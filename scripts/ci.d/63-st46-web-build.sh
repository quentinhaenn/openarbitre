#!/usr/bin/env bash
# Check: the interface installs, passes its tests and builds (ST-46; ST-89: the build is not committed). Runs only when the interface changes.
set -uo pipefail
ui=crates/web/ui
if git diff --quiet "$CI_BASE...$CI_HEAD" -- "$ui"; then
  echo "63-st46-web-build : interface unchanged, skipped"
  exit 0
fi
. scripts/tools.env
node_major=$(node -p 'process.versions.node.split(".")[0]' 2>/dev/null || echo none)
if [ "$node_major" != "$NODE_MAJOR" ]; then
  echo "63-st46-web-build : node $node_major instead of $NODE_MAJOR" >&2
  exit 1
fi
# ignore-scripts is also set in crates/web/ui/.npmrc; the flag keeps the check safe if that file changes.
(cd "$ui" && npm ci --ignore-scripts && npm test && npm run build)
