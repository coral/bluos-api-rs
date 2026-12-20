use crate::{Error, Request, Result};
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
    ($ty:ident, $root:literal, {$($field:ident: $t:ty = $key:literal),* $(,)?}
        $(, |$node:ident| {$($extra:ident: $kind:ty = $value:expr),* $(,)?})?
    ) => {
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        pub struct $ty {
            $(pub $field: Option<$t>,)*
            $($(pub $extra: $kind,)*)?
            pub raw: Element,
        }
        impl XmlModel for $ty {
            const ROOT: &'static str = $root;
            fn from_xml_element(element: Element) -> Result<Self> { Self::from_element(element) }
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
                $(let $node = &raw;)?
                Ok(Self {
                    $($field: raw.value($key)?,)*
                    $($($extra: $value,)*)?
                    raw
                })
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
mod devices;
mod library;
mod ui;
pub use devices::*;
pub use library::*;
pub use ui::*;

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
    service_type: String = "serviceType",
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
}, |e| {
    audio_quality: Option<Quality> = e.value("quality")?,
    repeat_mode: Option<RepeatMode> = e.value("repeat")?,
    muted: Option<bool> = e.flag("mute")?,
    shuffled: Option<bool> = e.flag("shuffle")?,
    sleep_minutes: Option<u32> = e.value("sleep")?,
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
    channel_mode: String = "channelMode",
    channel_name: String = "channelName",
    distance: f64 = "distance",
    waiting_to_pair_duration: u32 = "waitingToPairDuration",
    sync_stat: i64 = "syncStat",
    volume: i16 = "volume",
    db: f64 = "db",
    mute: u8 = "mute",
    mute_volume: i16 = "muteVolume",
    mute_db: f64 = "muteDb",
}, |e| {
    initialized: Option<bool> = e.flag("initialized")?,
    zone_master: Option<bool> = e.flag("zoneMaster")?,
    zone_controller: Option<bool> = e.flag("zoneController")?,
    managed_zone_slave: Option<bool> = e.flag("managedZoneSlave")?,
    pair_slave_only: Option<bool> = e.flag("pairSlaveOnly")?,
    waiting_to_pair: Option<bool> = e.flag("waitingToPair")?,
    has_subwoofer: Option<bool> = e.flag("hasSubwoofer")?,
    bluetooth_output: Option<BluetoothOutput> = e.model()?,
    zone_options: Option<ZoneOptions> = e.model()?,
    slave_volume: Option<SlaveVolume> = e.model()?,
    external_source: Option<ExternalSource> = e.child("externalSource").map(ExternalSource::read).transpose()?,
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
}, |e| {
    muted: Option<bool> = e.flag("mute")?,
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
}, |e| {
    repeat_mode: Option<RepeatMode> = e.value("repeat")?,
    shuffled: Option<bool> = e.flag("shuffle")?,
});
model!(Song, "song", {
    id: i64 = "id",
    sample_rate: u32 = "samplerate",
    sample_bits: u16 = "samplebits",
    channels: u16 = "channels",
    bitrate: u64 = "bitrate",
    audio_type: String = "atype",
    album_artist: String = "albumartist",
    composer: String = "composer",
    track: String = "track",
    disc: String = "discno",
    date: String = "date",
    duration_seconds: u64 = "time",
    album_id: String = "albumid",
    artist_id: String = "artistid",
    title: String = "title",
    artist: String = "art",
    album: String = "alb",
    filename: String = "fn",
    quality: String = "quality",
    service: String = "service",
    image: String = "image",
}, |e| {
    song_id: Option<String> = e.get("songID").or_else(|| e.get("songid")).map(str::to_owned),
    audio_quality: Option<Quality> = e.value("quality")?,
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
    volume: i16 = "volume",
    id: u32 = "id",
    name: String = "name",
    url: String = "url",
    image: String = "image",
}, |e| {
    shuffle: Option<bool> = e.flag("shuffle")?,
    can_shuffle: Option<bool> = e.flag("canShuffle")?,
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
}, |e| {
    groups: Vec<SettingsGroup> = devices::groups(e)?,
});
model!(Services, "services", {
    schema_version: u32 = "schemaVersion",
    sid: String = "sid",
});
model!(Alarms, "alarms", {
    supports_end_time: String = "supportsEndTime",
}, |e| {
    end_time_supported: Option<bool> = e.flag("supportsEndTime")?,
});
model!(Screen, "screen", {
    id: String = "id",
    title: String = "screenTitle",
    version: String = "version",
}, |e| {
    sections: Vec<UiNode> = ui::nodes(e)?,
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
    pub fn context_items(&self) -> impl Iterator<Item = Result<BrowseItem>> {
        self.context_menu().cloned().map(BrowseItem::from_element)
    }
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
}, |e| {
    enabled: Option<bool> = e.flag("enable")?,
    fade_in: Option<bool> = e.flag("fadein")?,
    shuffle: Option<bool> = e.flag("shuffle")?,
    can_shuffle: Option<bool> = e.flag("canShuffle")?,
    use_backup: Option<bool> = e.flag("useBackup")?,
});
model!(Service, "service", {
    name: String = "name",
    display_name: String = "displayname",
    kind: String = "type",
    icon: String = "icon",
}, |e| {
    requests: Vec<ServiceRequest> = devices::requests(e)?,
});
model!(Setting, "setting", {
    id: String = "id",
    display_name: String = "displayName",
    url: String = "url",
    value: String = "value",
    name: String = "name",
    description: String = "description",
    class: String = "class",
}, |e| {
    options: Vec<SettingValue> = e.items("value").map(SettingValue::read).collect::<Result<_>>()?,
    refresh: Option<bool> = e.flag("refresh")?,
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
    kind: String = "type",
    service_type: String = "serviceType",
    key: String = "key",
    player_name: String = "playerName",
    guide_id: String = "guide_id",
    preset_id: String = "preset_id",
    item: String = "item",
    current_track: String = "current_track",
    subtext: String = "subtext",
    playing: String = "playing",
    playing_image: String = "playing_image",
    topic_duration: String = "topic_duration",
    is_preset: String = "is_preset",
    has_profile: String = "has_profile",
    text: String = "text",
    image: String = "image",
});
entries!(SyncStatus, zone_slaves, "zoneSlave", ZoneSlave);
entries!(GroupAdded, zone_slaves, "zoneSlave", ZoneSlave);
entries!(SyncStatus, slaves, "slave", Slave);
entries!(GroupAdded, slaves, "slave", Slave);
entries!(Alarms, alarms, "alarm", Alarm);
entries!(Services, services, "service", Service);
entries!(Browse, categories, "category", Category);
entries!(Category, entries, "item", BrowseItem);
model!(RadioCategory, "category", {
    text: String = "text",
});
entries!(Radio, categories, "category", RadioCategory);
entries!(RadioCategory, sources, "item", Source);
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
    /// Decode an optional child using the model's XML tag.
    pub fn model<T: XmlModel>(&self) -> Result<Option<T>> {
        self.child(T::ROOT)
            .cloned()
            .map(T::from_xml_element)
            .transpose()
    }
    pub fn battery(&self) -> Result<Option<Battery>> {
        self.child("battery")
            .cloned()
            .map(Battery::from_element)
            .transpose()
    }
    pub fn advertised(&self, key: &str) -> Result<Request<Reply>> {
        self.get(key)
            .filter(|v| !v.is_empty())
            .map(Request::get)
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
        ServiceRequest::try_from(self)?.bind(item)
    }

    pub fn ui_route(&self, id: &str) -> Result<Request<Reply>> {
        self.items("item")
            .find(|e| e.get("id") == Some(id))
            .ok_or(Error::Unsupported)?
            .advertised("URI")
    }
}

/// Some firmware versions acknowledge a write without returning the updated resource.
#[derive(Debug, Clone, PartialEq)]
pub enum Update<T> {
    Updated(T),
    Empty,
    Other(Reply),
}
pub trait XmlModel: Sized {
    const ROOT: &'static str;
    fn from_xml_element(element: Element) -> Result<Self>;
}
impl<T: XmlModel> Decode for Update<T> {
    fn decode(bytes: &[u8]) -> Result<Self> {
        match Reply::decode(bytes)? {
            Reply::Empty => Ok(Self::Empty),
            Reply::Xml(e) if e.name.eq_ignore_ascii_case(T::ROOT) => {
                T::from_xml_element(e).map(Self::Updated)
            }
            other => Ok(Self::Other(other)),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ActionResult {
    Skip,
    Back,
    Love { liked: bool, skip: bool },
    Notification(String),
    Other(Reply),
}
impl Decode for ActionResult {
    fn decode(bytes: &[u8]) -> Result<Self> {
        let reply = Reply::decode(bytes)?;
        if let Reply::Xml(e) = &reply {
            match e.name.as_str() {
                "skip" => return Ok(Self::Skip),
                "back" => return Ok(Self::Back),
                "love" => {
                    return Ok(Self::Love {
                        liked: e
                            .flag("#text")?
                            .ok_or_else(|| Error::Malformed("love".into()))?,
                        skip: e.flag("skip")?.unwrap_or(false),
                    });
                }
                "response" => return Ok(Self::Notification(e.text.clone())),
                _ => {}
            }
        }
        Ok(Self::Other(reply))
    }
}
model!(MediaInfo, "info", {
    title: String = "title",
    artist: String = "artist",
    album: String = "album",
    image: String = "image",
    service: String = "service",
});
