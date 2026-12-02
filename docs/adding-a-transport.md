# Как добавить транспорт

Цель: новый протокол добавляется одним crate, без правок в чужих модулях и без
спецслучаев в UI.

## 1. Создайте crate

```bash
cargo new --lib rust/netless-myproto
```

`rust/netless-myproto/Cargo.toml`:

```toml
[package]
name = "netless-myproto"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
netless-core.workspace = true
serde.workspace = true
```

Добавьте crate в `members` корневого `Cargo.toml` и в
`[workspace.dependencies]`:

```toml
netless-myproto = { path = "rust/netless-myproto" }
```

## 2. Реализуйте контракт

```rust
use netless_core::transport::*;
use netless_core::{TransportConfig, Result, Error};

pub struct MyTransport;

impl Transport for MyTransport {
    fn info(&self) -> TransportInfo {
        TransportInfo {
            id: "myproto".into(),
            name: "My protocol".into(),
            family: Family::Lte,          // выберите существующую семью
            summary: "One sentence, neutral wording.".into(),
            capabilities: vec![Capability::Tcp, Capability::Udp],
            experimental: true,
            usage_note: "Requires a relay you control.".into(),
        }
    }

    fn validate(&self, config: &TransportConfig) -> Result<()> {
        config.deny_unknown(&["server", "port"])?;
        let _ = config.required_str("server")?;
        let port = config.u16("port", 443)?;
        if port == 0 {
            return Err(Error::Protocol("port must be non-zero".into()));
        }
        Ok(())
    }

    fn start(
        &self,
        config: &TransportConfig,
        options: &StartOptions,
    ) -> Result<std::sync::Arc<dyn RunningTransport>> {
        self.validate(config)?;
        // Верните handle, который умеет status() и stop().
        todo!()
    }
}
```

Правила:

- `validate` не ходит в сеть и не читает файлы;
- `start` возвращается быстро, работа уходит в поток;
- никаких паник на пользовательских данных;
- в `info().id` — стабильная строка, по ней UI хранит выбор;
- секреты не попадают в `Display` и события.

## 3. Зарегистрируйте

CLI (`rust/netless-cli/src/main.rs`) и JNI (`rust/netless-jni/src/lib.rs`):

```rust
registry.register(std::sync::Arc::new(netless_myproto::MyTransport))?;
```

Если это профиль LTE-семейства, добавьте запись в
`netless_lte::profiles::profiles()` и используйте `LteTransport`.

## 4. Добавьте тесты

Минимум четыре:

1. валидная конфигурация проходит;
2. неизвестное поле отклоняется;
3. граничное значение (0, максимум, пустая строка) отклоняется;
4. wire-формат делает round-trip или детерминированный разбор.

Негативный тест обязателен. Если протокол имеет криптографию, добавьте тест на
неверный ключ и на усечённый пакет.

## 5. UI

- добавьте профиль в каталог, который читает экран;
- не добавляйте новых экранов без необходимости;
- строка `usage_note` должна быть нейтральной;
- статус показывайте только из `RunningTransport::status()`.

## 6. Документация

- `docs/protocols/myproto.md`: контракт, инварианты, ограничения;
- `docs/status.md`: честный статус;
- `README.md`: одна строка в таблице разделов, если это новая семья.

## 7. Pull request

Заполните шаблон, приложите:

- вывод `cargo test --workspace`;
- вывод `cargo clippy --workspace --all-targets`;
- тест на негативный сценарий;
- подтверждение, что нет чужих серверов и секретов в коде.

## Чек-лист ревьюера

- [ ] нет `unwrap()` на внешних данных;
- [ ] все длины проверены;
- [ ] нет сетевых вызовов в `validate`;
- [ ] секреты редактируются;
- [ ] тест падает, если убрать проверку;
- [ ] формулировки нейтральны;
- [ ] статус в документации соответствует коду.
