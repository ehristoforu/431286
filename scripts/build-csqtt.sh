#!/usr/bin/env bash
set -euo pipefail
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
GO_DIR="$ROOT_DIR/go/csqtt-client"
ABI="${1:-arm64-v8a}"
case "$ABI" in
  arm64-v8a) GOARCH=arm64 ;;
  armeabi-v7a) GOARCH=arm ;;
  x86_64) GOARCH=amd64 ;;
  *) echo "unsupported ABI $ABI" >&2; exit 1 ;;
esac
OUT="$ROOT_DIR/android/app/src/main/jniLibs/$ABI/libcsqtt.so"
mkdir -p "$(dirname "$OUT")"
cd "$GO_DIR"
CGO_ENABLED=0 GOOS=android GOARCH="$GOARCH" go build -trimpath -ldflags="-s -w -checklinkname=0" -o "$OUT" .
echo "built $OUT"
