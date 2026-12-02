use crate::crypto::{
    build_client_ciphers, build_raw_ciphers, generate_relay_init, parse_handshake, secret_key,
    HANDSHAKE_LEN,
};
use crate::upstream;
use cipher::StreamCipher;
use netless_core::config::TransportConfig;
use netless_core::error::{Error, Result};
use netless_core::event::{EventLevel, EventLog};
use netless_core::transport::{
    Capability, Family, RunningTransport, StartOptions, Status, Transport, TransportInfo,
};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

const ALLOWED_KEYS: &[&str] = &[
    "listen",
    "secret",
    "dc",
    "upstream_port",
    "connect_timeout_ms",
];

pub struct TgTransport;

impl Transport for TgTransport {
    fn info(&self) -> TransportInfo {
        TransportInfo {
            id: "tg.local".into(),
            name: "MTProto local bridge".into(),
            family: Family::Telegram,
            summary: "Loopback MTProto listener with secret authentication and a direct DC carrier.".into(),
            capabilities: vec![Capability::Tcp, Capability::Ipv4],
            experimental: false,
            usage_note: "Operates on the device only; the Telegram client still talks to Telegram's servers.".into(),
        }
    }

    fn validate(&self, config: &TransportConfig) -> Result<()> {
        config.deny_unknown(ALLOWED_KEYS)?;
        config
            .str("listen", "127.0.0.1:1443")?
            .parse::<SocketAddr>()
            .map_err(|_| {
                Error::Config(netless_core::ConfigError::Invalid(
                    "listen".into(),
                    "expected IP:PORT".into(),
                ))
            })?;
        let secret = config.required_str("secret")?;
        let raw = hex::decode(secret).map_err(|_| {
            Error::Config(netless_core::ConfigError::Invalid(
                "secret".into(),
                "expected hex".into(),
            ))
        })?;
        if secret_key(&raw).len() < 16 {
            return Err(Error::Config(netless_core::ConfigError::Invalid(
                "secret".into(),
                "need at least 16 key bytes (32 hex characters)".into(),
            )));
        }
        if let Some(dc) = config.get("dc") {
            let dc = dc.as_u64().ok_or_else(|| {
                Error::Config(netless_core::ConfigError::WrongType("dc".into(), "u32"))
            })?;
            if upstream::dc_ip(dc as u32).is_none() {
                return Err(Error::Config(netless_core::ConfigError::Invalid(
                    "dc".into(),
                    "unknown DC id".into(),
                )));
            }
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
            .str("listen", "127.0.0.1:1443")?
            .parse()
            .map_err(|_| Error::Protocol("listen address".into()))?;
        let raw = hex::decode(config.required_str("secret")?)
            .map_err(|_| Error::Protocol("secret".into()))?;
        let secret = secret_key(&raw).to_vec();
        let dc_override = config.get("dc").and_then(|v| v.as_u64()).map(|v| v as u32);
        let connect_timeout =
            Duration::from_millis(config.u32("connect_timeout_ms", 8_000)? as u64);
        let log = options.log.clone().unwrap_or_else(|| EventLog::new(256));

        if options.dry_run {
            return Ok(Arc::new(TgHandle::dry()));
        }
        let listener = TcpListener::bind(listen)?;
        listener.set_nonblocking(true)?;
        let local = listener.local_addr()?;
        let running = Arc::new(AtomicBool::new(true));
        let sessions = Arc::new(AtomicU64::new(0));
        let flag = running.clone();
        let counter = sessions.clone();
        let log_thread = log.clone();
        std::thread::Builder::new()
            .name("netless-tg".into())
            .spawn(move || {
                accept_loop(
                    listener,
                    secret,
                    dc_override,
                    connect_timeout,
                    flag,
                    counter,
                    log_thread,
                )
            })?;
        log.push(
            EventLevel::Info,
            "tg",
            format!("MTProto listener on {local}"),
        );
        Ok(Arc::new(TgHandle {
            running,
            sessions,
            detail: format!("listening on {local}"),
        }))
    }
}

struct TgHandle {
    running: Arc<AtomicBool>,
    sessions: Arc<AtomicU64>,
    detail: String,
}

impl TgHandle {
    fn dry() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            sessions: Arc::new(AtomicU64::new(0)),
            detail: "dry-run: profile is valid".into(),
        }
    }
}

impl RunningTransport for TgHandle {
    fn status(&self) -> Status {
        Status {
            running: self.running.load(Ordering::Relaxed),
            detail: self.detail.clone(),
            active_sessions: self.sessions.load(Ordering::Relaxed),
        }
    }

    fn stop(&self) {
        self.running.store(false, Ordering::Relaxed);
    }
}

fn accept_loop(
    listener: TcpListener,
    secret: Vec<u8>,
    dc_override: Option<u32>,
    connect_timeout: Duration,
    running: Arc<AtomicBool>,
    sessions: Arc<AtomicU64>,
    log: EventLog,
) {
    while running.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((client, peer)) => {
                let secret = secret.clone();
                let log = log.clone();
                let sessions = sessions.clone();
                std::thread::spawn(move || {
                    sessions.fetch_add(1, Ordering::Relaxed);
                    if let Err(error) = serve(client, &secret, dc_override, connect_timeout, &log) {
                        log.push(EventLevel::Warn, "tg", format!("{peer}: {error}"));
                    }
                    sessions.fetch_sub(1, Ordering::Relaxed);
                });
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(error) => {
                log.push(EventLevel::Error, "tg", format!("accept: {error}"));
                break;
            }
        }
    }
}

fn serve(
    mut client: TcpStream,
    secret: &[u8],
    dc_override: Option<u32>,
    connect_timeout: Duration,
    log: &EventLog,
) -> Result<()> {
    client.set_read_timeout(Some(Duration::from_secs(20)))?;
    client.set_nodelay(true).ok();
    let mut handshake = [0u8; HANDSHAKE_LEN];
    client.read_exact(&mut handshake)?;
    let info = parse_handshake(&handshake, secret)
        .ok_or_else(|| Error::Protocol("MTProto secret mismatch".into()))?;
    let dc = dc_override.unwrap_or(info.dc_id);
    let ip = upstream::dc_ip(dc).ok_or_else(|| Error::Protocol("unknown DC".into()))?;
    let address: SocketAddr = format!("{ip}:443")
        .parse()
        .map_err(|_| Error::Protocol("DC address".into()))?;
    let mut upstream = TcpStream::connect_timeout(&address, connect_timeout)?;
    upstream.set_nodelay(true).ok();

    let signed_dc = if info.is_media {
        -(dc as i16)
    } else {
        dc as i16
    };
    let init = generate_relay_init(info.proto, signed_dc);
    let (mut tg_enc, mut tg_dec) = build_raw_ciphers(&init);
    let (mut clt_dec, mut clt_enc) = build_client_ciphers(&info.prekey_and_iv, secret);
    upstream.write_all(&init)?;

    let mut up_reader = upstream.try_clone()?;
    let mut client_writer = client.try_clone()?;
    let down = std::thread::spawn(move || -> Result<()> {
        let mut buffer = vec![0u8; 16_384];
        loop {
            let read = up_reader.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            tg_dec.apply_keystream(&mut buffer[..read]);
            clt_enc.apply_keystream(&mut buffer[..read]);
            client_writer.write_all(&buffer[..read])?;
        }
        Ok(())
    });

    let mut buffer = vec![0u8; 16_384];
    loop {
        let read = client.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        clt_dec.apply_keystream(&mut buffer[..read]);
        tg_enc.apply_keystream(&mut buffer[..read]);
        upstream.write_all(&buffer[..read])?;
    }
    let _ = upstream.shutdown(std::net::Shutdown::Write);
    let _ = down.join();
    log.push(
        EventLevel::Debug,
        "tg",
        format!(
            "session closed for DC{dc} via {}",
            info.proto.proto_tag_name()
        ),
    );
    Ok(())
}

impl crate::crypto::ProtoTag {
    fn proto_tag_name(self) -> &'static str {
        match self {
            Self::Abridged => "abridged",
            Self::Intermediate => "intermediate",
            Self::PaddedIntermediate => "padded-intermediate",
        }
    }
}
