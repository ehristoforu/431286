//! MTProto packet splitter. WebSocket and direct carriers need one complete
//! MTProto packet per message/frame, so a raw byte stream has to be cut at
//! packet boundaries described by the transport tag.

use crate::crypto::{AesCtr256, ProtoTag};
use cipher::StreamCipher;

pub struct MsgSplitter {
    proto: ProtoTag,
    pending: Vec<u8>,
    header: Vec<u8>,
    packet_len: Option<usize>,
}

impl MsgSplitter {
    pub fn new(proto: ProtoTag) -> Self {
        Self {
            proto,
            pending: Vec::new(),
            header: Vec::new(),
            packet_len: None,
        }
    }

    fn header_len(&self) -> usize {
        match self.proto {
            ProtoTag::Abridged if !matches!(self.header.first(), Some(0x7f | 0xff)) => 1,
            _ => 4,
        }
    }

    fn parse_len(&self) -> Option<usize> {
        match self.proto {
            ProtoTag::Abridged => {
                let extended = matches!(self.header.first(), Some(0x7f | 0xff));
                let needed = if extended { 4 } else { 1 };
                if self.header.len() < needed {
                    return None;
                }
                let words = if extended {
                    u32::from_le_bytes([self.header[1], self.header[2], self.header[3], 0]) as usize
                } else {
                    (self.header[0] & 0x7f) as usize
                };
                words.checked_mul(4).map(|payload| payload + needed)
            }
            _ => {
                if self.header.len() < 4 {
                    return None;
                }
                let payload =
                    (u32::from_le_bytes(self.header[..4].try_into().ok()?) & 0x7fff_ffff) as usize;
                Some(payload + 4)
            }
        }
    }

    /// Consume plaintext and return complete packets. Incomplete tails are kept.
    pub fn push(&mut self, bytes: &[u8]) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        for &byte in bytes {
            self.pending.push(byte);
            if self.packet_len.is_none() {
                self.header.push(byte);
                if self.header.len() >= self.header_len() {
                    if let Some(length) = self.parse_len() {
                        if length == 0 {
                            out.push(std::mem::take(&mut self.pending));
                            self.header.clear();
                        } else {
                            self.packet_len = Some(length);
                        }
                    }
                }
            }
            if let Some(length) = self.packet_len {
                if self.pending.len() >= length {
                    out.push(std::mem::take(&mut self.pending));
                    self.header.clear();
                    self.packet_len = None;
                }
            }
        }
        out
    }

    /// Encrypt complete packets in stream order.
    pub fn push_encrypted(&mut self, bytes: &[u8], cipher: &mut AesCtr256) -> Vec<Vec<u8>> {
        self.push(bytes)
            .into_iter()
            .map(|mut packet| {
                cipher.apply_keystream(&mut packet);
                packet
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abridged_splits_on_lengths() {
        let mut splitter = MsgSplitter::new(ProtoTag::Abridged);
        // 0x02 = two 4-byte words = 8 payload bytes.
        let mut stream = vec![0x02];
        stream.extend_from_slice(&[1; 8]);
        stream.push(0x01);
        stream.extend_from_slice(&[2; 4]);
        let packets = splitter.push(&stream);
        assert_eq!(packets.len(), 2);
        assert_eq!(packets[0].len(), 9);
        assert_eq!(packets[1].len(), 5);
    }

    #[test]
    fn intermediate_waits_for_full_packet() {
        let mut splitter = MsgSplitter::new(ProtoTag::Intermediate);
        let mut stream = 5u32.to_le_bytes().to_vec();
        stream.extend_from_slice(b"hello");
        let first = splitter.push(&stream[..5]);
        assert!(first.is_empty());
        let rest = splitter.push(&stream[5..]);
        assert_eq!(rest, vec![stream]);
    }

    #[test]
    fn zero_length_is_skipped() {
        let mut splitter = MsgSplitter::new(ProtoTag::Intermediate);
        let packets = splitter.push(&[0, 0, 0, 0]);
        assert_eq!(packets.len(), 1);
    }
}
