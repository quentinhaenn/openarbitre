# Implementation plan: ST-72, No re-run on an unknown outcome

Version 2 (DA findings F-1 to F-5 folded). Two PRs: docs (phases 1 to 5), code (phases 6 to 8).

## Technical context
- Codebase: `arbitre-agents` (`exec.rs`, `refusal.rs`, `reply.rs`), `agents_exec.rs`, the React page (`card.ts`, `Panel.tsx`).
- Patterns: pure rule in the crate, refusal ids as constants, integration tests through the real binary with `write_exec` fake executables (`crates/cli/tests/support/mod.rs`), surfaces from `support/surfaces/`.
- Tests that fail when the code is wrong: literal expected ids, the fake command's marker file proves "never ran".

## Pre-plan analysis

### Over-engineering avoided
- No new field, no new action, no new state: one pure function and one step.
- No change to `settle`: the go stays kept after a non-critical unknown; the refusal is the guard.
- No resolver action for the pilot (A-1 (b)); no pilot exemption (A-2).

### Under-engineering flagged
- "Check live state" does not unlock today (A-1). Said in the PR body and in the arbitrations.
- Same-second regrant stays locked (A-4); ceiling noted in the rule's doc line.

### Risks
| # | Risk | Prob. | Impact | Mitigation |
|---|---|---|---|---|
| R-1 | Existing tests re-run after an unknown outcome (`a_request_that_recovers_a_lost_run_never_launches` ends with "asked again, the kept go runs") | Certain | Fail | T-3 rewrites them to the new rule |
| R-2 | The page never offered a way to unlock | Certain | Rule unusable | T-4 (A-5) |
| R-3 | Epic 2 edits `refusal.rs` | Low | One-line conflict | Append the constant at the end of the gesture group |
| R-4 | #232 not merged when the code PR is ready | Medium | Diff includes its commits | Rebase onto main once merged; the code PR targets main |

## Tasks

### T-1: the rule and the refusal
- Zone: Full. Refs: RG-1.1, RG-1.2, RG-1.3, INV-1, INV-2. Depends: none.
- Do: `OUTCOME_UNKNOWN` in `refusal.rs`; `outcome_unknown_since_go(&Extension) -> bool` in `exec.rs` (compares with `Res::Unknown.as_str()`); step 4b in `take_checks`; unit tests of the table (boundaries: equal, one second before, one second after; unreadable; failure; success; absent go).
- Done when: unit tests pass; the order test shows not_authorized, then outcome_unknown, then not_playable. Size S.

### T-2: the session's next line
- Zone: Full. Refs: RG-3.1, INV-3. Depends: T-1.
- Do: `NEXT_UNKNOWN` and the branch in `reply.rs::reading`; unit tests (locked, unlocked by a later go, failure outcome).
- Done when: `reading` tests give the literal sentences. Size S.

### T-3: the lost-run message and the existing tests
- Zone: Std. Refs: RG-3.2, R-1. Depends: T-1.
- Do: reword the `OUTCOME_RECOVERED` reason in `agents_exec.rs`; update the tests that re-run after an unknown outcome (`a_request_that_recovers_a_lost_run_never_launches`, any other found by running the suite).
- Done when: the touched crates' tests pass. Size S.

### T-4: integration tests on three surfaces, and the unlock paths
- Zone: Full (tests of authorization). Refs: PROP-1 to PROP-4, matrix 3 to 20. Depends: T-1, T-3.
- Do: in `crates/cli/tests/agents_exec.rs`: a locked request (timeout run with `d_exec` 1 and `write_exec` script) refused on the CLI (`agents gesture run`), on MCP as a session (`ARBITRE_SESSION`), and through the page route as the pilot (`support/surfaces/gui.rs`); marker file absent, `executing` empty; unlock by revoke plus grant with a later time (runs, marker present); equal times; unknown before a later go; critical; recovery of a lost run keeps the lock; eight simultaneous; unreadable outcome.
- Done when: all pass; each assertion uses literal ids. Size M.

### T-5: the page
- Zone: Gen. Refs: RG-4.1, matrix 23, 24. Depends: none.
- Do: `card.ts` keeps `go` under unknown when the state is `waiting`; `Panel.tsx` sentence for that case; `card.test.ts` rows 23, 24 and the ST-61 rows that said "Send back only" for critical unknown; rebuild `crates/web/dist` only if it is tracked.
- Done when: `npm test` and `tsc --noEmit` pass. Size S.

### T-6: contract, decision record, review
- Add the id to CONTRIBUTING's amendments; one paragraph in `docs/decisions/ST-37-executor.md` (step 4b, why in `take_checks`); fmt, clippy, tests of `arbitre-agents` and `arbitre-cli` only; `07_review.md` (reviewer and ponytail-review). Size S.

## Order
T-1 -> T-2 -> T-3 -> T-4; T-5 anytime; T-6 last.

## Invariants and properties to tasks

| Id | Task | Check |
|---|---|---|
| INV-1 | T-1 | table test, literal booleans, boundaries |
| INV-2 | T-1 | `take_checks` order test |
| INV-3 | T-2 | `reading` test |
| PROP-1 | T-4 | three surfaces, marker file |
| PROP-2 | T-4 | revoke plus grant, marker present |
| PROP-3 | T-4 | eight parallel requests |
| PROP-4 | T-4 | killed processes, recover, still locked |

## Wrong cases to try in phase 7
Replace `>=` by `>` (equal-time test fails); drop the `unknown` result test (failure outcome test fails); test `last_outcome` presence only (success outcome); put the step after `playable`; check `authorized` absence as locked; compare `outcome.at` with `executing.started` instead of the go time; hide the check for the pilot; keep `NEXT_AUTHORIZED` for locked; keep "ask again" wording.
