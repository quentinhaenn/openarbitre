#!/usr/bin/env bash
# Seeds the knowledge base from knowledge.tsv; idempotent (ST-68, .ctdd/stories/ST-68/01_story.md).
# A piece's key is the tag line `[seed:<file>#<section>]` that opens its statement. Per piece:
# absent -> assert; same statement -> nothing (confirm if its file changed); else -> correct.
set -euo pipefail

PROJECT=${PROJECT:-openarbitre}                # scope of the `project` rows
GLOBAL_SCOPE=${GLOBAL_SCOPE:-global:personal}  # scope of the `global` rows (arbitrations.md, A-1)
ARBITRE=${ARBITRE:-arbitre}
here=$(cd "$(dirname "$0")" && pwd)
REPO=${REPO:-$(git -C "$here" rev-parse --show-toplevel)}  # the repository path as declared
MAX=1700                                       # body characters per piece (statement limit: 2,000)

cd "$REPO"  # the evidence of a piece (file fingerprints) is read in the writer's working copy
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
created=0 corrected=0 confirmed=0 unchanged=0

# sections <file> <regex>: one $tmp/NNN.key + $tmp/NNN.txt per piece (a `##`/`###` section, cut
# into parts when longer than MAX; a `###` carries its `##` title).
sections() {
  rm -f "$tmp"/*.key "$tmp"/*.txt
  awk -v dir="$tmp" -v pat="$2" -v max="$MAX" '
    function slug(s) { sub(/:.*/, "", s); s = tolower(s); gsub(/[^a-z0-9]+/, "-", s); gsub(/^-|-$/, "", s); return s }
    function put(k, text,   f) { n++; f = sprintf("%s/%03d", dir, n); printf "%s\n", k > (f ".key"); printf "%s", text > (f ".txt") }
    function flush(   i, c, buf, nl, t) {
      if (head !~ pat || body !~ /[^ \n]/) return
      c = 0; nl = split(body, line, "\n")
      for (i = 1; i <= nl; i++) {
        if (length(buf) + length(line[i]) + 1 > max && buf != "") { chunk[++c] = buf; buf = "" }
        buf = buf line[i] "\n"
      }
      chunk[++c] = buf
      for (i = 1; i <= c; i++) {
        t = (level == 3 && journey != "" ? "Journey: " journey "\n" : "") head "\n" chunk[i]
        put(key (c > 1 ? "-part-" i : ""), t)
      }
    }
    BEGIN { head = "Introduction"; key = "intro"; level = 2 }
    /^###? / {
      flush()
      level = (substr($0, 3, 1) == "#") ? 3 : 2
      head = $0; sub(/^#+ /, "", head); key = slug(head); body = ""
      if (level == 2) journey = head
      next
    }
    { body = body $0 "\n" }
    END { flush() }
  ' "$1"
}

# pieces <scope> <concerns>: JSON lines {id,statement,freshness} of the active pieces about it.
pieces() {
  local page="" out
  while :; do
    out=$("$ARBITRE" memory search --project "$1" --concerns "$2" ${page:+--page "$page"} --json)
    jq -c '.data.results[] | {id, statement, freshness}' <<<"$out"
    page=$(jq -r '.data.next // empty' <<<"$out")
    [ -n "$page" ] || break
  done
}

while IFS=$'\t' read -r scope file kind pat; do
  case "$scope" in '' | '#'*) continue ;; esac
  target=$PROJECT
  [ "$scope" = global ] && target=$GLOBAL_SCOPE
  [ -f "$REPO/$file" ] || { echo "missing source: $REPO/$file" >&2; exit 1; }
  existing=$(pieces "$target" "$REPO:$file")
  sections "$REPO/$file" "$pat"
  [ -z "$(cat "$tmp"/*.key | sort | uniq -d)" ] || { echo "duplicate section key in $file" >&2; exit 1; }
  for keyfile in "$tmp"/*.key; do
    [ -e "$keyfile" ] || continue
    tag="[seed:$file#$(<"$keyfile")]"
    statement=$(printf '%s\n%s' "$tag" "$(<"${keyfile%.key}.txt")")
    old=$(jq -c --arg tag "$tag" 'select((.statement | split("\n")[0]) == $tag)' <<<"$existing" | head -n1)
    if [ -z "$old" ]; then
      "$ARBITRE" memory assert --project "$target" --kinds "$kind" --concerns "$REPO:$file" \
        --statement "$statement" --json >/dev/null
      created=$((created + 1))
      continue
    fi
    id=$(jq -r .id <<<"$old")
    if [ "$(jq -r .statement <<<"$old")" != "$statement" ]; then
      "$ARBITRE" memory correct --project "$target" --id "$id" --statement "$statement" --json >/dev/null
      corrected=$((corrected + 1))
    elif [ "$(jq -r .freshness <<<"$old")" = to_recheck ]; then
      "$ARBITRE" memory confirm --project "$target" --id "$id" --json >/dev/null
      confirmed=$((confirmed + 1))
    else
      unchanged=$((unchanged + 1))
    fi
  done
done <"$here/knowledge.tsv"

echo "seed: created=$created corrected=$corrected confirmed=$confirmed unchanged=$unchanged"
