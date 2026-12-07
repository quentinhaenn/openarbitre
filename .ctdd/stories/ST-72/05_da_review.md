# Devil's Advocate review: ST-72

Applied by hand (the skill returns instructions only), against `01_story.md`, `02_specs.md`, `03_archi.md` and the code at `origin/st-61/code`.

## Iteration 1: verdict PASSES WITH RESERVATIONS

No blocking finding that only Quentin must answer: every question has a reversible default in `arbitrations.md`. Findings folded into the specs (v1 to the version in this folder) and plan v2.

### [MAJOR] F-1: the unlock path does not exist on the page
- Axis: Coherence. Source: `card.ts` `runOf` and the `go` filter; `agents_pilot.rs` `revoke`.
- After Withdraw the request is `waiting` with no go time, so ST-61's row 5 does not hide the outcome and `go` is filtered: the pilot cannot give a new go, and `grant` is pilot-only (no CLI). The requirement "withdraw and re-grant unlocks" is impossible. Folded: US-4, RG-4.1, A-5, T-5.

### [MAJOR] F-2: "Check live state" never unlocks
- Axis: Completeness. Source: `exec::close_lost`, `recover`.
- Recovery writes `unknown` only; it cannot resolve to done or failed. Folded: RG-2.2 (rule keyed on the stored result), A-1, said plainly in the PR body. No writer added.

### [MAJOR] F-3: a repeated grant does not restamp the go
- Axis: Edge cases. Source: `agents_pilot.rs` `grant` (`Go::Unchanged` returns before writing).
- Granting again with the same fingerprint while the go is held changes nothing, so it cannot unlock. Folded: RG-2.1, matrix row 10, T-4.

### [MAJOR] F-4: the session is told to run
- Axis: Security and integrity. Source: `reply.rs` `NEXT_AUTHORIZED`, `OUTCOME_RECOVERED` reason.
- A locked request reads `authorized` with "run it", and the lost-run refusal says "ask again to rerun": both push the session into the refusal. Folded: RG-3.1, RG-3.2, T-2, T-3.

### [MAJOR] F-5: existing tests contradict the rule
- Axis: Regressions. Source: `crates/cli/tests/agents_exec.rs` `a_request_that_recovers_a_lost_run_never_launches` ("asked again, the kept go runs"), the timeout test.
- Folded: R-1, T-3.

### [MINOR] F-6: where the check sits
- Axis: Security. `taker_rule` is also the step-7 recheck; the rule there would be dead (outcomes change only under the lease). A check in the page route or the CLI would miss the session's MCP path. Kept in `take_checks`; `INV-2` fixes the order. Folded: RG-1.2, 03_archi.

### [MINOR] F-7: a lost run with a kept go
- Axis: Edge cases. The first request after a lost run is refused `gesture_outcome_recovered` (it closes the run), the second `gesture_outcome_unknown`. Two different ids for one situation; kept (ST-37 behaviour, existing contract). Matrix row 11.

### [MINOR] F-8: equal times
- Axis: Edge cases. Same-millisecond regrant stays locked (A-4); the comparison is the one ST-61 chose for display.

## Axes without a finding
- Concurrency: eight simultaneous requests are all refused before any `executing` write (PROP-3); the lease is taken first, the refusal releases it.
- Critical requests: the go is consumed by `settle`, so the existing refusal answers (matrix 6, 7).
- Contract: the id is additive; the reply's shape is unchanged.

## Recommendation
Proceed to implementation with plan v2. Questions for Quentin (non-blocking): A-1 (the button does not unlock), A-5 (Authorize returns on a withdrawn request).
