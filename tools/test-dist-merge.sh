#!/usr/bin/env bash
# Hand-run test of the dist merge driver (ST-73): throwaway repos under target/, never this clone's config.
# Needs crates/web/ui/node_modules (npm ci --ignore-scripts). Usage: tools/test-dist-merge.sh
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
ui=crates/web/ui dist=crates/web/dist
[ -x "$root/$ui/node_modules/.bin/vite" ] || { echo "need $ui/node_modules: npm ci --ignore-scripts" >&2; exit 2; }
T=$root/target/dist-merge-test
rm -rf "$T" && mkdir -p "$T/base"
ok() { echo "ok   $*"; }
bad() { echo "FAIL $*" >&2; exit 1; }
g() { git -C "$1" "${@:2}"; }

# Base repo: this tree's interface sources, build and tools, on branches a and b.
(cd "$root" && git ls-files -co --exclude-standard -- crates/web tools .gitattributes | tar -cf - -T -) | tar -xf - -C "$T/base"
b=$T/base
g "$b" init -q -b main
g "$b" config user.email t@example.org
g "$b" config user.name t
ln -s "$root/$ui/node_modules" "$b/$ui/node_modules"
echo "node_modules" >>"$b/.git/info/exclude" # the ui .gitignore only matches a directory, not this symlink
build() { (cd "$1/$ui" && ./node_modules/.bin/tsc --noEmit && ./node_modules/.bin/vite build) >/dev/null; }
g "$b" add -A && g "$b" commit -qm base
for s in a b; do
  g "$b" switch -qc $s main
  if [ $s = a ]; then { echo "console.log('side-a')"; cat "$b/$ui/src/main.tsx"; } >"$b/main.new" && mv "$b/main.new" "$b/$ui/src/main.tsx"
  else echo "console.log('side-b')" >>"$b/$ui/src/main.tsx"; fi
  build "$b"
  g "$b" commit -qam "side $s"
done
g "$b" switch -q a

# scenario <name> <configure 0|1> <node_modules 0|1>: copy the base, merge b into a.
merge() {
  cp -R "$b" "$T/$1"
  [ "$2" = 1 ] && "$T/$1/tools/setup-dist-merge.sh" >/dev/null
  [ "$3" = 1 ] || rm "$T/$1/$ui/node_modules"
  g "$T/$1" merge --no-edit b >"$T/$1.log" 2>&1 && return 0 || return 1
}

# 1. Driver on: clean merge; dist equals a fresh build of the merged sources and has both changes.
merge on 1 1 || { cat "$T/on.log" >&2; bad "merge with the driver should succeed"; }
grep -q side-a "$T/on/$dist/assets/index.js" && grep -q side-b "$T/on/$dist/assets/index.js" || bad "merged build lacks a side"
cp -R "$T/on/$dist" "$T/on-merged-dist"
build "$T/on"
diff -r "$T/on-merged-dist" "$T/on/$dist" >/dev/null || bad "merged dist differs from a fresh build"
[ -z "$(g "$T/on" status --porcelain -- "$dist")" ] || bad "dist not committed as rebuilt"
ok "driver on: merge succeeds, dist equals a fresh build"

# 2. Driver on, no node_modules: conflict, never one side kept silently.
if merge nonode 1 0; then bad "merge without node_modules should conflict"; fi
[ -n "$(g "$T/nonode" ls-files -u -- "$dist")" ] || bad "dist not left in conflict"
grep -q "no $ui/node_modules" "$T/nonode.log" || bad "no explanation of the refusal"
ok "no node_modules: conflict"

# 3. Driver not configured: plain merge, conflicts on dist as before.
if merge off 0 1; then bad "unconfigured clone should conflict as before"; fi
[ -n "$(g "$T/off" ls-files -u -- "$dist")" ] || bad "dist not left in conflict"
ok "no config: plain merge conflict"

rm -rf "$T"
echo "all passed"
