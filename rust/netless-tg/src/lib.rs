//! Telegram MTProto bridge.
//!
//! Two independent pieces:
//! * [`crypto`] - obfuscated2 handshake parsing and AES-CTR ciphers, ported from
//!   the open `tg-ws-proxy-rs` research implementation.
//! * [`transport`] - a loopback MTProto listener that validates a proxy secret,
//!   opens a direct TCP carrier to a Telegram DC and relays the stream.
//!
//! WebSocket/Cloudflare carriers are represented by [`upstream`] as an ordered
//! fallback ladder. A platform that provides a TLS/WebSocket stack can attach it
//! without changing the handshake or cipher code.

pub mod crypto;
pub mod splitter;
pub mod transport;
pub mod upstream;

pub use transport::TgTransport;
pub use upstream::{LadderTier, UpstreamPlan, DEFAULT_DC_IPS};
