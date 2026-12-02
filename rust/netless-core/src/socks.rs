//! Minimal SOCKS5 server helpers. Only CONNECT is implemented: Netless carries
//! streams, not UDP ASSOCIATE.
//!
//! Parsing is kept separate from sockets so it can be fuzzed and unit-tested
//! without opening ports.

use crate::error::{Error, Result};
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, Shutdown, TcpStream};
use std::time::Duration;

pub const VERSION: u8 = 5;
pub const CMD_CONNECT: u8 = 1;
pub const ATYP_IPV4: u8 = 1;
pub const ATYP_DOMAIN: u8 = 3;
pub const ATYP_IPV6: u8 = 4;

pub const REP_SUCCEEDED: u8 = 0;
pub const REP_GENERAL_FAILURE: u8 = 1;
pub const REP_NOT_ALLOWED: u8 = 2;
pub const REP_HOST_UNREACHABLE: u8 = 4;
pub const REP_COMMAND_UNSUPPORTED: u8 = 7;

/// Destination requested by a SOCKS5 client.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Ip(IpAddr, u16),
    Domain(String, u16),
}

impl Target {
    pub fn port(&self) -> u16 {
        match self {
            Self::Ip(_, port) | Self::Domain(_, port) => *port,
        }
    }

    /// Host string for logging. Domain names are kept as-is; the port is
    /// separate so redaction rules still apply.
    pub fn host(&self) -> String {
        match self {
            Self::Ip(ip, _) => ip.to_string(),
            Self::Domain(name, _) => name.clone(),
        }
    }
}

impl std::fmt::Display for Target {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ip(ip @ IpAddr::V6(_), port) => write!(f, "[{ip}]:{port}"),
            Self::Ip(ip, port) => write!(f, "{ip}:{port}"),
            Self::Domain(name, port) => write!(f, "{name}:{port}"),
        }
    }
}

fn read_exact<const N: usize, R: Read>(reader: &mut R) -> Result<[u8; N]> {
    let mut buffer = [0u8; N];
    reader.read_exact(&mut buffer)?;
    Ok(buffer)
}

/// Read the SOCKS5 method negotiation and verify that no-auth is offered.
pub fn read_greeting<R: Read>(reader: &mut R) -> Result<()> {
    let [version, method_count] = read_exact::<2, _>(reader)?;
    if version != VERSION {
        return Err(Error::Protocol("not SOCKS5".into()));
    }
    let mut methods = vec![0u8; method_count as usize];
    reader.read_exact(&mut methods)?;
    if !methods.contains(&0) {
        return Err(Error::Protocol("client refused no-auth method".into()));
    }
    Ok(())
}

/// Read one CONNECT request (after the method reply has been sent).
pub fn read_request<R: Read>(reader: &mut R) -> Result<Target> {
    let [version, command, reserved, atyp] = read_exact::<4, _>(reader)?;
    if version != VERSION || reserved != 0 {
        return Err(Error::Protocol("malformed SOCKS5 request".into()));
    }
    if command != CMD_CONNECT {
        return Err(Error::Unsupported(
            "only SOCKS5 CONNECT is supported".into(),
        ));
    }

    let target = match atyp {
        ATYP_IPV4 => {
            let octets = read_exact::<4, _>(reader)?;
            let port = u16::from_be_bytes(read_exact::<2, _>(reader)?);
            Target::Ip(IpAddr::V4(Ipv4Addr::from(octets)), port)
        }
        ATYP_IPV6 => {
            let octets = read_exact::<16, _>(reader)?;
            let port = u16::from_be_bytes(read_exact::<2, _>(reader)?);
            Target::Ip(IpAddr::V6(Ipv6Addr::from(octets)), port)
        }
        ATYP_DOMAIN => {
            let length = read_exact::<1, _>(reader)?[0] as usize;
            if length == 0 {
                return Err(Error::Protocol("empty SOCKS5 domain".into()));
            }
            let mut name = vec![0u8; length];
            reader.read_exact(&mut name)?;
            let name = String::from_utf8(name)
                .map_err(|_| Error::Protocol("SOCKS5 domain is not UTF-8".into()))?;
            let port = u16::from_be_bytes(read_exact::<2, _>(reader)?);
            Target::Domain(name, port)
        }
        _ => return Err(Error::Protocol("unsupported SOCKS5 address type".into())),
    };

    if target.port() == 0 {
        return Err(Error::Protocol("SOCKS5 port 0".into()));
    }
    Ok(target)
}

/// Perform the SOCKS5 greeting and read one CONNECT request.
///
/// The greeting must offer method 0 (no authentication). Netless listeners bind
/// to loopback; profiles that need auth are wrapped by the platform VPN layer.
/// Prefer the split [`read_greeting`] / [`write_method_reply`] / [`read_request`]
/// sequence when the reply must be sent before the request is available.
pub fn handshake<R: Read>(reader: &mut R) -> Result<Target> {
    read_greeting(reader)?;
    read_request(reader)
}

/// Send the method-selection reply (no authentication).
pub fn write_method_reply<W: Write>(writer: &mut W) -> Result<()> {
    writer.write_all(&[VERSION, 0])?;
    Ok(())
}

/// Send a CONNECT result. On success the bound address is reported as
/// `0.0.0.0:0`, which clients accept and which leaks nothing.
pub fn write_reply<W: Write>(writer: &mut W, code: u8) -> Result<()> {
    writer.write_all(&[VERSION, code, 0, ATYP_IPV4, 0, 0, 0, 0, 0, 0])?;
    Ok(())
}

/// Bidirectional relay with half-close propagation. Returns when both
/// directions finish or the timeout expires.
pub fn relay(left: TcpStream, right: TcpStream) -> Result<()> {
    left.set_nodelay(true).ok();
    right.set_nodelay(true).ok();
    left.set_read_timeout(Some(Duration::from_secs(600))).ok();
    right.set_read_timeout(Some(Duration::from_secs(600))).ok();

    let mut left_reader = left.try_clone()?;
    let mut right_writer = right.try_clone()?;
    let up = std::thread::spawn(move || {
        let result = std::io::copy(&mut left_reader, &mut right_writer);
        let _ = right_writer.shutdown(Shutdown::Write);
        result
    });

    let mut right_reader = right.try_clone()?;
    let mut left_writer = left.try_clone()?;
    let down = std::thread::spawn(move || {
        let result = std::io::copy(&mut right_reader, &mut left_writer);
        let _ = left_writer.shutdown(Shutdown::Write);
        result
    });

    up.join()
        .map_err(|_| Error::Protocol("relay thread panicked".into()))??;
    down.join()
        .map_err(|_| Error::Protocol("relay thread panicked".into()))??;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn greet_and_connect(payload: &[u8]) -> Target {
        let mut cursor = Cursor::new(payload);
        // method negotiation is read by `handshake` in one pass
        handshake(&mut cursor).unwrap()
    }

    #[test]
    fn parses_ipv4_connect() {
        let bytes = [
            5, 1, 0, // greeting
            5, 1, 0, 1, 1, 2, 3, 4, 0x01, 0xbb, // CONNECT 1.2.3.4:443
        ];
        assert_eq!(
            greet_and_connect(&bytes),
            Target::Ip(IpAddr::V4(Ipv4Addr::new(1, 2, 3, 4)), 443)
        );
    }

    #[test]
    fn parses_domain_connect() {
        let mut bytes = vec![5, 1, 0, 5, 1, 0, 3, 11];
        bytes.extend_from_slice(b"example.org");
        bytes.extend_from_slice(&[0x00, 0x50]);
        assert_eq!(
            greet_and_connect(&bytes),
            Target::Domain("example.org".into(), 80)
        );
    }

    #[test]
    fn rejects_non_connect() {
        let bytes = [5, 1, 0, 5, 2, 0, 1, 1, 2, 3, 4, 0, 80];
        assert!(matches!(
            handshake(&mut Cursor::new(bytes)),
            Err(Error::Unsupported(_))
        ));
    }

    #[test]
    fn rejects_unknown_atyp() {
        let bytes = [5, 1, 0, 5, 1, 0, 9, 1, 2, 3, 4, 0, 80];
        assert!(handshake(&mut Cursor::new(bytes)).is_err());
    }
}
