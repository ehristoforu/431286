//! Catalog of LTE-family profiles. A profile is data; adding a protocol means
//! adding one entry and one module, not editing the UI.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LteProtocol {
    /// TURN relay carrying a DTLS-wrapped UDP tunnel.
    TurnDtls,
    /// CSQTT control + TURN/RTP data plane.
    Csqtt,
    /// WireGuard/AmneziaWG over a TURN carrier.
    Wdtt,
    /// OpenFlux-style authenticated relay envelope.
    Openflux,
    /// Conference-room rendezvous (VK, Telemost, WB Stream).
    RoomRendezvous,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LteProfile {
    pub id: String,
    pub name: String,
    pub protocol: LteProtocol,
    pub summary: String,
    /// A relay must be installed from the PUSH tab before connecting.
    pub needs_server: bool,
    pub experimental: bool,
    pub defaults: BTreeMap<String, String>,
    pub usage_note: String,
}

fn profile(
    id: &str,
    name: &str,
    protocol: LteProtocol,
    summary: &str,
    needs_server: bool,
    defaults: &[(&str, &str)],
) -> LteProfile {
    LteProfile {
        id: id.into(),
        name: name.into(),
        protocol,
        summary: summary.into(),
        needs_server,
        experimental: false,
        defaults: defaults
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect(),
        usage_note: "Requires a relay you control; no third-party relay is bundled.".into(),
    }
}

pub fn profiles() -> Vec<LteProfile> {
    vec![
        profile(
            "turn-dtls",
            "TURN / DTLS",
            LteProtocol::TurnDtls,
            "UDP tunnel wrapped in DTLS and carried by a TURN relay you control.",
            true,
            &[("port", "56040"), ("transport", "udp")],
        ),
        profile(
            "csqtt",
            "CSQTT",
            LteProtocol::Csqtt,
            "Control-plane negotiated TURN/RTP tunnel with multiple workers.",
            true,
            &[("port", "443"), ("workers", "4")],
        ),
        profile(
            "wdtt",
            "WireGuard / AmneziaWG over TURN",
            LteProtocol::Wdtt,
            "WireGuard profile carried through a TURN relay, with AmneziaWG jitter support.",
            true,
            &[("port", "56040"), ("mtu", "1280")],
        ),
        profile(
            "openflux",
            "OpenFlux session",
            LteProtocol::Openflux,
            "Authenticated envelope with a carrier fallback ladder.",
            true,
            &[("port", "443")],
        ),
        profile(
            "vk-call",
            "Room rendezvous (VK)",
            LteProtocol::RoomRendezvous,
            "Uses a conference-room identifier as a rendezvous with your relay.",
            true,
            &[("room", "")],
        ),
        profile(
            "telemost",
            "Room rendezvous (Telemost)",
            LteProtocol::RoomRendezvous,
            "Conference-room rendezvous variant.",
            true,
            &[("room", "")],
        ),
        profile(
            "wbstream",
            "Room rendezvous (WB Stream)",
            LteProtocol::RoomRendezvous,
            "Conference-room rendezvous variant.",
            true,
            &[("room", "")],
        ),
    ]
}

pub fn profile_by_id(id: &str) -> Option<LteProfile> {
    profiles().into_iter().find(|p| p.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_unique_and_complete() {
        let all = profiles();
        assert_eq!(all.len(), 7);
        let mut ids = std::collections::BTreeSet::new();
        for profile in &all {
            assert!(ids.insert(profile.id.clone()));
            assert!(!profile.summary.is_empty());
            assert!(!profile.usage_note.is_empty());
        }
        assert!(profile_by_id("csqtt").is_some());
        assert!(profile_by_id("nope").is_none());
    }
}
