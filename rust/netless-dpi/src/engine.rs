use crate::plan::{plan_segments, SplitPlan};
use crate::presets::{preset_by_id, DpiPreset};
use netless_core::config::TransportConfig;
use netless_core::error::{Error, Result};
use netless_core::event::{EventLevel, EventLog, EventSink};
use netless_core::socks;
use netless_core::transport::{
    Capability, Family, RunningTransport, StartOptions, Status, Transport, TransportInfo,
};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

const ALLOWED_KEYS: &[&str] = &[
    "listen",
    "preset",
    "read_timeout_ms",
    "allow_lan",
    "split_offset",
    "repeats",
    "seq_overlap",
    "fake_ttl",
    "fooling",
];

pub struct DpiTransport;

impl DpiTransport {
    pub fn new() -> Self {
        Self
    }
}

impl Default for DpiTransport {
    fn default() -> Self {
        Self::new()
    }
}

impl Transport for DpiTransport {
    fn info(&self) -> TransportInfo {
        TransportInfo {
            id: "dpi.local".into(),
            name: "DPI stream shaper".into(),
            family: Family::Dpi,
            summary: "Loopback SOCKS5 listener that shapes the first bytes of a stream according to a split profile.".into(),
            capabilities: vec![Capability::Tcp, Capability::Socks5, Capability::Ipv4],
            experimental: false,
            usage_note: "Research profile. No packets are sent anywhere except the destination chosen by the local client.".into(),
        }
    }

    fn validate(&self, config: &TransportConfig) -> Result<()> {
        config.deny_unknown(ALLOWED_KEYS)?;
        let listen = config.str("listen", "127.0.0.1:1081")?;
        listen.parse::<SocketAddr>().map_err(|_| {
            Error::Config(netless_core::ConfigError::Invalid(
                "listen".into(),
                "expected IP:PORT".into(),
            ))
        })?;
        let preset_id = config.str("preset", "general")?;
        if preset_by_id(preset_id).is_none() {
            return Err(Error::Config(netless_core::ConfigError::Invalid(
                "preset".into(),
                format!("unknown preset `{preset_id}`"),
            )));
        }
        let timeout = config.u32("read_timeout_ms", 5_000)?;
        if !(100..=120_000).contains(&timeout) {
            return Err(Error::Config(netless_core::ConfigError::OutOfRange(
                "read_timeout_ms".into(),
            )));
        }
        if let Some(value) = config.get("split_offset") {
            let value = value.as_u64().ok_or_else(|| {
                netless_core::ConfigError::WrongType("split_offset".into(), "u16")
            })?;
            if value > 16_000 {
                return Err(Error::Config(netless_core::ConfigError::OutOfRange(
                    "split_offset".into(),
                )));
            }
        }
        if let Some(value) = config.get("repeats") {
            let value = value
                .as_u64()
                .ok_or_else(|| netless_core::ConfigError::WrongType("repeats".into(), "u8"))?;
            if !(1..=32).contains(&value) {
                return Err(Error::Config(netless_core::ConfigError::OutOfRange(
                    "repeats".into(),
                )));
            }
        }
        if let Some(value) = config.get("seq_overlap") {
            let value = value
                .as_u64()
                .ok_or_else(|| netless_core::ConfigError::WrongType("seq_overlap".into(), "u16"))?;
            if value > 16_000 {
                return Err(Error::Config(netless_core::ConfigError::OutOfRange(
                    "seq_overlap".into(),
                )));
            }
        }
        if let Some(value) = config.get("fake_ttl") {
            let value = value
                .as_u64()
                .ok_or_else(|| netless_core::ConfigError::WrongType("fake_ttl".into(), "u8"))?;
            if !(1..=255).contains(&value) {
                return Err(Error::Config(netless_core::ConfigError::OutOfRange(
                    "fake_ttl".into(),
                )));
            }
        }
        if let Some(value) = config.get("fooling") {
            let value = value
                .as_str()
                .ok_or_else(|| netless_core::ConfigError::WrongType("fooling".into(), "string"))?;
            if !matches!(value, "none" | "badseq" | "timestamp" | "md5sig") {
                return Err(Error::Config(netless_core::ConfigError::Invalid(
                    "fooling".into(),
                    "expected none|badseq|timestamp|md5sig".into(),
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
            .str("listen", "127.0.0.1:1081")?
            .parse()
            .map_err(|_| Error::Protocol("listen address".into()))?;
        let mut preset = preset_by_id(config.str("preset", "general")?).expect("validated preset");
        if let Some(value) = config.get("split_offset").and_then(|v| v.as_u64()) {
            preset.split = crate::presets::SplitPosition::Fixed(value as u16);
        }
        if let Some(value) = config.get("repeats").and_then(|v| v.as_u64()) {
            preset.repeats = value as u8;
        }
        if let Some(value) = config.get("seq_overlap").and_then(|v| v.as_u64()) {
            preset.seq_overlap = value as u16;
        }
        if let Some(value) = config.get("fake_ttl").and_then(|v| v.as_u64()) {
            preset.fake_ttl = value as u8;
        }
        if let Some(value) = config.get("fooling").and_then(|v| v.as_str()) {
            preset.fooling = match value {
                "badseq" => crate::presets::Fooling::BadSeq,
                "timestamp" => crate::presets::Fooling::Timestamp,
                "md5sig" => crate::presets::Fooling::Md5Sig,
                _ => crate::presets::Fooling::None,
            };
        }
        let timeout = Duration::from_millis(config.u32("read_timeout_ms", 5_000)? as u64);
        let log = options.log.clone().unwrap_or_else(|| EventLog::new(256));

        if options.dry_run {
            log.push(EventLevel::Info, "dpi", "dry-run: profile is valid");
            return Ok(Arc::new(DpiHandle::dry(preset.id)));
        }

        let listener = TcpListener::bind(listen)?;
        listener.set_nonblocking(true)?;
        let local = listener.local_addr()?;
        let running = Arc::new(AtomicBool::new(true));
        let sessions = Arc::new(AtomicU64::new(0));
        let thread_running = running.clone();
        let thread_sessions = sessions.clone();
        let sink = options.events.clone();
        let thread_log = log.clone();
        std::thread::Builder::new()
            .name("netless-dpi".into())
            .spawn(move || {
                accept_loop(
                    listener,
                    preset,
                    timeout,
                    thread_running,
                    thread_sessions,
                    thread_log,
                    sink,
                )
            })?;

        log.push(
            EventLevel::Info,
            "dpi",
            format!(
                "listening on {local} with profile {}",
                config.str("preset", "general").unwrap_or("general")
            ),
        );
        Ok(Arc::new(DpiHandle {
            running,
            sessions,
            detail: format!("listening on {local}"),
        }))
    }
}

struct DpiHandle {
    running: Arc<AtomicBool>,
    sessions: Arc<AtomicU64>,
    detail: String,
}

impl DpiHandle {
    fn dry(detail: String) -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            sessions: Arc::new(AtomicU64::new(0)),
            detail: format!("dry-run: {detail}"),
        }
    }
}

impl RunningTransport for DpiHandle {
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

#[allow(clippy::too_many_arguments)]
fn accept_loop(
    listener: TcpListener,
    preset: DpiPreset,
    timeout: Duration,
    running: Arc<AtomicBool>,
    sessions: Arc<AtomicU64>,
    log: EventLog,
    sink: EventSink,
) {
    while running.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((client, peer)) => {
                let preset = preset.clone();
                let log = log.clone();
                let sink = sink.clone();
                let sessions = sessions.clone();
                std::thread::spawn(move || {
                    sessions.fetch_add(1, Ordering::Relaxed);
                    if let Err(err) = serve(client, &preset, timeout, &log) {
                        log.push(EventLevel::Warn, "dpi", format!("{peer}: {err}"));
                    }
                    sessions.fetch_sub(1, Ordering::Relaxed);
                    let _ = sink;
                });
            }
            Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(err) => {
                log.push(EventLevel::Error, "dpi", format!("accept: {err}"));
                break;
            }
        }
    }
}

fn serve(
    mut client: TcpStream,
    preset: &DpiPreset,
    timeout: Duration,
    log: &EventLog,
) -> Result<()> {
    client.set_read_timeout(Some(timeout))?;
    client.set_write_timeout(Some(timeout))?;
    socks::read_greeting(&mut client)?;
    socks::write_method_reply(&mut client)?;
    match socks::read_request_kind(&mut client)? {
        socks::Request::Connect(target) => serve_tcp(client, target, preset, timeout, log),
        socks::Request::UdpAssociate(_) => serve_udp(client, timeout, log),
    }
}

fn serve_tcp(
    mut client: TcpStream,
    target: socks::Target,
    preset: &DpiPreset,
    timeout: Duration,
    log: &EventLog,
) -> Result<()> {
    let addresses: Vec<_> = target
        .to_string()
        .to_socket_addrs()
        .map_err(|_| Error::Protocol("cannot resolve SOCKS5 target".into()))?
        .collect();
    let mut upstream = None;
    for address in addresses {
        if let Ok(stream) = TcpStream::connect_timeout(&address, timeout) {
            upstream = Some(stream);
            break;
        }
    }
    let mut upstream = upstream.ok_or(Error::Protocol("upstream unreachable".into()))?;
    upstream.set_nodelay(true).ok();
    socks::write_reply(&mut client, socks::REP_SUCCEEDED)?;

    let mut first = vec![0u8; 4096];
    let read = client.read(&mut first)?;
    first.truncate(read);
    if first.is_empty() {
        return Ok(());
    }
    let plan = plan_segments(&first, preset);
    log.push(
        EventLevel::Debug,
        "dpi",
        format!(
            "{} -> {}: {} segment(s), fake={}",
            preset.id,
            target,
            plan.segments.len(),
            plan.fake.is_some()
        ),
    );
    write_plan(&mut upstream, &plan)?;

    let mut upstream_reader = upstream.try_clone()?;
    let mut client_writer = client.try_clone()?;
    let down = std::thread::spawn(move || {
        std::io::copy(&mut upstream_reader, &mut client_writer)
            .map(|_| ())
            .map_err(Error::Io)
    });
    std::io::copy(&mut client, &mut upstream)?;
    let _ = upstream.shutdown(std::net::Shutdown::Write);
    let _ = down.join();
    Ok(())
}

fn serve_udp(mut client: TcpStream, timeout: Duration, log: &EventLog) -> Result<()> {
    let relay = UdpSocket::bind("127.0.0.1:0")?;
    relay.set_read_timeout(Some(Duration::from_millis(300)))?;
    socks::write_bind_reply(&mut client, relay.local_addr()?)?;
    client.set_nonblocking(true)?;
    let outbound = UdpSocket::bind("0.0.0.0:0")?;
    outbound.set_read_timeout(Some(timeout))?;
    let mut buffer = vec![0u8; 65_535];
    let mut response = vec![0u8; 65_535];
    loop {
        let mut probe = [0u8; 1];
        match client.peek(&mut probe) {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(_) => break,
        }
        match relay.recv_from(&mut buffer) {
            Ok((size, peer)) => {
                let datagram = match socks::parse_udp_datagram(&buffer[..size]) {
                    Ok(value) => value,
                    Err(error) => {
                        log.push(EventLevel::Warn, "dpi", format!("udp header: {error}"));
                        continue;
                    }
                };
                let Some(address) = datagram
                    .target
                    .to_string()
                    .to_socket_addrs()
                    .ok()
                    .and_then(|mut iter| iter.next())
                else {
                    continue;
                };
                if outbound.send_to(&datagram.payload, address).is_err() {
                    continue;
                }
                if let Ok((size, source)) = outbound.recv_from(&mut response) {
                    let target = socks::Target::Ip(source.ip(), source.port());
                    if let Ok(packet) = socks::encode_udp_datagram(&target, &response[..size]) {
                        let _ = relay.send_to(&packet, peer);
                    }
                }
            }
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock
                    || error.kind() == std::io::ErrorKind::TimedOut => {}
            Err(error) => {
                log.push(EventLevel::Warn, "dpi", format!("udp relay: {error}"));
                break;
            }
        }
    }
    Ok(())
}

fn write_plan(stream: &mut TcpStream, plan: &SplitPlan) -> Result<()> {
    for segment in &plan.segments {
        stream.write_all(&segment.data)?;
        stream.flush()?;
        if segment.delay_ms > 0 {
            std::thread::sleep(Duration::from_millis(segment.delay_ms));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets::preset_by_id;

    fn start_listener(preset: &str) -> (SocketAddr, Arc<AtomicBool>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        listener.set_nonblocking(true).unwrap();
        let running = Arc::new(AtomicBool::new(true));
        let flag = running.clone();
        let preset = preset_by_id(preset).unwrap();
        std::thread::spawn(move || {
            accept_loop(
                listener,
                preset,
                Duration::from_secs(2),
                flag,
                Arc::new(AtomicU64::new(0)),
                EventLog::new(16),
                EventSink::noop(),
            )
        });
        (addr, running)
    }

    fn echo_server() -> SocketAddr {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buffer = vec![0u8; 4096];
            loop {
                match stream.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if stream.write_all(&buffer[..n]).is_err() {
                            break;
                        }
                    }
                }
            }
        });
        addr
    }

    fn socks_connect(proxy: SocketAddr, target: SocketAddr) -> TcpStream {
        let mut stream = TcpStream::connect(proxy).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        stream.write_all(&[5, 1, 0]).unwrap();
        let mut reply = [0u8; 2];
        stream.read_exact(&mut reply).unwrap();
        assert_eq!(reply, [5, 0]);
        let ip = match target.ip() {
            std::net::IpAddr::V4(ip) => ip.octets(),
            _ => panic!("test uses IPv4"),
        };
        let mut request = vec![5, 1, 0, 1];
        request.extend_from_slice(&ip);
        request.extend_from_slice(&target.port().to_be_bytes());
        stream.write_all(&request).unwrap();
        let mut reply = [0u8; 10];
        stream.read_exact(&mut reply).unwrap();
        assert_eq!(reply[1], 0);
        stream
    }

    #[test]
    fn relays_through_a_split_profile() {
        let echo = echo_server();
        let (proxy, running) = start_listener("alt2");
        let mut client = socks_connect(proxy, echo);
        let payload = b"GET / HTTP/1.1\r\nHost: example.org\r\n\r\n".to_vec();
        client.write_all(&payload).unwrap();
        let mut received = vec![0u8; payload.len()];
        client.read_exact(&mut received).unwrap();
        assert_eq!(received, payload);
        running.store(false, Ordering::Relaxed);
    }
}
