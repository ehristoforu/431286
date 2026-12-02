use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use netless_core::transport::Registry;
use netless_core::ENGINE_VERSION;
use netless_dns::DnsTransport;
use netless_dpi::DpiTransport;
use netless_lte::{profiles, LteTransport};
use netless_tg::TgTransport;
use serde_json::json;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Parser)]
#[command(
    name = "netless",
    version,
    about = "Netless research toolkit: inspect transports, validate profiles, run diagnostics"
)]
struct Cli {
    #[arg(long, global = true, help = "machine-readable output")]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List compiled-in transports.
    Transports,
    /// Check the engine and local platform.
    Doctor,
    /// DPI stream-shaping tools.
    Dpi {
        #[command(subcommand)]
        command: DpiCommand,
    },
    /// Telegram MTProto tools.
    Tg {
        #[command(subcommand)]
        command: TgCommand,
    },
    /// DNS-over-HTTPS tools.
    Dns {
        #[command(subcommand)]
        command: DnsCommand,
    },
    /// Clash profile tools.
    Clash {
        #[command(subcommand)]
        command: ClashCommand,
    },
    /// LTE transport profiles.
    Lte {
        #[command(subcommand)]
        command: LteCommand,
    },
    /// PUSH server state helpers.
    Server {
        #[command(subcommand)]
        command: ServerCommand,
    },
}

#[derive(Subcommand)]
enum DpiCommand {
    /// List built-in profiles.
    List,
    /// Show how a payload would be split.
    Plan { preset: String, file: PathBuf },
}

#[derive(Subcommand)]
enum TgCommand {
    /// Generate a proxy secret.
    Secret,
    /// Build the upstream ladder for a DC.
    Plan { dc: u32 },
}

#[derive(Subcommand)]
enum DnsCommand {
    /// List DoH providers.
    Providers,
    /// Resolve a name through a provider.
    Resolve {
        name: String,
        #[arg(long, default_value = "cloudflare")]
        provider: String,
        #[arg(long, default_value = "A")]
        r#type: String,
    },
}

#[derive(Subcommand)]
enum ClashCommand {
    /// Parse and validate a YAML profile.
    Validate { file: PathBuf },
}

#[derive(Subcommand)]
enum LteCommand {
    /// List LTE profiles.
    List,
}

#[derive(Subcommand)]
enum ServerCommand {
    /// Create a server state document on stdout.
    Init {
        #[arg(long)]
        host: String,
        #[arg(long, default_value = "root")]
        user: String,
        #[arg(long, env = "NETLESS_SSH_PASSWORD")]
        password: String,
    },
    /// Print the SSH argument vector for a lifecycle action.
    Ssh {
        host: String,
        #[arg(long, default_value = "root")]
        user: String,
        #[arg(long, env = "NETLESS_SSH_PASSWORD")]
        password: String,
        #[arg(value_enum)]
        action: ActionArg,
    },
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum ActionArg {
    Install,
    Restart,
    Update,
    Remove,
    Status,
    Logs,
}

fn builtin_registry() -> Result<Registry> {
    let mut registry = Registry::new();
    registry.register(Arc::new(DpiTransport::new()))?;
    registry.register(Arc::new(TgTransport))?;
    registry.register(Arc::new(DnsTransport))?;
    registry.register(Arc::new(netless_clash::ClashTransport))?;
    for profile in profiles() {
        registry.register(Arc::new(LteTransport::new(profile)))?;
    }
    Ok(registry)
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Transports => {
            let registry = builtin_registry()?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&registry.list())?);
            } else {
                println!("Netless {ENGINE_VERSION} - {} transports", registry.len());
                for info in registry.list() {
                    println!(
                        "  {:<18} {:<10} {}",
                        info.id,
                        info.family.as_str(),
                        info.name
                    );
                }
            }
        }
        Command::Doctor => {
            let registry = builtin_registry()?;
            let report = json!({
                "engine": ENGINE_VERSION,
                "abi": netless_core::ENGINE_ABI,
                "transports": registry.len(),
                "families": {
                    "dpi": true, "telegram": true, "dns": true, "wifi": true, "lte": true, "remote": true
                },
                "notice": netless_core::RESEARCH_NOTICE,
            });
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!("engine {ENGINE_VERSION} (ABI {})", netless_core::ENGINE_ABI);
                println!("transports: {}", registry.len());
                println!("{}", netless_core::RESEARCH_NOTICE);
            }
        }
        Command::Dpi { command } => match command {
            DpiCommand::List => {
                let presets = netless_dpi::presets();
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&presets)?);
                } else {
                    for preset in presets {
                        println!("{:<8} {} - {}", preset.id, preset.name, preset.description);
                    }
                }
            }
            DpiCommand::Plan { preset, file } => {
                let preset = netless_dpi::preset_by_id(&preset)
                    .with_context(|| format!("unknown preset"))?;
                let payload = std::fs::read(&file).context("read payload")?;
                let plan = netless_dpi::plan_segments(&payload, &preset);
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&plan)?);
                } else {
                    println!(
                        "{}: {} segment(s), fake: {}, note: {}",
                        plan.preset_id,
                        plan.segments.len(),
                        plan.fake.is_some(),
                        plan.note
                    );
                    for (index, segment) in plan.segments.iter().enumerate() {
                        println!("  #{} {} bytes", index + 1, segment.data.len());
                    }
                }
            }
        },
        Command::Tg { command } => match command {
            TgCommand::Secret => {
                use rand::RngCore;
                let mut bytes = [0u8; 16];
                rand::thread_rng().fill_bytes(&mut bytes);
                println!("{}", hex::encode(bytes));
            }
            TgCommand::Plan { dc } => {
                let plan = netless_tg::upstream::plan(dc, false, false, false, false);
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&plan)?);
                } else {
                    println!(
                        "DC{dc}: {}",
                        plan.tiers
                            .iter()
                            .map(|t| t.as_str())
                            .collect::<Vec<_>>()
                            .join(" -> ")
                    );
                }
            }
        },
        Command::Dns { command } => match command {
            DnsCommand::Providers => {
                if cli.json {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&netless_dns::providers())?
                    );
                } else {
                    for provider in netless_dns::providers() {
                        println!("{:<12} {:<28} {}", provider.id, provider.name, provider.url);
                    }
                }
            }
            DnsCommand::Resolve {
                name,
                provider,
                r#type,
            } => {
                let provider = netless_dns::provider_by_id(&provider)
                    .with_context(|| format!("unknown provider `{provider}`"))?;
                let qtype = match r#type.to_ascii_uppercase().as_str() {
                    "A" => netless_dns::wire::TYPE_A,
                    "AAAA" => netless_dns::wire::TYPE_AAAA,
                    "TXT" => netless_dns::wire::TYPE_TXT,
                    "HTTPS" => netless_dns::wire::TYPE_HTTPS,
                    other => anyhow::bail!("unsupported type {other}"),
                };
                let query = netless_dns::wire::build_query(0, &name, qtype)?;
                let reply =
                    netless_dns::forward_public(&provider.url, &query).context("DoH query")?;
                let header = netless_dns::wire::parse_header(&reply)?;
                if cli.json {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&json!({
                            "provider": provider.id,
                            "rcode": header.rcode,
                            "answers": header.ancount,
                            "bytes": reply.len()
                        }))?
                    );
                } else {
                    println!(
                        "{} via {}: rcode={} answers={} ({} bytes)",
                        name,
                        provider.id,
                        header.rcode,
                        header.ancount,
                        reply.len()
                    );
                }
            }
        },
        Command::Clash { command } => match command {
            ClashCommand::Validate { file } => {
                let text = std::fs::read_to_string(&file).context("read profile")?;
                let config = netless_clash::load(&text)?;
                let summary = netless_clash::summary(&config);
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&summary)?);
                } else {
                    println!(
                        "ok: {} proxies, {} groups, {} rules ({})",
                        summary.proxies,
                        summary.groups,
                        summary.rules,
                        summary.kinds.join(", ")
                    );
                }
            }
        },
        Command::Lte { command } => match command {
            LteCommand::List => {
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&profiles())?);
                } else {
                    for profile in profiles() {
                        println!(
                            "{:<10} {:<26} {}",
                            profile.id, profile.name, profile.summary
                        );
                    }
                }
            }
        },
        Command::Server { command } => match command {
            ServerCommand::Init {
                host,
                user,
                password,
            } => {
                let profile = netless_server::ServerProfile::new(
                    &host,
                    &user,
                    netless_server::SshAuth::Password(password),
                )?;
                let mut state = netless_server::ServerState::new(profile);
                state.add_user("owner", 0)?;
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&state)?);
                } else {
                    println!("server id: {}", state.profile.id);
                    println!(
                        "install script bytes: {}",
                        netless_server::INSTALL_SCRIPT.len()
                    );
                    println!("owner secret: {}", state.users[0].secret);
                }
            }
            ServerCommand::Ssh {
                host,
                user,
                password,
                action,
            } => {
                let profile = netless_server::ServerProfile::new(
                    &host,
                    &user,
                    netless_server::SshAuth::Password(password),
                )?;
                let action = match action {
                    ActionArg::Install => netless_server::Action::Install,
                    ActionArg::Restart => netless_server::Action::Restart,
                    ActionArg::Update => netless_server::Action::Update,
                    ActionArg::Remove => netless_server::Action::Remove,
                    ActionArg::Status => netless_server::Action::Status,
                    ActionArg::Logs => netless_server::Action::Logs,
                };
                let argv = netless_server::ssh_argv(&profile, action)?;
                println!("{}", argv.join(" "));
            }
        },
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_registry_contains_every_family() {
        let registry = builtin_registry().expect("registry");
        let ids = registry.ids();
        assert!(ids.iter().any(|id| id == "dpi.local"));
        assert!(ids.iter().any(|id| id == "tg.local"));
        assert!(ids.iter().any(|id| id == "dns.doh"));
        assert!(ids.iter().any(|id| id == "wifi.clash"));
        assert!(ids.iter().any(|id| id == "lte.turn-dtls"));
        assert!(ids.len() >= 11);
    }

    #[test]
    fn dns_type_names_map_to_wire_constants() {
        assert_eq!(netless_dns::wire::TYPE_A, 1);
        assert_eq!(netless_dns::wire::TYPE_AAAA, 28);
        assert_ne!(netless_dns::wire::TYPE_TXT, netless_dns::wire::TYPE_HTTPS);
    }

    #[test]
    fn server_init_creates_owner_and_redacted_debug() {
        let profile = netless_server::ServerProfile::new(
            "vps.example.org",
            "root",
            netless_server::SshAuth::Password("hunter2".into()),
        )
        .expect("profile");
        let mut state = netless_server::ServerState::new(profile);
        state.add_user("owner", 0).expect("owner");
        assert_eq!(state.users.len(), 1);
        let debug = format!("{:?}", state.profile.auth);
        assert!(!debug.contains("hunter2"));
    }
}
