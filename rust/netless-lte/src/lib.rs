//! LTE-family transports for mobile-carrier paths.
//!
//! Each protocol is a separate module and a separate profile. The modules hold
//! the wire-level pieces that are independent of any vendor service: TURN
//! endpoint/STUN handling, the CSQTT control contract, the OpenFlux envelope,
//! WireGuard/AmneziaWG profile parsing, and conference-room link parsing.
//!
//! A carrier that needs a live relay is still described by a profile and
//! validated locally; the PUSH server side supplies the relay. This keeps the
//! client free of hard-coded third-party endpoints.

pub mod csqtt;
pub mod openflux;
pub mod profiles;
pub mod transport;
pub mod turn;
pub mod wdtt;
pub mod whitelist;

pub use profiles::{profile_by_id, profiles, LteProfile};
pub use transport::LteTransport;
