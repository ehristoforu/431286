# Netless

**Research transport toolkit: Rust engine · C++ packet primitives · Android control panel.**

[![CI](https://github.com/netless/netless/actions/workflows/ci.yml/badge.svg)](../../actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0-black)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-stable-black)](Cargo.toml)
[![Android](https://img.shields.io/badge/android-29%2B-black)](android/)

> ### Исследовательский проект
>
> Netless — это открытая исследовательская работа о сетевых транспортах: как
> устроены рукопожатия, как поток делится на сегменты, как разные среды
> меняют поведение одного и того же протокола. Проект **не является сервисом**,
> не продаёт подключения, не содержит чужих серверов и не обещает работу в
> какой-либо конкретной сети. Используйте его с соблюдением применимого права
> и правил сетей, к которым вы подключаетесь.
>
> ### Research project
>
> Netless is open research about network transports: handshakes, stream
> segmentation, and how different environments change the behaviour of the same
> protocol. It is **not a service**, sells no connectivity, bundles no
> third-party servers, and makes no availability claim for any network. Use it
> in compliance with applicable law and the policies of the networks you use.

---

## Что это

Netless — компактный монорепозиторий из четырёх независимых слоёв:

| Слой | Язык | Назначение |
|---|---|---|
| **Движок** (`rust/`) | Rust | Контракты транспортов, реестр, кодеки, профили, валидация |
| **Инструментарий** (`rust/netless-cli`) | Rust | Диагностика, каталоги, проверка профилей, генерация серверного состояния |
| **Нативные примитивы** (`native/`) | C++17 | Разбор TLS SNI, границы сегментов, контрольная сумма, DNS QNAME |
| **Приложение** (`android/`) | Kotlin + Compose | Material 3, чёрно-белая тема, RU/EN, семь разделов |

Серверная часть (`rust/netless-server`) — это библиотека управления: профиль
VPS, пользователи, методы, команды SSH и проверяемый установщик для Ubuntu
22.04. Она не открывает сетевых портов сама.

## Цели проекта

1. Дать **читаемую и модульную** реализацию транспортных примитивов, которые в
   открытых проектах часто перемешаны с UI и платформенным кодом.
2. Сделать добавление нового протокола **локальным изменением**: один crate,
   один профиль, один набор тестов.
3. Проверять каждый профиль **до** запуска: типы, диапазоны, ссылки, секреты.
4. Сохранять нейтральный язык и исследовательскую рамку в коде, документации и
   интерфейсе.
5. Дать воспроизводимую сборку и тесты на каждом коммите.

## Разделы приложения

| Раздел | Что уже в репозитории | Статус данных |
|---|---|---|
| **DPI** | 11 профилей, поиск SNI/Host, план сегментов, локальный SOCKS5-шейпер | Работает на loopback; VPN-режим через TUN |
| **TG** | obfuscated2-рукопожатие, AES-256-CTR, разбор пакетов, локальный MTProto-мост | Прямой TCP-карриер работает; WebSocket/Cloudflare — лестница описана |
| **DNS** | 12 публичных DoH-профилей, DNS wire, локальный UDP→DoH форвардер | Работает |
| **Wi-Fi** | Модель Clash YAML: прокси, группы, правила, DNS, валидация | Парсер и проверка; исполнение — платформенный адаптер |
| **VPN** | Системный TUN + hev-socks5-tunnel + локальный SOCKS5, DNS, статистика | Реализовано, нужна проверка на устройстве |
| **LTE** | TURN/STUN, CSQTT control, OpenFlux envelope, WireGuard/AmneziaWG, room-ссылки, 7 профилей | Валидация профилей; живой карриер требует relay из PUSH |
| **PUSH** | Профиль VPS, пользователи, ротация ключей, SSH argv, systemd-установщик, lifecycle | SSH-выполнение из приложения; серверный демон — следующий шаг |
| **UPDATE** | Проверка GitHub Releases, страница релиза, без тихой установки | Работает |

Полная матрица и известные ограничения: [`docs/status.md`](docs/status.md).

## Архитектура

```text
┌───────────────────────────── Android (Kotlin / Compose) ─────────────────────────────┐
│  DPI   TG   DNS   Wi-Fi   LTE   PUSH   UPDATE                                        │
│    └────┴─────┴──────┴───────┴──────┴──────┘                                          │
│                    JNI bridge (JSON, typed errors)                                    │
└───────────────────────────────────┬───────────────────────────────────────────────────┘
                                    │
┌───────────────────────────────────▼───────────────────────────────────────────────────┐
│ netless-core: Transport trait · Registry · TransportConfig · FrameCodec · SOCKS5      │
├──────────────┬──────────────┬──────────────┬──────────────┬──────────────┬────────────┤
│ netless-dpi  │ netless-tg   │ netless-dns  │ netless-clash│ netless-lte  │ netless-   │
│              │              │              │              │ turn/csqtt/  │ server     │
│              │              │              │              │ openflux/    │ users/ssh/ │
│              │              │              │              │ wdtt/rooms   │ installer  │
└──────────────┴──────────────┴──────────────┴──────────────┴──────────────┴────────────┘
                                    │
                          native/ (C++17 primitives)
```

Транспорты **не зависят друг от друга**. `netless-core` не знает ни одного
протокола; фронтенды (CLI, JNI) собирают реестр явно. Поэтому новый протокол не
требует правок в чужих модулях.

Подробнее: [`docs/architecture.md`](docs/architecture.md),
[`docs/adding-a-transport.md`](docs/adding-a-transport.md).

## Быстрый старт

Требования: Rust stable, g++ 13+ (или CMake 3.16+), JDK 17, Android SDK 35.

### Готовый APK

Каждый коммит в `main` собирает APK и публикует его в pre-release:
<https://github.com/ehristoforu/431286/releases>

```bash
# скачать последний preview APK из Releases, затем:
adb install -r netless-preview-*.apk
adb shell am start -n io.netless.app.debug/io.netless.app.MainActivity
```

```bash
# Движок и все тесты
cargo test --workspace

# Нативные примитивы
make -C native test

# CLI
cargo run -p netless-cli -- transports
cargo run -p netless-cli -- dns providers
cargo run -p netless-cli -- clash validate samples/clash.yaml

# Android (из папки android)
./gradlew :app:assembleDebug
```

JNI-библиотека собирается отдельно и кладётся в `android/app/src/main/jniLibs/`:

```bash
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 build -p netless-jni --release
# результат: target/<triple>/release/libnetless_jni.so
```

Без `.so` приложение собирается и показывает встроенный каталог, а запуск
профилей возвращает типизированную ошибку `E_NATIVE`.

## CLI

```text
netless transports            список зарегистрированных транспортов
netless doctor                версия, ABI, число транспортов, уведомление
netless dpi list              профили DPI
netless dpi plan <id> <file>  границы сегментов для файла
netless tg secret             секрет MTProto (hex)
netless tg plan <dc>          лестница карриеров
netless dns providers         каталог DoH
netless dns resolve <name>    запрос через DoH
netless clash validate <file> проверка YAML
netless lte list              профили LTE
netless server init ...       состояние сервера и установщик
netless server ssh ...        argv для SSH-действия
```

## Тесты

| Что | Команда |
|---|---|
| Rust unit + integration | `cargo test --workspace` |
| C++ self-test | `make -C native test` |
| Android compile | `./gradlew :app:compileDebugKotlin` |
| Форматирование Rust | `cargo fmt --all -- --check` |
| Линт Rust | `cargo clippy --workspace --all-targets` |
| Полный локальный прогон | `./scripts/test.sh` |

CI запускает матрицу на каждый push и pull request: см.
[`.github/workflows/ci.yml`](.github/workflows/ci.yml).

## Документация

- [`docs/status.md`](docs/status.md) — что реализовано, что нет, без обещаний
- [`docs/architecture.md`](docs/architecture.md) — слои и зависимости
- [`docs/protocols/`](docs/protocols/) — DPI, MTProto, DoH, Clash, LTE
- [`docs/adding-a-transport.md`](docs/adding-a-transport.md) — новый протокол за один crate
- [`docs/server.md`](docs/server.md) — PUSH, Ubuntu 22.04, systemd, пользователи
- [`docs/android.md`](docs/android.md) — сборка, JNI, тема, локализация
- [`docs/testing.md`](docs/testing.md) — стратегия тестов и что считается доказательством
- [`docs/legal.md`](docs/legal.md) — исследовательская рамка и нейтральные формулировки
- [`docs/pull-requests.md`](docs/pull-requests.md) — правила и авто-проверки PR

## Участие

Проект открыт для исследований и аккуратных патчей. Перед PR прочитайте
[`CONTRIBUTING.md`](CONTRIBUTING.md) и
[`docs/pull-requests.md`](docs/pull-requests.md). Шаблон PR и issue уже в
`.github/`. Новый протокол присылайте отдельным crate с тестами и нейтральным
описанием.

## Лицензия

Apache License 2.0. См. [`LICENSE`](LICENSE) и [`NOTICE`](NOTICE).
Исходные проекты в `examples/` имеют собственные лицензии; они используются как
справочный материал и не входят в сборку.

## English summary

Netless is a modular research toolkit for network transports. The Rust engine
owns transport contracts, codecs and validation; a C++ library provides packet
and DNS primitives; the Android app is a Material 3 control panel in Russian and
English. Tabs cover DPI stream shaping, an MTProto bridge, DoH profiles, Clash
YAML validation, LTE transport profiles, a VPS installer/control plane, and app
updates.

The repository ships tested building blocks. HTTP/SOCKS transport shaping, a
local MTProto bridge, DoH forwarding, a system VPN (TUN + hev-socks5-tunnel),
Clash YAML validation, LTE profile validation and the PUSH control plane are
implemented. Raw packet emission, a full Clash runtime and a live LTE relay are
explicitly tracked in `docs/status.md`. Every profile is validated
before use, secrets are redacted in logs, and SSH commands are built from fixed
tokens rather than interpolated shell strings.

Build: `cargo test --workspace`, `make -C native test`, and
`./gradlew :app:assembleDebug` in `android/`.
