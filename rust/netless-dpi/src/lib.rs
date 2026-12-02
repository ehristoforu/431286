//! DPI-family transport engineering.
//!
//! This crate models the *stream-shaping* part of open DPI research projects
//! such as zapret and ByeDPI: split a TLS/HTTP client hello at a chosen offset,
//! optionally prepend a synthetic segment, and pace the result. Raw packet
//! rewriting (TTL, bad sequence numbers, WinDivert/nfqueue) is intentionally
//! left to the platform layer; the plans and the SNI parser here are the shared,
//! testable core.
//!
//! Nothing in this crate contacts a remote service by itself. The transport is a
//! loopback SOCKS5 listener that the platform may route traffic into.

pub mod engine;
pub mod plan;
pub mod presets;

pub use engine::DpiTransport;
pub use plan::{find_host_offset, find_sni_offset, plan_segments, Segment, SplitPlan};
pub use presets::{preset_by_id, presets, DesyncMethod, DpiPreset, Fooling, SplitPosition};
