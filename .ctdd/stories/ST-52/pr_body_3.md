## What

"Request changes" now carries a note to the session (frame 06, step 3), the last slice of ST-52. Full cycle: the slice touches `crates/agents` and the contract (addenda in `02_specs.md` RG-ST52-9 and 10, `03_archi.md` decisions 14 to 18, `04_plan.md` T-8 to T-10, `05_da_review.md` "PR 3", `07_review.md` "PR 3").

- `agents.chantier.decide` gains an optional `note` (add-only). Cleaned to one line, at most 500 characters, `resume` only; stored in the `resumed` history entry (key written only when non-empty, old records decode unchanged); `show` history rows carry `note`; the output carries `push`.
- The note is relayed as a pushed reply through the ST-38b path (`new_push`, `PushKind::Pilot`, the existing delivery tick), to the session that handed the phase over, in the same batch as the transition. No second push path.
- The screen: a note field under the plan review (count, 500 limit), kept on a refusal and emptied on success; Approve sends no note; the result line says whether a session could receive it. The "note is not sent" wording is gone.
- One contract line in `CONTRIBUTING.md`.

## Trade-offs (and where)

- **Target session = the submitter of the phase** (A-9, `Chantier::submitter` in `crates/agents/src/chantier.rs`, `note_push` in `crates/cli/src/wiring/agents_chantier.rs`). The frame says "the orchestrator"; a work item does not name the project's orchestrator session. Reversible in those two places.
- **Note only with `resume`, refused otherwise** (A-10, `decide_with`): a push after `back-<phase>` would fail on every tick (`reserve_resume` checks the role against the phase). Refused rather than ignored.
- **Over-length is refused, never cut** (`clean_note`, `wake::NOTE_MAX` = 500, the number already used for a sent-back note).
- **No session to reach is never a refusal**: the decision applies and the note stays in the history; the screen says so.
- **`show` is an open read**, so sessions can read notes (DA F-12); the screen says it.
- `write_step` stays as a wrapper of `write_step_with` to avoid editing callers in other files (ST-61, ST-70 neighbours).

Arbitrations A-9 and A-10 are in `.ctdd/stories/ST-52/arbitrations.md` with their reversible defaults.

## Wrong cases tried

Each behaviour broken once, the named test seen failing, then restored:
- cap `> NOTE_MAX + 1`: `the_cap_is_500_characters_after_cleaning_and_refuses_never_cuts_case_36`
- `bare()` removed in the `validate` arm, then in the `back-` arm: `a_note_goes_with_resume_only_case_38`
- `log_note` replaced by `log` (note not stored): three tests in `crates/agents/tests/chantier.rs`
- `.rev()` removed from `submitter`: `the_submitter_is_the_last_session_that_handed_the_phase_over`
- `strip_control` removed: `no_note_or_a_blank_one_stores_nothing_case_35`, `a_note_is_one_line_...case_37`
- `note` written even when empty: `no_note_or_a_blank_one_stores_nothing_case_35`
- `can_push` filter removed / session-of-this-work-item check removed / `!released` check removed: `without_a_session_to_reach_the_note_stays_in_the_history_cases_39_40` (a different assertion each)
- push writes dropped from the batch: the three relay tests in `agents_wake_tests.rs`
- UI: `decideInput` sending the note with Approve, or untrimmed; `noteLine` branches swapped: `progress.test.ts` case 44

## Checks

`cargo fmt --check`, `cargo clippy -p arbitre-agents -p arbitre --all-targets --all-features -- -D warnings`, `cargo test -p arbitre-agents -p arbitre --all-features`, `npm ci`, `npm test`, `npm run build` (rebuilt `crates/web/dist` committed). `scripts/ci.sh` not run in full (rule #173). `Progress.tsx` is Gen with no component test; checked by `tsc` and by reading.

## Mutation catch-up (suspended this sprint)

`crates/agents/src/chantier.rs` (`clean_note`, `decide_with`, `submitter`, history codec), `crates/cli/src/wiring/agents_chantier.rs` (`decide`, `note_push`).

Closes #128

🤖 Generated with [Claude Code](https://claude.com/claude-code)
