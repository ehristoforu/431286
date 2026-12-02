//! WireGuard and AmneziaWG profile parsing. No key material is logged; the
//! parser is intentionally strict so a broken profile fails before a tunnel is
//! attempted.

use netless_core::error::{Error, Result};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireGuardPeer {
    pub public_key: String,
    pub endpoint: Option<String>,
    pub allowed_ips: Vec<String>,
    pub persistent_keepalive: Option<u16>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireGuardProfile {
    pub address: Vec<String>,
    pub private_key: String,
    pub dns: Vec<String>,
    pub mtu: Option<u16>,
    pub jc: Option<u16>,
    pub jmin: Option<u16>,
    pub jmax: Option<u16>,
    pub s1: Option<u16>,
    pub s2: Option<u16>,
    pub h1: Option<u32>,
    pub h2: Option<u32>,
    pub h3: Option<u32>,
    pub h4: Option<u32>,
    pub peers: Vec<WireGuardPeer>,
}

fn split_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

fn number<T: std::str::FromStr>(key: &str, value: &str) -> Result<T> {
    value
        .trim()
        .parse()
        .map_err(|_| Error::Protocol(format!("invalid numeric value for {key}")))
}

/// Parse a standard `wg-quick`-style configuration. Unknown keys are ignored so
/// AmneziaWG additions remain forward-compatible.
pub fn parse(text: &str) -> Result<WireGuardProfile> {
    let mut profile = WireGuardProfile::default();
    let mut section = String::new();
    let mut peer = WireGuardPeer::default();
    let mut has_peer = false;

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            if has_peer {
                profile.peers.push(peer.clone());
                peer = WireGuardPeer::default();
                has_peer = false;
            }
            section = line[1..line.len() - 1].trim().to_ascii_lowercase();
            if section == "peer" {
                has_peer = true;
            }
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| Error::Protocol("expected key = value".into()))?;
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim();
        match section.as_str() {
            "interface" => match key.as_str() {
                "address" => profile.address = split_list(value),
                "privatekey" => profile.private_key = value.to_owned(),
                "dns" => profile.dns = split_list(value),
                "mtu" => profile.mtu = Some(number("MTU", value)?),
                "jc" => profile.jc = Some(number("Jc", value)?),
                "jmin" => profile.jmin = Some(number("Jmin", value)?),
                "jmax" => profile.jmax = Some(number("Jmax", value)?),
                "s1" => profile.s1 = Some(number("S1", value)?),
                "s2" => profile.s2 = Some(number("S2", value)?),
                "h1" => profile.h1 = Some(number("H1", value)?),
                "h2" => profile.h2 = Some(number("H2", value)?),
                "h3" => profile.h3 = Some(number("H3", value)?),
                "h4" => profile.h4 = Some(number("H4", value)?),
                _ => {}
            },
            "peer" => match key.as_str() {
                "publickey" => peer.public_key = value.to_owned(),
                "endpoint" => peer.endpoint = Some(value.to_owned()),
                "allowedips" => peer.allowed_ips = split_list(value),
                "persistentkeepalive" => {
                    peer.persistent_keepalive = Some(number("PersistentKeepalive", value)?)
                }
                _ => {}
            },
            _ => return Err(Error::Protocol("value outside a section".into())),
        }
    }
    if has_peer {
        profile.peers.push(peer);
    }
    validate(&profile)?;
    Ok(profile)
}

pub fn validate(profile: &WireGuardProfile) -> Result<()> {
    if profile.private_key.is_empty() {
        return Err(Error::Protocol("missing Interface.PrivateKey".into()));
    }
    if profile.address.is_empty() {
        return Err(Error::Protocol("missing Interface.Address".into()));
    }
    if profile.peers.is_empty() {
        return Err(Error::Protocol("at least one [Peer] is required".into()));
    }
    for peer in &profile.peers {
        if peer.public_key.is_empty() {
            return Err(Error::Protocol("peer without PublicKey".into()));
        }
        if peer.allowed_ips.is_empty() {
            return Err(Error::Protocol("peer without AllowedIPs".into()));
        }
        if let Some(endpoint) = &peer.endpoint {
            let (host, port) = endpoint
                .rsplit_once(':')
                .ok_or_else(|| Error::Protocol("endpoint must be host:port".into()))?;
            if host.is_empty() || port.parse::<u16>().ok().filter(|p| *p > 0).is_none() {
                return Err(Error::Protocol("invalid endpoint".into()));
            }
        }
    }
    if let Some(mtu) = profile.mtu {
        if !(576..=9000).contains(&mtu) {
            return Err(Error::Protocol("MTU outside 576..9000".into()));
        }
    }
    if let (Some(min), Some(max)) = (profile.jmin, profile.jmax) {
        if min > max {
            return Err(Error::Protocol("Jmin must not exceed Jmax".into()));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
[Interface]
Address = 10.66.66.2/32
PrivateKey = aGVsbG8td29ybGQta2V5LW1hdGVyaWFs
DNS = 1.1.1.1, 9.9.9.9
MTU = 1280
Jc = 4
Jmin = 10
Jmax = 50

[Peer]
PublicKey = cGVlci1wdWJsaWMta2V5LW1hdGVyaWFs
Endpoint = relay.example.org:56040
AllowedIPs = 0.0.0.0/0
PersistentKeepalive = 25
"#;

    #[test]
    fn parses_wireguard_and_amnezia() {
        let profile = parse(SAMPLE).unwrap();
        assert_eq!(profile.address, ["10.66.66.2/32"]);
        assert_eq!(profile.dns.len(), 2);
        assert_eq!(profile.mtu, Some(1280));
        assert_eq!(profile.jc, Some(4));
        assert_eq!(profile.peers.len(), 1);
        assert_eq!(
            profile.peers[0].endpoint.as_deref(),
            Some("relay.example.org:56040")
        );
        assert_eq!(profile.peers[0].persistent_keepalive, Some(25));
    }

    #[test]
    fn rejects_missing_peer_and_bad_numbers() {
        assert!(parse("[Interface]\nAddress = 1.2.3.4/32\nPrivateKey = x\n").is_err());
        let missing_key =
            "[Interface]\nAddress = 1.2.3.4/32\n[Peer]\nPublicKey = p\nAllowedIPs = 0.0.0.0/0\n";
        assert!(parse(missing_key).is_err());
        let bad_mtu = "[Interface]\nAddress = a\nPrivateKey = x\nMTU = nope\n[Peer]\nPublicKey = p\nAllowedIPs = 0.0.0.0/0\n";
        assert!(parse(bad_mtu).is_err());
    }

    #[test]
    fn validates_jitter_range() {
        let mut profile = parse(SAMPLE).unwrap();
        profile.jmin = Some(100);
        profile.jmax = Some(10);
        assert!(validate(&profile).is_err());
    }
}
