# Roadmap

Порядок отражает зависимости, а не обещания сроков.

## 1. Android VPN data path

- `VpnService` + TUN;
- userspace TCP/IP или мост к локальному SOCKS5;
- foreground service и уведомление;
- тест на loopback-эмуляторе.

## 2. Server daemon

- бинарник `netless-server` с чтением `server.toml` и `users.conf`;
- методы TURN/DTLS и OpenFlux;
- health endpoint только на loopback;
- пакет `.deb` и проверка установщика в контейнере Ubuntu 22.04.

## 3. LTE live carrier

- пользовательский relay из PUSH;
- UDP-мультиплекс с потерями и восстановлением;
- интеграционный тест клиент↔сервер в одной сети.

## 4. Clash runtime

- адаптер для `ss`/`wireguard`/`socks5`;
- правила и группы;
- отказ от неподдерживаемых типов с типизированной ошибкой.

## 5. MTProto WebSocket

- TLS-клиент и пул соединений;
- Cloudflare-уровни лестницы;
- FakeTLS-сервер для `ee`-секретов.

## 6. Наблюдаемость

- метрики сессий без payload;
- экспорт лога в файл с redaction;
- воспроизводимый benchmark профилей.

## 7. Документация

- английские версии protocol-документов;
- ADR на каждое архитектурное решение;
- примеры CI для форков.
