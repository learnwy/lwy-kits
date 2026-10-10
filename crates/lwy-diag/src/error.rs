use thiserror::Error;

/// Why writing, reading, or validating an event failed.
#[derive(Debug, Error)]
pub enum EventError {
    /// File access or coordination failed.
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    /// A record could not be encoded or a stored record could not be decoded.
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    /// The event or the stream violates a contract (size budget, timestamp, required field).
    #[error("invalid event: {0}")]
    Invalid(String),
}
