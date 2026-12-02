use crate::profiles::{profile_by_id, LteProfile, LteProtocol};
use crate::whitelist;
use netless_core::config::{ConfigError, TransportConfig};
use netless_core::error::{Error, Result};
use netless_core::transport::{
    Capability, Family, RunningTransport, StartOptions, Status, Transport, TransportInfo,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

const ALLOWED_KEYS: &[&str] = &[
    "server",
    "port",
    "password",
    "workers",
    "mtu",
    "room",
    "transport",
    "profile",
];

/// One transport instance per LTE profile.
pub struct LteTransport {
    profile: LteProfile,
}

impl LteTransport {
    pub fn new(profile: LteProfile) -> Self {
        Self { profile }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        profile_by_id(id).map(Self::new)
    }
}

impl Transport for LteTransport {
    fn info(&self) -> TransportInfo {
        TransportInfo {
            id: format!("lte.{}", self.profile.id),
            name: self.profile.name.clone(),
            family: Family::Lte,
            summary: self.profile.summary.clone(),
            capabilities: vec![Capability::Tcp, Capability::Udp, Capability::Ipv4],
            experimental: self.profile.experimental,
            usage_note: self.profile.usage_note.clone(),
        }
    }

    fn validate(&self, config: &TransportConfig) -> Result<()> {
        config.deny_unknown(ALLOWED_KEYS)?;
        if config.required_str("server").is_err() {
            return Err(Error::Config(ConfigError::Missing("server".into())));
        }
        let port = config.u16("port", 443)?;
        if port == 0 {
            return Err(Error::Config(ConfigError::OutOfRange("port".into())));
        }
        if let Some(password) = config.get("password") {
            let password = password.as_str().ok_or_else(|| {
                Error::Config(ConfigError::WrongType("password".into(), "string"))
            })?;
            if password.len() < 8 {
                return Err(Error::Config(ConfigError::Invalid(
                    "password".into(),
                    "must be at least 8 characters".into(),
                )));
            }
        }
        match self.profile.protocol {
            LteProtocol::RoomRendezvous => {
                let room = config.required_str("room")?;
                whitelist::parse_join_url(room)?;
            }
            LteProtocol::Wdtt => {
                let mtu = config.u16("mtu", 1280)?;
                if !(576..=9000).contains(&mtu) {
                    return Err(Error::Config(ConfigError::OutOfRange("mtu".into())));
                }
            }
            LteProtocol::Csqtt => {
                let workers = config.u16("workers", 4)?;
                if !(1..=100).contains(&workers) {
                    return Err(Error::Config(ConfigError::OutOfRange("workers".into())));
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn start(
        &self,
        config: &TransportConfig,
        options: &StartOptions,
    ) -> Result<Arc<dyn RunningTransport>> {
        self.validate(config)?;
        if options.dry_run {
            return Ok(Arc::new(LteHandle::dry(self.profile.name.clone())));
        }
        // A live carrier needs the relay that the PUSH tab installs. Returning a
        // typed error is deliberate: silently connecting to a third-party relay
        // would violate the project's research-only contract.
        Err(Error::Unsupported(format!(
            "{} needs a relay installed from the PUSH tab; set `server` to that host and install it first",
            self.profile.name
        )))
    }
}

struct LteHandle {
    running: AtomicBool,
    detail: String,
}

impl LteHandle {
    fn dry(name: String) -> Self {
        Self {
            running: AtomicBool::new(false),
            detail: format!("dry-run: {name} profile is valid"),
        }
    }
}

impl RunningTransport for LteHandle {
    fn status(&self) -> Status {
        Status {
            running: self.running.load(Ordering::Relaxed),
            detail: self.detail.clone(),
            active_sessions: 0,
        }
    }

    fn stop(&self) {
        self.running.store(false, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn config(pairs: &[(&str, serde_json::Value)]) -> TransportConfig {
        TransportConfig::from_iter(pairs.iter().map(|(k, v)| (*k, v.clone())))
    }

    #[test]
    fn validates_server_and_password() {
        let transport = LteTransport::from_id("csqtt").unwrap();
        assert!(transport.validate(&config(&[])).is_err());
        assert!(transport
            .validate(&config(&[
                ("server", json!("relay.example.org")),
                ("password", json!("short"))
            ]))
            .is_err());
        assert!(transport
            .validate(&config(&[
                ("server", json!("relay.example.org")),
                ("password", json!("long-enough")),
                ("workers", json!(150))
            ]))
            .is_err());
        assert!(transport
            .validate(&config(&[("server", json!("relay.example.org"))]))
            .is_ok());
    }

    #[test]
    fn room_profile_requires_a_supported_link() {
        let transport = LteTransport::from_id("vk-call").unwrap();
        assert!(transport
            .validate(&config(&[
                ("server", json!("relay.example.org")),
                ("room", json!("https://example.org/x"))
            ]))
            .is_err());
        assert!(transport
            .validate(&config(&[
                ("server", json!("relay.example.org")),
                ("room", json!("https://vk.com/call/join/abc"))
            ]))
            .is_ok());
    }

    #[test]
    fn start_without_relay_is_a_typed_error() {
        let transport = LteTransport::from_id("turn-dtls").unwrap();
        let config = config(&[("server", json!("relay.example.org"))]);
        assert!(matches!(
            transport.start(&config, &StartOptions::default()),
            Err(Error::Unsupported(_))
        ));
    }
}
