# DPI: формирование границ потока

## Что моделируется

Открытые исследования (zapret, ByeDPI и их порты) показывают, что промежуточные
узлы по-разному реагируют на разбиение первого клиентского сообщения. Netless
выделяет из этого **только потоковую часть**:

- поиск конца SNI в TLS ClientHello;
- поиск конца значения `Host` в HTTP/1.x;
- вычисление границ сегментов;
- отправка сегментов по локальному SOCKS5-соединению.

Сырые методы (TTL, bad sequence, SYN data, переупорядочивание) не эмулируются.
Они помечаются в плане как `fake` и остаются задачей платформенного слоя.

## Формат плана

```rust
SplitPlan {
    preset_id: String,
    segments: Vec<Segment>,   // concat == исходный payload
    fake: Option<FakeSegment>,// ttl, repeats, template
    seq_overlap: u16,         // только для пакетного слоя
    note: String,
}
```

Инвариант: `segments.iter().map(len).sum() == payload.len()`. Он проверяется для
всех 11 профилей в `plan::tests::every_plan_round_trips`. Это защищает от
повреждения потока при любой стратегии.

## Профили

| id | Метод | Позиция |
|---|---|---|
| `general` | fake + split | 1 |
| `alt1` | multisplit | 681 |
| `alt2` | fake + multisplit | 652 |
| `alt3` | host fake split | mid-SLD |
| `alt4` | syndata + multidisorder | SNI end |
| `alt5` | fake + badseq | 1 |
| `alt6` | fake + fake split | 664 |
| `alt7` | multisplit + timestamp | 568 |
| `alt8` | fake + multisplit (media) | 679 |
| `alt9` | любой протокол | 1 |
| `alt10` | multisplit | mid-SLD |

Профили — данные (`presets.rs`), а не ветвления в коде. Добавление стратегии не
требует изменения движка.

## SNI-парсер

Поддерживается один record, ClientHello, extensions, `server_name`. Любое
нарушение границ возвращает `None`. Тест `rejects_malformed_tls` проверяет
обрезанные и выходящие за буфер длины.

## Локальный шейпер

`DpiTransport` поднимает SOCKS5 на `127.0.0.1:1081` (по умолчанию), читает первый
блок до 4096 байт, применяет план и затем переходит в обычный relay. End-to-end
тест поднимает echo-сервер, проходит SOCKS5 и сверяет байты.

## Ограничения

- Нет TUN и прав на изменение пакетов.
- `seq_overlap` не дублирует байты в потоке: это сделало бы поток
  некорректным. Перекрытие применяется только пакетным слоем.
- UDP/QUIC shaping не реализован.
