# PUSH: сервер на Ubuntu 22.04

## Что делает PUSH

PUSH — это раздел приложения и библиотека `netless-server`. Он:

1. хранит профиль VPS (host, port, user, auth, версия);
2. ведёт список пользователей и их секретов;
3. генерирует `users.conf` и `server.toml`;
4. строит argv для SSH без интерполяции shell-строк;
5. содержит проверяемый установщик systemd.

PUSH **не** является хостингом и не содержит чужих серверов. Пользователь
устанавливает relay на собственный VPS.

## Требования

- Ubuntu 22.04 LTS;
- root или sudo;
- открытый SSH;
- один свободный порт под выбранный метод.

## Установка из приложения

1. Заполните host, port, user и пароль SSH.
2. Нажмите «Установить сервер».
3. Приложение выполнит `sudo bash -s` и передаст скрипт в stdin.
4. Скрипт создаст `/etc/netless`, пользователя `netless`,
   `/etc/systemd/system/netless.service` и включит сервис.

Пароль используется только в памяти SSH-сессии и не записывается в
`SharedPreferences`.

## Установка вручную

```bash
scp scripts/install-server.sh root@HOST:/tmp/netless-install.sh
ssh root@HOST 'sudo bash /tmp/netless-install.sh'
```

Скрипт отказывается работать не на 22.04 и без root. Он не скачивает бинарники
из интернета: путь `/usr/local/bin/netless-server` должен быть предоставлен
пакетом.

## Пользователи

`ServerState::add_user` создаёт 24-байтный секрет, `rotate_secret` заменяет его
без возможности восстановить старый, `remove_user` удаляет запись. В
`users.conf` попадают только включённые пользователи:

```text
alice:9f2c...
bob:41aa...
```

`server.toml` содержит методы, порты и ревизию, но **никогда** не содержит
секреты пользователей.

## SSH-команды

| Action | Команда |
|---|---|
| Install | `sudo netless install --yes` |
| Restart | `sudo systemctl restart netless` |
| Update | `sudo netless update --yes` |
| Remove | `sudo netless uninstall --yes` |
| Status | `systemctl status netless --no-pager` |
| Logs | `journalctl -u netless -n 80 --no-pager` |

`ssh_argv` проверяет host/user по белому списку и возвращает массив аргументов,
а не строку. `Remove` помечен `is_destructive()`; UI показывает подтверждение.

## systemd-жёсткость

Юнит включает:

- `NoNewPrivileges=true`
- `PrivateTmp=true`
- `ProtectSystem=strict`
- `ProtectHome=true`
- `ReadWritePaths=/var/lib/netless`

## Ограничения текущей версии

- Демон relay не входит в сборку; установщик создаёт unit для будущего
  бинарника.
- Обновление реализовано как фиксированная команда, а не загрузка артефакта.
- Ключи SSH в UI пока не поддерживаются; библиотека уже принимает
  `SshAuth::PrivateKey`.
