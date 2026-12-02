# Тестирование

## Уровни

| Уровень | Где | Что доказывает |
|---|---|---|
| Unit | `#[cfg(test)]` в каждом crate | парсеры, границы, ошибки |
| Integration | `netless-dpi::engine::tests`, JNI tests | реальный loopback-обмен |
| Native | `native/tests/self_test.cpp` | SNI, split, checksum, DNS |
| Android | `compileDebugKotlin`, будущие UI-тесты | сборка и типы |
| CI | `.github/workflows/ci.yml` | всё выше на каждом PR |

## Обязательные негативные сценарии

- DPI: обрезанный TLS, неверные длины, пустой payload.
- MTProto: неверный секрет, DC=0, короткий пакет.
- DNS: HTTP URL, user-info в URL, короткий ответ.
- Clash: висячая ссылка группы, порт 0, отсутствующий ключ WireGuard.
- LTE: worker > 100, битая room-ссылка, MTU вне диапазона.
- Server: инъекция в host, дубль пользователя, секрет в daemon config.

## Правило регрессии

Тест считается доказательством, если при удалении проверяемой строки он падает.
Тест, который проходит всегда, удаляется или переписывается.

## Локальный прогон

```bash
./scripts/test.sh
```

Скрипт запускает:

1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets`
3. `cargo test --workspace`
4. `make -C native test`
5. `cargo build --release -p netless-cli`

Android-сборка вынесена в отдельную команду, потому что требует SDK:

```bash
cd android && ./gradlew :app:compileDebugKotlin
```

## CI

`ci.yml` содержит четыре job-а:

- `rust`: fmt, clippy, test, release build;
- `native`: `make test`;
- `android`: JDK 17, SDK 35, `assembleDebug`, artifact;
- `guards`: проверка, что в репозитории нет `.so`, APK, ключей и больших
  бинарников; проверка нейтральных формулировок в README.

## Чего тесты не доказывают

- работу в конкретной сети;
- совместимость с конкретным оператором;
- безопасность сторонних relay;
- корректность чужих реализаций протокола.

Эти утверждения не делаются ни в UI, ни в README.
