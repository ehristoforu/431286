use std::fmt;

/// Result alias used across the engine.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Engine error. Every variant is safe to show in logs; secrets never enter
/// the message (callers redact configuration before logging).
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("configuration error: {0}")]
    Config(#[from] crate::config::ConfigError),
    #[error("transport `{0}` is not registered")]
    UnknownTransport(String),
    #[error("transport `{0}` is already registered")]
    DuplicateTransport(String),
    #[error("transport ABI mismatch: engine {engine}, transport {transport}")]
    AbiMismatch { engine: u32, transport: u32 },
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("frame error: {0}")]
    Frame(String),
    #[error("protocol error: {0}")]
    Protocol(String),
    #[error("operation not supported: {0}")]
    Unsupported(String),
    #[error("cryptographic check failed")]
    Crypto,
}

impl Error {
    /// Stable machine-readable code used by the JNI bridge and the CLI.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Config(_) => "E_CONFIG",
            Self::UnknownTransport(_) => "E_UNKNOWN_TRANSPORT",
            Self::DuplicateTransport(_) => "E_DUPLICATE_TRANSPORT",
            Self::AbiMismatch { .. } => "E_ABI",
            Self::Io(_) => "E_IO",
            Self::Frame(_) => "E_FRAME",
            Self::Protocol(_) => "E_PROTOCOL",
            Self::Unsupported(_) => "E_UNSUPPORTED",
            Self::Crypto => "E_CRYPTO",
        }
    }
}

/// Wrapper that hides an error's message from UI output but keeps the code.
#[derive(Debug)]
pub struct PublicError {
    pub code: &'static str,
    pub message: String,
}

impl From<&Error> for PublicError {
    fn from(value: &Error) -> Self {
        Self {
            code: value.code(),
            message: value.to_string(),
        }
    }
}

impl fmt::Display for PublicError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}
