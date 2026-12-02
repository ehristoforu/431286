//! Minimal DNS wire codec: enough to build a query and validate a response
//! header. Full record decoding is deliberately out of scope; the forwarder
//! relays the resolver's answer untouched.

use netless_core::error::{Error, Result};

pub const TYPE_A: u16 = 1;
pub const TYPE_AAAA: u16 = 28;
pub const TYPE_TXT: u16 = 16;
pub const TYPE_HTTPS: u16 = 65;
pub const CLASS_IN: u16 = 1;
pub const RCODE_SERVFAIL: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub id: u16,
    pub flags: u16,
    pub qdcount: u16,
    pub ancount: u16,
    pub rcode: u8,
}

pub fn build_query(id: u16, name: &str, qtype: u16) -> Result<Vec<u8>> {
    let name = name.trim_end_matches('.');
    if name.is_empty() || name.len() > 253 {
        return Err(Error::Protocol("invalid DNS name length".into()));
    }
    let mut qname = Vec::new();
    for label in name.split('.') {
        if label.is_empty() || label.len() > 63 {
            return Err(Error::Protocol("invalid DNS label".into()));
        }
        qname.push(label.len() as u8);
        qname.extend_from_slice(label.as_bytes());
    }
    qname.push(0);

    let mut out = Vec::with_capacity(12 + qname.len() + 4);
    out.extend_from_slice(&id.to_be_bytes());
    out.extend_from_slice(&0x0100u16.to_be_bytes()); // RD
    out.extend_from_slice(&1u16.to_be_bytes()); // QDCOUNT
    out.extend_from_slice(&[0, 0, 0, 0, 0, 0]); // AN/NS/AR
    out.extend_from_slice(&qname);
    out.extend_from_slice(&qtype.to_be_bytes());
    out.extend_from_slice(&CLASS_IN.to_be_bytes());
    Ok(out)
}

pub fn parse_header(packet: &[u8]) -> Result<Header> {
    if packet.len() < 12 {
        return Err(Error::Protocol("short DNS header".into()));
    }
    let id = u16::from_be_bytes([packet[0], packet[1]]);
    let flags = u16::from_be_bytes([packet[2], packet[3]]);
    if flags & 0x8000 == 0 {
        return Err(Error::Protocol("not a DNS response".into()));
    }
    let qdcount = u16::from_be_bytes([packet[4], packet[5]]);
    let ancount = u16::from_be_bytes([packet[6], packet[7]]);
    let rcode = (flags & 0x000f) as u8;
    Ok(Header {
        id,
        flags,
        qdcount,
        ancount,
        rcode,
    })
}

/// Build a SERVFAIL response for a query. The question section is dropped, which
/// is valid and avoids parsing compressed names under pressure.
pub fn servfail(query: &[u8]) -> Result<Vec<u8>> {
    if query.len() < 12 {
        return Err(Error::Protocol("short DNS query".into()));
    }
    let mut out = vec![0u8; 12];
    out[0] = query[0];
    out[1] = query[1];
    // QR=1, RD copied, RA=1, RCODE=2
    let rd = query[2] & 0x01;
    out[2] = 0x80 | (rd << 0) | 0x80;
    out[3] = RCODE_SERVFAIL;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_a_query() {
        let query = build_query(0x1234, "example.org", TYPE_A).unwrap();
        assert_eq!(&query[..2], &[0x12, 0x34]);
        assert_eq!(query[2], 0x01);
        assert_eq!(&query[12..20], b"\x07example");
        assert!(query.ends_with(&[0, 1, 0, 1]));
    }

    #[test]
    fn rejects_bad_names() {
        assert!(build_query(1, "", TYPE_A).is_err());
        assert!(build_query(1, "a..b", TYPE_A).is_err());
        let long = "a".repeat(64);
        assert!(build_query(1, &long, TYPE_A).is_err());
    }

    #[test]
    fn parses_response_and_builds_servfail() {
        let query = build_query(7, "example.org", TYPE_AAAA).unwrap();
        let failure = servfail(&query).unwrap();
        let header = parse_header(&failure).unwrap();
        assert_eq!(header.id, 7);
        assert_eq!(header.rcode, RCODE_SERVFAIL);
        assert!(parse_header(&query).is_err());
    }
}
