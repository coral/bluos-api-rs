mod command;
mod responses;

use crate::error::Error;
use command::Command;
use reqwest::Response;
use responses::StateResponse;
pub use responses::{Browse, IdResponse, Playlist, PlaylistEntry, State, Status};
use serde::de::DeserializeOwned;
use std::net::{Ipv4Addr, SocketAddr};

#[cfg(feature = "discover")]
use crate::DiscoveredBluOSDevice;

// Documented here
// https://bluos.net/wp-content/uploads/2021/03/Custom-Integration-API-v1.0_March-2021.pdf
#[derive(Debug)]
pub struct BluOS {
    hostname: String,
    port: u16,

    client: reqwest::Client,
}

impl BluOS {
    /// Create a new BluOS device from an Ipv4Addr
    ///
    /// - If you for some reason managed to make your BluOS device listen on another port, define it using custom_port
    pub fn new(addr: Ipv4Addr, custom_port: Option<u16>) -> Result<BluOS, Error> {
        let port = custom_port.unwrap_or(11000);

        Ok(BluOS {
            hostname: addr.to_string(),
            port,
            client: reqwest::Client::builder().build()?,
        })
    }

    pub fn with_socket_addr(addr: SocketAddr) -> Result<BluOS, Error> {
        Ok(BluOS {
            hostname: addr.ip().to_string(),
            port: addr.port(),
            client: reqwest::Client::builder().build()?,
        })
    }

    /// Create a new BluOS device from a discovered device
    #[cfg(feature = "discover")]
    pub fn new_from_discovered(d: DiscoveredBluOSDevice) -> Result<BluOS, Error> {
        Ok(BluOS {
            hostname: d.hostname,
            port: d.port,
            client: reqwest::Client::builder().build()?,
        })
    }

    fn cmd(&self, action: &str) -> Command {
        Command::new(&self.client, &self.hostname, self.port, action)
    }

    /// Send your own command to the BluOS Device
    async fn command(&self, cmd: Command) -> Result<Response, Error> {
        Ok(cmd
            .into_request_builder()
            .send()
            .await?
            .error_for_status()?)
    }

    /// Send your own command to the BluOS device and expect a response
    /// The function is generic and uses the type to determine what struct to deserialize to
    async fn command_response<T: DeserializeOwned>(&self, cmd: Command) -> Result<T, Error> {
        let xml = self.command(cmd).await?.text().await?;
        Ok(serde_xml_rs::from_str(&xml)?)
    }

    /// Get the current status of the BluOS device
    pub async fn status(&self) -> Result<Status, Error> {
        self.command_response(self.cmd("Status")).await
    }

    pub async fn browse(&self, key: Option<&str>) -> Result<Browse, Error> {
        let mut cmd = self.cmd("Browse");
        cmd.add_optional("key", key);
        self.command_response(cmd).await
    }

    /// Re-indexes the library
    pub async fn update_library(&self) -> Result<(), Error> {
        self.command(self.cmd("Reindex")).await?;

        Ok(())
    }

    /// Plays whatever source is currently active
    pub async fn play(&self) -> Result<State, Error> {
        self.play_with_options(None, None, None).await
    }

    /// Start playback at an optional position or select a player input.
    ///
    /// - `seek` is the position in seconds.
    /// - `input_type` selects analog, SPDIF, HDMI, or Bluetooth.
    /// - `index` selects an input of that type and defaults to 1.
    pub async fn play_with_options(
        &self,
        seek: Option<i64>,
        input_type: Option<String>,
        index: Option<i64>,
    ) -> Result<State, Error> {
        let mut cmd = self.cmd("Play");

        cmd.add_optional("seek", seek);
        cmd.add_optional("inputType", input_type);
        cmd.add_optional("index", index);

        let state: StateResponse = self.command_response(cmd).await?;
        Ok(state.state)
    }

    /// Pause playback
    /// - toggle: If set to 1, then the current pause state is toggled.
    pub async fn pause(&self, toggle: bool) -> Result<State, Error> {
        let mut cmd = self.cmd("Pause");
        if toggle {
            cmd.add_param("toggle", 1);
        }
        let state: StateResponse = self.command_response(cmd).await?;
        Ok(state.state)
    }

    /// Stop playback
    pub async fn stop(&self) -> Result<State, Error> {
        let state: StateResponse = self.command_response(self.cmd("Stop")).await?;
        Ok(state.state)
    }

    /// Skip: Skip to the next audio track in the play queue
    pub async fn skip(&self) -> Result<IdResponse, Error> {
        self.command_response(self.cmd("Skip")).await
    }

    /// Back: If a track is playing and has been playing for more than four seconds, then back, will return to the start of the track.
    /// Otherwise, the back command will go to the previous song in the current playlist. If on the first song in the playlist
    /// calling back will go to the last song. It will go to the previous or first track in the queue regardless of the state of
    /// the repeat setting.
    pub async fn back(&self) -> Result<IdResponse, Error> {
        self.command_response(self.cmd("Back")).await
    }

    /// Shuffle
    /// The shuffle command creates a new queue by shuffling the current queue.
    /// The original (not shuffled) queue is retained for restore when shuffle is disabled.
    pub async fn shuffle(&self, enable: bool) -> Result<(), Error> {
        let mut cmd = self.cmd("Shuffle");
        cmd.add_param("state", u8::from(enable));
        self.command(cmd).await?;
        Ok(())
    }

    /// Set the repeat mode.
    pub async fn repeat(&self, setting: RepeatSetting) -> Result<(), Error> {
        let mut cmd = self.cmd("Repeat");

        cmd.add_param("state", setting as u8);

        self.command(cmd).await?;
        Ok(())
    }

    /// Get the current play queue from the BluOS device
    pub async fn queue(&self, pagination: Option<Pagination>) -> Result<Playlist, Error> {
        let mut cmd = self.cmd("Playlist");
        if let Some(p) = pagination {
            cmd.add_param("start", p.start);
            cmd.add_param("end", p.end);
        }
        self.command_response(cmd).await
    }

    /// Delete the song at the given queue position.
    pub async fn queue_delete_song(&self, position: u64) -> Result<(), Error> {
        let mut cmd = self.cmd("Delete");

        cmd.add_param("id", position);

        self.command(cmd).await?;
        Ok(())
    }

    /// Clear the play queue
    pub async fn queue_clear(&self) -> Result<(), Error> {
        let cmd = self.cmd("Clear");

        self.command(cmd).await?;
        Ok(())
    }
}

pub struct Pagination {
    pub start: u64,
    pub end: u64,
}

pub enum RepeatSetting {
    EntireQueue = 0,
    CurrentTrack = 1,
    Disable = 2,
}
