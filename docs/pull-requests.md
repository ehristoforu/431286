# Правила pull request

## Что принимается

- новый транспорт отдельным crate с тестами;
- исправление с воспроизводимым тестом;
- улучшение документации без изменения смысла;
- UI-правка с сохранением локализации RU/EN;
- оптимизация с замером до/после.

## Что не принимается

- чужие серверы, ключи, токены, персональные данные;
- отключение тестов или `#[ignore]` без объяснения;
- `unwrap()` на внешних данных;
- сетевые вызовы в `validate`;
- агрессивные формулировки в UI/README;
- бинарники, APK, `.so`, архивы;
- зависимости «на всякий случай».

## Обязательный чек-лист автора

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets`
- [ ] `cargo test --workspace`
- [ ] `make -C native test`
- [ ] `cd android && ./gradlew :app:compileDebugKotlin` (если менялся Android)
- [ ] новый код имеет негативный тест
- [ ] секреты не попадают в логи и фикстуры
- [ ] `docs/status.md` обновлён
- [ ] формулировки нейтральны
- [ ] нет новых бинарных файлов

## Автоматические проверки

| Проверка | Workflow | Блокирует merge |
|---|---|---|
| fmt | `ci.yml / rust` | да |
| clippy (warnings reviewed) | `ci.yml / rust` | да |
| unit/integration tests | `ci.yml / rust` | да |
| C++ self-test | `ci.yml / native` | да |
| Android compile + APK | `ci.yml / android` | да |
| guard-скрипт | `ci.yml / guards` | да |
| лицензия заголовков | `guards` | предупреждение |

## Процесс ревью

1. Автор открывает PR по шаблону и заполняет все пункты.
2. CI должен быть зелёным.
3. Один maintainer проверяет архитектуру и тесты.
4. Для нового протокола нужен второй ревьюер с опытом в этой области.
5. Merge — squash, сообщение в Conventional Commits.

## Шаблон сообщения коммита

```text
feat(lte): add turn endpoint parser

- parse turn/turns URLs with IPv6 literals
- reject zero port and unknown transport
- cover valid/invalid cases
```

Типы: `feat`, `fix`, `docs`, `test`, `refactor`, `chore`, `security`.

## Спорные изменения

Если изменение меняет сетевую семантику, сначала откройте issue с описанием
инвариантов и тестов. PR без обсуждения может быть закрыт.
