# Contributing

Спасибо за интерес. Проект исследовательский: ценится воспроизводимость,
нейтральные формулировки и маленькие проверяемые изменения.

## Быстрый старт

```bash
git clone https://github.com/netless/netless.git
cd netless
./scripts/test.sh
```

Android:

```bash
cd android
./gradlew :app:compileDebugKotlin
```

## Что можно улучшить без риска

- тесты на существующие парсеры;
- документацию с примерами;
- локализацию RU/EN;
- обработку ошибок без изменения сетевой семантики;
- новые профили на базе существующих примитивов.

## Новый протокол

Прочитайте [`docs/adding-a-transport.md`](docs/adding-a-transport.md). Кратко:
отдельный crate, реализация `Transport`, регистрация в CLI/JNI, UI-профиль,
тесты, запись в `docs/status.md`.

## Стиль

- Rust: `cargo fmt`, clippy без предупреждений, `?` вместо `unwrap` на внешних
  данных.
- Kotlin: официальный стиль, без новых зависимостей без причины.
- C++: C++17, `-Wall -Wextra -Werror`, без исключений в горячем пути.
- Комментарии только про «почему», а не «что».

## Коммиты

Conventional Commits:

```text
feat(dpi): add alt10 profile
fix(tg): reject zero DC
docs: clarify research scope
test(lte): cover worker overflow
```

## Pull request

1. Заполните шаблон.
2. Убедитесь, что CI зелёный.
3. Один PR — одна тема.
4. Не добавляйте бинарники и секреты.

Правила и авто-проверки: [`docs/pull-requests.md`](docs/pull-requests.md).

## Безопасность

Не открывайте публичный issue об уязвимости. См. [`SECURITY.md`](SECURITY.md).

## Лицензия вклада

Отправляя PR, вы соглашаетесь с Apache-2.0 и подтверждаете, что у вас есть право
на этот код.
