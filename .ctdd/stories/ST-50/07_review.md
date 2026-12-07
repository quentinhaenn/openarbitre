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
