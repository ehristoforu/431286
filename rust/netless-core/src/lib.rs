//! Netless core: contracts shared by every transport, the registry and small
//! platform-neutral helpers (SOCKS5, framed sessions, event log).
//!
//! The core deliberately contains no protocol and no platform code. A transport
//! lives in its own crate, implements [`Transport`], and is registered at the
//! edge (CLI, JNI, tests). That keeps transports independent from each other.

pub mod config;
pub mod error;
pub mod event;
pub mod frame;
pub mod redact;
pub mod postcard {}
pub mod socks;
pub mod transport;

pub use config::{ConfigError, TransportConfig};
pub use error::{Error, Result};
pub use event::{Event, EventLevel, EventLog, EventSink};
pub use frame::{Frame, FrameCodec, LengthPrefixedCodec};
pub use transport::Registry;
pub use transport::{
    Capability, Family, RunningTransport, StartOptions, Status, Transport, TransportInfo,
};

/// Semantic version of the engine contract. Transports compiled against a
/// different major version are rejected by the registry.
pub const ENGINE_ABI: u32 = 1;

/// Human-readable engine version.
pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The research-only notice shown by every front end.
pub const RESEARCH_NOTICE: &str = "Netless is a research project about network \
transport engineering. It is not a service, does not provide access to any \
specific resource, and must be used in compliance with applicable law and the \
terms of the networks you use.";
