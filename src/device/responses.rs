use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    #[serde(alias = "@etag")]
    pub etag: String,
    ////////////////
    // Volume
    /////////////////
    /// The player volume level in percentage
    /// -1 means player volume fixed.
    pub volume: i64,
    /// Volume in decibel
    #[serde(rename = "db")]
    pub volume_decibel: f64,
    /// Mute state. Set to 1 if volume is muted
    pub mute: u8,
    /// If the player is muted, then this contains the unmuted volume level.
    /// Values are from 0 to 100.
    #[serde(rename = "muteVolume")]
    pub muted_volume: Option<i64>,
    /// If the player is muted, then this contains the unmuted volume in dB.
    #[serde(rename = "muteDb")]
    pub muted_decibel: Option<i64>,

    ////////////////
    // Playback
    /////////////////
    /// The title of the current playing audio track. Also see title1 attribute.
    pub name: Option<String>,
    /// Album name of the current active track. Also see title1 attribute.
    pub album: Option<String>,
    /// Artist name of the current active track. Also see title1 attribute.
    pub artist: Option<String>,
    /// Total length of the current track, in seconds
    #[serde(rename = "totlen")]
    pub total_length: Option<i64>,
    /// The number of seconds the current audio track has been played
    #[serde(rename = "secs")]
    pub seconds_played: Option<i64>,

    /// 0, 1, or 2. 0 means repeat play queue, 1 means repeat a track, and 2 means repeat off
    pub repeat: u8,
    /// 0 or 1. 0 means shuffle off and 1 means shuffle on
    pub shuffle: u8,

    /// The position of the current track in the play queue. Also see streamUrl.
    #[serde(rename = "song")]
    pub song_queue_position: i64,
    /// Quality of the playing source audio:
    ///
    /// • cd - lossless audio at CD quality
    /// • hd – lossless audio with higher resolution that CD quality or samplerate of 88200 samples/s or more
    /// • dolbyAudio – DolbyDigital or AC3
    /// • mqa – valid MQA audio decoded
    /// • mqaAuthored - valid MQA-Authored audio decoded
    /// A numeric value is the approximate bitrate of a compressed audio source quality of the file.
    pub quality: Option<Quality>,
    #[serde(rename = "fn")]
    pub filename: Option<String>,
    ////////////////
    // Display
    /////////////////
    /// URL of image associated with the current audio (album, station, input, etc.)
    pub image: Option<String>,
    /// The first line of information describing the current audio.
    /// title1, title2 and title3 MUST be used as the text of any UI that displays three lines of now-playing
    // metadata. Do not use values such as album, artist and name.
    pub title1: Option<String>,
    /// The second line of information describing the current audio.
    pub title2: Option<String>,
    /// The third line of information describing the current audio.
    pub title3: Option<String>,

    /// The first of two lines describing the current audio.
    /// twoline_title1 & twoline_title2, if present, MUST be used as the text of any UI that displays two
    /// lines of now-playing metadata.
    pub twoline_title1: Option<String>,
    /// The second of two lines describing the current audio.
    pub twoline_title2: Option<String>,

    /// What the player displays currently?
    pub current_image: Option<String>,

    ////////////////
    // Group
    /////////////////
    /// Name of the group. The player must be the primary player in the group.
    pub group_name: Option<String>,
    /// Volume level of the group. The player must be the primary player in the group
    pub group_volume: Option<String>,

    ////////////////
    // Abilities
    /////////////////
    pub actions: Option<Actions>,
    pub can_seek: Option<u8>,
    pub can_move_playback: Option<bool>,

    ////////////////
    // System
    /////////////////
    ///URL for a pop up notification
    notify_url: Option<String>,

    pub mode: i64,
    /// The unique play queue id. It matches the id attribute of the /Playlist response. If
    /// the play queue is changed this number will change
    pub pid: i64,
    /// The unique preset id. It matches the prid attribute in the /Presets response. If a
    /// preset is changed this number will change indicating that any cached response to
    /// /Presets should be purged.
    pub prid: u8,

    pub sid: i64,
    /// The current player state. It could be play, pause, stop, stream, connecting, etc.
    /// /Play can be used to resume when in a pause state but not when in stop state
    pub state: String,
    pub stream_url: Option<String>,
    pub sync_stat: i64,

    ////////////////
    // Undocumented
    /////////////////
    pub cursor: Option<i64>,
    /// Most likely indicating if the player is currently indexing
    pub indexing: i64,
    pub mid: i64,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Actions {
    pub action: Vec<Action>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Action {
    #[serde(alias = "@hide")]
    pub hide: u8,
    #[serde(alias = "@name")]
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum State {
    Stop,
    Play,
    Pause,
    Stream,
    Connecting,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", from = "String")]
pub enum Quality {
    /// lossless audio at CD quality
    Cd,
    /// lossless audio with higher resolution that CD quality or samplerate of 88200 samples/s or more
    Hd,
    /// DolbyDigital or AC3
    DolbyAudio,
    ///  valid MQA audio decoded
    Mqa,
    /// valid MQA-Authored audio decoded
    MqaAuthored,
    /// A numeric value is the approximate bitrate of a compressed audio source quality
    Compressed(i64),
}

impl From<String> for Quality {
    fn from(s: String) -> Self {
        use Quality::*;

        match s.as_str() {
            "cd" => Cd,
            "hd" => Hd,
            "dolbyAudio" => DolbyAudio,
            "mqa" => Mqa,
            "mqaAuthored" => MqaAuthored,
            _ => Compressed(s.parse::<i64>().unwrap_or_default()),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StateResponse {
    #[serde(rename = "#text")]
    pub state: State,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IdResponse {
    #[serde(rename = "#text")]
    pub id: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    /// unique id for the current queue state
    #[serde(alias = "@id")]
    pub id: i64,
    /// The current play queue name.
    #[serde(alias = "@name")]
    pub name: Option<String>,
    /// 0 means the queue hasn’t been modified since it was loaded.
    /// 1 means the queue has been modified since it was loaded.
    #[serde(alias = "@modified")]
    pub modified: i64,
    /// total number of tracks in the current queue
    #[serde(alias = "@length")]
    pub length: i64,
    #[serde(default, rename = "song", alias = "entry")]
    pub entries: Vec<PlaylistEntry>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistEntry {
    /// track position in the current queue.
    /// If the track is currently selected, track id is same as `<song>` in /Status response.
    #[serde(alias = "@id")]
    pub id: i64,
    #[serde(rename = "songid", alias = "@songid")]
    pub song_id: Option<String>,
    /// = id of the album the track is in
    #[serde(rename = "albumid", alias = "@albumid")]
    pub album_id: Option<String>,
    #[serde(rename = "artistid", alias = "@artistid")]
    pub artist_id: Option<String>,
    #[serde(alias = "@service")]
    pub service: Option<String>,

    pub title: Option<String>,
    pub art: Option<String>,
    pub alb: Option<String>,
    #[serde(rename = "fn")]
    pub filename: Option<String>,
    pub quality: Option<Quality>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Browse {
    #[serde(alias = "@sid")]
    pub sid: String,
    #[serde(rename = "type", alias = "@type")]
    pub browse_type: String,

    #[serde(default, rename = "item")]
    pub items: Vec<BrowseItem>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BrowseItem {
    #[serde(alias = "@image")]
    pub image: Option<String>,
    #[serde(alias = "@serviceIcon")]
    pub service_icon: Option<String>,
    #[serde(alias = "@serviceName")]
    pub service_name: Option<String>,
    #[serde(alias = "@searchKey")]
    pub search_key: Option<String>,
    #[serde(alias = "@nextKey")]
    pub next_key: Option<String>,
    #[serde(alias = "@parentKey")]
    pub parent_key: Option<String>,
    #[serde(alias = "@browseKey")]
    pub browse_key: Option<String>,
    #[serde(alias = "@text")]
    pub text: Option<String>,
    #[serde(alias = "@text2")]
    pub text2: Option<String>,
    #[serde(rename = "type", alias = "@type")]
    pub item_type: Option<String>,
    #[serde(alias = "@playUrl")]
    pub play_url: Option<String>,
    #[serde(alias = "@autoplayUrl")]
    pub autoplay_url: Option<String>,
    #[serde(alias = "@contextMenuKey")]
    pub context_menu_key: Option<String>,
    #[serde(alias = "@actionUrl")]
    pub action_url: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_xml_rs::from_str;

    #[test]
    fn status_with_etag_and_actions() {
        let status: Status = from_str(
            r#"<status etag="abc">
            <volume>45</volume><db>-20.5</db><mute>0</mute>
            <repeat>2</repeat><shuffle>0</shuffle><song>1</song>
            <actions><action hide="0" name="play"/></actions>
            <mode>1</mode><pid>2</pid><prid>3</prid><sid>4</sid>
            <state>pause</state><syncStat>0</syncStat><indexing>0</indexing><mid>5</mid>
        </status>"#,
        )
        .unwrap();
        assert_eq!(status.etag, "abc");
        assert_eq!(status.actions.unwrap().action[0].name, "play");
    }

    #[test]
    fn playback_responses() {
        assert_eq!(
            from_str::<StateResponse>("<state>play</state>")
                .unwrap()
                .state,
            State::Play
        );
        assert_eq!(from_str::<IdResponse>("<id>42</id>").unwrap().id, Some(42));
    }

    #[test]
    fn playlist_attributes_and_tracks() {
        let queue: Playlist = from_str(
            r#"<playlist id="7" modified="0" length="2">
            <song id="0"><title>A &amp; B</title><quality>cd</quality></song>
            <song id="1"><quality>320</quality></song></playlist>"#,
        )
        .unwrap();
        assert_eq!(queue.id, 7);
        assert_eq!(queue.entries[0].title.as_deref(), Some("A & B"));
        assert_eq!(queue.entries[1].quality, Some(Quality::Compressed(320)));
        let empty: Playlist = from_str(r#"<playlist id="8" modified="0" length="0"/>"#).unwrap();
        assert!(empty.entries.is_empty());
    }

    #[test]
    fn browse_attributes() {
        let browse: Browse = from_str(r#"<browse sid="1" type="list"><item type="link" browseKey="a&amp;b"><text>Music</text></item></browse>"#).unwrap();
        assert_eq!(browse.items[0].browse_key.as_deref(), Some("a&b"));
        assert_eq!(browse.items[0].text.as_deref(), Some("Music"));
    }
}
