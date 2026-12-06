#!/usr/bin/env bash
# Check: the committed interface build equals its sources (ST-46; decision ST-45). Runs only when the interface changes.
set -uo pipefail
ui=crates/web/ui
if git diff --quiet "$CI_BASE...$CI_HEAD" -- "$ui" crates/web/dist; then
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
(cd "$ui" && npm ci --ignore-scripts && npm test && npm run build) || exit 1
if ! git diff --exit-code -- crates/web/dist || [ -n "$(git status --porcelain -- crates/web/dist)" ]; then
  echo "63-st46-web-build : crates/web/dist differs from its sources. Rebuild: (cd crates/web/ui && npm ci && npm run build), then commit it." >&2
  exit 1
fi
