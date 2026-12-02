#!/usr/bin/env bash
# Local gate: mirrors the CI rust + native jobs without touching Android.
set -euo pipefail
cd "$(dirname "$0")/.."

echo "== rustfmt =="
cargo fmt --all -- --check

echo "== clippy =="
cargo clippy --workspace --all-targets

echo "== rust tests =="
cargo test --workspace

echo "== native tests =="
make -C native test

echo "== release build =="
cargo build --release -p netless-cli

echo "== guards =="
./scripts/guards.sh

echo "all local checks passed"
