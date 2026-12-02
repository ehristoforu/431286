//! Clash-compatible profile model.
//!
//! Scope is deliberate: parse, validate and normalise a Clash YAML profile so
//! the app can show proxies, groups and rules, and so a platform adapter can
//! execute it. The parser accepts the common proxy kinds and refuses profiles
//! with dangling group references. It does not implement the proxy protocols
//! themselves; those belong to the platform adapter.

use netless_core::config::TransportConfig;
use netless_core::error::{Error, Result};
use netless_core::transport::{
    Capability, Family, RunningTransport, StartOptions, Transport, TransportInfo,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

pub const SUPPORTED_PROXY_KINDS: &[&str] = &[
    "ss",
    "vmess",
    "vless",
    "trojan",
    "hysteria2",
    "tuic",
    "wireguard",
    "socks5",
    "http",
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Proxy {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub server: String,
    pub port: u16,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_yaml::Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProxyGroup {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub proxies: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DnsConfig {
    pub nameserver: Vec<String>,
    pub fallback: Vec<String>,
    pub enhanced_mode: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClashConfig {
    pub mode: Option<String>,
    pub proxies: Vec<Proxy>,
    pub proxy_groups: Vec<ProxyGroup>,
    pub rules: Vec<String>,
    pub dns: Option<DnsConfig>,
}

#[derive(Deserialize)]
struct RawConfig {
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    proxies: Vec<Proxy>,
    #[serde(default, rename = "proxy-groups")]
    proxy_groups: Vec<ProxyGroup>,
    #[serde(default)]
    rules: Vec<String>,
    #[serde(default)]
    dns: Option<RawDns>,
}

#[derive(Deserialize)]
struct RawDns {
    #[serde(default)]
    nameserver: Vec<String>,
    #[serde(default)]
    fallback: Vec<String>,
    #[serde(default, rename = "enhanced-mode")]
    enhanced_mode: Option<String>,
}

/// Parse and validate a Clash YAML profile.
pub fn load(text: &str) -> Result<ClashConfig> {
    if text.len() > 2 * 1024 * 1024 {
        return Err(Error::Protocol("profile is larger than 2 MiB".into()));
    }
    let raw: RawConfig =
        serde_yaml::from_str(text).map_err(|error| Error::Protocol(format!("YAML: {error}")))?;
    let config = ClashConfig {
        mode: raw.mode,
        proxies: raw.proxies,
        proxy_groups: raw.proxy_groups,
        rules: raw.rules,
        dns: raw.dns.map(|dns| DnsConfig {
            nameserver: dns.nameserver,
            fallback: dns.fallback,
            enhanced_mode: dns.enhanced_mode,
        }),
    };
    validate(&config)?;
    Ok(config)
}

fn validate(config: &ClashConfig) -> Result<()> {
    if config.proxies.is_empty() && config.proxy_groups.is_empty() {
        return Err(Error::Protocol("profile has no proxies or groups".into()));
    }
    let mut names = std::collections::BTreeSet::new();
    for proxy in &config.proxies {
        if proxy.name.trim().is_empty() {
            return Err(Error::Protocol("proxy without name".into()));
        }
        if !names.insert(proxy.name.clone()) {
            return Err(Error::Protocol(format!("duplicate proxy `{}`", proxy.name)));
        }
        if !SUPPORTED_PROXY_KINDS.contains(&proxy.kind.as_str()) {
            return Err(Error::Protocol(format!(
                "unsupported proxy kind `{}` for `{}`",
                proxy.kind, proxy.name
            )));
        }
        if proxy.server.trim().is_empty() {
            return Err(Error::Protocol(format!(
                "proxy `{}` has no server",
                proxy.name
            )));
        }
        if proxy.port == 0 {
            return Err(Error::Protocol(format!(
                "proxy `{}` has port 0",
                proxy.name
            )));
        }
        match proxy.kind.as_str() {
            "wireguard" => {
                if !proxy.extra.contains_key("private-key") {
                    return Err(Error::Protocol(format!(
                        "wireguard proxy `{}` needs private-key",
                        proxy.name
                    )));
                }
            }
            "hysteria2" => {
                if !proxy.extra.contains_key("password") && !proxy.extra.contains_key("auth") {
                    return Err(Error::Protocol(format!(
                        "hysteria2 proxy `{}` needs password",
                        proxy.name
                    )));
                }
            }
            "vless" => {
                if !proxy.extra.contains_key("uuid") {
                    return Err(Error::Protocol(format!(
                        "vless proxy `{}` needs uuid",
                        proxy.name
                    )));
                }
            }
            _ => {}
        }
    }

    let mut group_names = std::collections::BTreeSet::new();
    for group in &config.proxy_groups {
        if group.name.trim().is_empty() {
            return Err(Error::Protocol("group without name".into()));
        }
        if !group_names.insert(group.name.clone()) {
            return Err(Error::Protocol(format!("duplicate group `{}`", group.name)));
        }
        if !matches!(
            group.kind.as_str(),
            "select" | "url-test" | "fallback" | "load-balance" | "relay"
        ) {
            return Err(Error::Protocol(format!(
                "unsupported group type `{}`",
                group.kind
            )));
        }
        if group.proxies.is_empty() {
            return Err(Error::Protocol(format!("group `{}` is empty", group.name)));
        }
        for member in &group.proxies {
            if matches!(member.as_str(), "DIRECT" | "REJECT" | "PASS" | "COMPATIBLE") {
                continue;
            }
            if !names.contains(member) && !group_names.contains(member) {
                return Err(Error::Protocol(format!(
                    "group `{}` references unknown proxy `{member}`",
                    group.name
                )));
            }
        }
    }

    if config.rules.is_empty() {
        return Err(Error::Protocol("profile has no rules".into()));
    }
    for rule in &config.rules {
        let kind = rule.split(',').next().unwrap_or_default().trim();
        if kind.is_empty() || rule.trim().is_empty() {
            return Err(Error::Protocol("empty rule".into()));
        }
        if !matches!(
            kind,
            "DOMAIN"
                | "DOMAIN-SUFFIX"
                | "DOMAIN-KEYWORD"
                | "GEOIP"
                | "IP-CIDR"
                | "IP-CIDR6"
                | "MATCH"
                | "RULE-SET"
                | "PROCESS-NAME"
                | "DSCP"
                | "SRC-IP-CIDR"
                | "IP-ASN"
        ) {
            return Err(Error::Protocol(format!("unsupported rule type `{kind}`")));
        }
    }
    Ok(())
}

/// Summary shown in the Wi-Fi tab.
#[derive(Clone, Debug, Serialize)]
pub struct ProfileSummary {
    pub proxies: usize,
    pub groups: usize,
    pub rules: usize,
    pub kinds: Vec<String>,
}

pub fn summary(config: &ClashConfig) -> ProfileSummary {
    let mut kinds: Vec<String> = config
        .proxies
        .iter()
        .map(|p| p.kind.clone())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    kinds.sort();
    ProfileSummary {
        proxies: config.proxies.len(),
        groups: config.proxy_groups.len(),
        rules: config.rules.len(),
        kinds,
    }
}

pub struct ClashTransport;

impl Transport for ClashTransport {
    fn info(&self) -> TransportInfo {
        TransportInfo {
            id: "wifi.clash".into(),
            name: "Clash profile".into(),
            family: Family::Wifi,
            summary: "Validates a Clash-compatible YAML profile (proxies, groups, rules).".into(),
            capabilities: vec![Capability::Tcp, Capability::Udp, Capability::Socks5],
            experimental: true,
            usage_note: "Profile validation only on this platform; the tunnel adapter is a separate component.".into(),
        }
    }

    fn validate(&self, config: &TransportConfig) -> Result<()> {
        config.deny_unknown(&["yaml", "yaml_path"])?;
        let text = config.required_str("yaml")?;
        load(text)?;
        Ok(())
    }

    fn start(
        &self,
        _config: &TransportConfig,
        _options: &StartOptions,
    ) -> Result<Arc<dyn RunningTransport>> {
        Err(Error::Unsupported(
            "Clash profile execution is provided by the platform adapter; validation is available in this build".into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
mode: rule
proxies:
  - name: "ss-1"
    type: ss
    server: 192.0.2.10
    port: 8388
    cipher: aes-256-gcm
    password: secret
  - name: "wg-1"
    type: wireguard
    server: 192.0.2.20
    port: 51820
    private-key: aGVsbG8=
    peers:
      - server: 192.0.2.20
        port: 51820
        public-key: cGVlcg==
proxy-groups:
  - name: "auto"
    type: url-test
    proxies: ["ss-1", "wg-1"]
  - name: "select"
    type: select
    proxies: ["auto", "DIRECT"]
rules:
  - DOMAIN-SUFFIX,example.org,auto
  - GEOIP,RU,DIRECT
  - MATCH,select
dns:
  nameserver:
    - https://cloudflare-dns.com/dns-query
  fallback:
    - 9.9.9.9
  enhanced-mode: fake-ip
"#;

    #[test]
    fn parses_full_profile() {
        let config = load(SAMPLE).unwrap();
        let summary = summary(&config);
        assert_eq!(summary.proxies, 2);
        assert_eq!(summary.groups, 2);
        assert_eq!(summary.rules, 3);
        assert_eq!(config.dns.unwrap().nameserver.len(), 1);
    }

    #[test]
    fn rejects_dangling_group_reference() {
        let broken = SAMPLE.replace("\"ss-1\", \"wg-1\"", "\"ss-1\", \"missing\"");
        assert!(load(&broken).is_err());
    }

    #[test]
    fn rejects_bad_kind_and_port() {
        let bad_kind = SAMPLE.replace("type: ss", "type: shadow");
        assert!(load(&bad_kind).is_err());
        let bad_port = SAMPLE.replace("port: 8388", "port: 0");
        assert!(load(&bad_port).is_err());
    }

    #[test]
    fn rejects_missing_wireguard_key() {
        let missing = SAMPLE.replace("    private-key: aGVsbG8=\n", "");
        assert!(load(&missing).is_err());
    }

    #[test]
    fn rejects_empty_rules() {
        let empty = "proxies:\n  - name: x\n    type: ss\n    server: h\n    port: 1\nrules: []\n";
        assert!(load(empty).is_err());
    }
}
