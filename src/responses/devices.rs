use super::*;
model!(Version, "version", {
    version: String = "#text",
});
model!(SleepTimer, "sleep", {
    minutes: u32 = "#text",
});
model!(SlaveVolume, "slaveVolume", {
    min: f64 = "min",
    max: f64 = "max",
    step: f64 = "step",
    db: f64 = "#text",
});
model!(UpgradeStatus, "upgrade", {}, |e| {
    in_progress: Option<bool> = e.flag("inProgress")?,
    available: Option<bool> = e.flag("available")?,
});
model!(Shares, "shares", {
    count: u32 = "count",
}, |e| {
    entries: Vec<Share> = e.items("share").cloned().map(Share::from_element).collect::<Result<_>>()?,
});
model!(Share, "share", {
    name: String = "sharename",
    username: String = "username",
});
model!(BluetoothDevices, "btdevices", {
    etag: String = "etag",
}, |e| {
    connecting: Option<bool> = e.flag("connecting")?,
    devices: Vec<BluetoothDevice> = e.items("device").cloned().map(BluetoothDevice::from_element).collect::<Result<_>>()?,
});
model!(BluetoothDevice, "device", {
    id: String = "id",
    name: String = "name",
    kind: String = "type",
    mac: String = "mac",
}, |e| {
    paired: Option<bool> = e.flag("paired")?,
    connecting: Option<bool> = e.flag("connecting")?,
    connected: Option<bool> = e.flag("connected")?,
});
model!(UnpairedPlayers, "unpairedSlaves", {}, |e| {
    players: Vec<UnpairedPlayer> = e.items("unpairedSlave").cloned().map(UnpairedPlayer::from_element).collect::<Result<_>>()?,
});
model!(UnpairedPlayer, "unpairedSlave", {
    brand: String = "brand",
    model: String = "model",
    model_name: String = "modelName",
    version: String = "version",
    mac: String = "mac",
    pair_url: String = "pairUrl",
});

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExternalSource {
    pub id: Option<String>,
    pub name: Option<String>,
    pub is_bluos: Option<bool>,
    pub inputs: Vec<ExternalSource>,
}
impl ExternalSource {
    pub(super) fn read(e: &Element) -> Result<Self> {
        Ok(Self {
            id: e.value("id")?,
            name: e.value("name")?,
            is_bluos: e.flag("isBluos")?,
            inputs: e.items("item").map(Self::read).collect::<Result<_>>()?,
        })
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SettingsGroup {
    pub id: Option<String>,
    pub display_name: Option<String>,
    pub icon: Option<String>,
    pub url: Option<String>,
    pub settings: Vec<Setting>,
    pub groups: Vec<SettingsGroup>,
}
pub(super) fn groups(e: &Element) -> Result<Vec<SettingsGroup>> {
    e.items("menuGroup")
        .map(|g| {
            Ok(SettingsGroup {
                id: g.value("id")?,
                display_name: g.value("displayName")?,
                icon: g.value("icon")?,
                url: g.value("url")?,
                settings: g
                    .items("setting")
                    .cloned()
                    .map(Setting::from_element)
                    .collect::<Result<_>>()?,
                groups: groups(g)?,
            })
        })
        .collect()
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SettingValue {
    pub name: Option<String>,
    pub display_name: Option<String>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub min_range: Option<f64>,
    pub units: Option<String>,
}
impl SettingValue {
    pub(super) fn read(e: &Element) -> Result<Self> {
        Ok(Self {
            name: e.value("name")?,
            display_name: e.value("displayName")?,
            min: e.value("min")?,
            max: e.value("max")?,
            min_range: e.value("minRange")?,
            units: e.value("units")?,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ServiceParameter {
    Fixed(String),
    Item {
        name: String,
        source: Option<String>,
        optional: bool,
    },
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ServiceRequest {
    pub tag: String,
    pub url: String,
    pub kind: Option<String>,
    pub subtype: Option<String>,
    pub result_type: Option<String>,
    pub parameters: Vec<ServiceParameter>,
}
pub(super) fn requests(e: &Element) -> Result<Vec<ServiceRequest>> {
    e.descendants()
        .filter(|r| {
            matches!(
                r.name.as_str(),
                "request" | "browseRequest" | "contextRequest" | "artworkRequest"
            )
        })
        .filter(|r| r.get("url").is_some_and(|url| !url.is_empty()))
        .map(ServiceRequest::try_from)
        .collect()
}

impl TryFrom<&Element> for ServiceRequest {
    type Error = Error;

    fn try_from(r: &Element) -> Result<Self> {
        let url = r
            .get("url")
            .filter(|url| !url.is_empty())
            .ok_or(Error::Unsupported)?;
        let mut parameters = Vec::new();
        for p in &r.children {
            match p.name.as_str() {
                "requestParameter" => parameters.push(ServiceParameter::Fixed(p.text.clone())),
                "requestItemParameter" => parameters.push(ServiceParameter::Item {
                    name: p.value("name")?.ok_or(Error::Invalid("parameter name"))?,
                    source: p.value("source")?,
                    optional: p.flag("optional")?.unwrap_or(false),
                }),
                _ => {}
            }
        }
        Ok(Self {
            tag: r.name.clone(),
            url: url.into(),
            kind: r.value("type")?,
            subtype: r.value("subtype")?,
            result_type: r.value("resultType")?,
            parameters,
        })
    }
}
impl ServiceRequest {
    /// Resolve a player-provided template against a selected service item.
    pub fn bind(&self, item: &Element) -> Result<Request<Reply>> {
        let mut req = Request::get(&self.url);
        for parameter in &self.parameters {
            match parameter {
                ServiceParameter::Fixed(text) => {
                    let (key, value) = text
                        .trim()
                        .split_once('=')
                        .ok_or(Error::Invalid("requestParameter"))?;
                    req = req.param(key, value);
                }
                ServiceParameter::Item {
                    name,
                    source,
                    optional,
                } => {
                    if let Some(value) = item.get(source.as_deref().unwrap_or(name)) {
                        req = req.param(name, value);
                    } else if !optional {
                        return Err(Error::Invalid("missing item parameter"));
                    }
                }
            }
        }
        Ok(req)
    }
}

model!(AudioModes, "audiomode", {
    channel_mode: String = "channelMode",
    volume: String = "volume",
    replay_gain_mode: String = "replayGainMode",
    crossover: String = "crossover",
    capture_latency: u32 = "captureLatency",
    volume_min: f64 = "volMin",
    volume_max: f64 = "volMax",
    volume_min_limit: f64 = "volMinLimit",
    volume_max_limit: f64 = "volMaxLimit",
    volume_min_default: f64 = "volMinDefault",
    volume_max_default: f64 = "volMaxDefault",
    volume_ramp: String = "volRamp",
    volume_ramp_default: String = "volRampDefault",
}, |e| {
    bluetooth_autoplay: Option<bool> = e.flag("bluetoothAutoplay")?,
    capture_autoplay: Option<bool> = e.flag("captureAutoplay")?,
    can_fix_volume: Option<bool> = e.flag("canFixVolume")?,
    mqa_disabled: Option<bool> = e.flag("mqaDisable")?,
});

model!(BluetoothOutput, "bluetoothOutput", {
    name: String = "name",
    codec: String = "codec",
});
model!(ZoneOptions, "zoneOptions", {}, |e| {
    multi: Option<bool> = e.flag("multi")?,
    options: Vec<ZoneOption> = e.items("option").cloned().map(ZoneOption::from_element).collect::<Result<_>>()?,
});
model!(ZoneOption, "option", {
    name: String = "#text",
}, |e| {
    can_have_centre: Option<bool> = e.flag("canHaveCentre")?,
    zone_master: Option<bool> = e.flag("zoneMaster")?,
});

macro_rules! group_member {
    ($ty:ident, $tag:literal) => {
        model!($ty, $tag, {
            id: String = "id",
            port: u16 = "port",
            channel_mode: String = "channelMode",
            channel_name: String = "channelName",
            model_name: String = "modelName",
            icon: String = "icon",
            zone_subnet: String = "zoneSubnet",
        }, |e| {
            upgrading: Option<bool> = e.flag("upgrading")?,
            pair_slave: Option<bool> = e.flag("pairSlave")?,
            zone_slave: Option<bool> = e.flag("zoneSlave")?,
        });
    };
}
group_member!(Slave, "slave");
group_member!(ZoneSlave, "zoneSlave");
