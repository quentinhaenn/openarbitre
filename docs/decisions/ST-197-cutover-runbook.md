# Runbook: ST-197 cutover (window of 2026-12-22, 19:30 Paris)

Decision and conditions: `ST-197-work-state-in-store.md`. The window is not an authorisation: step 7 needs the pilot's explicit go. The orchestrator runs every step; only the pilot does steps 7 and 12.

**No data is rewritten.** The new binary reads the same store and starts writing new kinds of records. "Migration" here is the first start of the new binary on the real store (step 10).

**A stop before step 9 costs nothing**: run `r4` (the old server starts again) and choose another window.

## How to run it

Every step is one call of `.ctdd/stories/ST-197/cutover.sh`, the script that was rehearsed. It checks its own proofs. The last line is `STEP <n> OK` or `STEP <n> STOPPED`, with the reason above it. After `STOPPED`, or with neither line, do nothing else and read the "If it stops" column.

The values are in one file, given with "stack ready". Use the copies of the script and of the drill that are beside it, not those of a checkout: step 8 changes the checkout.

```sh
G=$HOME/anvil-handoff-2026-12-22/go
bash $G/cutover.sh $G/values 1
```

| Value | What it is |
|---|---|
| `R` | the main checkout |
| `S` | the real store |
| `K` | the kept folder, private, made by step 1 (must not exist before) |
| `OLD` | the deployed signed binary and its interface (`anvil`, `dist/`) |
| `NEW` | the final signed binary and its interface, built from the same tree (`anvil`, `dist/`) |
| `NEWSHA` | the sha256 of `NEW/anvil` |
| `DISTSHA` | the sum of the files of `NEW/dist` |
| `TREE` | the tree of the head of #510, which `main` must have after the merge |
| `DRILL` | the restore drill |

From step 1 on, nobody runs `cargo build --release` in the main checkout: it would replace the served binary.

## Before the window

| Step | What it does | If it stops |
|---|---|---|
| `1` | Keeps the launch file. Checks that `OLD` is exactly what is deployed (binary, signing requirement, interface) that the main checkout is clean and on `main`, and that the remote answers | No window: the rollback copy, or the checkout, is not what we think |
| `2` | Checks the new binary and its interface: tested sums, same signing requirement as the old one (Touch ID and the keychain depend on it), 10 GB free | No window |

## Window, up to the go

| Step | What it does | If it stops |
|---|---|---|
| `3` | Reads the verdicts with the **old** binary: none may wait | The pilot applies the verdict, or the window moves |
| `4` | Stops the server. Checks that no Anvil process is left and that nobody holds the store open | An `anvil mcp` belongs to a Claude session, which can open the store at any call: close that session. Never kill it blindly |
| `5` | Copies the store files into `K/try-<n>`, then checks and backs up **that copy**. The store is only read | Read the message. Running 4 and 5 again is safe: each try has its own folder |
| `6` | Runs the restore drill with the **new** binary, on copies: every record is kept, every work item is readable, none is in flight, and the store did not change | A work item in flight is never closed for the window: the window moves |

**Step 7. Go or no-go, by the pilot**, on the output of steps 3 to 6. No go: run `r4`.

## Window, after the go

| Step | What it does | If it stops |
|---|---|---|
| merge | Merge **#510 only**, with a merge commit. Its base must be `main` before the window. It contains #583 and #589: GitHub marks #583 as merged, and #589, whose base is the branch of #583, is closed by hand after the window | A conflict means that `main` moved: no deployment, `r4` |
| `8` | Updates the main checkout and checks that its tree is exactly `TREE` | No deployment, `r4` |
| `9` | Checks that the store has not changed since step 5, then replaces the served binary | Store changed: steps 4 to 6 again. Do not rebuild |
| `10` | **First opening of the real store by the new binary**: installs the interface and starts the server, with the same recorded PATH as today | Rollback |
| `11` | Checks the server, the number of work items against the drill, that none is unreadable, that the old verdict action is gone, and the store itself. Prints the time of the progress list and the repositories it could not read | Rollback |
| 12 | **The pilot** opens `http://localhost:8406`, opens the Touch ID window, looks at Work and Needs you, then accepts the cards (Settings > Agents) | Something is missing or unreadable: rollback |

No agent is launched before step 12 is done. Then tell the sessions that the window is over.

On the first session launched after step 12, check what no test on a throwaway store could show: a real agent session with its token submits its document, moves its tasks, and runs `law.verify` on its own copy only.

## Rollback

Allowed from step 8 on, for any stop, or on the pilot's word. **Everything written since step 10 leaves the store**; it stays in `K/aside-<n>`.

| Step | What it does |
|---|---|
| `r1` | Stops the server; no process, no open file |
| `r2` | Only if step 10 started (it refuses otherwise): sets the three store files aside together, then puts back the backup of step 5 |
| `r3` | Puts the old binary back |
| `r4` | Starts the old server with the old interface. It refuses if the served binary is not the old one |
| `r5` | Checks that the old binary reads the store and answers |

If #510 was already merged, `main` is ahead of what is deployed: nobody deploys `main` until the pilot decides between a fix and a revert.

To try again after a rollback: steps 4 to 6, a new go, then 9 to 12.

Keep `K` until the pilot has worked a day on the new version. It holds full copies of the store: the orchestrator deletes it on the pilot's word.

## What was rehearsed

On 2026-12-22, with the two real signed binaries, on a throwaway home and store with stand-ins for `launchctl` and `pgrep`: every step forward, every step back, then forward again. Tried on purpose, and stopped as expected: a write after the backup, a wrong tree, `r2` before step 10, `r4` before `r3`, step 9 with the server running, step 10 without step 9. That store had no work item. Stopping and starting the real service with the old binary was rehearsed separately the same day.
