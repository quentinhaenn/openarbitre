# Review: ST-38b (PR 1 to PR 3, T-1 to T-8)

Phase 8: the `reviewer` and `ponytail:ponytail-review` skills were invoked on the diff `origin/main..st-38b/pr3`. Both returned instructions only; their axes and formats were applied by hand. Local branches `st-38b/pr1` (PR 1, to be pushed as `st-38b/story`, which another worktree holds), `st-38b/pr2`, `st-38b/pr3`, stacked.

## Verdict: APPROVED, with the gaps below named. Merge of PR 2 waits for the live run (A-6, Quentin's gesture).

## Conformity
| Rule | Status | Notes |
|---|---|---|
| RG-ST38b-1.1 to 1.5, INV-ST38b-1 to 5 | covered | rows 1 to 17 (rule level, in-process store, binary with a fake `claude`); `role.set` is `pilot_only` (flag test, pilot-actions list) |
| RG-ST38b-1.6 launch without `model`, A-9 role word | covered | rows 7, 9, 11, 18 |
| RG-ST38b-2.1 to 2.4, INV-ST38b-6 to 8 | covered | rows 19 to 36, 74 to 76; rows 26 and 30 through two real processes and a proven token |
| RG-ST38b-2.5, PROP-ST38b-3 restart | covered | rows 38, 62: every binary call is a rebuilt process; pending pushes delivered later |
| RG-ST38b-3.1 to 3.8, PROP-ST38b-1, 2, 4 | covered | rows 39 to 61, 72, 73; the wrong case of PROP-ST38b-2 (idle at the poll, busy at the fresh read) kills the stop |
| RG-ST38b-4.1, INV-ST38b-9 | covered | rows 63 to 65 (66, 67 are ST-38a's, still green) |
| RG-ST38b-5.1, INV-ST38b-10 | covered | rows 68 to 71; a proptest over generated piles; CLI and tool server return the same document |

## Gaps (not hidden)
- **A-6 not run.** Resume wording, the copy's name and settings, the transcript model, `stop` on an idle session and `--bg` with the sandbox are known from S7's text and fixtures only. `agents_wake_live` is written (`#[ignore]`), the how-to is in PR 2's body. Until it passes, the rule "identity after a resume" is shown for every linked session.
- **Row 72 scope** is tested with three answered gestures of a released session, not 200; **R-5** (the scan's read cost per tick) is not measured.
- **Row 40** is covered with a decision chosen through the store (`ItemOp::Choose`), not through the interface.
- `attach` holds the launch lock across one tool read (8 s at most); a delivery blocks the tick up to the adapter's timeouts (stated ceilings, `docs/decisions/ST-38b-resume-push.md`).
- No automatic link of a resume done outside OpenArbitre (A-5).

## Findings applied
- Reviewer: a test written late (`a_delivery_planned_on_a_state_the_session_left...`) failed from the start and made six mutations look killed; found by CI on PR 2. Fix: the mutation batch is only read against a green baseline now, and the six were rerun (all killed).
- Reviewer: the first transcript fixture had one own line, so "first instead of last line" survived; a second line was added. A path-climbing id (`../escape`) survived until a test planted a file to find.
- Reviewer: three survivors in PR 2 (planned state not rechecked under the lock, cap counting the session itself, dedupe by stored keys) each got a direct test.
- Reviewer: the ST-38a live test passed `--model`, now refused by the schema: it writes the role declaration into its scratch store (PR 1).
- Ponytail: no trait with one implementation (`Launcher` has the adapter and the simulator), no new dependency or crate, no new timer; `with_launcher` is `#[cfg(test)]`; the plan's PR 1 held the resume port and `wake.rs` with no caller: moved to PR 2 so each PR has no dead code. Kept, named: `Pending` and `model_pass` in the session wiring (the gap needs the launcher and the record), `fresh()` in `agents_wake_tests.rs` (a name clash with the constructor). net: about -10 lines possible, not worth a change.

## Wrong cases tried
Per behaviour, each broken once, the named test fails (lists in the three PR bodies): 7 in `role.rs`, 7 in the adapter transcript read, 16 in the launch and poll wiring, 12 pure ones in `wake.rs`, 34 in resume and push (6 re-run after the baseline fix), 5 in `where`. Survivors left: none known.

## Mutation catch-up (suspended this sprint)
Files to mutate: `crates/agents/src/{role,wake}.rs`, `crates/agents/src/adapters/claude_code.rs` (`model_from_transcript`, `effective_model_in`, `resume_args`, `parse_resumed`, `resume`), `crates/agents/src/launcher.rs` (simulator is test support), `crates/cli/src/wiring/{agents_role,agents_wake}.rs`, the edits to `agents_session.rs` (`model_pass`, `Pending`, `poll_once`, launch) and `arbitre_item.rs` (`where_of`).
