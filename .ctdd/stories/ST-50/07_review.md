# Review: ST-50 PR 1 (server, T-1 to T-5b)

Phase 8: the `reviewer` and `ponytail:ponytail-review` skills were invoked on the diff `origin/main...st-50/pr1`. Both returned instructions only; their axes and formats were applied by hand.

## Verdict: APPROVED, with the gap below named

## Conformity
| Rule | Status | Notes |
|---|---|---|
| RG-ST50-1.1, INV-ST50-1 | covered | `start` and `retire` are `pilot_only`; the generic `check_pilot` and the help filter apply (binary test rows 7, 73); plain launch refuses the role (row 8) |
| RG-ST50-1.2, 1.3, INV-ST50-3 | covered | one per project under the launch lock, stopped included, released excluded; no gate, no record, no cap; `orch-` refused to a plain launch, also by a proven session (row 63) |
| RG-ST50-1.5 | covered | exact `scope == "merge"` (same set as `SCOPES`), by a verified orchestrator only; refusal recorded through the usual deposit refusal |
| RG-ST50-1.6 | covered | under the launch lock: stop (with `copy_in_use`), then release; a stop failure leaves the record and files (row 74) |
| RG-ST50-3.2, 3.3 | covered | `say` takes the project from the proven record, never from input; `thread` refused to any proven session |

## Findings applied
- Reviewer R-1 (MAJOR): a released orchestrator kept its digest and `caller` does not filter released records, so a retired one could still `say` into the project's thread (next to its successor). `say` refuses a released caller. Test `a_retired_orchestrator_with_its_token_no_longer_says_review_r1`.

## Checked, not changed
- Resume reaches an orchestrator only for the pilot or the session itself; the phase check is skipped when no work item record exists; the cap counts the pseudo item alone. Intended (wake, row 64).
- `chantier_of` collision (48 bits FNV): two projects would share a pseudo name that has no record; uniqueness and cap use `orchestrates`, so no effect.
- Refactors (`stop_live`, `alert_word`, `release_session`, `store_file`): moved code, same order of calls and same errors; `store_file` differs only under test (data dir set).
- A plain launch by a proven orchestrator of a normal work item is the ordinary session launch (gate and cap apply).

## Ponytail
Lean enough: no trait, no new dependency, helpers shared with the code they were cut from. `launch_orchestrator` builds its `Start` from an empty input (`start_of(&Value::Object(..))`); a `Default` for `Start` would be shorter, left as is. net: 0 lines worth cutting.

## Wrong cases tried
R-1: filter removed, the new test fails; restored.

## Gaps
- Mutation suspended this sprint: catch-up files `crates/agents/src/orchestrator.rs`, `crates/cli/src/wiring/agents_orchestrator.rs`, the ST-50 edits to `agents_session.rs` (`launch_of` branch) and `agents.rs` (`deposit`).

---

# Review: ST-50 PR 2 (interface, T-6 to T-8)

Phase 8: the `reviewer` and `ponytail:ponytail-review` skills were invoked on the working diff (excluding `crates/web/dist`). Both returned instructions only; their axes were applied by hand.

## Verdict: APPROVED, with the gaps below named

## Conformity
| Rule | Status | Notes |
|---|---|---|
| RG-ST50-4.1 (rows 49 to 54, 62) | covered | line words, age from 2 min, pending singular and plural, alert, gap; Talk to it (`aria-expanded`); Start it disabled with its reason (catalogue, repository, window); Retire with an inline confirmation |
| RG-ST50-4.2 (rows 55 to 57, 69) | covered | the seven delivery sentences (`deliveryWords`), Ctrl or Cmd with Enter, text kept on refusal, no prompt (A-7), buttons disabled with a message while the window is closed |
| RG-ST50-4.3 (row 58) | covered | `groupSessions` on the project home; also on Sessions when one project is chosen |
| RG-ST50-4.4 (row 59) | covered | one `agents.orchestrator.list` read shared by the cards; no row, no line |
| RG-ST50-4.5 (rows 60, 61) | covered | Message toggle per row, `push list {session}`, Terminal greyed with ST-51; `greyed.ts` entries |

## Findings applied
- Reviewer R-1 (MAJOR, row 54 "nothing fetched"): `useRead` fetched `agents.orchestrator.list` and `agents.push.list` even when the catalogue lacks them. `useRead` takes `enabled`; both callers pass the catalogue answer.
- Reviewer R-2 (MINOR): a Send that did not run (window closed in between, or another action running) said "open the window" in both cases; the sentence now covers both.
- Ponytail: `groupSessions` carried an index tie-break that `Array.sort` (stable) already gives; removed (it was an equivalent mutant).

## Checked, not changed
- `run` takes the same one-at-a-time guard as `alone` and never prompts; `decide` (ST-39) is the same shape.
- `Project.tsx` reads the orchestrator list twice (screen and line), one request each, same generation. `ponytail:` fold into one read if the cost shows.
- Screens have no DOM test (the plan: build typecheck plus the visual check); the pure words are tested.

## Wrong cases tried
Each broken once in `orchestrator.ts`, a test fails, restored (20 variants, all caught but the redundant tie-break, then removed): age threshold 120 to 90; hours divided by 60; pending singular; age shown without a doing line; gap word inverted; `active` and `waiting_permission` sentences swapped; `not_found` treated as reachable; "try" plural; skipped sentence; thread accepting any side; blank time accepted; pilot-text suffix not checked; pushes of any origin; pending always waiting on the state; children ranked after the rest; window message inverted; `firstRepo` accepting a relative path; no trim on send; malformed orchestrator row kept.

## Gaps
- Visual check against a scratch store, a fake `claude` and planted records (a start needs the Touch ID window, which headless Chrome did not open): window closed and, with the presence read faked in the browser, open (Send refused by the real server and text kept, Retire confirmation). A real start, a real send and a real retire were not run from the page.
- Mutation catch-up does not cover TypeScript.
