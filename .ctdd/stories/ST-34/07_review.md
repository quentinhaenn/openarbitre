# Code review: ST-34 sources and reconciliation

## Verdict: APPROVED (reviewer skill and ponytail-review applied by the implementing agent on `origin/main...HEAD`; one finding fixed)

## Summary
Pure rules in `core/source.rs`, `gh` adapter and bounded reads in `arbitre-sources`, glue and four foundation actions in `wiring/sources.rs`, in-flight guard in `serve/refresh.rs`. No frozen file edited except the recorded `ForgeObject.passed` amendment. Mutation testing is suspended this sprint; wrong cases were tried by hand (see `pr_body.md`).

## Spec conformance

| Rule | Status | Where / test |
|---|---|---|
| RG-ST34-1.1 main closes, Q2 passed CI | covered | `core/tests/source.rs`; `sources.rs` tests `a_merged_main...`, `a_failed_ci_run...` |
| 1.2 third-party only (INV-1) | covered | core test (agent-written source withdraws); glue passes `third_party = true` |
| 1.3 idempotence, one call per object | covered | `a_merged_main...` second run 0 calls; `tests/source.rs` 1 call for 2 citers |
| 1.4 reopen, 1.5 outside the executor | covered | core tests; signal asserted in CLI test |
| 1.6 malformed object | covered | `a_malformed_object_is_listed...` |
| 2.1, 2.2 flag, never current | covered (predicate `flagged`); ordering belongs to ST-06/ST-36 | `a_closed_secondary_object_flags...` |
| 3.1, 3.2 grouped question, answers (Q3 c) | covered | `suspect_then_answer_all_done...`, `answer_none...`, `a_question_over...retired` |
| 4.1, 4.2 unknown, age | covered | `a_down_forge...`, CLI `an_unreachable_forge...`; failed reading shows the attempt time, not the last success (recorded) |
| 5.1 triggers, read leaves store unchanged | covered | `status_reads_without_writing...`, CLI status test; idle bench in CI |
| 5.2 budget, order, rate limit | covered | `crates/sources/tests/refresh.rs` (T-4) |
| 5.3 one run at a time | covered | `serve/refresh.rs` unit test, `two_refreshes_through_the_server...` |
| 5.4 only `gh`, no injection | covered | `crates/sources/tests/forge.rs` (T-3), fake `gh` on PATH in CLI tests |
| 6.1 facts, atomic apply | covered | one `apply_items` per run, retry on refusal |
| F-9 parity, CLI refusal | covered | `pilot.rs` names list, `pilot_only_source_actions_are_refused_by_the_cli`, conformance check 7 green |

Open point: the "taken" fact (ST-37) is read from `agents/gesture.taken_at`, absent today, so the "done outside the executor" alert always fires for `authorize` gestures (spec 1.5, recorded).

## Plan conformance
T-1 to T-7 done. T-5 and T-6 share one commit (the serve test lives with the CLI tests).

## Issues
- [MINEUR, fixed] `pilot_settings` returned an unused record: reduced to `Settings`.
- [MINEUR, fixed] clippy in T-1/T-4 tests (collapsible if, range loop).
- [MINEUR, fixed] a rewrite-if-moved rule for readings (F-8) was dead code (a reread is always older than half the max age): dropped, `select` is the rate limit.

## Ponytail findings
- `sources.rs`: Lean: no trait with one implementation, no scheduler, serial reads (ceilings recorded in the decision record).
- `serve/refresh.rs`: 20 lines for join semantics; a plain mutex would re-run with 0 calls but return different counts: kept.
- `ST-34` `Reading` has no `last_ok`: deliberate (ponytail, decision record).
- net: -0 lines further possible.
