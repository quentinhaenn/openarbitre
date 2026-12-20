# ST-208 skeleton, PR 1 (T-1..T-8)

Tests first: every test below is red (a `todo!` or a failed assertion, never a compile error). T-9 (contract) and T-21 are not part of this skeleton; PR 2 gets its own.

## Public API (stubs, `todo!` bodies)

- `crates/agents/src/transition.rs` (new): `RecordRow {InProgress, ToValidate, AllValidated, Final}` (named `At` in the architecture; renamed so the law can resolve it), `Kind`, `Cell {Ok, Refuse(&str)}`, `at_of`, `cell`, `all`.
- `crates/agents/src/chantier.rs`: `Actor`, `Side`, `CiteTarget`, `Cite`; `Entry` gains `actor, event, attempt, head, digest, cites` (encode and decode left to T-2); `PilotEvent` (`option`, `canonical`), `Call {actor, rev, payload, lazy_digest, now}`, `Applied {Step, Replay}`, `Submitter`, `Submission`, `fenced`; `Chantier::{rev, attempt, event_at, apply, submit_as}`.
- `crates/agents/src/refusal.rs`: `REV_STALE`, `SESSION_FENCED`, `PHASE_CHANGED`, `PHASE_WAITING`, `NOT_PILOT_ACTION`, `CITE_INVALID`, `INPUT_INVALID`.
- `crates/agents/src/machine.rs`: `Launch.attempt` (0 until T-4).
- Wiring (`crates/cli/src/wiring/`): `Rec.attempt`, `Start.expected`, `launch_machine(.., expected, ..)`, `launch_gate(.., expected)`, `Gate.attempt`, `Ask.rev` and `Ask.cites`, `rev` and `digest` descriptor inputs, test seams `seam("locked")` and `seam("prechecked")` (`Agents::set_seam`, test builds only).
- `laws/cycle.law` (new): TR-04, INV-04, REF-04, tags `// CTDD:` on the pure tests; `anvil law compile --check` is clean.

## Tests by task (all red)

- T-1 `crates/agents/tests/transition.rs`: 8 (7 table tests plus `cycle_law_allowed_moves_equal_table_all`).
- T-2 `crates/agents/tests/bound.rs`: 7 (incl. 1 proptest).
- T-3 same file: 16 (incl. 1 proptest).
- T-4 same file: 7.
- T-5 `crates/cli/src/wiring/agents_bound_tests.rs`: 14, plus 1 seam test.
- T-6 same file: 11; `expected_json_attempt_is_mapped` in `crates/cli/tests/mvp_store_snapshot.rs` is green by design (the loader was extended now).
- T-7: the cycle law test above; `compile --check` fails with `no_check` until the tags exist.
- T-8 `crates/web/ui/src/progress.test.ts`: `stale_validate_is_refused_and_current_state_shown`.

## Deviations to arbitrate

1. `Chantier::submit` keeps its legacy meaning (about 85 test sites, F-STORE fixtures): the bound method is `submit_as`.
2. `apply` takes a `Call` (actor, payload hash and lazy digest are computed by the wiring: the agents crate has no sha2). `PilotEvent::canonical()` added.
3. Plan inconsistency: a reopen always starts an attempt, so by RG-208-21 the session gets `session_fenced`, not `phase_changed`. `submit_after_reopen_between_precheck_and_transition_is_phase_changed` uses a `law_saved` entry; a second test covers the reopen case.
4. Plan inconsistency: (AllValidated x Submit) is `phase_transition_refused` in the RG-208-11 table but attempt 0 is fenced first (RG-208-16): the table keeps PTR, the matrix test expects `session_fenced` for that cell.
5. 21 cites give `input_invalid` (RG-208-45), not `cite_invalid`.
6. T-2..T-4 tests live in `tests/bound.rs`, T-5/T-6 in `agents_bound_tests.rs` (new files, not in `chantier.rs` and `agents_chantier_tests.rs`).
7. `sheet_digest` stays; `digest` is added next to it.
8. s1 `at-12` is not story-named: its lazy digest is asserted through `show`.
9. The pilot review change appends a `reviewed` entry.
10. The law ids are TR-04, INV-04, REF-04 (INV-01..03 and REF-01..03 belong to `agents.law`); the enum `At` is renamed `RecordRow` because law terms resolve by last name segment.
11. The F-STORE loader and `expected.json` now carry the session `attempt` (test support is locked for the coder).
12. Existing wiring tests were only updated mechanically (signatures, `rev` injection of the harness `run_as`, `Entry` default).
13. `agents.spec` drifts from unrelated atlas tests when `anvil law compile` writes; not touched here.
14. `crates/web/ui` tests that import react fail in a worktree without `node_modules` (pre-existing); `progress.test.ts` runs.
