use serde::{Deserialize, Serialize};

/// Default Telegram DC addresses. Public and widely documented; a profile can
/// override every entry.
pub const DEFAULT_DC_IPS: &[(u32, &str)] = &[
    (1, "149.154.175.50"),
    (2, "149.154.167.51"),
    (3, "149.154.175.100"),
    (4, "149.154.167.91"),
    (5, "149.154.171.5"),
    (203, "91.105.192.100"),
];

/// Ordered fallback ladder. The first tier that is configured and reachable is
/// used; the order is part of the documented behaviour, not an accident.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LadderTier {
    /// Direct WebSocket to a Telegram DC.
    Ws,
    /// Cloudflare Worker TCP tunnel.
    CfWorker,
    /// Cloudflare-proxied WebSocket.
    CfProxy,
    /// Upstream MTProto proxy.
    Mtproto,
    /// Raw TCP :443 to the DC.
    Tcp,
}

impl LadderTier {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ws => "ws",
            Self::CfWorker => "cf_worker",
            Self::CfProxy => "cf_proxy",
            Self::Mtproto => "mtproto",
            Self::Tcp => "tcp",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct UpstreamPlan {
    pub dc_id: u32,
    pub tiers: Vec<LadderTier>,
}

/// Build the ladder from configured capabilities. WebSocket tiers are only
/// included when the caller supplies a WebSocket stack; this crate does not
/// pretend to have one.
pub fn plan(
    dc_id: u32,
    has_ws: bool,
    has_cf_worker: bool,
    has_cf_proxy: bool,
    has_mtproto: bool,
) -> UpstreamPlan {
    let mut tiers = Vec::new();
    if has_ws {
        tiers.push(LadderTier::Ws);
    }
    if has_cf_worker {
        tiers.push(LadderTier::CfWorker);
    }
    if has_cf_proxy {
        tiers.push(LadderTier::CfProxy);
    }
    if has_mtproto {
        tiers.push(LadderTier::Mtproto);
    }
    tiers.push(LadderTier::Tcp);
    UpstreamPlan { dc_id, tiers }
}

pub fn dc_ip(dc_id: u32) -> Option<&'static str> {
    DEFAULT_DC_IPS
        .iter()
        .find_map(|(id, ip)| (*id == dc_id).then_some(*ip))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ladder_always_ends_with_tcp() {
        let simple = plan(2, false, false, false, false);
        assert_eq!(simple.tiers, vec![LadderTier::Tcp]);
        let full = plan(4, true, true, true, true);
        assert_eq!(full.tiers.last(), Some(&LadderTier::Tcp));
        assert_eq!(full.tiers.len(), 5);
    }

    #[test]
    fn known_dc_resolves() {
        assert!(dc_ip(2).is_some());
        assert!(dc_ip(999).is_none());
    }
}
