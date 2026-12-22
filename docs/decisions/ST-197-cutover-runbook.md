# Runbook: ST-197 cutover (window of 2026-12-22, 19:30 Paris)

Decision and conditions: `ST-197-work-state-in-store.md`. The window is not an authorisation: step 7 needs the pilot's explicit go. The orchestrator runs every step; only the pilot does steps 7 and 12.

**No data is rewritten.** The new binary reads the same store and starts writing new kinds of records. "Migration" here is the first start of the new binary on the real store (step 10).

**Any stop condition before step 8 costs nothing**: start the old server again (rollback R4) and choose another window.

## Values

Keep one terminal open for the whole window. `ANVIL_STORE` must not be set: `serve install` would record it in the launch file.

```sh
unset ANVIL_STORE ANVIL_SESSION
R=$HOME/Perso/openarbitre                               # main checkout
S="$HOME/Library/Application Support/anvil/anvil.db"    # the real store
K=$HOME/anvil-cutover-2026-12-22                        # kept folder, private
OLD=$HOME/Perso/anvil-rollback-2026-12-22-f09ef2de      # deployed signed binary and its interface (anvil, dist/)
NEW=<signed binary given with "stack ready">
NEWSHA=<its sha256, same message>
HEAD510=<head of #510, same message>
DRILL=<restore_drill.py given with "stack ready">
D=gui/$(id -u); L=dev.anvil.serve
stamp() { stat -f '%N %m %z' "$S" "$S-wal" 2>/dev/null | shasum; }
```

## Before the window

| # | Command | Binary | Proof | Stop if |
|---|---|---|---|---|
| 1 | `mkdir -m 700 "$K" && cp -p ~/Library/LaunchAgents/$L.plist "$K/" && codesign -v "$OLD/anvil" && shasum -a 256 "$OLD/anvil" $R/target/release/anvil && diff -rq "$OLD/dist" "$(dirname "$S")/web" && echo SAME INTERFACE` | none | `codesign` silent, the two sums are equal, `SAME INTERFACE` | anything else: the rollback copy is not what is deployed |
| 2 | `shasum -a 256 "$NEW"; codesign -v "$NEW" && codesign -dv "$NEW" 2>&1 \| grep Identifier; df -h /System/Volumes/Data` | none | the sum is `$NEWSHA`, `Identifier=dev.anvil.anvil`, 10 GB free or more | anything else |

From here on nobody runs `cargo build --release` in the main checkout: it would replace the served binary.

## Window, up to the go

| # | Command | Binary | Proof | Stop if |
|---|---|---|---|---|
| 3 | `"$OLD/anvil" agents story verdicts --store "$S" --json` | **old** | `"ok":true` and `"verdicts":[]` | a verdict is `pending`: the pilot applies it, or the window moves |
| 4 | `launchctl bootout $D/$L; sleep 2; pgrep -fl 'anvil (serve\|mcp)'; lsof "$S" "$S-wal" "$S-shm"` | none | no line from `pgrep`, no line from `lsof` | a process is left. An `anvil mcp` belongs to a Claude session and can open the store at any call, even when `lsof` shows nothing: close that session, or have the pilot confirm it uses another store. Never kill it blindly |
| 5 | `stamp \| tee "$K/stamp"; /usr/bin/sqlite3 "file:$S?mode=ro" "PRAGMA integrity_check; VACUUM INTO '$K/anvil.db.2026-12-22.bak'"; chmod 400 "$K/anvil.db.2026-12-22.bak"` | none (`sqlite3`) | `ok`, and the file exists | any other output |
| 6 | `python3 -I "$DRILL" "$K/anvil.db.2026-12-22.bak" "$NEW" "$HOME/anvil-drill-2026-12-22" \| tee "$K/drill.txt"; stamp \| diff - "$K/stamp" && echo STORE UNCHANGED` | **new**, on copies only | `not ended: 0 []`, `0 unreadable` three times, `DRILL PASSED, no work item in flight`, `STORE UNCHANGED` | a work item is not ended (never close it for the window), any `DRILL FAILED`, or the store changed |

Step 5 uses `sqlite3` because Anvil's own backup is one per day and today's name is taken (`backup_exists`).

**Step 7. Go or no-go, by the pilot**, on the outputs of steps 3 to 6. No go: rollback R4.

## Window, after the go

| # | Command | Binary | Proof | Stop if |
|---|---|---|---|---|
| 8 | Merge #583, then #589, then #510 (merge commits, branches kept: deleting a base branch closes the PR above it). Before each of the last two: `gh pr edit <n> --base main`. Then `git -C $R pull --ff-only && git -C $R diff --stat $HEAD510 HEAD -- '*.rs' '*.toml' Cargo.lock laws` | none | the three are merged, and the last command prints nothing. If `crates/web/ui` changed on `main` since the final run, `npm test` in that folder passes | a conflict, or a Rust, manifest or law file differs from what was tested: no deployment, R4 |
| 9 | `stamp \| diff - "$K/stamp" && rm -f $R/target/release/anvil && cp -p "$NEW" $R/target/release/anvil && shasum -a 256 $R/target/release/anvil && codesign -v $R/target/release/anvil` | none | the sum is `$NEWSHA` | the store changed since step 5: back to step 4. Do not rebuild: this exact binary passed the drill |
| 10 | `cd $R && bash scripts/build-ui.sh` (builds the interface, then `serve install` starts the server) | **new, first opening of the real store** | the JSON of `serve install`, with `"ok":true` | an error: rollback |
| 11 | the four checks below | new | as said below | any of them fails: rollback |
| 12 | **The pilot** opens `http://localhost:8406`, opens the Touch ID window, looks at Work and Needs you, then accepts the cards (Settings > Agents) | new | the known work items are there, every card reads accepted | something is missing or unreadable: rollback |

Checks of step 11:

```sh
launchctl print $D/$L | grep -E 'state|pid|program ='      # running, target/release/anvil
A=http://localhost:8406/api
curl -s "$A/agents.progress.list" | python3 -c 'import json,sys; r=[s for s in json.load(sys.stdin)["data"]["stories"] if s["source"]=="store"]; print(len(r), "work items,", sum(s["unreadable"] for s in r), "unreadable")'   # the numbers of the drill
curl -s "$A/agents.story.verdicts"; echo                   # refused: the new binary has no such action
/usr/bin/sqlite3 "file:$S?mode=ro" "PRAGMA quick_check"     # ok
```

No agent is launched before step 12 is done. Then tell the sessions that the window is over.

## Rollback

Allowed from step 8 on, for any stop condition, or on the pilot's word. **Everything written since step 10 is lost from the store** (it stays in the files set aside). In this order:

| # | Command | Binary | Proof |
|---|---|---|---|
| R1 | `launchctl bootout $D/$L; sleep 2; pgrep -fl 'anvil (serve\|mcp)'; lsof "$S" "$S-wal" "$S-shm"` | none | no process, no open file |
| R2 | Only if step 10 ran: `mkdir "$K/aside" && for f in "$S" "$S-wal" "$S-shm"; do [ -e "$f" ] && mv "$f" "$K/aside/"; done; cp "$K/anvil.db.2026-12-22.bak" "$S" && chmod 600 "$S" && /usr/bin/sqlite3 "file:$S?mode=ro" "PRAGMA integrity_check"` | none | `ok`. The three files move together: an old `-wal` beside a replaced file corrupts it |
| R3 | `rm -f $R/target/release/anvil && cp -p "$OLD/anvil" $R/target/release/anvil && codesign -v $R/target/release/anvil && shasum -a 256 $R/target/release/anvil "$OLD/anvil"` | none | two equal sums |
| R4 | `$R/target/release/anvil serve install --web "$OLD/dist"` | **old** | `"ok":true` with `--json`, or the address line |
| R5 | `launchctl print $D/$L \| grep state; "$OLD/anvil" agents story verdicts --store "$S" --json; curl -s "http://localhost:8406/api/agents.progress.list" \| head -c 300` | old | running, `"ok":true` twice |

If #583, #589 and #510 were already merged, `main` is then ahead of what is deployed: nobody deploys `main` until the pilot decides between a fix and a revert.

Keep `$K` until the pilot has worked a day on the new version. It holds full copies of the store, and so does `~/anvil-drill-2026-12-22`: the orchestrator deletes both on the pilot's word.
