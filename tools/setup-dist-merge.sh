#!/usr/bin/env bash
# Run once per clone (ST-73): turns on the dist merge driver declared in .gitattributes.
set -euo pipefail
cd "$(dirname "$0")/.."
git config merge.arbitre-dist.name "Rebuild crates/web/dist from the merged sources"
git config merge.arbitre-dist.driver "tools/dist-merge-driver.sh %O %A %B %P"
echo "dist merge driver enabled in $PWD (needs crates/web/ui/node_modules: npm ci --ignore-scripts)"
