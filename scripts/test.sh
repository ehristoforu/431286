#!/usr/bin/env bash
# Local gate for the Go engine and Android app.
set -euo pipefail
cd "$(dirname "$0")/.."

echo "== go vet =="
(cd go/wdtt-client && go vet ./...)

echo "== go test =="
(cd go/wdtt-client && go test ./...)

echo "== go build =="
(cd go/wdtt-client && go build -trimpath -o /tmp/netless-wdtt .)

echo "== guards =="
./scripts/guards.sh

echo "all local checks passed"
