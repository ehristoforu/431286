# Netless

**WDTT research client: Go engine · Kotlin/Compose Android UI.**

> Research project. It studies transport behaviour and is not a service. Use it
> in compliance with applicable law and network policies.

## Current state

The app is focused on WDTT. The Go client is vendored from the open qWDTT
project, built for Android as `libclient.so`, and controlled by the Kotlin UI.

| Part | Language | State |
|---|---|---|
| WDTT engine | Go (`go/wdtt-client`) | runs as a separate process, SOCKS5 mode |
| Android UI | Kotlin + Compose | connect, profile import, servers, logs, settings |
| Server install | Kotlin + SSH | Ubuntu 22.04 installer and user management |
| DPI / Telegram / DNS | removed from UI and autostart | code deleted |
| CSQTT / OpenFlux | not integrated yet | next engines |

## Build

```bash
cd go/wdtt-client
go test ./...
go build -trimpath -o /tmp/netless-wdtt .

cd ../../android
./gradlew :app:assembleDebug
```

The Android APK needs the Go binary for the target ABI:

```bash
./scripts/build-native-libs.sh
```

Requirements for that script: Go 1.25+, Android NDK, `ANDROID_NDK_HOME`.

## CI

Every push to `main` builds the Go client for `arm64-v8a`, `armeabi-v7a`,
`x86_64`, assembles the APK, and publishes a GitHub pre-release:
`preview-<run>-<sha>`.

## Layout

```text
go/wdtt-client/      vendored WDTT Go client (GPL-3.0)
android/             Kotlin Material 3 app
scripts/             Go Android build, installer, guards
docs/                protocol and usage notes
```

## License

The repository is Apache-2.0 except `go/wdtt-client`, which is GPL-3.0 and keeps
its own `LICENSE`. See `NOTICE`.
