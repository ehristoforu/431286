# Архитектура

## Принципы

1. **Ядро без протоколов.** `netless-core` знает только контракты. Он не
   импортирует ни один транспорт, поэтому циклов зависимостей нет.
2. **Один протокол — один crate.** DPI, Telegram, DNS, Clash и LTE не видят
   внутренности друг друга.
3. **Фронтенд собирает реестр.** CLI и JNI явно регистрируют транспорты. Это
   делает состав сборки очевидным и позволяет вырезать лишнее.
4. **Ошибки типизированы.** `Error::code()` возвращает стабильный `E_*`, который
   UI показывает без разбора текста.
5. **Секреты не логируются.** `TransportConfig::Display` и `redact_json`
   заменяют значения ключей с `password`, `secret`, `token`, `private_key`,
   `psk`, `uuid`, `auth`.

## Слои

```text
frontends:  netless-cli        netless-jni (Android)
                 \               /
contracts:        netless-core
                 /   |    |    \
protocols:    dpi   tg   dns  clash   lte
                                      |
server:                          netless-server
native:                          native/ (C++17)
```

### `netless-core`

- `Transport` — `info`, `validate`, `start`.
- `RunningTransport` — `status`, `stop`.
- `Registry` — проверка ABI, запрет дублей, сортированный список.
- `TransportConfig` — типизированные геттеры и `deny_unknown`.
- `FrameCodec` / `LengthPrefixedCodec` — общий формат `NLF1` для LTE-семейства.
- `socks` — разбор CONNECT и двусторонний relay.
- `EventLog` — ограниченный кольцевой лог без payload.

### Транспорты

| Crate | Публичный вход | Что внутри |
|---|---|---|
| `netless-dpi` | `DpiTransport` | профили, SNI/Host, план, loopback-шейпер |
| `netless-tg` | `TgTransport` | obfuscated2, AES-CTR, splitter, прямой мост |
| `netless-dns` | `DnsTransport` | каталог DoH, wire, UDP→HTTPS |
| `netless-clash` | `ClashTransport` | YAML-модель и валидация |
| `netless-lte` | `LteTransport` | TURN, CSQTT, OpenFlux, WDTT, room, профили |

### `netless-server`

Чистая библиотека: не открывает сокеты. Хранит `ServerProfile`, `User`,
`MethodState`, генерирует `users.conf`, `server.toml` и argv для SSH. Команды
собираются из фиксированных строк; host и user валидируются по белому списку
символов, поэтому shell-инъекция невозможна.

### `native/`

C++17 без внешних зависимостей: поиск SNI, Host, границы сегментов, RFC 1071
checksum, DNS QNAME. Используется как самостоятельный toolkit и как кандидат на
JNI-ускорение пакетного пути.

## Поток данных Android

```text
Compose screen
  → AppViewModel (state + SharedPreferences)
  → NativeEngine (JNI, JSON)
  → Registry → Transport::validate / start
  → RunningTransport (потоки внутри процесса)
```

JNI возвращает только JSON:

```json
{"ok": true, "token": "run-1", "status": {"running": true, "detail": "listening on 127.0.0.1:1081", "active_sessions": 0}}
{"ok": false, "code": "E_CONFIG", "error": "configuration error: ..."}
```

Токены сессий хранятся в глобальной таблице Rust; `nativeStop` останавливает
handle. Это позволяет UI управлять несколькими профилями без перезапуска
процесса.

## Границы ответственности

| Слой | Делает | Не делает |
|---|---|---|
| Rust-движок | валидация, криптография, loopback-сервисы | не меняет маршруты ОС |
| C++ | быстрые примитивы | не знает про UI и сеть |
| Android | состояние, JNI, SSH, тема | не содержит протоколов |
| Сервер | пользователи и конфиг | не является анонимным сервисом |

## Расширение

См. [`adding-a-transport.md`](adding-a-transport.md). Кратко: новый crate,
реализация `Transport`, запись в реестр CLI/JNI, профиль в UI, тесты, запись в
`docs/status.md`.
