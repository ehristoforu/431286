# Clash-совместимый профиль

## Область

`netless-clash` разбирает YAML и проверяет ссылочную целостность. Он **не**
исполняет прокси-протоколы: для каждого нужна своя криптография и транспорт.

## Поддерживаемые прокси

`ss`, `vmess`, `vless`, `trojan`, `hysteria2`, `tuic`, `wireguard`, `socks5`,
`http`.

Обязательные поля: `name`, `type`, `server`, `port`. Дополнительно:

- `wireguard`: `private-key`;
- `hysteria2`: `password` или `auth`;
- `vless`: `uuid`.

Неизвестные ключи сохраняются в `extra` и не теряются.

## Группы

`select`, `url-test`, `fallback`, `load-balance`, `relay`. Каждый участник —
существующий прокси, ранее объявленная группа или `DIRECT`/`REJECT`/`PASS`/
`COMPATIBLE`. Висячая ссылка — ошибка загрузки.

## Правила

Поддержаны типы: `DOMAIN`, `DOMAIN-SUFFIX`, `DOMAIN-KEYWORD`, `GEOIP`,
`IP-CIDR`, `IP-CIDR6`, `MATCH`, `RULE-SET`, `PROCESS-NAME`, `DSCP`,
`SRC-IP-CIDR`, `IP-ASN`. Пустой список правил отклоняется.

## DNS

`nameserver`, `fallback`, `enhanced-mode` переносятся в модель. Семантика
fake-ip не исполняется.

## Безопасность

- Лимит профиля 2 MiB.
- Дубли имён запрещены.
- Порт 0 запрещён.
- Пароли не попадают в `summary` и не логируются.

## Пример

```yaml
mode: rule
proxies:
  - name: office
    type: ss
    server: 192.0.2.10
    port: 8388
    cipher: aes-256-gcm
    password: change-me
proxy-groups:
  - name: auto
    type: select
    proxies: [office, DIRECT]
rules:
  - MATCH,auto
```

Проверка: `netless clash validate samples/clash.yaml`.
