# Review: ST-70

## PR 2, interface (T-5, T-6)

Phase 8: the `reviewer` and `ponytail:ponytail-review` skills were invoked on the diff `origin/main..st-70/pr2`. Both returned instructions only; their axes and formats were applied by hand. PR 1 (server) has its own section below.

### Verdict: APPROVED, with the gaps below named

### Conformity
| Rule | Status | Notes |
|---|---|---|
| RG-ST70-4.1 labels (eight words) | covered | `SHOWN` in `model.ts`; frame 03a words, "Finished" replaces the server's "Stopped" in the panel |
| RG-ST70-4.1 five filters, order, counts | covered | row 13: `All 5, Waiting for you 3, Working 1, Silent 1, Idle or finished 0` |
| RG-ST70-4.1 fallback from `state` | covered | row 14 and the six-state table; `shown` wins over `state` |
| RG-ST70-4.1 unknown word reads `unknown`, in Idle or finished | covered | tests "shown wins over state" and "Idle or finished holds" |
| AC-4.3 old server | covered by tests, not by eye | against today's server, Waiting-for-answer and Silent tabs read 0 until PR 1 |
| "No sign of activity for N min" | covered | floored minutes; absent without `silent_secs` or when not silent |
| A-5 orchestrator line keeps server words | held | `STATE` and `orchestrator.ts` untouched; `Project.tsx` untouched (shared `SessionRow`) |

### Gaps (not hidden)
- No visual check against a scratch store: the UI is verified by pure-function tests and a clean build only. A server returning `shown` does not exist yet.
- The row badge stays the neutral `Badge` (as before); the frame colours it by state. Dot colour carries the state beside the word.
- `silent_secs` is trusted as sent; a negative value would print a negative minute count (the server floors from a non-negative age).

### Findings applied
- Ponytail: `silentLine(s)` was called twice in the row; computed once.
- Ponytail: the filter list reuses `Object.keys(SHOWN)` for All and one `inFilter` helper for rows and counts; no new module, no dependency. net: 0 lines worth cutting beyond the above.
- Reviewer: the `model.ts` comment on server states now says the orchestrator line keeps them (A-5).

### Wrong cases tried
Each broken once in `model.ts`, the named test fails:
1. `waiting_answer` left out of Waiting for you: "frame 03a" fails.
2. Silent filter also holds `working`: "frame 03a" fails.
3. Idle or finished loses `unknown`: "Idle or finished holds" fails.
4. Fallback `inactive` to `working`: "without shown takes the word of its state" fails.
5. Fallback `stopped` to `idle`: same test fails.
6. `state` read before `shown`: "frame 03a", "shown wins over state" and the silent line test fail.
7. Word outside the list kept as is: "shown wins over state" fails.
8. Silent minutes rounded instead of floored: silent line test fails.
9. Silent line shown for a non-silent row: silent line test fails.
10. `silent_secs` not read by `toSession`: silent line test fails.
Survivors: none.

### Mutation catch-up (suspended this sprint)
`crates/web/ui` is TypeScript; no mutation tool applies.

## PR 1, server (T-1 to T-4)

Phase 8: the `reviewer` and `ponytail:ponytail-review` skills were invoked on the diff `origin/main..st-70/pr1`. Both returned instructions only; their axes and formats were applied by hand.

### Verdict: APPROVED

### Conformity
| Rule | Status | Notes |
|---|---|---|
| RG-ST70-1.1 derivation, rows 1 to 9 | covered | `agents_shown.rs` unit tests with literal words, boundary 1 800 000 / 1 800 001 ms, proptest for the closed list |
| RG-ST70-1.2 read only, INV-ST70-3 | covered | row 12: same rows twice, same number of store writes |
| RG-ST70-2.1 asks, rows 8 to 10, 9b | covered | store tests: decision, by-hand, authorize, go, consumed go, sent back, unproven, unnamed, two asks |
| RG-ST70-3.1 last sign, rows 11, 11c, 11d | covered | temp-home tests with `set_times`; Sim scripted answers on the list |
| Contract line, glossary, decision record | covered | `CONTRIBUTING.md` (2 rows, 1 bullet), `docs/decisions/ST-70-session-states.md` |
| A-1 to A-6 defaults | held | A-6: port method `Launcher::last_sign` |

### Gaps (not hidden)
- Row 11b (long command shown silent) is a stated ceiling, not tested.
- "Reads the sign for an `active` session only" is an optimisation: dropping the guard gives the same words, so no test can kill it (equivalent mutant).
- The proptest repeats the threshold of the code; the boundary is held by the unit and store tests.
- No check against a real Claude home by eye.

### Findings applied
- Ponytail: the empty-depositor `remove("")` after the loop folded into the filter of `asks`.
- Reviewer: `transcript_file` is one helper shared by `effective_model_in` and `last_sign_in` (no copy; ST-43 had not defined one).

### Wrong cases tried
Each broken once, the named test fails, then restored:
1. Id guard removed in `transcript_file`: `no_file_no_home_or_an_odd_id_gives_none`.
2. Sub-agent folder ignored: `a_newer_sub_agent_transcript_wins...`.
3. `>=` instead of `>` on the age: `silence_is_strictly_after_thirty_minutes...` and `the_threshold_is_exact_to_the_millisecond_row_2`.
4. Rows 4 and 5 swapped: `the_tool_prompt_comes_before_an_ask...`.
5. Rows 1 to 3 after row 5: `an_ended_session_shows_no_wait...` (unit and store).
6. Authorized requests counted: `a_failed_critical_run...`, `an_authorize_waits...`.
7. `verified` ignored: `an_unproven_or_unnamed_depositor_gives_no_ask_row_10`.
8. `waiting()` ignores the recipient: `a_request_addressed_to_the_agent_is_no_ask_row_9`.
Survivor: the `active`-only guard on the sign read (equivalent).

### Mutation catch-up (suspended this sprint)
`crates/cli/src/wiring/agents_shown.rs`, `crates/cli/src/wiring/agents_session.rs` (`session_list`), `crates/cli/src/wiring/agents.rs` (`waiting`), `crates/agents/src/adapters/claude_code.rs` (`transcript_file`, `last_sign_in`), `crates/agents/src/launcher.rs` (`SimLauncher::last_sign`).

