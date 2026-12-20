//! BluOS 2.0. Use [protocol] directly for synchronous, runtime-free request construction.
mod error;
pub use error::*;
mod responses;
pub use lsdp;
pub use responses::*;
#[macro_use]
pub mod protocol;
pub use protocol::{
    AlarmSchedule, BluetoothMode, Encoded, Input, Method, Params, PresetSelection, Repeat, Request,
    Response, Target,
};
mod client;
pub use client::*;
#[cfg(feature = "discover")]
pub mod discover;
#[cfg(feature = "discover")]
pub use discover::{DiscoveredBluOSDevice, Discovery};
