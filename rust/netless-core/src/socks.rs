//! Minimal SOCKS5 server helpers. Only CONNECT is implemented: Netless carries
//! streams, not UDP ASSOCIATE.
//!
//! Parsing is kept separate from sockets so it can be fuzzed and unit-tested
//! without opening ports.

use crate::error::{Error, Result};
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, Shutdown, SocketAddr, TcpStream};
use std::time::Duration;

pub const VERSION: u8 = 5;
pub const CMD_CONNECT: u8 = 1;
pub const CMD_UDP_ASSOCIATE: u8 = 3;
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

/// A parsed SOCKS5 request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    Connect(Target),
    UdpAssociate(Target),
}

/// Read one CONNECT or UDP ASSOCIATE request.
pub fn read_request_kind<R: Read>(reader: &mut R) -> Result<Request> {
    let [version, command, reserved, atyp] = read_exact::<4, _>(reader)?;
    if version != VERSION || reserved != 0 {
        return Err(Error::Protocol("malformed SOCKS5 request".into()));
    }
    if command != CMD_CONNECT && command != CMD_UDP_ASSOCIATE {
        return Err(Error::Unsupported(
            "only SOCKS5 CONNECT and UDP ASSOCIATE are supported".into(),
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

    if target.port() == 0 && command == CMD_CONNECT {
        return Err(Error::Protocol("SOCKS5 port 0".into()));
    }
    if command == CMD_UDP_ASSOCIATE {
        Ok(Request::UdpAssociate(target))
    } else {
        Ok(Request::Connect(target))
    }
}

/// Read one CONNECT request (after the method reply has been sent).
pub fn read_request<R: Read>(reader: &mut R) -> Result<Target> {
    match read_request_kind(reader)? {
        Request::Connect(target) => Ok(target),
        Request::UdpAssociate(_) => Err(Error::Unsupported(
            "UDP ASSOCIATE must be handled by the caller".into(),
        )),
    }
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

/// Send a reply that carries the UDP relay address (SOCKS5 UDP ASSOCIATE).
pub fn write_bind_reply<W: Write>(writer: &mut W, addr: SocketAddr) -> Result<()> {
    let mut out = vec![VERSION, REP_SUCCEEDED, 0];
    match addr {
        SocketAddr::V4(v4) => {
            out.push(ATYP_IPV4);
            out.extend_from_slice(&v4.ip().octets());
            out.extend_from_slice(&v4.port().to_be_bytes());
        }
        SocketAddr::V6(v6) => {
            out.push(ATYP_IPV6);
            out.extend_from_slice(&v6.ip().octets());
            out.extend_from_slice(&v6.port().to_be_bytes());
        }
    }
    writer.write_all(&out)?;
    Ok(())
}

/// One SOCKS5 UDP request datagram: `RSV(2) FRAG(1) ATYP ADDR PORT PAYLOAD`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UdpDatagram {
    pub target: Target,
    pub payload: Vec<u8>,
}

/// Parse a SOCKS5 UDP datagram. Fragmentation is rejected.
pub fn parse_udp_datagram(data: &[u8]) -> Result<UdpDatagram> {
    if data.len() < 4 || data[0] != 0 || data[1] != 0 {
        return Err(Error::Protocol("malformed SOCKS5 UDP header".into()));
    }
    if data[2] != 0 {
        return Err(Error::Unsupported("SOCKS5 UDP fragmentation".into()));
    }
    let atyp = data[3];
    let (target, offset) = match atyp {
        ATYP_IPV4 => {
            if data.len() < 10 {
                return Err(Error::Protocol("short SOCKS5 UDP IPv4".into()));
            }
            let ip = Ipv4Addr::new(data[4], data[5], data[6], data[7]);
            let port = u16::from_be_bytes([data[8], data[9]]);
            (Target::Ip(IpAddr::V4(ip), port), 10)
        }
        ATYP_IPV6 => {
            if data.len() < 22 {
                return Err(Error::Protocol("short SOCKS5 UDP IPv6".into()));
            }
            let mut octets = [0u8; 16];
            octets.copy_from_slice(&data[4..20]);
            let port = u16::from_be_bytes([data[20], data[21]]);
            (Target::Ip(IpAddr::V6(Ipv6Addr::from(octets)), port), 22)
        }
        ATYP_DOMAIN => {
            if data.len() < 5 {
                return Err(Error::Protocol("short SOCKS5 UDP domain".into()));
            }
            let length = data[4] as usize;
            if length == 0 || data.len() < 5 + length + 2 {
                return Err(Error::Protocol("bad SOCKS5 UDP domain".into()));
            }
            let name = String::from_utf8(data[5..5 + length].to_vec())
                .map_err(|_| Error::Protocol("SOCKS5 UDP domain is not UTF-8".into()))?;
            let port = u16::from_be_bytes([data[5 + length], data[6 + length]]);
            (Target::Domain(name, port), 7 + length)
        }
        _ => return Err(Error::Protocol("unsupported SOCKS5 UDP atyp".into())),
    };
    Ok(UdpDatagram {
        target,
        payload: data[offset..].to_vec(),
    })
}

/// Encode a UDP relay reply datagram with the given source address.
pub fn encode_udp_datagram(target: &Target, payload: &[u8]) -> Result<Vec<u8>> {
    let mut out = vec![0, 0, 0];
    match target {
        Target::Ip(IpAddr::V4(ip), port) => {
            out.push(ATYP_IPV4);
            out.extend_from_slice(&ip.octets());
            out.extend_from_slice(&port.to_be_bytes());
        }
        Target::Ip(IpAddr::V6(ip), port) => {
            out.push(ATYP_IPV6);
            out.extend_from_slice(&ip.octets());
            out.extend_from_slice(&port.to_be_bytes());
        }
        Target::Domain(name, port) => {
            if name.len() > 255 {
                return Err(Error::Protocol("SOCKS5 domain too long".into()));
            }
            out.push(ATYP_DOMAIN);
            out.push(name.len() as u8);
            out.extend_from_slice(name.as_bytes());
            out.extend_from_slice(&port.to_be_bytes());
        }
    }
    out.extend_from_slice(payload);
    Ok(out)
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
        let bytes = [5, 1, 0, 5, 9, 0, 1, 1, 2, 3, 4, 0, 80];
        assert!(matches!(
            handshake(&mut Cursor::new(bytes)),
            Err(Error::Unsupported(_))
        ));
    }

    #[test]
    fn parses_udp_associate_and_datagrams() {
        let bytes = [5, 1, 0, 5, 3, 0, 1, 0, 0, 0, 0, 0, 0];
        let mut cursor = Cursor::new(bytes);
        read_greeting(&mut cursor).unwrap();
        let request = read_request_kind(&mut cursor).unwrap();
        assert!(matches!(request, Request::UdpAssociate(_)));

        let datagram = [0, 0, 0, 1, 1, 1, 1, 1, 0, 53, 9, 9];
        let parsed = parse_udp_datagram(&datagram).unwrap();
        assert_eq!(
            parsed.target,
            Target::Ip(IpAddr::V4(Ipv4Addr::new(1, 1, 1, 1)), 53)
        );
        assert_eq!(parsed.payload, [9, 9]);
        let encoded = encode_udp_datagram(&parsed.target, &parsed.payload).unwrap();
        assert_eq!(encoded, datagram);
    }

    #[test]
    fn rejects_unknown_atyp() {
        let bytes = [5, 1, 0, 5, 1, 0, 9, 1, 2, 3, 4, 0, 80];
        assert!(handshake(&mut Cursor::new(bytes)).is_err());
    }
}
