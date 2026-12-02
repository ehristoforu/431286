#!/usr/bin/env bash
set -euo pipefail
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
mkdir -p "$ROOT_DIR/android/app/src/main/assets"
cd "$ROOT_DIR/go/wdtt-server"
GOOS=linux GOARCH=amd64 CGO_ENABLED=0 go build -trimpath -ldflags="-s -w" -o "$ROOT_DIR/android/app/src/main/assets/wdtt-server" ./server
cp deploy.sh "$ROOT_DIR/android/app/src/main/assets/deploy.sh"
echo "built server asset"
