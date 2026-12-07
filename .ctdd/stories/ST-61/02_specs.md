# Functional specifications: ST-61, Execution outcome in the request

## Traceability
- Source: `01_story.md`; frames 02b, 07a; ST-37 `docs/decisions/ST-37-executor.md`; code read: `crates/agents/src/{exec,pilot,reply}.rs`, `crates/cli/src/wiring/{agents_exec,agents_reply}.rs`, `crates/web/ui/src/card.ts`.
- Status: VALIDATED by default (arbitrations A-1 to A-5 take their defaults).

## Glossary

| Term | Definition |
|---|---|
| Run | One execution of an authorized request by the executor. |
| Outcome | `last_outcome` of the request: result (`success`, `failure`, `unknown`), time, cause (`exited`, `timeout`, `interrupted`, `lost`), exit status when there is one. |
| Lost run | `executing` is set, the lease is free, no newer outcome: the process is gone and nothing was recorded (`is_lost`). |
| Run state | What the page derives: `running`, `done`, `failed`, `unknown`, or none. |
| Go | The pilot's authorization (`authorized`, with its time). |

## SPEC-US-1: See how the run ended (Ref US-1)

**RG-1.1: show carries the outcome** `@Property`
- Ref AC: US-1/AC-1.1 to 1.4.
- Pre: the request has a stored record.
- Post: `agents.gesture.show` returns `outcome` {result, at, copy_changed, cause?, code?} when `last_outcome` is present and readable, and `run_lost: true` when the state is `executing` and the run is lost; neither key otherwise. Nothing is written.
- External state: the stored fields and the lease file (a fake executable in tests).
- Simulator: the real store plus `write_exec` fake executables.
- Errors: an unreadable `last_outcome` yields no `outcome` and the existing `unreadable` warning path; `cause` or `code` absent or of another type are omitted, never an error (records written before ST-37 carry three keys).

**RG-1.2: run state of a card** `@Invariant`
- Ref AC: US-1/AC-1.1 to 1.6, US-2/AC-2.1; arbitration A-2.
- Expression, first row wins, on (state, outcome, authorized_at, run_lost):
  1. state `executing`, `run_lost` -> `unknown` (cause `lost`).
  2. state `executing` -> `running`.
  3. state not in {`waiting`, `authorized`, `done`} -> none.
  4. no outcome -> none.
  5. state `waiting` or `authorized`, `authorized_at` present and `outcome.at < authorized_at` -> none.
  6. state `done`, result not `success` -> none.
  7. else the outcome's result: `success` -> `done`, `failure` -> `failed`, `unknown` -> `unknown`.
- Errors: unknown result string -> none (the server only writes the three).

**RG-1.3: words** `@Invariant`
- Ref AC: US-1/AC-1.2 to 1.4, 1.7.
- `failed`: "Run failed (exit N) at <time>." with N when `code` is present, "(ended by a signal)" when absent. Then: state `authorized` -> "The go still stands; withdraw it to stop a retry."; state `waiting` -> "The go was used up."
- `unknown`: "Outcome unknown at <time>: <cause words>." with cause words `lost` -> "the executor lost contact", `timeout` -> "the run passed its time limit", `interrupted` -> "you stopped it", absent -> "the executor could not tell".
- `done`: "Ran successfully at <time>."; `running`: "Running since <time>." (unchanged).

## SPEC-US-2: Unknown, no retry (Ref US-2)

**RG-2.1: actions under unknown** `@Invariant`
- Ref AC: US-2/AC-2.1.
- Run state `unknown` removes `go` and `done`; keeps `withdraw` (state `authorized`) and `sendBack`. The row verb is "Check live state" and is the only row action. A `failed` run removes nothing (the pilot may authorize again when the go was used up).
- The server is not changed to refuse: see A-3.

**RG-2.2: row and panel text** `@Invariant`
- Ref AC: US-2/AC-2.2, 2.3, US-4/AC-4.1.
- Row: "Outcome unknown, do not retry · <cause words> · since <time>". Panel: the RG-1.3 sentence plus "The command may or may not have happened. Running it again could repeat it. Check the live state first."

## SPEC-US-3: Check live state (Ref US-3)

**RG-3.1: the check** `@Property`
- Ref AC: US-3/AC-3.1 to 3.4.
- Calls, in order, `agents.exec.recover` then `arbitre.source.refresh` (the second only when the catalogue offers it; its failure does not hide the first's result), then re-reads the cards. The line shown: "Checked: runs settled, sources re-read. This cannot look inside a deploy target." If `agents.exec.recover` is refused or unreachable, the refusal sentence is shown.
- Never calls a pilot route, never `run`, `grant` or `revoke`.

## Case matrix

| # | Case | State | Outcome | Go | Run state | Row / banner |
|---|---|---|---|---|---|---|
| 1 | Run in progress | executing | none | held | running | Running since |
| 2 | Process gone | executing, run_lost | none | held | unknown | Outcome unknown, lost |
| 3 | Exit 2, non critical | authorized | failure, code 2 | held (older) | failed | Run failed (exit 2); go stands |
| 4 | Exit 2, critical | waiting | failure | cleared | failed | Run failed; go used up |
| 5 | Failure then new go | authorized | failure, at < authorized_at | newer | none | Authorized at |
| 6 | Success | done | success | cleared | done | Ran successfully |
| 7 | By-hand done after old failure | done | failure | none | none | Done |
| 8 | Lost, then recovered | authorized | unknown, cause lost | held | unknown | Outcome unknown, lost; no Authorize |
| 9 | Timeout | waiting | unknown, timeout | cleared | unknown | ran past its limit; Send back only |
| 10 | Killed by signal | authorized | failure, no code | held | failed | (ended by a signal) |
| 11 | Old record, 3 keys | authorized | failure, no cause | held | failed | no cause words needed |
| 12 | Never run | waiting | none | none | none | unchanged |
| 13 | Stale after a run | stale | any | any | none | stale rendering (07a) |
| 14 | Unreadable outcome | any | unreadable | any | none | warning only |
| 15 | Check live, recover refused | executing, run_lost | - | - | unchanged | refusal sentence |

## Dependencies

| Dependency | Type | Impact |
|---|---|---|
| `last_outcome`, `executing`, lease (ST-37) | Internal | Blocking, exists |
| `agents.exec.recover`, `arbitre.source.refresh` | Internal actions | Blocking, exist, not pilot-only |

## Conflicts and ambiguities

| # | Description | Resolution |
|---|---|---|
| CONFLICT-1 | "No retry on unknown" (US-2) vs the server keeping the go and letting the session re-run (ST-37 `settle`). | The page hides and offers Withdraw; the server refusal is A-3, not built. |

## Candidate invariants

### @Invariant
- `INV-1`: run state follows RG-1.2 for every row (table test, one literal expectation per case).
- `INV-2`: while the run state is `unknown`, no `go` action exists on the card.
- `INV-3`: the outcome words for each cause and for code present or absent are those of RG-1.3.

### @Property
- `PROP-1`: `show` returns `outcome` for a run recorded by the real executor with a fake command exiting 0, 3 and for a killed one; `run_lost` for a process-gone fixture; neither for a never-run request (simulator: real store, `write_exec`).
- `PROP-2`: `show` writes nothing (store generation unchanged).
