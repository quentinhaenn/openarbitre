#!/usr/bin/env bash
# Builds the interface into crates/web/dist (not committed; ST-89), then refreshes the served copy when the release binary exists.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root/crates/web/ui"
npm ci --ignore-scripts && npm run build
if [ -x "$root/target/release/anvil" ]; then
  echo "build-ui: refreshing the served copy with 'anvil serve install'"
  "$root/target/release/anvil" serve install --web "$root/crates/web/dist"
else
  echo "build-ui: target/release/anvil not found; served copy not refreshed (build the binary, then run 'anvil serve install')"
fi
