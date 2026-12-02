use crate::presets::{DesyncMethod, DpiPreset, SplitPosition};
use serde::Serialize;

/// One real byte range written to the upstream socket.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Segment {
    pub data: Vec<u8>,
    /// Pause before the next segment. Used by the stream shaper.
    pub delay_ms: u64,
}

/// Packet-level synthetic prefix. Stream transports cannot inject it without
/// corrupting the byte stream, so the platform layer may consume it; the engine
/// reports it but does not send it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FakeSegment {
    pub ttl: u8,
    pub repeats: u8,
    pub template: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SplitPlan {
    pub preset_id: String,
    pub segments: Vec<Segment>,
    pub fake: Option<FakeSegment>,
    pub seq_overlap: u16,
    pub note: String,
}

impl SplitPlan {
    pub fn reassembled_len(&self) -> usize {
        self.segments.iter().map(|s| s.data.len()).sum()
    }
}

/// Find the TLS SNI end offset. Returns the index one past the last byte of the
/// host name, so splitting there leaves the name intact in the first segment.
pub fn find_sni_offset(payload: &[u8]) -> Option<usize> {
    if payload.len() < 5 || payload[0] != 0x16 {
        return None;
    }
    let record_len = u16::from_be_bytes([payload[3], payload[4]]) as usize;
    let end = (5 + record_len).min(payload.len());
    if end < 49 || payload[5] != 0x01 {
        return None;
    }
    let mut pos = 5 + 4 + 2 + 32;
    if pos >= end {
        return None;
    }
    let session_len = payload[pos] as usize;
    pos += 1 + session_len;
    if pos + 2 > end {
        return None;
    }
    let ciphers_len = u16::from_be_bytes([payload[pos], payload[pos + 1]]) as usize;
    pos += 2 + ciphers_len;
    if pos >= end {
        return None;
    }
    let compression_len = payload[pos] as usize;
    pos += 1 + compression_len;
    if pos + 2 > end {
        return None;
    }
    let extensions_len = u16::from_be_bytes([payload[pos], payload[pos + 1]]) as usize;
    pos += 2;
    let extensions_end = (pos + extensions_len).min(end);

    while pos + 4 <= extensions_end {
        let kind = u16::from_be_bytes([payload[pos], payload[pos + 1]]);
        let len = u16::from_be_bytes([payload[pos + 2], payload[pos + 3]]) as usize;
        pos += 4;
        if pos + len > extensions_end {
            return None;
        }
        if kind == 0 {
            // server_name list: u16 list length, then entries.
            if len < 5 {
                return None;
            }
            let mut cursor = pos + 2;
            let list_end = pos + len;
            while cursor + 3 <= list_end {
                let name_type = payload[cursor];
                let name_len =
                    u16::from_be_bytes([payload[cursor + 1], payload[cursor + 2]]) as usize;
                cursor += 3;
                if cursor + name_len > list_end {
                    return None;
                }
                if name_type == 0 && name_len > 0 {
                    return Some(cursor + name_len);
                }
                cursor += name_len;
            }
            return None;
        }
        pos += len;
    }
    None
}

/// Find the end of an HTTP/1.x `Host:` value.
pub fn find_host_offset(payload: &[u8]) -> Option<usize> {
    let needle = b"host:";
    let mut index = 0;
    while index + needle.len() <= payload.len() {
        let window = &payload[index..index + needle.len()];
        if window.eq_ignore_ascii_case(needle) {
            let mut end = index + needle.len();
            while end < payload.len() && payload[end] != b'\r' && payload[end] != b'\n' {
                end += 1;
            }
            return Some(end);
        }
        index += 1;
    }
    None
}

fn split_offset(payload: &[u8], preset: &DpiPreset) -> usize {
    let len = payload.len();
    if len < 2 {
        return len;
    }
    let raw = match preset.split {
        SplitPosition::Fixed(n) => n as usize,
        SplitPosition::SniEndPlusOne => find_sni_offset(payload)
            .or_else(|| find_host_offset(payload))
            .unwrap_or(len / 2),
        SplitPosition::MidSld => find_sni_offset(payload)
            .or_else(|| find_host_offset(payload))
            .map(|end| end.saturating_sub(4))
            .unwrap_or(len / 2),
        SplitPosition::None => len,
    };
    raw.clamp(1, len.saturating_sub(1).max(1))
}

/// Translate a preset into concrete byte segments. The concatenation of
/// `segments` is always exactly `payload`; only write boundaries change.
pub fn plan_segments(payload: &[u8], preset: &DpiPreset) -> SplitPlan {
    if payload.is_empty() {
        return SplitPlan {
            preset_id: preset.id.clone(),
            segments: Vec::new(),
            fake: None,
            seq_overlap: 0,
            note: "empty payload".into(),
        };
    }

    let fake = preset.has(DesyncMethod::Fake).then(|| FakeSegment {
        ttl: preset.fake_ttl,
        repeats: preset.repeats,
        template: if preset.udp_ports.contains(&443) {
            "quic-initial"
        } else {
            "tls-client-hello"
        },
    });

    let wants_split = preset.methods.iter().any(|m| {
        matches!(
            m,
            DesyncMethod::Split
                | DesyncMethod::Multisplit
                | DesyncMethod::FakeSplit
                | DesyncMethod::HostFakeSplit
                | DesyncMethod::Multidisorder
        )
    });

    let mut segments = Vec::new();
    if !wants_split || payload.len() < 3 {
        segments.push(Segment {
            data: payload.to_vec(),
            delay_ms: 0,
        });
    } else {
        let first = split_offset(payload, preset);
        let mut cuts = vec![0, first];
        if preset.has(DesyncMethod::Multisplit) || preset.has(DesyncMethod::Multidisorder) {
            let second = (first + (payload.len() - first) / 2).max(first + 1);
            if second < payload.len() {
                cuts.push(second);
            }
        }
        cuts.push(payload.len());
        cuts.dedup();
        for pair in cuts.windows(2) {
            if pair[0] == pair[1] {
                continue;
            }
            segments.push(Segment {
                data: payload[pair[0]..pair[1]].to_vec(),
                delay_ms: 0,
            });
        }
    }

    let note = if preset.seq_overlap > 0 {
        "sequence overlap is applied by the packet layer only; stream bytes are not duplicated"
            .into()
    } else {
        "stream split".into()
    };

    SplitPlan {
        preset_id: preset.id.clone(),
        segments,
        fake,
        seq_overlap: preset.seq_overlap,
        note,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets::{preset_by_id, presets};

    /// Minimal syntactically valid TLS ClientHello containing an SNI.
    fn hello(host: &str) -> Vec<u8> {
        let mut body = Vec::new();
        body.extend_from_slice(&[0x03, 0x03]); // version
        body.extend_from_slice(&[0x11; 32]); // random
        body.push(0); // session id
        body.extend_from_slice(&[0x00, 0x02, 0x13, 0x01]); // ciphers
        body.extend_from_slice(&[0x01, 0x00]); // compression
        let mut sni = Vec::new();
        sni.extend_from_slice(&((host.len() + 3) as u16).to_be_bytes());
        sni.push(0);
        sni.extend_from_slice(&(host.len() as u16).to_be_bytes());
        sni.extend_from_slice(host.as_bytes());
        let mut ext = Vec::new();
        ext.extend_from_slice(&[0x00, 0x00]);
        ext.extend_from_slice(&(sni.len() as u16).to_be_bytes());
        ext.extend_from_slice(&sni);
        body.extend_from_slice(&(ext.len() as u16).to_be_bytes());
        body.extend_from_slice(&ext);

        let mut handshake = vec![0x01, 0, 0, 0];
        let len = body.len() as u32;
        handshake[1..4].copy_from_slice(&len.to_be_bytes()[1..4]);
        handshake.extend_from_slice(&body);

        let mut record = vec![0x16, 0x03, 0x01];
        record.extend_from_slice(&(handshake.len() as u16).to_be_bytes());
        record.extend_from_slice(&handshake);
        record
    }

    #[test]
    fn finds_sni_end() {
        let payload = hello("example.org");
        let offset = find_sni_offset(&payload).unwrap();
        assert_eq!(&payload[offset - 11..offset], b"example.org");
        assert_eq!(offset, payload.len());
    }

    #[test]
    fn rejects_malformed_tls() {
        assert!(find_sni_offset(&[]).is_none());
        assert!(find_sni_offset(&[0x16, 3, 1, 0, 200]).is_none());
        assert!(find_sni_offset(&hello("x")[..20]).is_none());
    }

    #[test]
    fn finds_host_header() {
        let request = b"GET / HTTP/1.1\r\nHost: example.org\r\n\r\n";
        let offset = find_host_offset(request).unwrap();
        assert_eq!(&request[offset - 11..offset], b"example.org");
    }

    #[test]
    fn every_plan_round_trips() {
        let payload = hello("www.youtube.com");
        for preset in presets() {
            let plan = plan_segments(&payload, &preset);
            assert_eq!(plan.reassembled_len(), payload.len(), "{}", preset.id);
            let joined: Vec<u8> = plan.segments.iter().flat_map(|s| s.data.clone()).collect();
            assert_eq!(joined, payload, "{}", preset.id);
            assert!(!plan.segments.is_empty());
        }
    }

    #[test]
    fn fake_is_marked_not_emitted() {
        let preset = preset_by_id("general").unwrap();
        let payload = b"plain bytes";
        let plan = plan_segments(payload, &preset);
        assert!(plan.fake.is_some());
        let joined: Vec<u8> = plan.segments.iter().flat_map(|s| s.data.clone()).collect();
        assert_eq!(joined, payload);
    }

    #[test]
    fn tiny_payload_stays_single_segment() {
        let preset = preset_by_id("alt2").unwrap();
        let plan = plan_segments(b"ab", &preset);
        assert_eq!(plan.segments.len(), 1);
        assert_eq!(plan.segments[0].data, b"ab");
    }
}
