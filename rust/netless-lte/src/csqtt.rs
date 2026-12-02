//! CSQTT control contract (client side), transcribed from the open research
//! implementation. Only the textual control plane is covered; the data plane is
//! carrier-specific and lives behind the same transport trait.

use netless_core::error::{Error, Result};

pub const PANEL_RESTART_NOTICE: &[u8] = b"\xffCSQTT_PANEL_RESTART_V1\x00\x91\x7d\x03\xa8";
pub const STREAM_REPAIR_PREFIX: &[u8] = b"\xffCSQTT_STREAM_REPAIR_V1";
pub const STREAM_ALIVE_PREFIX: &[u8] = b"\xffCSQTT_STREAM_ALIVE_V1";
pub const MAX_STREAM_WORKERS: u16 = 100;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigResponse {
    Config(String),
    NoConfig,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamCommand {
    pub sequence: u64,
    pub desired_count: u16,
    pub worker_ids: Vec<u16>,
}

pub fn config_request(
    local_port: &str,
    password: &str,
    generation_id: u64,
    salt: &str,
    worker_id: usize,
    desired_count: Option<usize>,
) -> String {
    let desired = desired_count.map_or_else(String::new, |v| v.to_string());
    format!("GETCONF:{local_port}|{password}|{generation_id}|{salt}|{worker_id}|{desired}")
}

pub fn parse_config_response(payload: &[u8]) -> Result<ConfigResponse> {
    let text = std::str::from_utf8(payload)
        .map_err(|_| Error::Protocol("control response is not UTF-8".into()))?;
    if text == "NOCONF" {
        return Ok(ConfigResponse::NoConfig);
    }
    if let Some(reason) = text.strip_prefix("DENIED:") {
        return Err(Error::Protocol(format!(
            "access denied by server: {reason}"
        )));
    }
    if text.starts_with("TUNCONF:") {
        return Ok(ConfigResponse::Config(text.to_owned()));
    }
    Err(Error::Protocol("unexpected control response".into()))
}

pub fn is_control_response(payload: &[u8]) -> bool {
    [
        b"TUNCONF:".as_slice(),
        b"NOCONF".as_slice(),
        b"DENIED:".as_slice(),
        b"READY_OK".as_slice(),
        b"OK:disconnected".as_slice(),
        b"ROUTING:".as_slice(),
        b"TUNWORKERS:".as_slice(),
        b"WORKERS:".as_slice(),
        STREAM_REPAIR_PREFIX,
        STREAM_ALIVE_PREFIX,
    ]
    .iter()
    .any(|prefix| payload.starts_with(prefix))
}

pub fn disconnect_request(password: &str, salt: &str) -> String {
    format!("DISCONNECT:{password}|{salt}")
}

pub fn parse_stream_repair(payload: &[u8]) -> Option<StreamCommand> {
    parse_stream_command(payload, STREAM_REPAIR_PREFIX)
}

pub fn parse_stream_alive(payload: &[u8]) -> Option<StreamCommand> {
    parse_stream_command(payload, STREAM_ALIVE_PREFIX)
}

fn parse_stream_command(payload: &[u8], prefix: &[u8]) -> Option<StreamCommand> {
    let rest = payload.strip_prefix(prefix)?;
    if rest.len() < 11 {
        return None;
    }
    let sequence = u64::from_be_bytes(rest[0..8].try_into().ok()?);
    let desired = u16::from_be_bytes(rest[8..10].try_into().ok()?);
    let count = rest[10] as usize;
    if sequence == 0
        || desired == 0
        || desired > MAX_STREAM_WORKERS
        || rest[11..].len() != count * 2
    {
        return None;
    }
    let mut ids = Vec::with_capacity(count);
    for chunk in rest[11..].chunks_exact(2) {
        let id = u16::from_be_bytes(chunk.try_into().ok()?);
        if id == 0 || id > desired {
            return None;
        }
        ids.push(id);
    }
    (!ids.is_empty()).then_some(StreamCommand {
        sequence,
        desired_count: desired,
        worker_ids: ids,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_shape_is_stable() {
        assert_eq!(
            config_request("9000", "pass1234567890ab", 7, "salt", 4, None),
            "GETCONF:9000|pass1234567890ab|7|salt|4|"
        );
        assert_eq!(
            config_request("9000", "pass1234567890ab", 7, "salt", 4, Some(36)),
            "GETCONF:9000|pass1234567890ab|7|salt|4|36"
        );
    }

    #[test]
    fn parses_config_and_denial() {
        assert_eq!(
            parse_config_response(b"TUNCONF:10.66.66.2:1.1.1.1").unwrap(),
            ConfigResponse::Config("TUNCONF:10.66.66.2:1.1.1.1".into())
        );
        assert!(parse_config_response(b"DENIED:wrong_password").is_err());
        assert!(parse_config_response(b"???").is_err());
    }

    #[test]
    fn control_responses_do_not_enter_tun() {
        for response in [b"READY_OK".as_slice(), b"NOCONF", b"DENIED:expired"] {
            assert!(is_control_response(response));
        }
        assert!(!is_control_response(&[0x45, 0, 0, 20]));
    }

    #[test]
    fn stream_command_rejects_worker_overflow() {
        let mut payload = STREAM_REPAIR_PREFIX.to_vec();
        payload.extend_from_slice(&1u64.to_be_bytes());
        payload.extend_from_slice(&2u16.to_be_bytes());
        payload.push(2);
        payload.extend_from_slice(&3u16.to_be_bytes());
        payload.extend_from_slice(&1u16.to_be_bytes());
        assert!(parse_stream_repair(&payload).is_none());
    }
}
