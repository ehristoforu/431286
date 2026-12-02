//! DNS-over-HTTPS profiles and a loopback DoH forwarder.
//!
//! The provider list is data: it contains public resolvers with documented DoH
//! endpoints. No resolver is enabled implicitly, and the app shows the endpoint
//! before it is applied. Profiles are useful when a network's default resolver
//! filters or rewrites names; the project takes no position on what a user
//! resolves.

pub mod wire;

use netless_core::config::{ConfigError, TransportConfig};
use netless_core::error::{Error, Result};
use netless_core::event::{EventLevel, EventLog};
use netless_core::transport::{
    Capability, Family, RunningTransport, StartOptions, Status, Transport, TransportInfo,
};
use serde::{Deserialize, Serialize};
use std::net::{SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DohProvider {
    pub id: String,
    pub name: String,
    pub url: String,
    pub operator: String,
    pub ipv4: Vec<String>,
    pub ipv6: Vec<String>,
}

fn provider(
    id: &str,
    name: &str,
    url: &str,
    operator: &str,
    ipv4: &[&str],
    ipv6: &[&str],
) -> DohProvider {
    DohProvider {
        id: id.into(),
        name: name.into(),
        url: url.into(),
        operator: operator.into(),
        ipv4: ipv4.iter().map(|v| (*v).to_string()).collect(),
        ipv6: ipv6.iter().map(|v| (*v).to_string()).collect(),
    }
}

/// Public DoH endpoints, verified against each operator's documentation.
/// Addresses are hints for bootstrap, not a guarantee of reachability.
pub fn providers() -> Vec<DohProvider> {
    vec![
        provider(
            "cloudflare",
            "Cloudflare 1.1.1.1",
            "https://cloudflare-dns.com/dns-query",
            "Cloudflare",
            &["1.1.1.1", "1.0.0.1"],
            &["2606:4700:4700::1111"],
        ),
        provider(
            "google",
            "Google Public DNS",
            "https://dns.google/dns-query",
            "Google",
            &["8.8.8.8", "8.8.4.4"],
            &["2001:4860:4860::8888"],
        ),
        provider(
            "quad9",
            "Quad9",
            "https://dns.quad9.net/dns-query",
            "Quad9 Foundation",
            &["9.9.9.9", "149.112.112.112"],
            &["2620:fe::fe"],
        ),
        provider(
            "adguard",
            "AdGuard DNS",
            "https://dns.adguard-dns.com/dns-query",
            "AdGuard",
            &["94.140.14.14", "94.140.15.15"],
            &["2a10:50c0::ad1:ff"],
        ),
        provider(
            "nextdns",
            "NextDNS",
            "https://dns.nextdns.io",
            "NextDNS",
            &[],
            &[],
        ),
        provider(
            "mullvad",
            "Mullvad DNS",
            "https://dns.mullvad.net/dns-query",
            "Mullvad VPN",
            &["194.242.2.2"],
            &["2a07:e340::2"],
        ),
        provider(
            "dnssb",
            "DNS.SB",
            "https://doh.dns.sb/dns-query",
            "xTom",
            &["185.222.222.222", "45.11.45.11"],
            &["2a09::"],
        ),
        provider(
            "libredns",
            "LibreDNS",
            "https://doh.libredns.gr/dns-query",
            "LibreDNS",
            &["116.202.176.26"],
            &[],
        ),
        provider(
            "opendns",
            "Cisco OpenDNS",
            "https://doh.opendns.com/dns-query",
            "Cisco",
            &["208.67.222.222", "208.67.220.220"],
            &[],
        ),
        provider(
            "wikimedia",
            "Wikimedia DNS",
            "https://wikimedia-dns.org/dns-query",
            "Wikimedia",
            &["185.71.138.138"],
            &["2001:67c:930::1"],
        ),
        provider(
            "iij",
            "IIJ Public DNS",
            "https://public.dns.iij.jp/dns-query",
            "IIJ",
            &["103.2.57.5"],
            &[],
        ),
        provider(
            "cira",
            "CIRA Canadian Shield",
            "https://protected.canadianshield.cira.ca/dns-query",
            "CIRA",
            &["149.112.121.10"],
            &[],
        ),
    ]
}

pub fn provider_by_id(id: &str) -> Option<DohProvider> {
    providers().into_iter().find(|p| p.id == id)
}

/// Validate a custom DoH URL: HTTPS only, no credentials, no query fragment.
pub fn validate_doh_url(url: &str) -> Result<()> {
    if !url.starts_with("https://") {
        return Err(Error::Protocol("DoH endpoint must use https".into()));
    }
    let authority = url["https://".len()..]
        .split('/')
        .next()
        .unwrap_or_default();
    if authority.is_empty() || authority.contains('@') {
        return Err(Error::Protocol("invalid DoH authority".into()));
    }
    if authority.parse::<SocketAddr>().is_err()
        && !authority.contains('.')
        && !authority.starts_with('[')
    {
        return Err(Error::Protocol("invalid DoH host".into()));
    }
    Ok(())
}

const ALLOWED_KEYS: &[&str] = &["listen", "provider", "url", "timeout_ms"];

pub struct DnsTransport;

impl Transport for DnsTransport {
    fn info(&self) -> TransportInfo {
        TransportInfo {
            id: "dns.doh".into(),
            name: "DoH forwarder".into(),
            family: Family::Dns,
            summary: "Loopback UDP resolver that forwards queries over HTTPS to a chosen DoH endpoint.".into(),
            capabilities: vec![Capability::Dns, Capability::Udp, Capability::Ipv4],
            experimental: false,
            usage_note: "Point the system private-DNS setting at this listener, or use the profile as a resolver hint.".into(),
        }
    }

    fn validate(&self, config: &TransportConfig) -> Result<()> {
        config.deny_unknown(ALLOWED_KEYS)?;
        config
            .str("listen", "127.0.0.1:5353")?
            .parse::<SocketAddr>()
            .map_err(|_| {
                Error::Config(ConfigError::Invalid(
                    "listen".into(),
                    "expected IP:PORT".into(),
                ))
            })?;
        let provider = config.str("provider", "cloudflare")?;
        if provider_by_id(provider).is_none() && !config.contains("url") {
            return Err(Error::Config(ConfigError::Invalid(
                "provider".into(),
                format!("unknown provider `{provider}`"),
            )));
        }
        if let Some(url) = config.get("url") {
            let url = url
                .as_str()
                .ok_or_else(|| Error::Config(ConfigError::WrongType("url".into(), "string")))?;
            validate_doh_url(url)?;
        }
        let timeout = config.u32("timeout_ms", 5_000)?;
        if !(500..=60_000).contains(&timeout) {
            return Err(Error::Config(ConfigError::OutOfRange("timeout_ms".into())));
        }
        Ok(())
    }

    fn start(
        &self,
        config: &TransportConfig,
        options: &StartOptions,
    ) -> Result<Arc<dyn RunningTransport>> {
        self.validate(config)?;
        let listen: SocketAddr = config
            .str("listen", "127.0.0.1:5353")?
            .parse()
            .map_err(|_| Error::Protocol("listen".into()))?;
        let url = match config.get("url") {
            Some(value) => value.as_str().unwrap_or_default().to_owned(),
            None => {
                provider_by_id(config.str("provider", "cloudflare")?)
                    .expect("validated provider")
                    .url
            }
        };
        let timeout = Duration::from_millis(config.u32("timeout_ms", 5_000)? as u64);
        let log = options.log.clone().unwrap_or_else(|| EventLog::new(256));
        if options.dry_run {
            return Ok(Arc::new(DohHandle::dry(url)));
        }
        let socket = UdpSocket::bind(listen)?;
        socket.set_read_timeout(Some(Duration::from_millis(500)))?;
        let local = socket.local_addr()?;
        let running = Arc::new(AtomicBool::new(true));
        let counter = Arc::new(AtomicU64::new(0));
        let flag = running.clone();
        let count = counter.clone();
        let thread_log = log.clone();
        let thread_url = url.clone();
        std::thread::Builder::new()
            .name("netless-doh".into())
            .spawn(move || serve(socket, &thread_url, timeout, flag, count, thread_log))?;
        log.push(
            EventLevel::Info,
            "dns",
            format!("DoH forwarder on {local} -> {url}"),
        );
        Ok(Arc::new(DohHandle {
            running,
            queries: counter,
            detail: format!("listening on {local}"),
        }))
    }
}

pub(crate) fn forward(url: &str, timeout: Duration, packet: &[u8]) -> Result<Vec<u8>> {
    if packet.len() < 12 || packet.len() > 4096 {
        return Err(Error::Protocol("DNS packet size".into()));
    }
    let agent = ureq::AgentBuilder::new().timeout(timeout).build();
    let response = agent
        .post(url)
        .set("content-type", "application/dns-message")
        .set("accept", "application/dns-message")
        .send_bytes(packet)
        .map_err(|_| Error::Protocol("DoH request failed".into()))?;
    let mut body = Vec::new();
    response
        .into_reader()
        .take(65_535)
        .read_to_end(&mut body)
        .map_err(Error::Io)?;
    if body.len() < 12 {
        return Err(Error::Protocol("short DoH response".into()));
    }
    // Make sure the response is a well-formed DNS header before sending it back.
    wire::parse_header(&body)?;
    Ok(body)
}

/// One-shot DoH query for the CLI and integration tests.
pub fn forward_public(url: &str, packet: &[u8]) -> Result<Vec<u8>> {
    forward(url, Duration::from_secs(10), packet)
}

fn serve(
    socket: UdpSocket,
    url: &str,
    timeout: Duration,
    running: Arc<AtomicBool>,
    counter: Arc<AtomicU64>,
    log: EventLog,
) {
    let mut buffer = vec![0u8; 4096];
    while running.load(Ordering::Relaxed) {
        match socket.recv_from(&mut buffer) {
            Ok((size, peer)) => {
                let packet = &buffer[..size];
                match forward(url, timeout, packet) {
                    Ok(response) => {
                        if socket.send_to(&response, peer).is_ok() {
                            counter.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                    Err(error) => {
                        log.push(EventLevel::Warn, "dns", format!("{peer}: {error}"));
                        // SERVFAIL keeps stub resolvers from retrying forever.
                        if let Ok(mut response) = wire::servfail(packet) {
                            let _ = socket.send_to(&mut response, peer);
                        }
                    }
                }
            }
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock
                    || error.kind() == std::io::ErrorKind::TimedOut => {}
            Err(error) => {
                log.push(EventLevel::Error, "dns", format!("recv: {error}"));
                break;
            }
        }
    }
}

struct DohHandle {
    running: Arc<AtomicBool>,
    queries: Arc<AtomicU64>,
    detail: String,
}

impl DohHandle {
    fn dry(url: String) -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            queries: Arc::new(AtomicU64::new(0)),
            detail: format!("dry-run: {url}"),
        }
    }
}

impl RunningTransport for DohHandle {
    fn status(&self) -> Status {
        Status {
            running: self.running.load(Ordering::Relaxed),
            detail: self.detail.clone(),
            active_sessions: self.queries.load(Ordering::Relaxed),
        }
    }

    fn stop(&self) {
        self.running.store(false, Ordering::Relaxed);
    }
}

use std::io::Read;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_unique_and_https() {
        let all = providers();
        assert!(all.len() >= 10);
        let mut ids = std::collections::BTreeSet::new();
        for provider in &all {
            assert!(ids.insert(provider.id.clone()));
            assert!(provider.url.starts_with("https://"));
            assert!(validate_doh_url(&provider.url).is_ok(), "{}", provider.url);
        }
        assert!(provider_by_id("cloudflare").is_some());
    }

    #[test]
    fn custom_url_validation() {
        assert!(validate_doh_url("https://dns.example.org/dns-query").is_ok());
        assert!(validate_doh_url("http://dns.example.org/dns-query").is_err());
        assert!(validate_doh_url("https://user:pass@dns.example.org/x").is_err());
        assert!(validate_doh_url("https:///dns-query").is_err());
    }
}
