use crate::config::TransportConfig;
use crate::error::{Error, Result};
use crate::event::{EventLog, EventSink};
use serde::Serialize;
use std::sync::Arc;

/// Transport family shown as a tab in the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Family {
    Dpi,
    Telegram,
    Dns,
    Wifi,
    Lte,
    Remote,
}

impl Family {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dpi => "dpi",
            Self::Telegram => "telegram",
            Self::Dns => "dns",
            Self::Wifi => "wifi",
            Self::Lte => "lte",
            Self::Remote => "remote",
        }
    }
}

/// What a transport can carry. The app uses this to disable incompatible
/// profiles instead of failing at connect time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    Tcp,
    Udp,
    Ipv4,
    Ipv6,
    Dns,
    Socks5,
    HttpConnect,
    Yar,
    MultipleSessions,
}

/// Declarative metadata. Adding a transport never requires editing this list.
#[derive(Clone, Debug, Serialize)]
pub struct TransportInfo {
    pub id: String,
    pub name: String,
    pub family: Family,
    pub summary: String,
    pub capabilities: Vec<Capability>,
    /// Research/experimental transports are hidden behind an explicit opt-in.
    pub experimental: bool,
    /// One-line legal/usage note shown in the app.
    pub usage_note: String,
}

/// Runtime state exposed to the UI.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Status {
    pub running: bool,
    pub detail: String,
    pub active_sessions: u64,
}

impl Status {
    pub fn stopped(detail: impl Into<String>) -> Self {
        Self {
            running: false,
            detail: detail.into(),
            active_sessions: 0,
        }
    }

    pub fn running(detail: impl Into<String>) -> Self {
        Self {
            running: true,
            detail: detail.into(),
            active_sessions: 0,
        }
    }
}

/// Options passed to [`Transport::start`].
#[derive(Clone, Debug)]
pub struct StartOptions {
    pub dry_run: bool,
    pub events: EventSink,
    pub log: Option<EventLog>,
    pub app_version: String,
}

impl Default for StartOptions {
    fn default() -> Self {
        Self {
            dry_run: false,
            events: EventSink::noop(),
            log: None,
            app_version: env!("CARGO_PKG_VERSION").into(),
        }
    }
}

/// A started transport. Dropping it does not stop background work; call
/// [`RunningTransport::stop`] explicitly so the UI can report the transition.
pub trait RunningTransport: Send + Sync {
    fn status(&self) -> Status;
    fn stop(&self);
}

/// The only contract a new protocol must implement.
pub trait Transport: Send + Sync {
    fn info(&self) -> TransportInfo;

    /// Engine contract version this transport was built against.
    fn abi(&self) -> u32 {
        crate::ENGINE_ABI
    }

    /// Validate a profile without starting anything. Must not touch the network
    /// or the filesystem, so it is safe to call from a settings screen.
    fn validate(&self, config: &TransportConfig) -> Result<()> {
        let _ = config;
        Ok(())
    }

    /// Start the transport. Implementations must return quickly; background
    /// work belongs to the returned handle.
    fn start(
        &self,
        config: &TransportConfig,
        options: &StartOptions,
    ) -> Result<Arc<dyn RunningTransport>>;
}

/// Registry owned by a front end. Sorted output keeps UI lists stable.
#[derive(Default)]
pub struct Registry {
    items: std::collections::BTreeMap<String, Arc<dyn Transport>>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, transport: Arc<dyn Transport>) -> Result<()> {
        let info = transport.info();
        if transport.abi() != crate::ENGINE_ABI {
            return Err(Error::AbiMismatch {
                engine: crate::ENGINE_ABI,
                transport: transport.abi(),
            });
        }
        if self.items.contains_key(&info.id) {
            return Err(Error::DuplicateTransport(info.id));
        }
        self.items.insert(info.id, transport);
        Ok(())
    }

    pub fn get(&self, id: &str) -> Result<Arc<dyn Transport>> {
        self.items
            .get(id)
            .cloned()
            .ok_or_else(|| Error::UnknownTransport(id.into()))
    }

    pub fn list(&self) -> Vec<TransportInfo> {
        self.items.values().map(|t| t.info()).collect()
    }

    pub fn ids(&self) -> Vec<String> {
        self.items.keys().cloned().collect()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }
}

/// A descriptor-only transport for protocols documented but not yet backed by
/// a runnable carrier on this platform. It keeps the registry honest: the app
/// sees the profile, `start` returns a typed error instead of pretending.
pub struct DescriptorTransport {
    info: TransportInfo,
}

impl DescriptorTransport {
    pub fn new(info: TransportInfo) -> Self {
        Self { info }
    }
}

impl Transport for DescriptorTransport {
    fn info(&self) -> TransportInfo {
        self.info.clone()
    }

    fn start(
        &self,
        _config: &TransportConfig,
        _options: &StartOptions,
    ) -> Result<Arc<dyn RunningTransport>> {
        Err(Error::Unsupported(format!(
            "{} is documented but has no carrier on this platform yet",
            self.info.id
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Dummy;

    impl Transport for Dummy {
        fn info(&self) -> TransportInfo {
            TransportInfo {
                id: "dummy".into(),
                name: "Dummy".into(),
                family: Family::Dpi,
                summary: "test".into(),
                capabilities: vec![Capability::Tcp],
                experimental: false,
                usage_note: "test".into(),
            }
        }

        fn start(
            &self,
            _config: &TransportConfig,
            _options: &StartOptions,
        ) -> Result<Arc<dyn RunningTransport>> {
            Err(Error::Unsupported("test".into()))
        }
    }

    #[test]
    fn registry_rejects_duplicates_and_lists_sorted() {
        let mut registry = Registry::new();
        registry.register(Arc::new(Dummy)).unwrap();
        assert_eq!(registry.ids(), ["dummy"]);
        assert!(matches!(
            registry.register(Arc::new(Dummy)),
            Err(Error::DuplicateTransport(_))
        ));
        assert!(registry.get("missing").is_err());
    }
}
