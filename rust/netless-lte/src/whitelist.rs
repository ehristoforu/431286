//! Conference-room join-link parsing. The original research projects use these
//! links as a rendezvous identifier. Netless treats them as opaque room ids and
//! never joins a third-party service on its own.

use netless_core::error::{Error, Result};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomPlatform {
    VkCall,
    Telemost,
    WbStream,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomLink {
    pub platform: RoomPlatform,
    pub id: String,
}

pub fn parse_join_url(input: &str) -> Result<RoomLink> {
    let trimmed = input.trim();
    if !trimmed.starts_with("https://") {
        return Err(Error::Protocol("room link must be https".into()));
    }
    let without_scheme = &trimmed["https://".len()..];
    let (authority, path) = without_scheme
        .split_once('/')
        .map_or((without_scheme, ""), |(a, p)| (a, p));
    let host = authority
        .split(':')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let id = path
        .rsplit('/')
        .next()
        .unwrap_or_default()
        .split(['?', '#'])
        .next()
        .unwrap_or_default()
        .to_owned();
    if id.is_empty() {
        return Err(Error::Protocol("room link without id".into()));
    }
    let platform = match host.as_str() {
        "vk.com" | "www.vk.com" | "m.vk.com" => RoomPlatform::VkCall,
        "telemost.yandex.ru" | "telemost.yandex.com" => RoomPlatform::Telemost,
        "stream.wb.ru" | "wbstream.ru" | "www.wbstream.ru" => RoomPlatform::WbStream,
        _ => return Err(Error::Protocol("unsupported room host".into())),
    };
    Ok(RoomLink { platform, id })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_supported_rooms() {
        assert_eq!(
            parse_join_url("https://vk.com/call/join/AbCdEf123").unwrap(),
            RoomLink {
                platform: RoomPlatform::VkCall,
                id: "AbCdEf123".into()
            }
        );
        assert_eq!(
            parse_join_url("https://telemost.yandex.ru/j/123456?x=1")
                .unwrap()
                .id,
            "123456"
        );
        assert_eq!(
            parse_join_url("https://stream.wb.ru/room/xyz")
                .unwrap()
                .platform,
            RoomPlatform::WbStream
        );
    }

    #[test]
    fn rejects_untrusted_input() {
        assert!(parse_join_url("http://vk.com/call/join/x").is_err());
        assert!(parse_join_url("https://example.org/room/x").is_err());
        assert!(parse_join_url("https://vk.com/").is_err());
    }
}
