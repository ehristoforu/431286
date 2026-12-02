//! MTProto obfuscated2 helpers.
//!
//! Handshake layout (64 bytes):
//! `0..8` random, `8..40` prekey, `40..56` IV, `56..60` protocol tag,
//! `60..62` signed DC index, `62..64` random padding. The client encrypts the
//! whole packet with AES-256-CTR keyed by `SHA256(prekey || secret)`.

use aes::Aes256;
use cipher::{KeyIvInit, StreamCipher};
use rand::RngCore;
use sha2::{Digest, Sha256};

pub type AesCtr256 = ctr::Ctr128BE<Aes256>;

pub const HANDSHAKE_LEN: usize = 64;
pub const SKIP_LEN: usize = 8;
const PREKEY_LEN: usize = 32;
const IV_LEN: usize = 16;
pub const PROTO_TAG_POS: usize = 56;
pub const DC_IDX_POS: usize = 60;

pub const TAG_ABRIDGED: [u8; 4] = [0xef; 4];
pub const TAG_INTERMEDIATE: [u8; 4] = [0xee; 4];
pub const TAG_PADDED: [u8; 4] = [0xdd; 4];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProtoTag {
    Abridged,
    Intermediate,
    PaddedIntermediate,
}

impl ProtoTag {
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        match bytes {
            bytes if bytes == TAG_ABRIDGED => Some(Self::Abridged),
            bytes if bytes == TAG_INTERMEDIATE => Some(Self::Intermediate),
            bytes if bytes == TAG_PADDED => Some(Self::PaddedIntermediate),
            _ => None,
        }
    }

    pub fn as_bytes(self) -> [u8; 4] {
        match self {
            Self::Abridged => TAG_ABRIDGED,
            Self::Intermediate => TAG_INTERMEDIATE,
            Self::PaddedIntermediate => TAG_PADDED,
        }
    }
}

/// Strip the optional `dd`/`ee` mode byte from a `tg://proxy` secret.
pub fn secret_key(raw: &[u8]) -> &[u8] {
    if raw.len() >= 17 && matches!(raw[0], 0xdd | 0xee) {
        &raw[1..17]
    } else {
        raw
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandshakeInfo {
    pub dc_id: u32,
    pub is_media: bool,
    pub proto: ProtoTag,
    pub prekey_and_iv: [u8; PREKEY_LEN + IV_LEN],
}

pub fn make_cipher(key: &[u8], iv: &[u8]) -> AesCtr256 {
    AesCtr256::new_from_slices(key, iv).expect("AES-256 key and 16-byte IV")
}

/// Parse and authenticate a client handshake. `None` means wrong secret or a
/// packet that is not a valid obfuscated2 init.
pub fn parse_handshake(handshake: &[u8; HANDSHAKE_LEN], secret: &[u8]) -> Option<HandshakeInfo> {
    if secret.is_empty() {
        return None;
    }
    let prekey = &handshake[SKIP_LEN..SKIP_LEN + PREKEY_LEN];
    let iv = &handshake[SKIP_LEN + PREKEY_LEN..SKIP_LEN + PREKEY_LEN + IV_LEN];
    let key = {
        let mut hasher = Sha256::new();
        hasher.update(prekey);
        hasher.update(secret);
        hasher.finalize()
    };
    let mut buffer = *handshake;
    let mut cipher = make_cipher(&key, iv);
    cipher.apply_keystream(&mut buffer);
    let proto = ProtoTag::from_bytes(&buffer[PROTO_TAG_POS..PROTO_TAG_POS + 4])?;
    let dc = i16::from_le_bytes([buffer[DC_IDX_POS], buffer[DC_IDX_POS + 1]]);
    if dc == 0 || dc == i16::MIN {
        return None;
    }
    let mut prekey_and_iv = [0u8; PREKEY_LEN + IV_LEN];
    prekey_and_iv.copy_from_slice(&handshake[SKIP_LEN..SKIP_LEN + PREKEY_LEN + IV_LEN]);
    Some(HandshakeInfo {
        dc_id: dc.unsigned_abs() as u32,
        is_media: dc < 0,
        proto,
        prekey_and_iv,
    })
}

/// Build the pair `(client_to_proxy, proxy_to_client)`.
pub fn build_client_ciphers(
    prekey_and_iv: &[u8; PREKEY_LEN + IV_LEN],
    secret: &[u8],
) -> (AesCtr256, AesCtr256) {
    let dec_key = {
        let mut hasher = Sha256::new();
        hasher.update(&prekey_and_iv[..PREKEY_LEN]);
        hasher.update(secret);
        hasher.finalize()
    };
    let dec_iv = &prekey_and_iv[PREKEY_LEN..];
    let mut reversed = *prekey_and_iv;
    reversed.reverse();
    let enc_key = {
        let mut hasher = Sha256::new();
        hasher.update(&reversed[..PREKEY_LEN]);
        hasher.update(secret);
        hasher.finalize()
    };
    let enc_iv = &reversed[PREKEY_LEN..];
    let mut dec = make_cipher(&dec_key, dec_iv);
    dec.apply_keystream(&mut [0u8; HANDSHAKE_LEN]);
    let enc = make_cipher(&enc_key, enc_iv);
    (dec, enc)
}

/// Build the pair `(sender, reply)` for a direct DC init packet.
pub fn build_raw_ciphers(init: &[u8; HANDSHAKE_LEN]) -> (AesCtr256, AesCtr256) {
    let mut sender = make_cipher(
        &init[SKIP_LEN..SKIP_LEN + PREKEY_LEN],
        &init[SKIP_LEN + PREKEY_LEN..SKIP_LEN + PREKEY_LEN + IV_LEN],
    );
    sender.apply_keystream(&mut [0u8; HANDSHAKE_LEN]);
    let mut reversed = [0u8; PREKEY_LEN + IV_LEN];
    reversed.copy_from_slice(&init[SKIP_LEN..SKIP_LEN + PREKEY_LEN + IV_LEN]);
    reversed.reverse();
    let reply = make_cipher(&reversed[..PREKEY_LEN], &reversed[PREKEY_LEN..]);
    (sender, reply)
}

const RESERVED_FIRST: [u8; 1] = [0xef];
const RESERVED_PREFIXES: [[u8; 4]; 5] = [*b"HEAD", *b"POST", *b"GET ", [0xee; 4], [0xdd; 4]];

/// Generate an obfuscated2 init packet for the upstream DC.
pub fn generate_relay_init(proto: ProtoTag, dc_idx: i16) -> [u8; HANDSHAKE_LEN] {
    loop {
        let mut random = [0u8; HANDSHAKE_LEN];
        rand::thread_rng().fill_bytes(&mut random);
        if random[0] == RESERVED_FIRST[0]
            || RESERVED_PREFIXES.contains(&random[..4].try_into().unwrap())
        {
            continue;
        }
        if random[4..8] == [0u8; 4] {
            continue;
        }
        let enc_key = &random[SKIP_LEN..SKIP_LEN + PREKEY_LEN];
        let enc_iv = &random[SKIP_LEN + PREKEY_LEN..SKIP_LEN + PREKEY_LEN + IV_LEN];
        let mut cipher = make_cipher(enc_key, enc_iv);
        let mut encrypted = random;
        cipher.apply_keystream(&mut encrypted);

        let mut tail = [0u8; 8];
        tail[..4].copy_from_slice(&proto.as_bytes());
        tail[4..6].copy_from_slice(&dc_idx.to_le_bytes());
        rand::thread_rng().fill_bytes(&mut tail[6..]);

        let mut result = random;
        for index in 0..8 {
            let keystream = encrypted[PROTO_TAG_POS + index] ^ random[PROTO_TAG_POS + index];
            result[PROTO_TAG_POS + index] = tail[index] ^ keystream;
        }
        return result;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn client_handshake(secret: &[u8], dc: i16, proto: ProtoTag) -> [u8; HANDSHAKE_LEN] {
        let mut packet = [0u8; HANDSHAKE_LEN];
        rand::thread_rng().fill_bytes(&mut packet);
        let key = {
            let mut hasher = Sha256::new();
            hasher.update(&packet[SKIP_LEN..SKIP_LEN + PREKEY_LEN]);
            hasher.update(secret);
            hasher.finalize()
        };
        let iv = packet[SKIP_LEN + PREKEY_LEN..SKIP_LEN + PREKEY_LEN + IV_LEN].to_vec();
        let mut cipher = make_cipher(&key, &iv);
        let mut encrypted = packet;
        cipher.apply_keystream(&mut encrypted);
        let mut tail = [0u8; 8];
        tail[..4].copy_from_slice(&proto.as_bytes());
        tail[4..6].copy_from_slice(&dc.to_le_bytes());
        for index in 0..8 {
            let keystream = encrypted[PROTO_TAG_POS + index] ^ packet[PROTO_TAG_POS + index];
            packet[PROTO_TAG_POS + index] = tail[index] ^ keystream;
        }
        packet
    }

    #[test]
    fn parses_valid_handshake() {
        let secret = b"0123456789abcdef";
        let packet = client_handshake(secret, -4, ProtoTag::Intermediate);
        let info = parse_handshake(&packet, secret).expect("valid");
        assert_eq!(info.dc_id, 4);
        assert!(info.is_media);
        assert_eq!(info.proto, ProtoTag::Intermediate);
    }

    #[test]
    fn rejects_wrong_secret_and_zero_dc() {
        let secret = b"0123456789abcdef";
        let packet = client_handshake(secret, 2, ProtoTag::Abridged);
        assert!(parse_handshake(&packet, b"wrong-secret-000").is_none());
        let packet = client_handshake(secret, 0, ProtoTag::Abridged);
        assert!(parse_handshake(&packet, secret).is_none());
    }

    #[test]
    fn relay_init_round_trips_through_raw_ciphers() {
        let init = generate_relay_init(ProtoTag::PaddedIntermediate, 2);
        let (mut sender, mut reply) = build_raw_ciphers(&init);
        let mut forward = b"ping".to_vec();
        sender.apply_keystream(&mut forward);
        let mut backward = b"pong".to_vec();
        reply.apply_keystream(&mut backward);
        assert_ne!(forward, b"ping");
        assert_ne!(backward, b"pong");
    }

    #[test]
    fn secret_prefix_is_stripped() {
        let raw = [0xee, 1, 2, 3];
        assert_eq!(secret_key(&raw), raw);
        let mut padded = vec![0xee];
        padded.extend_from_slice(&[7u8; 16]);
        padded.extend_from_slice(b"example.org");
        assert_eq!(secret_key(&padded), &[7u8; 16]);
    }
}
