# LTE-семейство

Мобильные сети часто имеют несколько уровней фильтрации и NAT. Открытые
исследования (`turn-proxy`, CSQTT/WDTT, OpenFlux, room-rendezvous) показывают
разные способы нести один и тот же поток. Netless разносит их по независимым
модулям и профилям.

## Профили

| id | Протокол | Что проверяется |
|---|---|---|
| `turn-dtls` | TURN + DTLS | URL, порт, транспорт |
| `csqtt` | CSQTT control | пароль, 1..100 воркеров |
| `wdtt` | WireGuard/AmneziaWG | MTU 576..9000, jitter |
| `openflux` | OFN envelope | hello, роли, capabilities |
| `vk-call` | room rendezvous | ссылка VK |
| `telemost` | room rendezvous | ссылка Telemost |
| `wbstream` | room rendezvous | ссылка WB Stream |

## TURN

`parse_url` принимает `turn:` и `turns:`, IPv4, hostname и bracketed IPv6.
Порт обязателен. `transport=udp|tcp` — единственные допустимые значения.
`allocate_request` собирает STUN ALLOCATE с `USERNAME` и
`REQUESTED-TRANSPORT=UDP`, выравнивает атрибуты по 4 байта и проверяется
`parse_header`.

## CSQTT control

Текстовый контракт: `GETCONF:port|password|gen|salt|worker|desired`,
`TUNCONF:`, `NOCONF`, `DENIED:reason`, `READY_OK`, `DISCONNECT:`. Бинарные
команды `STREAM_REPAIR_V1`/`STREAM_ALIVE_V1` разбираются с проверкой
последовательности, числа воркеров (≤100), длины и диапазона id.

## OpenFlux envelope

78 байт: `OFN` + версия 1 + тип + роль + два challenge по 32 байта + 8 байт
полей. Hello требует capabilities IPv4|TCP и max packet 1280..65000. Неизвестная
версия, тип, роль или ненулевой reserved-байт отклоняются. Тесты делают
round-trip и ломают каждое поле.

## WireGuard / AmneziaWG

Парсер `wg-quick`-подобного INI: `[Interface]`, `[Peer]`, `Address`,
`PrivateKey`, `DNS`, `MTU`, `PublicKey`, `Endpoint`, `AllowedIPs`,
`PersistentKeepalive`, а также `Jc`, `Jmin`, `Jmax`, `S1`, `S2`, `H1..H4`.
Проверяется наличие ключей, endpoint `host:port`, MTU и порядок jitter.
Приватный ключ не попадает в `Debug`-вывод UI.

## Room-ссылки

Принимаются только `https://` и известные хосты: `vk.com`, `telemost.yandex.ru`,
`stream.wb.ru` и их варианты. Идентификатор комнаты — непрозрачная строка; модуль
не подключается к сервису.

## Почему live-карриер не включён

Каждый профиль требует relay, который устанавливается из PUSH. Подключаться к
чужому релею приложение не будет: это противоречит исследовательской рамке и
создаёт зависимость от неконтролируемой инфраструктуры. `LteTransport::start`
возвращает `E_UNSUPPORTED` с точной причиной, а не имитирует соединение.
