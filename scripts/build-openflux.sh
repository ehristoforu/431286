#!/usr/bin/env bash
set -euo pipefail
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
GO_DIR="$ROOT_DIR/go/openflux"
ABI="${1:-arm64-v8a}"
API_LEVEL="${ANDROID_NATIVE_API_LEVEL:-29}"
NDK_DIR="${ANDROID_NDK_HOME:-${ANDROID_NDK_ROOT:-}}"
case "$ABI" in
  arm64-v8a) GOARCH=arm64; CC_NAME=aarch64-linux-android ;;
  armeabi-v7a) GOARCH=arm; CC_NAME=armv7a-linux-androideabi ;;
  x86_64) GOARCH=amd64; CC_NAME=x86_64-linux-android ;;
  *) echo "unsupported ABI $ABI" >&2; exit 1 ;;
esac
CC="$NDK_DIR/toolchains/llvm/prebuilt/linux-x86_64/bin/${CC_NAME}${API_LEVEL}-clang"
OUT="$ROOT_DIR/android/app/src/main/jniLibs/$ABI/libopenflux.so"
mkdir -p "$(dirname "$OUT")"
cd "$GO_DIR"
CXX="$NDK_DIR/toolchains/llvm/prebuilt/linux-x86_64/bin/${CC_NAME}${API_LEVEL}-clang++"
CGO_ENABLED=1 GOOS=android GOARCH="$GOARCH" CC="$CC" CXX="$CXX" \
  CGO_LDFLAGS="-Wl,-rpath,/system/lib64 -Wl,-rpath,/vendor/lib64" \
  go build -trimpath -ldflags="-s -w -linkmode external -extldflags '-Wl,-rpath,/system/lib64 -Wl,-rpath,/vendor/lib64' -checklinkname=0" \
  -o "$OUT" .
echo "built $OUT"
