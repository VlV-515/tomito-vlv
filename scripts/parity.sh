#!/usr/bin/env bash
# Compares the Rust logic with the original Swift code of version 1, step by step.
# Usage: parity.sh [sequences]
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WORK="$ROOT_DIR/target/parity"
DOMAIN="tomito-parity"
mkdir -p "$WORK"
cd "$ROOT_DIR"
trap 'defaults delete "$DOMAIN" >/dev/null 2>&1 || true' EXIT

cat legacy/swift/Sources/TomitoVLv/App/TimerState.swift scripts/parity/harness.swift > "$WORK/all.swift"
swiftc -O -suppress-warnings -parse-as-library -swift-version 5 "$WORK/all.swift" -o "$WORK/$DOMAIN" & SWIFT=$!
cargo build -q --release -p tomito-core --examples
wait "$SWIFT"

echo "Timer:"
target/release/examples/parity "${1:-200}" > "$WORK/steps.txt"
"$WORK/$DOMAIN" replay < "$WORK/steps.txt"

echo "Texts of version 1 that changed:"
"$WORK/$DOMAIN" texts > "$WORK/texts.json"
python3 -I - "$WORK/texts.json" src/lib/texts.json <<'PY'
import json, sys
old, new = (json.load(open(path)) for path in sys.argv[1:])
for language, texts in old.items():
    for key, value in texts.items():
        if new[language][key] != value:
            print(f"  {language} {key}: {value!r} is now {new[language][key]!r}")
PY

echo "Bugs of version 1:"
"$WORK/$DOMAIN" bugs | sed 's/^/  /'

if [[ -d crates/macos ]] && grep -q crates/macos Cargo.toml; then
  echo "Preferences written by version 1:"
  "$WORK/$DOMAIN" store
  cargo run -q --release -p tomito-macos --example read_v1 -- "$DOMAIN"
fi
