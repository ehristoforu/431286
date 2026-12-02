//! OpenFlux-style authenticated envelope (v1), reduced to the byte layout that
//! is needed to interoperate with a compatible exit.
//!
//! Layout: `OFN` + version, message kind, sender role, sender challenge (32),
//! recipient challenge (32), then 8 bytes whose meaning depends on the kind.
//! Hello is exactly 78 bytes. Unknown versions and kinds fail closed.

use netless_core::error::{Error, Result};

pub const MAGIC: [u8; 3] = *b"OFN";
pub const VERSION: u8 = 1;
pub const ENVELOPE_LEN: usize = 78;

pub const KIND_HELLO: u8 = 1;
pub const KIND_DATA: u8 = 2;
pub const KIND_CONTROL: u8 = 3;

pub const ROLE_CLIENT: u8 = 0;
pub const ROLE_EXIT: u8 = 1;

pub const CAP_IPV4: u32 = 1 << 0;
pub const CAP_TCP: u32 = 1 << 1;
pub const CAP_UDP: u32 = 1 << 2;
pub const CAP_ICMP: u32 = 1 << 3;
pub const MANDATORY: u32 = CAP_IPV4 | CAP_TCP;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hello {
    pub role: u8,
    pub sender_challenge: [u8; 32],
    pub recipient_challenge: [u8; 32],
    pub capabilities: u32,
    pub max_packet: u16,
    pub ready: bool,
}

pub fn encode_hello(hello: &Hello) -> Result<Vec<u8>> {
    if hello.role > ROLE_EXIT {
        return Err(Error::Protocol("invalid envelope role".into()));
    }
    if hello.capabilities & MANDATORY != MANDATORY {
        return Err(Error::Protocol(
            "IPv4 and TCP capabilities are mandatory".into(),
        ));
    }
    if !(1280..=65000).contains(&hello.max_packet) {
        return Err(Error::Protocol("max packet outside 1280..65000".into()));
    }
    let mut out = Vec::with_capacity(ENVELOPE_LEN);
    out.extend_from_slice(&MAGIC);
    out.push(VERSION);
    out.push(KIND_HELLO);
    out.push(hello.role);
    out.extend_from_slice(&hello.sender_challenge);
    out.extend_from_slice(&hello.recipient_challenge);
    out.extend_from_slice(&hello.capabilities.to_be_bytes());
    out.extend_from_slice(&hello.max_packet.to_be_bytes());
    out.push(u8::from(hello.ready));
    out.push(0);
    debug_assert_eq!(out.len(), ENVELOPE_LEN);
    Ok(out)
}

pub fn decode_hello(bytes: &[u8]) -> Result<Hello> {
    if bytes.len() != ENVELOPE_LEN {
        return Err(Error::Protocol("hello must be exactly 78 bytes".into()));
    }
    if bytes[..3] != MAGIC || bytes[3] != VERSION {
        return Err(Error::Protocol("bad envelope magic/version".into()));
    }
    if bytes[4] != KIND_HELLO {
        return Err(Error::Protocol("not a hello envelope".into()));
    }
    if bytes[5] > ROLE_EXIT {
        return Err(Error::Protocol("invalid role".into()));
    }
    if bytes[77] != 0 {
        return Err(Error::Protocol("reserved byte must be zero".into()));
    }
    let capabilities = u32::from_be_bytes(bytes[70..74].try_into().expect("fixed slice"));
    if capabilities & MANDATORY != MANDATORY {
        return Err(Error::Protocol("missing mandatory capabilities".into()));
    }
    let max_packet = u16::from_be_bytes(bytes[74..76].try_into().expect("fixed slice"));
    if !(1280..=65000).contains(&max_packet) {
        return Err(Error::Protocol("max packet outside 1280..65000".into()));
    }
    if bytes[76] > 1 {
        return Err(Error::Protocol("ready flag must be 0 or 1".into()));
    }
    Ok(Hello {
        role: bytes[5],
        sender_challenge: bytes[6..38].try_into().expect("fixed slice"),
        recipient_challenge: bytes[38..70].try_into().expect("fixed slice"),
        capabilities,
        max_packet,
        ready: bytes[76] == 1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hello() -> Hello {
        Hello {
            role: ROLE_CLIENT,
            sender_challenge: [1; 32],
            recipient_challenge: [0; 32],
            capabilities: MANDATORY,
            max_packet: 1280,
            ready: false,
        }
    }

    #[test]
    fn hello_round_trips() {
        let encoded = encode_hello(&hello()).unwrap();
        assert_eq!(encoded.len(), 78);
        assert_eq!(decode_hello(&encoded).unwrap(), hello());
    }

    #[test]
    fn rejects_wrong_magic_version_and_reserved() {
        let encoded = encode_hello(&hello()).unwrap();
        let mut bad = encoded.clone();
        bad[0] = b'X';
        assert!(decode_hello(&bad).is_err());
        let mut bad = encoded.clone();
        bad[3] = 9;
        assert!(decode_hello(&bad).is_err());
        let mut bad = encoded;
        bad[77] = 1;
        assert!(decode_hello(&bad).is_err());
    }

    #[test]
    fn rejects_missing_capabilities_and_bad_role() {
        let mut value = hello();
        value.capabilities = CAP_IPV4;
        assert!(encode_hello(&value).is_err());
        let mut value = hello();
        value.role = 7;
        assert!(encode_hello(&value).is_err());
        let mut value = hello();
        value.max_packet = 100;
        assert!(encode_hello(&value).is_err());
    }
}
