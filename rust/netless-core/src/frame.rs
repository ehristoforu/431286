use crate::error::{Error, Result};

/// Maximum payload carried by one frame. Keeps a decoder from allocating on a
/// hostile length field.
pub const MAX_PAYLOAD: usize = 65_280;

/// A protocol-neutral tunnel frame. Transports map this to their own wire
/// format; the engine only sees frames.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub session: u32,
    pub seq: u64,
    pub flags: u8,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn data(session: u32, seq: u64, payload: impl Into<Vec<u8>>) -> Self {
        Self {
            session,
            seq,
            flags: 0,
            payload: payload.into(),
        }
    }
}

/// Wire codec contract. Every LTE-family transport implements this (or wraps a
/// carrier-specific codec) so transports stay interchangeable.
pub trait FrameCodec: Send + Sync {
    fn id(&self) -> &'static str;
    fn encode(&self, frame: &Frame) -> Result<Vec<u8>>;
    fn decode(&self, bytes: &[u8]) -> Result<Frame>;
}

/// Simple, dependency-free codec used by the built-in LTE transports and tests.
///
/// Layout (big endian): `NLF1` magic, version (1), flags (1), session (4),
/// sequence (8), payload length (2), payload.
pub struct LengthPrefixedCodec {
    max_payload: usize,
}

impl LengthPrefixedCodec {
    pub const MAGIC: [u8; 4] = *b"NLF1";
    pub const HEADER_LEN: usize = 20;

    pub fn new() -> Self {
        Self {
            max_payload: MAX_PAYLOAD,
        }
    }

    pub fn with_limit(max_payload: usize) -> Self {
        Self {
            max_payload: max_payload.min(MAX_PAYLOAD),
        }
    }
}

impl Default for LengthPrefixedCodec {
    fn default() -> Self {
        Self::new()
    }
}

impl FrameCodec for LengthPrefixedCodec {
    fn id(&self) -> &'static str {
        "nlf1"
    }

    fn encode(&self, frame: &Frame) -> Result<Vec<u8>> {
        if frame.payload.len() > self.max_payload {
            return Err(Error::Frame(format!(
                "payload {} exceeds limit {}",
                frame.payload.len(),
                self.max_payload
            )));
        }
        let mut out = Vec::with_capacity(Self::HEADER_LEN + frame.payload.len());
        out.extend_from_slice(&Self::MAGIC);
        out.push(1);
        out.push(frame.flags);
        out.extend_from_slice(&frame.session.to_be_bytes());
        out.extend_from_slice(&frame.seq.to_be_bytes());
        out.extend_from_slice(&(frame.payload.len() as u16).to_be_bytes());
        out.extend_from_slice(&frame.payload);
        Ok(out)
    }

    fn decode(&self, bytes: &[u8]) -> Result<Frame> {
        if bytes.len() < Self::HEADER_LEN {
            return Err(Error::Frame("short header".into()));
        }
        if bytes[..4] != Self::MAGIC {
            return Err(Error::Frame("bad magic".into()));
        }
        if bytes[4] != 1 {
            return Err(Error::Frame("unsupported frame version".into()));
        }
        let flags = bytes[5];
        let session = u32::from_be_bytes(bytes[6..10].try_into().expect("fixed slice"));
        let seq = u64::from_be_bytes(bytes[10..18].try_into().expect("fixed slice"));
        let len = u16::from_be_bytes(bytes[18..20].try_into().expect("fixed slice")) as usize;
        if len > self.max_payload {
            return Err(Error::Frame("payload exceeds limit".into()));
        }
        if bytes.len() != Self::HEADER_LEN + len {
            return Err(Error::Frame("length mismatch".into()));
        }
        Ok(Frame {
            session,
            seq,
            flags,
            payload: bytes[Self::HEADER_LEN..].to_vec(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let codec = LengthPrefixedCodec::new();
        let frame = Frame::data(7, 42, b"hello".to_vec());
        let encoded = codec.encode(&frame).unwrap();
        assert_eq!(encoded.len(), LengthPrefixedCodec::HEADER_LEN + 5);
        assert_eq!(codec.decode(&encoded).unwrap(), frame);
    }

    #[test]
    fn rejects_bad_magic() {
        let codec = LengthPrefixedCodec::new();
        let mut encoded = codec.encode(&Frame::data(1, 1, vec![0])).unwrap();
        encoded[0] = b'X';
        assert!(codec.decode(&encoded).is_err());
    }

    #[test]
    fn rejects_truncated_and_oversized() {
        let codec = LengthPrefixedCodec::new();
        assert!(codec.decode(&[0; 3]).is_err());
        let mut encoded = codec.encode(&Frame::data(1, 1, vec![0; 4])).unwrap();
        encoded[19] = 255;
        assert!(codec.decode(&encoded).is_err());
    }

    #[test]
    fn enforces_encode_limit() {
        let codec = LengthPrefixedCodec::with_limit(8);
        assert!(codec.encode(&Frame::data(1, 1, vec![0; 9])).is_err());
    }
}
