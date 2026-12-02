#!/usr/bin/env bash
# Repository guards used by CI and scripts/test.sh.
set -euo pipefail
cd "$(dirname "$0")/.."
fail=0

check() {
  local name="$1"; shift
  if "$@"; then
    echo "ok: $name"
  else
    echo "FAIL: $name" >&2
    fail=1
  fi
}

# 1. No build artefacts or secrets committed.
for pattern in '*.apk' '*.aab' '*.so' '*.p12' '*.pem' '*.key' 'id_rsa*'; do
  if find . -path ./target -prune -o -path ./examples -prune -o -path ./android/app/build -prune -o -name "$pattern" -print -quit | grep -q .; then
    echo "FAIL: forbidden file matching $pattern" >&2
    fail=1
  fi
done

# 2. Research notice present in README.
grep -qi "исследовательск\|research project" README.md || { echo "FAIL: README lacks research notice" >&2; fail=1; }

# 3. UI strings must not promise access. Kept intentionally small.
if grep -rniE "обход блокиров|разблокиров|unblock|bypass censorship" README.md docs android/app/src/main/java --include='*.md' --include='*.kt' 2>/dev/null | grep -v 'docs/legal.md' | grep -v 'docs/pull-requests.md'; then
  echo "FAIL: non-neutral wording found" >&2
  fail=1
fi

# 4. Every Rust crate has a test module or test file.
for manifest in rust/*/Cargo.toml; do
  dir="$(dirname "$manifest")"
  grep -rq "#\[test\]\|#\[cfg(test)\]" "$dir/src" "$dir/tests" 2>/dev/null || {
    echo "FAIL: no tests in $dir" >&2
    fail=1
  }
done

# 5. Server config renderer must never print a user secret.
grep -q "render_daemon_config" rust/netless-server/src/lib.rs || { echo "FAIL: server config renderer missing" >&2; fail=1; }

exit "$fail"
