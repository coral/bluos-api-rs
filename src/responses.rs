use crate::{Error, Request, Result, protocol};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, str::FromStr};

/// Ordered player metadata. Preserves firmware-specific children and attributes.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Element {
    pub name: String,
    pub attributes: BTreeMap<String, String>,
    pub text: String,
    pub children: Vec<Element>,
}
impl Element {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let xml = std::str::from_utf8(bytes).map_err(|_| Error::Malformed("UTF-8".into()))?;
        let doc = roxmltree::Document::parse(xml).map_err(|e| Error::Malformed(e.to_string()))?;
        fn read(node: roxmltree::Node, depth: u8) -> Result<Element> {
            if depth > 64 {
                return Err(Error::Malformed("XML depth".into()));
            }
            Ok(Element {
                name: node.tag_name().name().into(),
                attributes: node
                    .attributes()
                    .map(|a| (a.name().into(), a.value().into()))
                    .collect(),
                text: node
                    .children()
                    .filter(|n| n.is_text())
                    .filter_map(|n| n.text())
                    .collect(),
                children: node
                    .children()
                    .filter(|n| n.is_element())
                    .map(|n| read(n, depth + 1))
                    .collect::<Result<_>>()?,
            })
        }
        let root = read(doc.root_element(), 0)?;
        if root.name.eq_ignore_ascii_case("error") {
            return Err(Error::Player {
                message: root.get("message").unwrap_or(&root.text).into(),
                details: root.items("detail").map(|x| x.text.clone()).collect(),
            });
        }
        Ok(root)
    }
    pub fn items<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a Self> {
        self.children.iter().filter(move |x| x.name == key)
    }
    pub fn child(&self, key: &str) -> Option<&Self> {
        self.children.iter().find(|x| x.name == key)
    }
    pub fn get(&self, key: &str) -> Option<&str> {
        if key == "#text" {
            return Some(&self.text);
        }
        self.attributes
            .get(key)
            .map(String::as_str)
            .or_else(|| self.child(key).map(|x| x.text.as_str()))
    }
    pub fn value<T: FromStr>(&self, key: &str) -> Result<Option<T>> {
        self.get(key)
            .filter(|s| !s.is_empty())
            .map(|v| {
                v.parse()
                    .map_err(|_| Error::Malformed(format!("invalid {key}")))
            })
            .transpose()
    }
    pub fn flag(&self, key: &str) -> Result<Option<bool>> {
        match self.get(key) {
            None | Some("") => Ok(None),
            Some("true" | "1") => Ok(Some(true)),
            Some("false" | "0") => Ok(Some(false)),
            _ => Err(Error::Malformed(key.into())),
        }
    }
    pub fn descendants(&self) -> impl Iterator<Item = &Self> {
        let mut stack = vec![self];
        std::iter::from_fn(move || {
            let node = stack.pop()?;
            stack.extend(node.children.iter().rev());
            Some(node)
        })
    }
}
pub trait Decode: Sized {
    fn decode(bytes: &[u8]) -> Result<Self>;
}
impl Decode for Element {
    fn decode(b: &[u8]) -> Result<Self> {
        Self::parse(b)
    }
}
impl Decode for Vec<u8> {
    fn decode(b: &[u8]) -> Result<Self> {
        Ok(b.to_vec())
    }
}
impl Decode for String {
    fn decode(b: &[u8]) -> Result<Self> {
        String::from_utf8(b.to_vec()).map_err(|_| Error::Malformed("UTF-8".into()))
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum Reply {
    Empty,
    Xml(Element),
    Text(String),
}
impl Decode for Reply {
    fn decode(b: &[u8]) -> Result<Self> {
        let b = b.trim_ascii();
        if b.is_empty() {
            return Ok(Self::Empty);
        }
        if b.starts_with(b"<") && !b.starts_with(b"<!") && !b.starts_with(b"<html") {
            return Element::parse(b).map(Self::Xml);
        }
        String::decode(b).map(Self::Text)
    }
}
macro_rules! model {
    ($ty:ident, $root:literal, {$($field:ident: $t:ty = $key:literal),* $(,)?}) => {
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        pub struct $ty {
            $(pub $field: Option<$t>,)*
            pub raw: Element,
        }
        impl Decode for $ty {
            fn decode(bytes: &[u8]) -> Result<Self> {
                Self::from_element(Element::parse(bytes)?)
            }
        }
        impl $ty {
            pub fn from_element(raw: Element) -> Result<Self> {
                if !raw.name.eq_ignore_ascii_case($root) {
                    return Err(Error::Malformed(format!("expected {}, received {}", $root, raw.name)));
                }
                Ok(Self { $($field: raw.value($key)?,)* raw })
            }
        }
        impl std::ops::Deref for $ty {
            type Target = Element;
            fn deref(&self) -> &Element { &self.raw }
        }
    };
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum State {
    Play,
    Stop,
    Pause,
    Stream,
    Connecting,
    Unknown(String),
}
impl FromStr for State {
    type Err = std::convert::Infallible;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        Ok(match s {
            "play" => Self::Play,
            "stop" => Self::Stop,
            "pause" => Self::Pause,
            "stream" => Self::Stream,
            "connecting" => Self::Connecting,
            other => Self::Unknown(other.into()),
        })
    }
}
model!(Status, "status", {
    etag: String = "etag",
    state: State = "state",
    volume: i16 = "volume",
    db: f64 = "db",
    mute: u8 = "mute",
    mute_db: f64 = "muteDb",
    mute_volume: i16 = "muteVolume",
    group_name: String = "groupName",
    group_volume: i16 = "groupVolume",
    name: String = "name",
    album: String = "album",
    artist: String = "artist",
    title1: String = "title1",
    title2: String = "title2",
    title3: String = "title3",
    twoline_title1: String = "twoline_title1",
    twoline_title2: String = "twoline_title2",
    service: String = "service",
    service_icon: String = "serviceIcon",
    service_name: String = "serviceName",
    image: String = "image",
    station_image: String = "stationImage",
    filename: String = "fn",
    quality: String = "quality",
    stream_format: String = "streamFormat",
    stream_url: String = "streamUrl",
    seconds_played: i64 = "secs",
    total_length: i64 = "totlen",
    song: i64 = "song",
    repeat: u8 = "repeat",
    shuffle: u8 = "shuffle",
    pid: i64 = "pid",
    prid: i64 = "prid",
    sync_stat: i64 = "syncStat",
    sid: i64 = "sid",
    mid: i64 = "mid",
    mode: i64 = "mode",
    cursor: i64 = "cursor",
    indexing: i64 = "indexing",
    can_seek: u8 = "canSeek",
    alarm_seconds_remaining: i64 = "alarmsecondsremaining",
    sleep: String = "sleep",
    notify_url: String = "notifyurl",
    preset_id: String = "preset_id",
    preset_url: String = "preset_url",
});
impl Status {
    pub fn actions(&self) -> impl Iterator<Item = &Element> {
        self.child("actions")
            .into_iter()
            .flat_map(|e| e.items("action"))
    }
    pub fn is_stream(&self) -> bool {
        self.child("streamUrl").is_some()
    }
    pub fn can_move_playback(&self) -> Result<Option<bool>> {
        self.flag("canMovePlayback")
    }
}
model!(SyncStatus, "SyncStatus", {
    etag: String = "etag",
    id: String = "id",
    name: String = "name",
    brand: String = "brand",
    model: String = "model",
    model_name: String = "modelName",
    version: String = "version",
    schema_version: u32 = "schemaVersion",
    mac: String = "mac",
    icon: String = "icon",
    group: String = "group",
    zone: String = "zone",
    sync_stat: i64 = "syncStat",
    volume: i16 = "volume",
    db: f64 = "db",
    mute: u8 = "mute",
    mute_volume: i16 = "muteVolume",
    mute_db: f64 = "muteDb",
});
model!(Volume, "volume", {
    level: i16 = "#text",
    db: f64 = "db",
    offset_db: f64 = "offsetDb",
    mute: u8 = "mute",
    mute_volume: i16 = "muteVolume",
    mute_db: f64 = "muteDb",
    etag: String = "etag",
    source: String = "source",
});
model!(Playback, "state", {
    state: State = "#text",
});
model!(TrackId, "id", {
    id: i64 = "#text",
});
model!(Playlist, "playlist", {
    id: i64 = "id",
    length: u64 = "length",
    name: String = "name",
    modified: u8 = "modified",
    shuffle: u8 = "shuffle",
    repeat: u8 = "repeat",
});
model!(Song, "song", {
    id: i64 = "id",
    song_id: String = "songid",
    album_id: String = "albumid",
    artist_id: String = "artistid",
    title: String = "title",
    artist: String = "art",
    album: String = "alb",
    filename: String = "fn",
    quality: String = "quality",
    service: String = "service",
    image: String = "image",
});
model!(Browse, "browse", {
    sid: String = "sid",
    kind: String = "type",
    search_key: String = "searchKey",
    next_key: String = "nextKey",
    parent_key: String = "parentKey",
    service: String = "service",
    service_icon: String = "serviceIcon",
    service_name: String = "serviceName",
});
model!(BrowseItem, "item", {
    kind: String = "type",
    text: String = "text",
    text2: String = "text2",
    browse_key: String = "browseKey",
    image: String = "image",
    play_url: String = "playURL",
    autoplay_url: String = "autoplayURL",
    action_url: String = "actionURL",
    context_menu_key: String = "contextMenuKey",
    input_type: String = "inputType",
});
model!(Presets, "presets", {
    prid: i64 = "prid",
});
model!(Preset, "preset", {
    id: u32 = "id",
    name: String = "name",
    url: String = "url",
    image: String = "image",
});
model!(Saved, "saved", {
    entries: u64 = "entries",
});
model!(Deleted, "deleted", {
    position: u64 = "#text",
});
model!(Moved, "moved", {
    result: String = "#text",
});
model!(Doorbell, "status", {
    enable: u8 = "enable",
    volume: u8 = "volume",
    chime: String = "chime",
});
model!(Radio, "radiotime", {
    service: String = "service",
});
model!(Settings, "settings", {
    schema_version: u32 = "schemaVersion",
    page_id: String = "pageId",
});
model!(Services, "services", {
    schema_version: u32 = "schemaVersion",
    sid: String = "sid",
});
model!(Alarms, "alarms", {
    supports_end_time: String = "supportsEndTime",
});
model!(Screen, "screen", {
    id: String = "id",
    title: String = "screenTitle",
    version: String = "version",
});
model!(GroupAdded, "addSlave", {});
model!(Loaded, "loaded", {
    entries: u64 = "entries",
    service: String = "service",
});
#[derive(Debug, Clone, PartialEq)]
pub enum PresetResult {
    Loaded(Loaded),
    Playing(Playback),
}
impl Decode for PresetResult {
    fn decode(b: &[u8]) -> Result<Self> {
        let e = Element::parse(b)?;
        match e.name.as_str() {
            "loaded" => Loaded::from_element(e).map(Self::Loaded),
            _ => Playback::from_element(e).map(Self::Playing),
        }
    }
}
macro_rules! entries {
    ($model:ident,$method:ident,$tag:literal,$item:ident) => {
        impl $model {
            pub fn $method(&self) -> impl Iterator<Item = Result<$item>> {
                self.items($tag).cloned().map($item::from_element)
            }
        }
    };
}
entries!(Playlist, songs, "song", Song);
entries!(Presets, presets, "preset", Preset);
entries!(Browse, entries, "item", BrowseItem);
impl BrowseItem {
    pub fn context_menu(&self) -> impl Iterator<Item = &Element> {
        self.child("contextMenu")
            .into_iter()
            .flat_map(|m| m.items("item"))
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct IrCode(pub Option<String>);
impl Decode for IrCode {
    fn decode(b: &[u8]) -> Result<Self> {
        let e = Element::parse(b)?;
        if !matches!(e.name.as_str(), "IRCodes" | "lastscancode") {
            return Err(Error::Malformed(e.name));
        }
        Ok(Self(
            (!matches!(e.text.trim(), "" | "na")).then_some(e.text),
        ))
    }
}
model!(Battery, "battery", {
    level: u8 = "level",
    charging: u8 = "charging",
    icon: String = "icon",
});
model!(Action, "action", {
    name: String = "name",
    url: String = "url",
    notification: String = "notification",
    state: String = "state",
    text: String = "text",
    icon: String = "icon",
    hide: u8 = "hide",
});
model!(Slave, "slave", {
    id: String = "id",
    port: u16 = "port",
});
model!(Master, "master", {
    host: String = "#text",
    port: u16 = "port",
    reconnecting: String = "reconnecting",
});
model!(Alarm, "alarm", {
    id: String = "id",
    hour: u8 = "hour",
    minute: u8 = "minute",
    days: String = "days",
    duration: u32 = "duration",
    end: String = "end",
    volume: u8 = "volume",
    source: String = "source",
    service: String = "service",
    url: String = "url",
    image: String = "image",
});
model!(Service, "service", {
    name: String = "name",
    display_name: String = "displayname",
    kind: String = "type",
    icon: String = "icon",
});
model!(Setting, "setting", {
    id: String = "id",
    display_name: String = "displayName",
    url: String = "url",
    value: String = "value",
    name: String = "name",
    description: String = "description",
    class: String = "class",
});
model!(Category, "category", {
    text: String = "text",
    next_key: String = "nextKey",
    parent_key: String = "parentKey",
});
model!(Source, "item", {
    id: String = "id",
    url: String = "URL",
    input_type: String = "inputType",
    type_index: String = "typeIndex",
    player_name: String = "playerName",
    text: String = "text",
    image: String = "image",
});
entries!(SyncStatus, slaves, "slave", Slave);
entries!(GroupAdded, slaves, "slave", Slave);
entries!(Alarms, alarms, "alarm", Alarm);
entries!(Services, services, "service", Service);
entries!(Browse, categories, "category", Category);
entries!(Category, entries, "item", BrowseItem);
entries!(Radio, sources, "item", Source);
impl Radio {
    pub fn remote_sources(&self) -> impl Iterator<Item = Result<Source>> {
        self.descendants()
            .filter(|n| n.name == "remoteitem")
            .cloned()
            .map(|mut e| {
                e.name = "item".into();
                Source::from_element(e)
            })
    }
}
impl Settings {
    pub fn settings(&self) -> impl Iterator<Item = Result<Setting>> {
        self.descendants()
            .filter(|e| e.name == "setting")
            .cloned()
            .map(Setting::from_element)
    }
    pub fn input_ids(&self) -> impl Iterator<Item = &str> {
        self.descendants()
            .filter(|e| e.name == "menuGroup")
            .filter_map(|e| e.get("id"))
            .filter(|id| id.starts_with("capture-input"))
    }
}
impl SyncStatus {
    pub fn master(&self) -> Result<Option<Master>> {
        self.child("master")
            .cloned()
            .map(Master::from_element)
            .transpose()
    }
}
impl Element {
    pub fn battery(&self) -> Result<Option<Battery>> {
        self.child("battery")
            .cloned()
            .map(Battery::from_element)
            .transpose()
    }
    pub fn advertised(&self, key: &str) -> Result<Request<Reply>> {
        self.get(key)
            .filter(|v| !v.is_empty())
            .map(protocol::action)
            .ok_or(Error::Unsupported)
    }
}
impl Status {
    pub fn streaming_actions(&self) -> impl Iterator<Item = Result<Action>> {
        self.actions().cloned().map(Action::from_element)
    }
}

impl Element {
    /// Bind a Services request template to a selected item without performing I/O.
    pub fn bind(&self, item: &Element) -> Result<Request<Reply>> {
        let mut req = self.advertised("url")?;
        for parameter in &self.children {
            match parameter.name.as_str() {
                "requestParameter" => {
                    let (key, value) = parameter
                        .text
                        .trim()
                        .split_once('=')
                        .ok_or(Error::Invalid("requestParameter"))?;
                    req = req.param(key, value);
                }
                "requestItemParameter" => {
                    let key = parameter
                        .get("name")
                        .ok_or(Error::Invalid("parameter name"))?;
                    let source = parameter.get("source").unwrap_or(key);
                    if let Some(value) = item.get(source) {
                        req = req.param(key, value);
                    } else if !parameter.flag("optional")?.unwrap_or(false) {
                        return Err(Error::Invalid("missing item parameter"));
                    }
                }
                _ => {}
            }
        }
        Ok(req)
    }

    pub fn ui_route(&self, id: &str) -> Result<Request<Reply>> {
        self.items("item")
            .find(|e| e.get("id") == Some(id))
            .ok_or(Error::Unsupported)?
            .advertised("URI")
    }
}
