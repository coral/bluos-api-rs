#![cfg(feature = "discover")]
use crate::Error;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use zeroconf::prelude::*;
use zeroconf::{BrowserEvent, MdnsBrowser, ServiceType};

#[derive(Debug)]
pub struct DiscoveredBluOSDevice {
    pub name: String,
    pub hostname: String,
    pub port: u16,
}

#[derive(Default)]
pub struct Discovery {
    // Dropping the sender tells the polling thread to stop.
    cancel: Option<oneshot::Sender<()>>,
}

impl Discovery {
    pub fn new() -> Self {
        Self::default()
    }

    /// Stream BluOS devices found via mDNS until this discovery or the receiver is dropped.
    pub async fn discover(&mut self) -> Result<mpsc::Receiver<DiscoveredBluOSDevice>, Error> {
        if self.cancel.as_ref().is_some_and(|tx| !tx.is_closed()) {
            return Err(Error::AlreadyDiscovering);
        }

        let (tx, rx) = mpsc::channel(200);
        let (cancel, mut cancelled) = oneshot::channel();
        let (ready, started) = oneshot::channel();
        let service = ServiceType::new("musc", "tcp")?;
        tokio::task::spawn_blocking(move || {
            let mut browser = MdnsBrowser::new(service);
            let devices = tx.clone();
            browser.set_service_callback(Box::new(move |event, _| {
                if let Ok(BrowserEvent::Add(device)) = event {
                    let _ = devices.try_send(DiscoveredBluOSDevice {
                        name: device.name().clone(),
                        hostname: device.address().clone(),
                        port: *device.port(),
                    });
                }
            }));

            let event_loop = match browser.browse_services() {
                Ok(event_loop) => event_loop,
                Err(error) => {
                    let _ = ready.send(Err(error));
                    return;
                }
            };
            let _ = ready.send(Ok(()));
            while !tx.is_closed()
                && matches!(
                    cancelled.try_recv(),
                    Err(oneshot::error::TryRecvError::Empty)
                )
            {
                if event_loop.poll(Duration::from_millis(500)).is_err() {
                    break;
                }
            }
        });

        started.await.map_err(|_| Error::NoBluOSError)??;
        self.cancel = Some(cancel);
        Ok(rx)
    }

    /// Return the first BluOS device found on the network.
    pub async fn discover_one() -> Result<DiscoveredBluOSDevice, Error> {
        let mut discovery = Self::new();
        let mut devices = discovery.discover().await?;
        devices.recv().await.ok_or(Error::NoBluOSError)
    }
}
