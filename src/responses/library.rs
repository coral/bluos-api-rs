use super::*;
use std::convert::Infallible;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Quality {
    Cd,
    Hd,
    DolbyAudio,
    Mqa,
    MqaAuthored,
    Bitrate(u64),
    Unknown(String),
}
impl FromStr for Quality {
    type Err = Infallible;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        Ok(match s {
            "cd" => Self::Cd,
            "hd" => Self::Hd,
            "dolbyAudio" => Self::DolbyAudio,
            "mqa" => Self::Mqa,
            "mqaAuthored" => Self::MqaAuthored,
            _ => s
                .parse()
                .map(Self::Bitrate)
                .unwrap_or_else(|_| Self::Unknown(s.into())),
        })
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RepeatMode {
    Queue,
    Track,
    Off,
    Unknown(u8),
}
impl FromStr for RepeatMode {
    type Err = std::num::ParseIntError;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        Ok(match s.parse()? {
            0 => Self::Queue,
            1 => Self::Track,
            2 => Self::Off,
            v => Self::Unknown(v),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Artist {
    pub name: String,
    pub id: Option<String>,
    pub image: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Album {
    pub title: String,
    pub artist: Option<String>,
    pub id: Option<String>,
    pub tracks: Option<u32>,
    pub date: Option<String>,
    pub cover: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedPlaylist {
    pub name: String,
    pub id: Option<String>,
    pub image: Option<String>,
    pub service: Option<String>,
}

fn string(e: &Element, keys: &[&str]) -> Option<String> {
    keys.iter()
        .find_map(|k| e.get(k).filter(|s| !s.trim().is_empty()))
        .map(str::to_owned)
}
fn artist_list(e: &Element) -> Vec<Artist> {
    e.children
        .iter()
        .filter(|v| matches!(v.name.as_str(), "artist" | "art"))
        .map(|a| Artist {
            name: string(a, &["name", "#text"]).unwrap_or_default(),
            id: string(a, &["artistid", "id"]),
            image: string(a, &["image", "cover"]),
        })
        .collect()
}
fn album_list(e: &Element) -> Result<Vec<Album>> {
    let mut entries = Vec::new();
    let mut add = |a: &Element, parent: Option<&str>| -> Result<()> {
        entries.push(Album {
            title: string(a, &["title", "name", "#text"]).unwrap_or_default(),
            artist: string(a, &["art", "artist"]).or_else(|| parent.map(str::to_owned)),
            id: string(a, &["albumid", "id"]),
            tracks: a.value("tracks")?,
            date: a.value("date")?,
            cover: string(a, &["cover", "image"]),
        });
        Ok(())
    };
    for group in &e.children {
        match group.name.as_str() {
            "artist" => {
                for a in group.items("album") {
                    add(a, group.get("name"))?
                }
            }
            "album" => add(group, e.get("artist"))?,
            _ => {}
        }
    }
    Ok(entries)
}
fn playlist_list(e: &Element) -> Vec<SavedPlaylist> {
    e.children
        .iter()
        .filter(|x| matches!(x.name.as_str(), "name" | "playlist"))
        .map(|x| SavedPlaylist {
            name: string(x, &["name", "title", "#text"]).unwrap_or_default(),
            id: string(x, &["id", "playlistid"]),
            image: x.get("image").map(str::to_owned),
            service: x
                .get("service")
                .or_else(|| e.get("service"))
                .map(str::to_owned),
        })
        .collect()
}
fn names(e: &Element, key: &str) -> Vec<String> {
    e.items(key)
        .filter_map(|x| string(x, &["name", "#text"]))
        .collect()
}
macro_rules! page {
    ($name:ident, $tag:literal, $entry:ty, |$node:ident| $entries:expr) => {
        model!($name, $tag, {
            id: String = "id",
            service: String = "service",
            start: u64 = "start",
            end: u64 = "end",
            length: u64 = "length",
            next_link: String = "nextlink",
            expression: String = "expr",
        }, |$node| {
            entries: Vec<$entry> = $entries,
        });
    };
}
page!(Artists, "artists", Artist, |e| artist_list(e));
page!(Albums, "albums", Album, |e| album_list(e)?);
page!(Genres, "genres", String, |e| names(e, "genre"));
page!(Composers, "composers", String, |e| names(e, "composer"));
page!(Playlists, "playlists", SavedPlaylist, |e| playlist_list(e));
page!(Songs, "songs", Song, |e| e
    .items("song")
    .cloned()
    .map(Song::from_element)
    .collect::<Result<_>>()?);
model!(Folders, "folders", {
    path: String = "path",
    id: String = "id",
    service: String = "service",
    start: u64 = "start",
    end: u64 = "end",
    next_link: String = "nextlink",
}, |e| {
    folders: Vec<String> = names(e.child("subfolders").unwrap_or(e), "folder"),
    songs: Option<Songs> = e.model()?,
    playlists: Option<Playlists> = e.model()?,
});
model!(LibrarySearch, "search", {
    expression: String = "expr",
    service: String = "service",
    start: u64 = "start",
    end: u64 = "end",
}, |e| {
    artists: Option<Artists> = e.model()?,
    albums: Option<Albums> = e.model()?,
    songs: Option<Songs> = e.model()?,
    composers: Option<Composers> = e.model()?,
    genres: Option<Genres> = e.model()?,
    playlists: Option<Playlists> = e.model()?,
});
model!(PlaylistOptions, "addToPlaylistOptions", {
    service: String = "service",
    url_path: String = "urlPath",
}, |e| {
    parameters: Vec<String> = names(e, "requestParameter"),
    groups: Vec<Playlists> = e.items("playlists").cloned().map(Playlists::from_element).collect::<Result<_>>()?,
});
