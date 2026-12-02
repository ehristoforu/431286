//! TURN URL and STUN message helpers (RFC 8656 / RFC 5389 subset).
//!
//! The research projects in `examples/` use TURN relays as a carrier for an
//! encrypted tunnel. This module handles only endpoint parsing and the STUN
//! ALLOCATE request shape, which is enough to validate a profile and to build a
//! testable request without a full ICE stack.

use netless_core::error::{Error, Result};
use serde::{Deserialize, Serialize};

pub const MAGIC_COOKIE: u32 = 0x2112_A442;
pub const BINDING_REQUEST: u16 = 0x0001;
pub const ALLOCATE_REQUEST: u16 = 0x0003;
pub const ATTR_USERNAME: u16 = 0x0006;
pub const ATTR_REQUESTED_TRANSPORT: u16 = 0x0019;
pub const TRANSPORT_UDP: u8 = 17;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnEndpoint {
    pub host: String,
    pub port: u16,
    pub udp: bool,
    pub username: Option<String>,
    pub password: Option<String>,
}

/// Parse `turn:host:port?transport=udp` and `turns:host:port`.
/// Credentials are never taken from the URL; profiles store them separately so
/// they can be redacted.
pub fn parse_url(input: &str) -> Result<TurnEndpoint> {
    let (scheme, rest) = input
        .split_once(':')
        .ok_or_else(|| Error::Protocol("TURN URL without scheme".into()))?;
    let udp = match scheme.to_ascii_lowercase().as_str() {
        "turn" => true,
        "turns" => false,
        _ => return Err(Error::Protocol("unsupported TURN scheme".into())),
    };
    let (authority, query) = rest.split_once('?').unwrap_or((rest, ""));
    let authority = authority.trim_start_matches("//");
    let (host, port) = if let Some(rest) = authority.strip_prefix('[') {
        let (host, tail) = rest
            .split_once(']')
            .ok_or_else(|| Error::Protocol("unterminated IPv6 literal".into()))?;
        let port = tail
            .strip_prefix(':')
            .ok_or_else(|| Error::Protocol("TURN URL without port".into()))?;
        (host.to_string(), port)
    } else {
        authority
            .rsplit_once(':')
            .map(|(host, port)| (host.to_string(), port))
            .ok_or_else(|| Error::Protocol("TURN URL without port".into()))?
    };
    if host.is_empty() {
        return Err(Error::Protocol("empty TURN host".into()));
    }
    let port: u16 = port
        .parse()
        .map_err(|_| Error::Protocol("invalid TURN port".into()))?;
    if port == 0 {
        return Err(Error::Protocol("TURN port 0".into()));
    }
    let udp = match query {
        "" => udp,
        q if q == "transport=udp" => true,
        q if q == "transport=tcp" => false,
        _ => return Err(Error::Protocol("unsupported TURN transport".into())),
    };
    Ok(TurnEndpoint {
        host: host.to_string(),
        port,
        udp,
        username: None,
        password: None,
    })
}

/// Build a STUN ALLOCATE request. The transaction id is supplied by the caller
/// so tests are deterministic.
pub fn allocate_request(username: &str, transaction: [u8; 12]) -> Result<Vec<u8>> {
    if username.is_empty() || username.len() > 512 {
        return Err(Error::Protocol("invalid TURN username length".into()));
    }
    let mut attributes = Vec::new();
    let mut user = username.as_bytes().to_vec();
    while user.len() % 4 != 0 {
        user.push(0);
    }
    attributes.extend_from_slice(&ATTR_USERNAME.to_be_bytes());
    attributes.extend_from_slice(&(username.len() as u16).to_be_bytes());
    attributes.extend_from_slice(&user);

    attributes.extend_from_slice(&ATTR_REQUESTED_TRANSPORT.to_be_bytes());
    attributes.extend_from_slice(&4u16.to_be_bytes());
    attributes.extend_from_slice(&[TRANSPORT_UDP, 0, 0, 0]);

    let mut message = Vec::with_capacity(20 + attributes.len());
    message.extend_from_slice(&ALLOCATE_REQUEST.to_be_bytes());
    message.extend_from_slice(&(attributes.len() as u16).to_be_bytes());
    message.extend_from_slice(&MAGIC_COOKIE.to_be_bytes());
    message.extend_from_slice(&transaction);
    message.extend_from_slice(&attributes);
    Ok(message)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StunHeader {
    pub kind: u16,
    pub length: u16,
    pub transaction: [u8; 12],
}

pub fn parse_header(bytes: &[u8]) -> Option<StunHeader> {
    if bytes.len() < 20 {
        return None;
    }
    let kind = u16::from_be_bytes([bytes[0], bytes[1]]);
    if kind & 0xc000 != 0 {
        return None;
    }
    let length = u16::from_be_bytes([bytes[2], bytes[3]]);
    if u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) != MAGIC_COOKIE {
        return None;
    }
    if 20 + length as usize > bytes.len() {
        return None;
    }
    Some(StunHeader {
        kind,
        length,
        transaction: bytes[8..20].try_into().ok()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_turn_urls() {
        let endpoint = parse_url("turn:turn.example.org:3478?transport=udp").unwrap();
        assert_eq!(endpoint.host, "turn.example.org");
        assert_eq!(endpoint.port, 3478);
        assert!(endpoint.udp);

        let endpoint = parse_url("turns:[2001:db8::1]:5349").unwrap();
        assert_eq!(endpoint.host, "2001:db8::1");
        assert!(!endpoint.udp);
    }

    #[test]
    fn rejects_bad_turn_urls() {
        assert!(parse_url("http://x:1").is_err());
        assert!(parse_url("turn:host").is_err());
        assert!(parse_url("turn:host:0").is_err());
        assert!(parse_url("turn:host:1?transport=sctp").is_err());
    }

    #[test]
    fn allocate_request_is_well_formed() {
        let request = allocate_request("alice", [7u8; 12]).unwrap();
        let header = parse_header(&request).unwrap();
        assert_eq!(header.kind, ALLOCATE_REQUEST);
        assert_eq!(header.transaction, [7u8; 12]);
        assert_eq!(header.length as usize + 20, request.len());
    }

    #[test]
    fn rejects_truncated_stun() {
        assert!(parse_header(&[0u8; 19]).is_none());
        let mut message = allocate_request("alice", [0u8; 12]).unwrap();
        message[2] = 0xff;
        assert!(parse_header(&message).is_none());
    }
}
