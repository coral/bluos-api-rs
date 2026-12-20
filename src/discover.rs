use crate::{Error, Result};
use lsdp::{
    ClassID, HUB, Message, PAIR, PLAYER, PORT, QueryMessage, SECONDARY,
    net::{Config, Listener},
};
use std::{
    collections::{HashMap, HashSet},
    net::{Ipv4Addr, SocketAddrV4, ToSocketAddrs},
    time::Duration,
};
use tokio::sync::mpsc;
use zeroconf::{BrowserEvent, MdnsBrowser, ServiceType, prelude::*};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveredBluOSDevice {
    pub name: String,
    pub hostname: String,
    pub port: u16,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Added(DiscoveredBluOSDevice),
    Removed(DiscoveredBluOSDevice),
}
#[derive(Clone, Debug)]
pub struct Discovery {
    pub mdns: bool,
    pub lsdp: bool,
    pub broadcast: Ipv4Addr,
    pub timeout: Duration,
}
impl Default for Discovery {
    fn default() -> Self {
        Self {
            mdns: true,
            lsdp: true,
            broadcast: Ipv4Addr::BROADCAST,
            timeout: Duration::from_secs(75),
        }
    }
}
type Source = (u16, Vec<u8>);
enum Update {
    Add(Source, DiscoveredBluOSDevice),
    Remove(Source),
    Failure(Error),
}
fn mdns(service: &'static str, class: u16, tx: mpsc::Sender<Update>) -> Result<()> {
    let mut browser = MdnsBrowser::new(ServiceType::new(service, "tcp")?);
    let sender = tx.clone();
    browser.set_service_callback(Box::new(move |event, _| {
        let update = match event {
            Ok(BrowserEvent::Add(d)) => Update::Add(
                (class, d.name().as_bytes().to_vec()),
                DiscoveredBluOSDevice {
                    name: d.name().clone(),
                    hostname: if matches!(d.address().as_str(), "0.0.0.0" | "::") {
                        let host = d.host_name().as_str();
                        (host, *d.port())
                            .to_socket_addrs()
                            .ok()
                            .and_then(|mut addresses| addresses.find(|a| a.is_ipv4()))
                            .map(|a| a.ip().to_string())
                            .unwrap_or_else(|| host.to_owned())
                    } else {
                        d.address().clone()
                    },
                    port: *d.port(),
                },
            ),
            Ok(BrowserEvent::Remove(d)) => Update::Remove((class, d.name().as_bytes().to_vec())),
            Err(e) => Update::Failure(e.into()),
        };
        let _ = sender.try_send(update);
    }));
    let events = browser.browse_services()?;
    while !tx.is_closed() {
        events.poll(Duration::from_millis(250))?;
    }
    Ok(())
}
async fn listen(addr: Ipv4Addr, tx: mpsc::Sender<Update>) -> Result<()> {
    let mut listener = Listener::bind(Config {
        destination: SocketAddrV4::new(addr, PORT),
        ..Config::default()
    })?;
    listener.start_query(QueryMessage::new(vec![
        ClassID::Player,
        ClassID::SecondaryPlayer,
        ClassID::Pair,
        ClassID::Hub,
    ]))?;
    loop {
        tokio::select! {
            _ = tx.closed() => return Ok(()),
            packet = listener.recv() => publish(packet?.messages, &tx).await,
        }
    }
}

async fn publish(messages: Vec<Message>, tx: &mpsc::Sender<Update>) {
    for msg in messages {
        match msg {
            Message::Announce {
                node,
                address,
                records,
            } => {
                let Ok(ip) = lsdp::ip_address(&address) else {
                    continue;
                };
                let host = ip.to_string();
                for record in records {
                    if !matches!(record.class, PLAYER | SECONDARY | PAIR | HUB) {
                        continue;
                    }
                    let port = record
                        .get("port")
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(11000);
                    let device = DiscoveredBluOSDevice {
                        name: record.get("name").unwrap_or(&host).into(),
                        hostname: host.clone(),
                        port,
                    };
                    let _ = tx
                        .send(Update::Add((record.class, node.clone()), device))
                        .await;
                }
            }
            Message::Delete { node, classes } => {
                for class in classes {
                    let _ = tx.send(Update::Remove((class, node.clone()))).await;
                }
            }
            _ => {}
        }
    }
}
impl Discovery {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn discover(&self) -> mpsc::Receiver<Result<Event>> {
        let (tx, rx) = mpsc::channel(128);
        let (out, results) = mpsc::channel(128);
        if self.mdns {
            for (kind, class) in [("musc", 101), ("musp", 103)] {
                let tx = tx.clone();
                tokio::task::spawn_blocking(move || {
                    if let Err(e) = mdns(kind, class, tx.clone()) {
                        let _ = tx.try_send(Update::Failure(e));
                    }
                });
            }
        }
        if self.lsdp {
            let tx = tx.clone();
            let addr = self.broadcast;
            tokio::spawn(async move {
                if let Err(e) = listen(addr, tx.clone()).await {
                    let _ = tx.send(Update::Failure(e)).await;
                }
            });
        }
        drop(tx);
        tokio::spawn(merge(rx, out));
        results
    }
    pub async fn first(&self) -> Result<DiscoveredBluOSDevice> {
        let mut events = self.discover();
        tokio::time::timeout(self.timeout, async {
            let mut error = Error::NoPlayer;
            while let Some(event) = events.recv().await {
                match event {
                    Ok(Event::Added(d)) => return Ok(d),
                    Ok(_) => {}
                    Err(e) => error = e,
                }
            }
            Err(error)
        })
        .await
        .map_err(|_| Error::NoPlayer)?
    }
    pub async fn discover_one() -> Result<DiscoveredBluOSDevice> {
        Self::new().first().await
    }
}

async fn merge(mut rx: mpsc::Receiver<Update>, out: mpsc::Sender<Result<Event>>) {
    let mut devices: HashMap<(String, u16), (DiscoveredBluOSDevice, HashSet<Source>)> =
        HashMap::new();
    loop {
        let update = tokio::select! {
            _ = out.closed() => break,
            msg = rx.recv() => match msg { Some(m) => m, None => break },
        };
        match update {
            Update::Failure(e) => {
                let _ = out.send(Err(e)).await;
            }
            Update::Add(source, d) => {
                let (_, sources) = devices
                    .entry((d.hostname.clone(), d.port))
                    .or_insert_with(|| (d.clone(), HashSet::new()));
                if sources.is_empty() {
                    let _ = out.send(Ok(Event::Added(d))).await;
                }
                sources.insert(source);
            }
            Update::Remove(source) => {
                let mut removed = vec![];
                devices.retain(|_, (d, s)| {
                    s.remove(&source);
                    if s.is_empty() {
                        removed.push(d.clone());
                        false
                    } else {
                        true
                    }
                });
                for d in removed {
                    let _ = out.send(Ok(Event::Removed(d))).await;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn merge_sources_and_remove_last() {
        let (tx, rx) = mpsc::channel(8);
        let (out, mut events) = mpsc::channel(8);
        let device = DiscoveredBluOSDevice {
            name: "Player".into(),
            hostname: "192.0.2.1".into(),
            port: 11010,
        };
        let mdns = (103, b"Player".to_vec());
        tx.send(Update::Add(mdns.clone(), device.clone()))
            .await
            .unwrap();
        let announce = Message::Announce {
            node: vec![1],
            address: vec![192, 0, 2, 1],
            records: vec![lsdp::Record {
                class: SECONDARY,
                txt: vec![(b"port".to_vec(), b"11010".to_vec())],
            }],
        };
        publish(vec![announce.clone(), announce], &tx).await;
        tx.send(Update::Remove(mdns)).await.unwrap();
        publish(
            vec![Message::Delete {
                node: vec![1],
                classes: vec![SECONDARY],
            }],
            &tx,
        )
        .await;
        drop(tx);
        merge(rx, out).await;
        assert_eq!(
            events.recv().await.unwrap().unwrap(),
            Event::Added(device.clone())
        );
        assert_eq!(
            events.recv().await.unwrap().unwrap(),
            Event::Removed(device)
        );
        assert!(events.recv().await.is_none());
    }
}
