use crate::*;
use std::{marker::PhantomData, net::SocketAddr, time::Duration};
pub type Params<'a> = &'a [(&'a str, &'a str)];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Player,
    Admin,
    Settings,
    Library,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
}
#[derive(Clone)]
pub struct Encoded {
    pub method: Method,
    pub target: Target,
    pub path: String,
    pub body: Vec<u8>,
    pub timeout: Duration,
    pub headers: Vec<(String, String)>,
}
pub struct Response {
    pub status: u16,
    pub body: Vec<u8>,
    pub headers: Vec<(String, String)>,
}
impl Response {
    pub fn ok(body: impl Into<Vec<u8>>) -> Self {
        Self {
            status: 200,
            body: body.into(),
            headers: vec![],
        }
    }
}
pub struct Request<T> {
    wire: Encoded,
    error: Option<&'static str>,
    output: PhantomData<T>,
}
fn encode(params: Params) -> String {
    form_urlencoded::Serializer::new(String::new())
        .extend_pairs(params.iter().copied())
        .finish()
}
impl<T> Request<T> {
    pub fn get(path: &str) -> Self {
        Self {
            wire: Encoded {
                method: Method::Get,
                target: Target::Player,
                path: path.into(),
                body: vec![],
                timeout: Duration::from_secs(30),
                headers: vec![],
            },
            error: None,
            output: PhantomData,
        }
    }
    pub fn target(mut self, t: Target) -> Self {
        self.wire.target = t;
        self
    }
    pub fn timeout(mut self, d: Duration) -> Self {
        self.wire.timeout = d;
        self
    }
    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.wire.headers.push((name.into(), value.into()));
        self
    }
    pub fn params(mut self, p: Params) -> Self {
        if !p.is_empty() {
            self.wire.path.push(if self.wire.path.contains('?') {
                '&'
            } else {
                '?'
            });
            self.wire.path.push_str(&encode(p));
        }
        self
    }
    pub fn param(self, k: &str, v: impl ToString) -> Self {
        self.params(&[(k, &v.to_string())])
    }
    pub fn optional(self, k: &str, v: Option<impl ToString>) -> Self {
        if let Some(v) = v {
            self.param(k, v)
        } else {
            self
        }
    }
    pub fn form(mut self, p: Params) -> Self {
        self.wire.method = Method::Post;
        self.wire.body = encode(p).into_bytes();
        self.header("Content-Type", "application/x-www-form-urlencoded")
    }
    fn check(mut self, ok: bool, msg: &'static str) -> Self {
        if !ok {
            self.error = Some(msg)
        }
        self
    }
    fn poll(self, etag: &str, seconds: u32) -> Self {
        self.param("timeout", seconds)
            .param("etag", etag)
            .timeout(Duration::from_secs(u64::from(seconds) + 10))
            .check(seconds > 0 && !etag.is_empty(), "poll")
    }
    pub fn encode(&self) -> Result<Encoded> {
        if let Some(e) = self.error {
            return Err(Error::Invalid(e));
        }
        let p = &self.wire.path;
        if !(p.starts_with('/') || p.starts_with("http://"))
            || p.starts_with("//")
            || p.contains(['#', '\\'])
            || p.chars().any(char::is_control)
        {
            return Err(Error::Invalid("player URI"));
        }
        Ok(self.wire.clone())
    }
}
impl<T: Decode> Request<T> {
    pub fn decode(&self, r: Response) -> Result<T> {
        if !(200..300).contains(&r.status) {
            return Err(Error::Http(r.status));
        }
        T::decode(&r.body)
    }
}
#[repr(u8)]
#[derive(Clone, Copy, Debug)]
pub enum Repeat {
    Queue,
    Track,
    Off,
}
#[repr(u8)]
#[derive(Clone, Copy, Debug)]
pub enum BluetoothMode {
    Manual,
    Automatic,
    Guest,
    Disabled,
}
#[derive(Clone, Copy, Debug)]
pub enum Input {
    Spdif,
    Analog,
    Coax,
    Bluetooth,
    Arc,
    Earc,
    Phono,
    Computer,
    Aesebu,
    Balanced,
    Microphone,
}
#[derive(Clone, Copy, Debug)]
pub enum PresetSelection {
    Id(u32),
    Next,
    Previous,
}
fn group<T>(path: &str, players: &[SocketAddr]) -> Request<T> {
    let req = Request::get(path);
    if let [p] = players {
        return req.param("slave", p.ip()).param("port", p.port());
    }
    let hosts = players
        .iter()
        .map(|x| x.ip().to_string())
        .collect::<Vec<_>>()
        .join(",");
    let ports = players
        .iter()
        .map(|x| x.port().to_string())
        .collect::<Vec<_>>()
        .join(",");
    req.param("slaves", hosts)
        .param("ports", ports)
        .check(!players.is_empty(), "players")
}
fn capture_url(v: &str) -> String {
    if v.contains(':') {
        return v.into();
    }
    form_urlencoded::parse(format!("v={v}").as_bytes())
        .next()
        .map(|(_, v)| v.into_owned())
        .unwrap_or_default()
}
pub fn raw(path: &str) -> Request<Vec<u8>> {
    Request::get(path)
}
include!("protocol/volume.rs");
include!("protocol/groups.rs");
include!("protocol/alarms.rs");
include!("protocol/library.rs");
include!("protocol/playback.rs");
include!("protocol/transport.rs");
include!("protocol/queue.rs");
include!("protocol/presets.rs");
include!("protocol/browse.rs");
include!("protocol/system.rs");
include!("protocol/inputs.rs");
include!("protocol/devices.rs");
include!("protocol/settings.rs");
include!("protocol/ui.rs");

macro_rules! operations {
    ($emit:ident) => {
        volume_operations!($emit);
        groups_operations!($emit);
        alarms_operations!($emit);
        library_operations!($emit);
        playback_operations!($emit);
        transport_operations!($emit);
        queue_operations!($emit);
        presets_operations!($emit);
        browse_operations!($emit);
        system_operations!($emit);
        inputs_operations!($emit);
        devices_operations!($emit);
        settings_operations!($emit);
        ui_operations!($emit);
    };
}

macro_rules! declare {
    ($(fn $name:ident($($arg:ident: $ty:ty),* $(,)?) -> $out:ty $body:block)*) => {
        $(pub fn $name($($arg: $ty),*) -> Request<$out> $body)*
    };
}
operations!(declare);
impl Request<Volume> {
    pub fn group_volume(self, enabled: bool) -> Self {
        self.param("tell_slaves", u8::from(enabled))
    }
}

#[derive(Clone, Debug)]
pub struct AlarmSchedule<'a> {
    pub id: Option<u32>,
    pub hour: u8,
    pub minute: u8,
    /// Sunday through Saturday.
    pub days: [bool; 7],
    pub duration: Option<u32>,
    pub end: Option<(u8, u8)>,
    pub volume: u8,
    pub fade_in: bool,
    pub enabled: bool,
    pub source: &'a str,
    pub timezone: &'a str,
}
impl AlarmSchedule<'_> {
    pub fn request(&self) -> Request<Update<Alarms>> {
        let days = self
            .days
            .map(|v| if v { '1' } else { '0' })
            .into_iter()
            .collect::<String>();
        save_alarm(&[])
            .optional("id", self.id)
            .param("days", days)
            .param("hour", format!("{:02}", self.hour))
            .param("minute", format!("{:02}", self.minute))
            .optional("duration", self.duration)
            .optional("end", self.end.map(|(h, m)| format!("{h:02}{m:02}")))
            .param("volume", self.volume)
            .param("fadein", u8::from(self.fade_in))
            .param("enable", u8::from(self.enabled))
            .param("source", self.source)
            .param("tz", self.timezone)
            .check(
                self.hour < 24
                    && self.minute < 60
                    && self.volume <= 100
                    && self
                        .end
                        .is_none_or(|(h, m)| h < 24 && m < 60 && self.duration.is_none()),
                "alarm schedule",
            )
    }
}
