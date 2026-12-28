#!/usr/bin/env bash
# ST-197 cutover, one step per call: docs/decisions/ST-197-work-state-in-store.md (runbook of the 2026-12-22 window: git history, dec65256)
# usage: bash cutover.sh <values file> <step>. The last line is "STEP <n> OK" or "STEP <n> STOPPED".
set -euo pipefail
# shellcheck source=/dev/null
source "$1"
step=$2
trap '[ $? = 0 ] || echo "STEP $step STOPPED"' EXIT
unset ANVIL_STORE ANVIL_SESSION
label=dev.anvil.serve
domain="gui/$(id -u)"
live="$R/target/release/anvil"
port=${PORT:-8406} # another one for a rehearsal only
api="http://localhost:$port"
want='designated => identifier "dev.anvil.anvil" and certificate leaf = H"797aca642850eb9702e87d6c45c3cd4699980ded"'

stop() { echo "STOP: $*"; exit 1; }
sum() { shasum -a 256 "$1" | cut -d' ' -f1; }
same() { # Touch ID and the keychain know Anvil by this requirement
  local b
  for b in "$@"; do
    codesign --verify --strict "$b" || stop "bad signature: $b"
    [ "$(codesign -d -r - "$b" 2>/dev/null | sed 's/^# //')" = "$want" ] || stop "wrong requirement: $b"
  done
}
stamp() { # name, date and size of the store files that exist
  local f
  for f in "$S" "$S-wal"; do if [ -e "$f" ]; then stat -f '%N %m %z' "$f"; fi; done
}
unchanged() { [ "$(stamp)" = "$(cat "$try/stamp")" ] || stop "the store changed since step 5: run steps 4 to 6 again"; }
nobody() { # no Anvil process, no open store file
  if pgrep -fl 'anvil (serve|mcp)'; then stop "an Anvil process is left: its owner closes it, never kill it blindly"; fi
  local held
  held="$(lsof "$S" "$S-wal" "$S-shm" 2>/dev/null || true)" # its exit code is 1 as soon as one name is missing
  [ -z "$held" ] || stop "the store is open: $held"
}
halt() {
  if launchctl print "$domain/$label" >/dev/null 2>&1; then launchctl bootout "$domain/$label"; fi
  sleep 2
  nobody
}
install() { # binary, interface; keeps the PATH recorded in the deployed launch file
  PATH="$(plutil -extract EnvironmentVariables.PATH raw "$K/$label.plist")" "$1" serve install --port "$port" --web "$2"
}
put() { # binary: replaces the served one in one move
  cp -p "$1" "$live.new"
  same "$live.new"
  mv -f "$live.new" "$live"
  [ "$(sum "$live")" = "$(sum "$1")" ] || stop "the copy differs"
}
running() { # a first start can be slow: 30 s
  local i
  for i in $(seq 30); do
    if launchctl print "$domain/$label" 2>/dev/null | grep -q 'state = running' && curl -sf -o /dev/null "$api/"; then return; fi
    sleep 1
  done
  stop "no running server, or no answer from $api, after $i s"
}
verdicts() { # with the old binary: none may wait
  "$OLD/anvil" agents story verdicts --store "$S" --json | python3 -c '
import json, sys
d = json.load(sys.stdin); v = d["data"]["verdicts"]; print(len(v), "verdicts", v)
sys.exit(not d["ok"] or any(x.get("state") == "pending" for x in v))' || stop "a verdict waits, or cannot be read"
}
try=
if [ -e "$K/current" ]; then try="$(cat "$K/current")"; fi

case $step in
1) # before the window: what is deployed is what we can put back
  [ ! -e "$K" ] || stop "$K exists"
  same "$OLD/anvil"
  [ "$(sum "$OLD/anvil")" = "$(sum "$live")" ] || stop "the rollback copy is not the deployed binary"
  diff -rq "$OLD/dist" "$(dirname "$S")/web" || stop "the rollback interface is not the deployed one"
  [ "$(git -C "$R" branch --show-current)" = main ] || stop "the main checkout is not on main"
  [ -z "$(git -C "$R" status --short --untracked-files=no)" ] || stop "the main checkout has changes"
  git -C "$R" fetch -q || stop "cannot reach the remote"
  mkdir -m 700 "$K"
  cp -p "$HOME/Library/LaunchAgents/$label.plist" "$K/"
  ;;
2) # before the window: the new binary is the tested one
  [ "$(sum "$NEW/anvil")" = "$NEWSHA" ] || stop "not the tested binary"
  same "$OLD/anvil" "$NEW/anvil"
  [ "$(cd "$NEW/dist" && find . -type f -print0 | sort -z | xargs -0 shasum -a 256 | shasum -a 256 | cut -d' ' -f1)" = "$DISTSHA" ] || stop "not the tested interface"
  [ "$(df -k /System/Volumes/Data | awk 'END {print int($4 / 1048576)}')" -ge 10 ] || stop "less than 10 GB free"
  ;;
3) verdicts ;;
4) halt ;;
5) # private copies of the store files, then a backup made from the copy; the store is only read
  nobody
  n=1; while [ -e "$K/try-$n" ]; do n=$((n + 1)); done
  try="$K/try-$n"; mkdir -m 700 "$try" "$try/raw" "$try/bak"
  stamp > "$try/stamp"
  for f in "$S" "$S-wal" "$S-shm"; do if [ -e "$f" ]; then cp -p "$f" "$try/raw/"; fi; done
  unchanged
  bak="$try/bak/anvil.db.$(date -u +%F).bak"
  [ "$(/usr/bin/sqlite3 "$try/raw/anvil.db" 'PRAGMA integrity_check')" = ok ] || stop "integrity_check"
  /usr/bin/sqlite3 "$try/raw/anvil.db" "VACUUM INTO '$bak'"
  chmod 400 "$bak"
  echo "$bak" > "$try/backup"
  echo "$try" > "$K/current"
  ls -l "$bak"
  ;;
6) # the restore drill, on copies, with the binary to deploy
  nobody
  python3 -I "$DRILL" "$(cat "$try/backup")" "$NEW/anvil" "$try/drill" | tee "$try/drill.txt"
  grep -qx 'DRILL PASSED, no work item in flight' "$try/drill.txt" || stop "the drill did not pass, or a work item is in flight"
  unchanged
  ;;
8) # after the go and the merge of #510: main is exactly the tested tree
  git -C "$R" pull --ff-only
  [ "$(git -C "$R" rev-parse 'HEAD^{tree}')" = "$TREE" ] || stop "main is not the tested tree: no deployment"
  ;;
9) nobody; unchanged; put "$NEW/anvil" ;;
10) # first opening of the real store by the new binary
  nobody; unchanged
  [ "$(sum "$live")" = "$NEWSHA" ] || stop "step 9 has not run"
  touch "$K/opened"
  install "$live" "$NEW/dist"
  running
  ;;
11)
  running
  launchctl print "$domain/$label" | grep -F "program = $live" || stop "another binary is served"
  curl -sf -w '\n%{time_total}\n' "$api/api/agents.progress.list" | python3 -c '
import json, re, sys
body, took = sys.stdin.read().rstrip().rsplit("\n", 1); d = json.loads(body)["data"]
store = [s for s in d["stories"] if s["source"] == "store"]; bad = [s["story"] for s in store if s["unreadable"]]
drill = int(re.search(r"^work items: (\d+)", open(sys.argv[1]).read(), re.M)[1])
print(len(store), "work items,", drill, "in the drill,", len(bad), "unreadable,", len(d["stories"]), "stories in", took, "s; not read:", d["unread"])
sys.exit(len(store) != drill or bool(bad))' "$try/drill.txt" || stop "the work items differ from the drill"
  curl -s "$api/api/agents.story.verdicts" | grep -F 'unknown action' || stop "the old action still answers"
  [ "$(/usr/bin/sqlite3 "file:$S?mode=ro" 'PRAGMA quick_check')" = ok ] || stop "quick_check"
  ;;
r1) halt ;;
r2) # only useful once step 10 has started: what was written since is set aside
  nobody
  [ -e "$K/opened" ] || stop "the new binary never opened the store: skip to r3"
  n=1; while [ -e "$K/aside-$n" ]; do n=$((n + 1)); done
  mkdir -m 700 "$K/aside-$n"
  for f in "$S" "$S-wal" "$S-shm"; do if [ -e "$f" ]; then mv "$f" "$K/aside-$n/"; fi; done
  if [ -e "$S" ] || [ -e "$S-wal" ] || [ -e "$S-shm" ]; then stop "a store file is still there"; fi
  cp "$(cat "$try/backup")" "$S"
  chmod "$(stat -f %Lp "$try/raw/anvil.db")" "$S"
  [ "$(sum "$S")" = "$(sum "$(cat "$try/backup")")" ] || stop "the copy differs"
  ;;
r3) nobody; put "$OLD/anvil" ;;
r4)
  [ "$(sum "$live")" = "$(sum "$OLD/anvil")" ] || stop "the served binary is not the old one: r3 first"
  install "$live" "$OLD/dist"
  running
  ;;
r5)
  running
  verdicts
  body="$(curl -sf "$api/api/agents.progress.list")"
  echo "${body:0:200}"
  ;;
*) stop "no step $step" ;;
esac
echo "STEP $step OK"
