use crate::{protocol::*, *};
use std::net::SocketAddr;

pub trait Transport {
    fn send(&self, request: Encoded) -> Result<Response>;
}
pub struct Client<T> {
    pub transport: T,
}
macro_rules! sync_methods {
    ($(fn $name:ident($($arg:ident: $ty:ty),* $(,)?) -> $out:ty $body:block)*) => {
        $(pub fn $name(&self, $($arg: $ty),*) -> Result<$out> {
            self.execute(protocol::$name($($arg),*))
        })*
    };
}
impl<T: Transport> Client<T> {
    pub fn with_transport(transport: T) -> Self {
        Self { transport }
    }
    pub fn execute<R: Decode>(&self, request: Request<R>) -> Result<R> {
        request.decode(self.transport.send(request.encode()?)?)
    }
    operations!(sync_methods);
}
#[derive(Clone, Debug)]
pub struct Player {
    pub host: String,
    pub port: u16,
    pub admin_port: u16,
    pub settings_port: u16,
    pub library_port: u16,
}
impl Player {
    pub fn new(host: impl Into<String>) -> Self {
        Self {
            host: host.into(),
            port: 11000,
            admin_port: 80,
            settings_port: 11001,
            library_port: 11004,
        }
    }
    pub fn port_for(&self, target: Target) -> u16 {
        match target {
            Target::Player => self.port,
            Target::Admin => self.admin_port,
            Target::Settings => self.settings_port,
            Target::Library => self.library_port,
        }
    }
    #[cfg(any(feature = "async", feature = "blocking"))]
    fn url(&self, r: &Encoded, redirect: Option<(&url::Url, &str)>) -> Result<url::Url> {
        let host = if self.host.parse::<std::net::Ipv6Addr>().is_ok() {
            format!("[{}]", self.host)
        } else {
            self.host.clone()
        };
        if host.contains(['/', '?', '#', '@', '\\']) {
            return Err(Error::Invalid("host"));
        }
        let base = url::Url::parse(&format!("http://{host}:{}/", self.port_for(r.target)))
            .map_err(|_| Error::Invalid("host"))?;
        let (origin, path) = redirect.unwrap_or((&base, r.path.as_str()));
        let dest = origin.join(path).map_err(|_| Error::Invalid("URI"))?;
        if dest.scheme() != "http"
            || dest.host() != base.host()
            || !dest.username().is_empty()
            || dest.password().is_some()
            || ![
                self.port,
                self.admin_port,
                self.settings_port,
                self.library_port,
            ]
            .contains(&dest.port_or_known_default().unwrap_or(0))
        {
            return Err(Error::Redirect);
        }
        Ok(dest)
    }
}
impl From<SocketAddr> for Player {
    fn from(a: SocketAddr) -> Self {
        Self {
            port: a.port(),
            ..Self::new(a.ip().to_string())
        }
    }
}
#[cfg(feature = "discover")]
impl From<DiscoveredBluOSDevice> for Player {
    fn from(d: DiscoveredBluOSDevice) -> Self {
        Self {
            port: d.port,
            ..Self::new(d.hostname)
        }
    }
}
#[cfg(any(feature = "async", feature = "blocking"))]
fn redirect(status: u16, method: Method) -> bool {
    method == Method::Get && matches!(status, 301 | 302 | 303 | 307 | 308)
}
#[cfg(feature = "async")]
#[derive(Clone)]
pub struct BluOS {
    pub player: Player,
    http: reqwest::Client,
}
#[cfg(feature = "async")]
fn http_error(e: reqwest::Error) -> Error {
    Error::Transport(e.without_url().to_string())
}
#[cfg(feature = "async")]
macro_rules! async_methods {
    ($(fn $name:ident($($arg:ident: $ty:ty),* $(,)?) -> $out:ty $body:block)*) => {
        $(pub async fn $name(&self, $($arg: $ty),*) -> Result<$out> {
            self.execute(protocol::$name($($arg),*)).await
        })*
    };
}
#[cfg(feature = "async")]
impl BluOS {
    pub fn new(host: impl Into<String>) -> Result<Self> {
        Self::from_player(Player::new(host))
    }
    pub fn from_player(player: Player) -> Result<Self> {
        Ok(Self {
            player,
            http: reqwest::Client::builder()
                .no_proxy()
                .redirect(reqwest::redirect::Policy::none())
                .retry(reqwest::retry::never())
                .build()
                .map_err(http_error)?,
        })
    }
    pub async fn execute<R: Decode>(&self, request: Request<R>) -> Result<R> {
        let r = request.encode()?;
        let mut url = self.player.url(&r, None)?;
        for _ in 0..5 {
            let mut b = match r.method {
                Method::Get => self.http.get(url.clone()),
                Method::Post => self.http.post(url.clone()).body(r.body.clone()),
            };
            for (k, v) in &r.headers {
                b = b.header(k, v)
            }
            let res = b.timeout(r.timeout).send().await.map_err(http_error)?;
            let status = res.status().as_u16();
            if redirect(status, r.method) {
                let path = res
                    .headers()
                    .get("location")
                    .and_then(|h| h.to_str().ok())
                    .ok_or(Error::Redirect)?;
                url = self.player.url(&r, Some((&url, path)))?;
                continue;
            }
            let headers = res
                .headers()
                .iter()
                .filter_map(|(k, v)| Some((k.to_string(), v.to_str().ok()?.into())))
                .collect();
            let body = res.bytes().await.map_err(http_error)?.to_vec();
            return request.decode(Response {
                status,
                headers,
                body,
            });
        }
        Err(Error::Redirect)
    }
    operations!(async_methods);
}
#[cfg(feature = "blocking")]
pub type BlockingBluOS = Client<BlockingTransport>;
#[cfg(feature = "blocking")]
pub struct BlockingTransport {
    pub player: Player,
    http: ureq::Agent,
}
#[cfg(feature = "blocking")]
impl Client<BlockingTransport> {
    pub fn new(host: impl Into<String>) -> Result<Self> {
        Self::from_player(Player::new(host))
    }
    pub fn from_player(player: Player) -> Result<Self> {
        let config = ureq::Agent::config_builder()
            .proxy(None)
            .max_redirects(0)
            .http_status_as_error(false)
            .build();
        Ok(Self::with_transport(BlockingTransport {
            player,
            http: config.into(),
        }))
    }
}
#[cfg(feature = "blocking")]
impl Transport for BlockingTransport {
    fn send(&self, r: Encoded) -> Result<Response> {
        let mut url = self.player.url(&r, None)?;
        for _ in 0..5 {
            macro_rules! configure {
                ($b:expr) => {{
                    let mut builder = $b.config().timeout_global(Some(r.timeout)).build();
                    for (k, v) in &r.headers {
                        builder = builder.header(k.as_str(), v.as_str())
                    }
                    builder
                }};
            }
            let mut res = match r.method {
                Method::Get => configure!(self.http.get(url.as_str())).call(),
                Method::Post => configure!(self.http.post(url.as_str())).send(&r.body[..]),
            }
            .map_err(|_| Error::Transport("blocking HTTP request failed".into()))?;
            let status = res.status().as_u16();
            if redirect(status, r.method) {
                let path = res
                    .headers()
                    .get("location")
                    .and_then(|h| h.to_str().ok())
                    .ok_or(Error::Redirect)?;
                url = self.player.url(&r, Some((&url, path)))?;
                continue;
            }
            let headers = res
                .headers()
                .iter()
                .filter_map(|(k, v)| Some((k.to_string(), v.to_str().ok()?.into())))
                .collect();
            let body = res
                .body_mut()
                .with_config()
                .limit(64 * 1024 * 1024)
                .read_to_vec()
                .map_err(|_| Error::Transport("reading response".into()))?;
            return Ok(Response {
                status,
                headers,
                body,
            });
        }
        Err(Error::Redirect)
    }
}

#[cfg(all(test, any(feature = "async", feature = "blocking")))]
mod tests {
    use super::*;
    #[test]
    fn routing() -> Result<()> {
        let player = Player::new("::1");
        let req = settings().encode()?;
        let url = player.url(&req, None)?;
        assert_eq!(url.as_str(), "http://[::1]:11000/Settings");
        assert!(
            player
                .url(&req, Some((&url, "http://[::1]:11001/Settings")))
                .is_ok()
        );
        for uri in [
            "http://example.org/",
            "//other/",
            "http://[::1]:9000/",
            "http://user@[::1]/",
        ] {
            assert!(matches!(
                player.url(&req, Some((&url, uri))),
                Err(Error::Redirect)
            ));
        }
        Ok(())
    }
}
