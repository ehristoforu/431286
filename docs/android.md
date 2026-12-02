# Android-приложение

## Стек

- Kotlin 2.0, Jetpack Compose, Material 3;
- minSdk 29 (hev-socks5-tunnel AAR), targetSdk 35, JDK 17;
- JNI-мост к Rust (`libnetless_jni.so`);
- JSch для SSH-действий PUSH.

## Тема

`ui/theme/Theme.kt`:

- фиксированная чёрно-белая палитра (`Ink`, `Paper`, `Line`);
- крупная типографика, отрицательный tracking у заголовков;
- скругления 10–36 dp;
- никакого dynamic color: внешний вид одинаков на всех устройствах.

Material 3 Expressive в текущей стабильной ветке Compose недоступен как единый
компонент, поэтому выразительность собрана из формы, масштаба и контраста
средствами M3. При обновлении Compose до версии с `MaterialExpressiveTheme`
тема заменяется в одном файле.

## Локализация

`ui/I18n.kt` содержит `Language` и `LocalStrings`. Каждый экран вызывает
`LocalStrings.current.t("русский", "english")`. Переключатель RU/EN находится в
шапке. Системные строки приложения продублированы в `values/` и `values-ru/`.

## Навигация

Семь вкладок: DPI, TG, DNS, Wi-Fi, LTE, PUSH, UPDATE. `ScrollableTabRow`
позволяет сохранить крупные подписи на узких экранах. Состояние экрана живёт в
`AppViewModel`, поэтому поворот не сбрасывает введённые значения.

## JNI

`engine/NativeEngine.kt`:

- загружает библиотеку в `init`, при ошибке переходит на встроенный каталог;
- все внешние методы возвращают JSON;
- ошибки имеют код `E_*`;
- `start` возвращает токен, `stop` принимает токен.

Сборка `.so`:

```bash
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 build -p netless-jni --release
mkdir -p android/app/src/main/jniLibs/arm64-v8a
cp target/aarch64-linux-android/release/libnetless_jni.so android/app/src/main/jniLibs/arm64-v8a/
```

Если `.so` нет, приложение запускается, показывает каталоги и возвращает
`E_NATIVE` при попытке старта. Это ожидаемое поведение preview-сборки.

## SSH

`engine/SshRunner.kt` выполняет только команду, полученную из
`NativeEngine.sshCommand`, либо проверяемый скрипт через `sudo bash -s`.
Пароль не сохраняется. Установка требует подтверждения пользователя.

## Сборка

```bash
cd android
./gradlew :app:assembleDebug
```

APK: `android/app/build/outputs/apk/debug/app-debug.apk`.

## Preview APK по adb

Каждый push в `main` публикует APK в
[pre-releases](https://github.com/ehristoforu/431286/releases). Имя файла:
`netless-preview-<sha>.apk`.

```bash
adb devices
adb install -r netless-preview-<sha>.apk
adb shell am start -n io.netless.app.debug/io.netless.app.MainActivity
adb logcat --pid=$(adb shell pidof io.netless.app.debug)
```

Без кабеля:

```bash
adb pair <ip>:<port>
adb connect <ip>:<port>
adb install -r netless-preview-<sha>.apk
```

## Ограничения

- VPN использует `VpnService` + `hev-socks5-tunnel` (MIT) + локальный SOCKS5.
  Собственный процесс исключён из VPN-маршрута, чтобы upstream не зацикливался.
- Есть foreground service для VPN и SOCKS-режима.
- Проверка на реальном устройстве обязательна: TUN, DNS и UDP зависят от прошивки.
- Нет QR-импорта и sharing-интентов.
