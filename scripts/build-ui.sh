#!/usr/bin/env bash
# Builds the interface into crates/web/dist (not committed; ST-89).
set -euo pipefail
cd "$(dirname "$0")/../crates/web/ui"
npm ci --ignore-scripts && npm run build
