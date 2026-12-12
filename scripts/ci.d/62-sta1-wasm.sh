#!/usr/bin/env bash
# Check: wasm32 build of the browser-side crates; absent crates are skipped (RG-STA1-13.1).
set -uo pipefail
rc=0
for c in anvil-core anvil-memory anvil-plan; do
  cargo pkgid -p "$c" >/dev/null 2>&1 || { echo "wasm: $c absent, skipped"; continue; }
  cargo build --locked -p "$c" --target wasm32-unknown-unknown || rc=1
done
exit $rc
