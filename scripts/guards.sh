#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
fail=0

for pattern in '*.apk' '*.aab' '*.p12' '*.pem' '*.key' 'id_rsa*'; do
  if find . -path ./target -prune -o -path ./examples -prune -o -path ./android/app/build -prune -o -name "$pattern" -print -quit | grep -q .; then
    echo "FAIL: forbidden file matching $pattern" >&2
    fail=1
  fi
done

grep -qi "research\|исследовательск" README.md || { echo "FAIL: README lacks research notice" >&2; fail=1; }
grep -q "go 1.25" go/wdtt-client/go.mod || { echo "FAIL: Go engine version" >&2; fail=1; }
grep -q "wdtt-client" scripts/build-go-lib.sh || { echo "FAIL: Go build script" >&2; fail=1; }

if grep -rniE "обход блокиров|разблокиров|unblock|bypass censorship" README.md docs android/app/src/main/java --include='*.md' --include='*.kt' 2>/dev/null | grep -v 'docs/legal.md' | grep -v 'docs/pull-requests.md'; then
  echo "FAIL: non-neutral wording found" >&2
  fail=1
fi

exit "$fail"
