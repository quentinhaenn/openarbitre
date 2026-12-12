#!/usr/bin/env bash
# Builds the interface into crates/web/dist (not committed; ST-89), then refreshes the served copy when the release binary exists.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root/crates/web/ui"
npm ci --ignore-scripts && npm run build
if [ -x "$root/target/release/arbitre" ]; then
  echo "build-ui: refreshing the served copy with 'arbitre serve install'"
  "$root/target/release/arbitre" serve install --web "$root/crates/web/dist"
else
  echo "build-ui: target/release/arbitre not found; served copy not refreshed (build the binary, then run 'arbitre serve install')"
fi
