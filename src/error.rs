use thiserror::Error;
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Debug, Error)]
pub enum Error {
    #[error("Invalid parameter: {0}")]
    Invalid(&'static str),
    #[error("Malformed response: {0}")]
    Malformed(String),
    #[error("HTTP status {0}")]
    Http(u16),
    #[error("Player error: {message}")]
    Player {
        message: String,
        details: Vec<String>,
    },
    #[error("Unsupported capability")]
    Unsupported,
    #[error("Transport failed: {0}")]
    Transport(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("Unsafe or excessive redirect")]
    Redirect,
    #[error("No player found")]
    NoPlayer,
    #[cfg(feature = "discover")]
    #[error(transparent)]
    DiscoveryError(#[from] zeroconf::error::Error),
    #[cfg(feature = "discover")]
    #[error(transparent)]
    Lsdp(#[from] lsdp::net::DiscoverError),
}
