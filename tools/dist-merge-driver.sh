#!/usr/bin/env bash
# Merge driver for crates/web/dist/** (ST-73): rebuild from the merged crates/web/ui, or answer "conflict".
# Args: %O %A %B %P. Design: .ctdd/stories/ST-73/01_story.md.
set -euo pipefail
dest=$2 path=$4
ui=crates/web/ui dist=crates/web/dist drv=arbitre-dist
fail() { echo "dist merge driver: $* (resolve by hand: rebuild dist)" >&2; exit 1; }

# Git hands the merged commit over as GITHEAD_<sha>=<name>; other operations (rebase, cherry-pick) are not supported.
case "${GIT_REFLOG_ACTION:-}" in merge*|pull*) ;; *) fail "only 'git merge' is supported" ;; esac
[ -d "$(git rev-parse --git-dir)/rebase-merge" ] && fail "only 'git merge' is supported"
theirs=$(env | sed -n 's/^GITHEAD_\([0-9a-f]*\)=.*/\1/p' | grep -vx "$(git rev-parse HEAD)" || true)
[ "$(wc -w <<<"$theirs")" -eq 1 ] || fail "cannot tell which commit is merged"
# Merged sources are not in the work tree yet: merge the two commits in memory (driver off, no recursion).
out=$(git -c "merge.$drv.driver=false" merge-tree --write-tree --name-only HEAD "$theirs" || true)
tree=${out%%$'\n'*}
git cat-file -e "$tree^{tree}" 2>/dev/null || fail "cannot merge the two sides in memory"
if sed '1d;/^$/,$d' <<<"$out" | grep -q "^$ui/"; then fail "$ui conflicts"; fi
uitree=$(git rev-parse "$tree:$ui")

cache=$(git rev-parse --git-path arbitre-dist-cache)
if [ ! -d "$cache/$uitree/dist" ]; then # one build per merge: keyed by the merged sources
  [ -x "$ui/node_modules/.bin/vite" ] || fail "no $ui/node_modules (run: npm ci --ignore-scripts)"
  git show "$tree:$ui/package-lock.json" | cmp -s - "$ui/package-lock.json" || fail "dependencies changed (run: npm ci)"
  mkdir -p "$cache"
  work=$(mktemp -d "$cache/work.XXXXXX")
  git archive "$uitree" --prefix="$ui/" | tar -x -C "$work"
  ln -s "$PWD/$ui/node_modules" "$work/$ui/node_modules"
  (cd "$work/$ui" && ./node_modules/.bin/tsc --noEmit && ./node_modules/.bin/vite build) >&2 || fail "build failed"
  find "$cache" -mindepth 1 -maxdepth 1 ! -path "$work" -exec rm -rf {} +
  mkdir "$cache/$uitree" && mv "$work/$dist" "$cache/$uitree/dist"
  rm -rf "$work"
fi
src=$cache/$uitree/dist/${path#"$dist"/}
[ -f "$src" ] || fail "the build has no $path"
cp "$src" "$dest"
