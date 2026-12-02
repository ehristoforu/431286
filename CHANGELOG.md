# Changelog

All notable changes are documented here. Format: Keep a Changelog; versioning:
Semantic Versioning.

## [0.1.0] - 2026-12-02

### Added

- Rust workspace: core contracts, registry, typed config, frame codec, SOCKS5.
- DPI transport with 11 data-only profiles, TLS SNI / HTTP Host parsing, stream
  plan and a tested loopback shaper.
- Telegram MTProto obfuscated2 handshake, AES-256-CTR ciphers, packet splitter
  and a direct-TCP loopback bridge.
- DNS wire codec, 12-provider DoH catalogue and a UDP→DoH forwarder.
- Clash-compatible YAML model with proxy/group/rule validation.
- LTE modules: TURN/STUN, CSQTT control, OpenFlux envelope, WireGuard/AmneziaWG,
  room links and seven profiles.
- PUSH control plane: server profile, users, secret rotation, SSH argv, systemd
  installer for Ubuntu 22.04.
- JNI bridge with JSON responses, session tokens and typed error codes.
- Android Material 3 monochrome app in Russian and English with seven tabs.
- C++17 native primitives with self-tests.
- Documentation, PR/issue templates, CI, release workflow and repository guards.

### Known limitations

- No raw packet emission, full Clash runtime, live LTE carrier, server daemon or
  Android VPN data path. See `docs/status.md`.
