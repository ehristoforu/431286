//! PUSH-side control plane.
//!
//! This crate is a pure library: it owns the server profile, users, method
//! configuration and the commands that a remote installer runs over SSH. It does
//! not open sockets. The Android app and the CLI both use it, which keeps the
//! admin UI and the generated server config in sync.
//!
//! All remote commands are built from validated tokens; a host or user that
//! contains shell metacharacters is rejected instead of escaped.

use netless_core::error::{Error, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

pub const INSTALL_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const SUPPORTED_OS: &str = "Ubuntu 22.04 LTS";

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SshAuth {
    Password(String),
    PrivateKey(String),
}

impl fmt::Debug for SshAuth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Password(_) => f.write_str("Password(<redacted>)"),
            Self::PrivateKey(_) => f.write_str("PrivateKey(<redacted>)"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerProfile {
    pub id: String,
    pub host: String,
    pub ssh_port: u16,
    pub ssh_user: String,
    pub auth: SshAuth,
    pub version: String,
    pub installed_at: u64,
}

impl ServerProfile {
    pub fn new(host: &str, ssh_user: &str, auth: SshAuth) -> Result<Self> {
        let profile = Self {
            id: String::new(),
            host: host.to_owned(),
            ssh_port: 22,
            ssh_user: ssh_user.to_owned(),
            auth,
            version: INSTALL_VERSION.into(),
            installed_at: now(),
        };
        profile.validate()?;
        Ok(Self {
            id: format!("srv-{:x}", hash(&format!("{host}:{ssh_user}")) as u32),
            ..profile
        })
    }

    pub fn validate(&self) -> Result<()> {
        if !valid_host(&self.host) {
            return Err(Error::Protocol("invalid SSH host".into()));
        }
        if !valid_user(&self.ssh_user) {
            return Err(Error::Protocol("invalid SSH user".into()));
        }
        if self.ssh_port == 0 {
            return Err(Error::Protocol("invalid SSH port".into()));
        }
        match &self.auth {
            SshAuth::Password(value) if value.is_empty() => {
                Err(Error::Protocol("empty SSH password".into()))
            }
            SshAuth::PrivateKey(value) if !value.contains("PRIVATE KEY") => Err(Error::Protocol(
                "SSH key does not look like a private key".into(),
            )),
            _ => Ok(()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct User {
    pub name: String,
    pub secret: String,
    pub enabled: bool,
    pub created_at: u64,
    pub quota_bytes: u64,
    pub used_bytes: u64,
}

impl User {
    pub fn remaining(&self) -> u64 {
        self.quota_bytes.saturating_sub(self.used_bytes)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodState {
    pub id: String,
    pub enabled: bool,
    pub port: u16,
    pub config: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerState {
    pub profile: ServerProfile,
    pub users: Vec<User>,
    pub methods: Vec<MethodState>,
    pub revision: u64,
}

impl ServerState {
    pub fn new(profile: ServerProfile) -> Self {
        let methods = ["turn-dtls", "csqtt", "openflux", "wdtt"]
            .iter()
            .map(|id| MethodState {
                id: (*id).to_string(),
                enabled: false,
                port: match *id {
                    "turn-dtls" | "wdtt" => 56040,
                    _ => 443,
                },
                config: BTreeMap::new(),
            })
            .collect();
        Self {
            profile,
            users: Vec::new(),
            methods,
            revision: 1,
        }
    }

    pub fn add_user(&mut self, name: &str, quota_bytes: u64) -> Result<&User> {
        if !valid_user(name) {
            return Err(Error::Protocol("invalid user name".into()));
        }
        if self.users.iter().any(|user| user.name == name) {
            return Err(Error::Protocol("user already exists".into()));
        }
        let user = User {
            name: name.to_owned(),
            secret: generate_secret(),
            enabled: true,
            created_at: now(),
            quota_bytes,
            used_bytes: 0,
        };
        self.users.push(user);
        self.bump();
        Ok(self.users.last().expect("just pushed"))
    }

    pub fn remove_user(&mut self, name: &str) -> Result<()> {
        let before = self.users.len();
        self.users.retain(|user| user.name != name);
        if self.users.len() == before {
            return Err(Error::Protocol("unknown user".into()));
        }
        self.bump();
        Ok(())
    }

    /// Replace a user's secret and return the new value. The old value is not
    /// recoverable, which is the point.
    pub fn rotate_secret(&mut self, name: &str) -> Result<String> {
        let secret = {
            let user = self
                .users
                .iter_mut()
                .find(|user| user.name == name)
                .ok_or_else(|| Error::Protocol("unknown user".into()))?;
            user.secret = generate_secret();
            user.secret.clone()
        };
        self.bump();
        Ok(secret)
    }

    pub fn set_method(&mut self, id: &str, enabled: bool, port: u16) -> Result<()> {
        if port == 0 {
            return Err(Error::Protocol("invalid method port".into()));
        }
        let method = self
            .methods
            .iter_mut()
            .find(|method| method.id == id)
            .ok_or_else(|| Error::Protocol("unknown method".into()))?;
        method.enabled = enabled;
        method.port = port;
        self.bump();
        Ok(())
    }

    fn bump(&mut self) {
        self.revision += 1;
    }

    /// Render the user database consumed by the server daemon. One
    /// `name:secret` line per enabled user; disabled users are omitted.
    pub fn render_users(&self) -> String {
        let mut out =
            String::from("# netless users v1\n# generated by netless; do not edit by hand\n");
        for user in self.users.iter().filter(|user| user.enabled) {
            out.push_str(&format!("{}:{}\n", user.name, user.secret));
        }
        out
    }

    /// Render the daemon configuration. Secrets stay out of the method section.
    pub fn render_daemon_config(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("version = \"{}\"\n", INSTALL_VERSION));
        out.push_str(&format!("revision = {}\n", self.revision));
        out.push_str("[methods]\n");
        for method in &self.methods {
            out.push_str(&format!(
                "{} = {{ enabled = {}, port = {} }}\n",
                method.id, method.enabled, method.port
            ));
        }
        out
    }
}

/// A remote lifecycle action. Every variant maps to one fixed command; no
/// user-supplied shell fragment is ever interpolated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Install,
    Restart,
    Update,
    Remove,
    Status,
    Logs,
}

impl Action {
    pub fn remote_command(self) -> &'static str {
        match self {
            Self::Install => "sudo netless install --yes",
            Self::Restart => "sudo systemctl restart netless",
            Self::Update => "sudo netless update --yes",
            Self::Remove => "sudo netless uninstall --yes",
            Self::Status => "systemctl status netless --no-pager",
            Self::Logs => "journalctl -u netless -n 80 --no-pager",
        }
    }

    /// Destructive actions must be confirmed in the UI before this is called.
    pub fn is_destructive(self) -> bool {
        matches!(self, Self::Remove)
    }
}

/// Build an SSH invocation as an argument vector. SSH itself must be executed by
/// the platform; the app never builds a shell string.
pub fn ssh_argv(profile: &ServerProfile, action: Action) -> Result<Vec<String>> {
    profile.validate()?;
    Ok(vec![
        "ssh".into(),
        "-p".into(),
        profile.ssh_port.to_string(),
        "-o".into(),
        "StrictHostKeyChecking=accept-new".into(),
        "-o".into(),
        "ConnectTimeout=15".into(),
        format!("{}@{}", profile.ssh_user, profile.host),
        action.remote_command().into(),
    ])
}

/// systemd unit and installer script for Ubuntu 22.04. Kept as a constant so the
/// exact bytes can be hashed and reviewed in tests.
pub const INSTALL_SCRIPT: &str = r#"#!/usr/bin/env bash
# netless PUSH installer - Ubuntu 22.04 LTS
# Installs a self-hosted relay for the Netless research toolkit.
set -euo pipefail
if [[ $EUID -ne 0 ]]; then echo "run as root" >&2; exit 1; fi
if ! grep -q '22.04' /etc/os-release; then echo "Ubuntu 22.04 expected" >&2; exit 1; fi

install -d -m 0750 /etc/netless /var/lib/netless
if [[ ! -f /etc/netless/users.conf ]]; then
  install -m 0600 /dev/null /etc/netless/users.conf
fi
cat >/etc/systemd/system/netless.service <<'UNIT'
[Unit]
Description=Netless research relay
After=network-online.target
Wants=network-online.target
[Service]
Type=simple
User=netless
Group=netless
ExecStart=/usr/local/bin/netless-server --config /etc/netless/server.toml --users /etc/netless/users.conf
Restart=on-failure
RestartSec=3
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=/var/lib/netless
[Install]
WantedBy=multi-user.target
UNIT
id -u netless >/dev/null 2>&1 || useradd --system --no-create-home --shell /usr/sbin/nologin netless
systemctl daemon-reload
systemctl enable --now netless.service
echo "netless relay installed"
"#;

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn hash(value: &str) -> u64 {
    let digest = Sha256::digest(value.as_bytes());
    u64::from_be_bytes(digest[..8].try_into().expect("fixed slice"))
}

fn generate_secret() -> String {
    use rand::RngCore;
    let mut bytes = [0u8; 24];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

/// Hostnames and IPv4 literals only; IPv6 must be bracketed by the SSH layer.
fn valid_host(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 253
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']'))
        && !host.starts_with('-')
}

fn valid_user(user: &str) -> bool {
    !user.is_empty()
        && user.len() <= 32
        && user
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && user
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> ServerState {
        let profile = ServerProfile::new(
            "vps.example.org",
            "root",
            SshAuth::Password("hunter2".into()),
        )
        .unwrap();
        ServerState::new(profile)
    }

    #[test]
    fn users_are_added_and_rendered_without_disabled_accounts() {
        let mut state = state();
        state.add_user("alice", 10_000).unwrap();
        state.add_user("bob", 20_000).unwrap();
        state.users[1].enabled = false;
        let rendered = state.render_users();
        assert!(rendered.contains("alice:"));
        assert!(!rendered.contains("bob:"));
        assert_eq!(state.revision, 3);
    }

    #[test]
    fn duplicate_and_invalid_users_are_rejected() {
        let mut state = state();
        state.add_user("alice", 1).unwrap();
        assert!(state.add_user("alice", 1).is_err());
        assert!(state.add_user("bad;rm", 1).is_err());
        assert!(state.remove_user("missing").is_err());
    }

    #[test]
    fn rotating_a_secret_invalidates_the_old_one() {
        let mut state = state();
        let old = state.add_user("alice", 1).unwrap().secret.clone();
        let new = state.rotate_secret("alice").unwrap();
        assert_ne!(old, new);
        assert!(state.render_users().contains(&new));
        assert!(!state.render_users().contains(&old));
    }

    #[test]
    fn ssh_argv_rejects_injection() {
        let mut profile = state().profile;
        profile.host = "example.org; rm -rf /".into();
        assert!(ssh_argv(&profile, Action::Restart).is_err());
        let profile = ServerProfile::new(
            "vps.example.org",
            "root",
            SshAuth::Password("hunter2".into()),
        )
        .unwrap();
        let argv = ssh_argv(&profile, Action::Status).unwrap();
        assert_eq!(argv[0], "ssh");
        assert_eq!(argv.last().unwrap(), "systemctl status netless --no-pager");
    }

    #[test]
    fn install_script_is_systemd_and_ubuntu_pinned() {
        assert!(INSTALL_SCRIPT.contains("Ubuntu 22.04"));
        assert!(INSTALL_SCRIPT.contains("systemd/system/netless.service"));
        assert!(INSTALL_SCRIPT.contains("NoNewPrivileges=true"));
    }

    #[test]
    fn install_script_matches_reviewable_copy() {
        let copy = include_str!("../../../scripts/install-server.sh");
        assert_eq!(INSTALL_SCRIPT, copy);
    }

    #[test]
    fn daemon_config_never_contains_user_secrets() {
        let mut state = state();
        state.add_user("alice", 1).unwrap();
        let secret = state.users[0].secret.clone();
        assert!(!state.render_daemon_config().contains(&secret));
    }
}
