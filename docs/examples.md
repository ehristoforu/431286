# Обзор `examples/`

`examples/` — справочная коллекция открытых проектов. Она **не входит в
сборку**, не коммитится (см. `.gitignore`) и сохраняет лицензии авторов. Ниже —
что именно взято в Netless и что осталось за рамками.

| Проект | Что изучено | Что перенесено |
|---|---|---|
| `ZapretDroid` | стратегии, SNI, fake/multisplit | 11 профилей, идея границ сегментов |
| `ByeByeDPI` | настройки, тестирование стратегий | нейтральная модель профиля |
| `zapret-discord-youtube` | наборы хостов и стратегий | только структура данных |
| `zaprett`, `zaprett-app` | управление сервисом, листы | не переносилось (root-специфика) |
| `tg-ws-proxy-rs` | obfuscated2, splitter, лестница карриеров | криптография, splitter, ladder |
| `tg-ws-proxy-android` | JNI, foreground service | идея JSON-моста |
| `tg-ws-proxy-ios`, `tg-ws-proxy` | клиентские обвязки | не переносилось |
| `tgwsp-android-rewrite` | UI-организация | не переносилось |
| `turn-proxy` | DTLS/TURN, конфиг, systemd | TURN URL, STUN, структура сервера |
| `csqtt` | control plane, воркеры | CSQTT control, лимиты |
| `proxy-turn-vk-android(-orig)` | профили, TURN, клиент | профиль `wdtt` |
| `vk-turn-proxy-ios` | iOS-мост, TURN | только идея envelope |
| `turnbridge` | WireGuard/AmneziaWG | парсер профиля |
| `lionheart` | self-hosted подход | не переносилось (архив) |
| `OpenFlux` | envelope, карриеры, сессии | 78-байтный OFN hello |
| `whitelist-bypass` | room-rendezvous, VPS | парсер ссылок, идея PUSH |
| `ByeByeDPI/.../sbox` | sing-box заметки | не переносилось |

## Что сознательно не переносилось

- Чужие TURN/WebRTC-эндпоинты и идентификаторы комнат.
- Автоматическое решение капч и любые взаимодействия с чужими аккаунтами.
- Root-модули, правка `/etc/hosts`, nfqueue/WinDivert.
- Готовые бинарники и скрипты загрузки.
- Формулировки, обещающие результат в конкретной сети.

## Лицензии

Каждый пример содержит собственный `LICENSE`. При переносе фрагмента в Netless
указывайте источник и совместимую лицензию в PR. Текущий код написан заново по
описанным контрактам; прямых копий больших файлов нет.
