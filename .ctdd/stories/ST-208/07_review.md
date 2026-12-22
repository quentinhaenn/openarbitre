# ST-208 review, PR 1 (T-1..T-8, S-A1 Bound transitions)

Phase 8, adversarial, read-only on code. Scope: `git diff origin/main...HEAD` on `story/st-208-bound-transitions`, PR 1 tasks only (T-9 contract and all PR 2 tasks out of scope). Full zone. Inputs read: `01_story.md`, `02_specs.md` (RG-208-1..26, 45/46 shape, 48..51), `03_archi.md`, `04_plan.md`, `05_da_review.md`, `06_skeleton.md`, `state.json`.

Ran: `cargo nextest run -p anvil-agents -p anvil --all-features -E 'test(/bound|transition|ended_by|end_names_session|launch_exists|cycle_law/)'`: 76 passed. Full suites, clippy, fmt and `npm test` not re-run here (the coder's report covers them; the PR body must list them).

## Verdict

**Changes requested.** The core is sound: `rev`, attempt, the append-only history, the fence, the two-step submit, the closing push and `launch_gate(expected)` are right and tested by tests that fail when the rule breaks. Four blocking findings, all small: one rule left out (RG-208-13 by attempt), one replay hole on the most common gesture (sheet `validate`), one input that production cannot send (`cites`), and a law that states nothing (`cycle.law` INV-04/REF-04).

## Blocking

**B-1 A sheet `validate` replay never returns `already` (AC-3, RG-208-9, scenario 4).**
`chantier.rs:905-909`: the payload hashed into the event key holds `confirm` (`light:lightened:base`), which the server derives from the sheet view (`agents_chantier.rs:1827`, `seen.commit`, `proposal`), not from what the pilot sent. On the replay the sheet is already validated, so `on_sheet` is false (`agents_chantier.rs:1788`): the request takes the non-sheet branch, which refuses `phase_invalid` when `cycle`/`size` are sent (`:1844`), or otherwise builds `confirm: None`, a different payload, hence `rev_stale`. A double click on "validate the sheet" (the first pilot gesture of every story) answers an error instead of `already: true`. Safety holds (one entry, one launch), the contract does not. `double_validate_gives_one_entry_and_one_launch` uses phase 1, not `sheet`, so no test sees it.
Fix: hash only what the pilot sent (option, note, cites, `digest`, `cycle`, `size`), and look the key up before any sheet-specific check; add the sheet double-validate wiring test.

**B-2 RG-208-13 is not implemented: `idle` is not keyed by attempt.**
`agents_chantier.rs:1786-1787` keeps the pre-S-A1 rule: "some session of the work item ever ran, and no non-released one is live", whatever its attempt. RG-208-13 wants "no live session of the current attempt, and at least one non-released record of the current attempt". Consequences: a phase whose current attempt never got a session (records of attempt 3 only, current 5) accepts `resume` (spec: refused, the launch is owed); a live session of a fenced older attempt blocks `resume`. The doc comment `chantier.rs:863` ("`idle` is computed by the wiring from `Rec.attempt`") is false. The pure test `resume_in_progress_needs_idle` passes `idle` in, so nothing tests the wiring half.
Fix: filter `mine()` and `ran` on `r.attempt == Some(st.rec.attempt())`; add the two wiring cases of RG-208-13 (older-attempt records only: refused; one ended record of the current attempt: accepted).

**B-3 `cites` cannot reach production (RG-208-45 shape, AC-21 PR 1 half).**
`cites` is not declared as an input of `agents.chantier.decide` or `reopen` (`agents_chantier.rs` descriptors, around `:298-312` and `:349-358`). `dispatch.rs:82` calls `conforms`, which refuses an undeclared key (`catalog.rs:356`), so every CLI, MCP or web request carrying `cites` is refused `input_invalid` before the handler. `reopen_code_with_citation_starts_new_attempt_against_h1` passes because the harness calls `agents.execute` directly and skips `conforms`. The `show` history rows also do not return `cites`. Flagged by the coder.
Fix (pick one, the second is the ponytail one): declare `cites` (list of objects) on both inputs and in the history row of `show_out`, with one test through `dispatch`; or drop the `cites` wiring (`Ask.cites`, `cites_of`, `cites_in`) from PR 1 and land it with T-19 in PR 2, keeping the pure `check_cites`.

**B-4 `laws/cycle.law` states nothing (RG-208-51, AC-24).**
`laws/cycle.law:16-22`: `INV-04` ("INV-A1") ensures `submission.expected_rev >= 0` on a `u64`, a tautology; `REF-04` fires `\when \not expected_rev >= 0`, never. INV-A1 is also mislabelled (INV-A1 is "at most one session record holds `(work item, attempt)`"), and INV-A2 and INV-A5 are absent. "Vacuous until S-A5 PR 1" means no verifier runs it yet, not that its rules may be empty: a rule that cannot fail is a hollow test (`AGENTS.md`). TR-04 also misses `InProgress -> AllValidated` (amend with an empty list; a non-pilot last phase).
Fix: write INV-A1, A2, A5 in the law language if the compiler can express them; otherwise delete INV-04/REF-04 and say in the header which invariants land with S-A5 PR 1. Pilot arbitrates.

## Minor (fix in this PR if cheap, else list in the PR body / T-9 contract)

- **M-1 `validate` without `digest` is not compared** (`agents_chantier.rs:1851`, flagged by the coder): for a non-sheet phase an absent `digest` becomes the shown one. Bounded: `rev` already binds the submission (a new submission is a new entry), and `docs` is empty outside `sheet` until S-A4. RG-208-50 makes `digest` an input of `validate`; either refuse its absence or state the deviation in the T-9 contract rows.
- **M-2 Check order vs RG-208-6.** Several specifics answer before `rev_stale`: `extend_cap`, a note on `validate`, `story_of`, `size` and the sheet view (`agents_chantier.rs:1793-1827`); in `end_run` the forge read and `chantier_not_ended` (`agents_end.rs:548`). The actor check precedes the replay in `apply` (spec: after the lookup, harmless). A stale tab may see a specific refusal instead of `rev_stale`; no write happens either way. State it or move the `pilot_apply` prefix (replay, live, `rev`) first.
- **M-3 The session record is not re-read under the lock** (`submit_by`, `agents_chantier.rs:2074-2111`): `by.attempt`/`by.released` come from the `Rec` read before step 1. The attempt half is safe (the record is re-read under the lock), but a release landing between the steps is not seen. Re-read `by` under the lock or name the window in the PR body.
- **M-4 `rev_stale` state built with `SheetView::default()`** (`stale_error`, `:2526`): the `digest` field of that state differs from `show` for an old-shape `sheet` submission. Display only.
- **M-5 `launch_exists` lost its `field: "phase"`** (`:2366`, `ActionError::refusal`). Contract change: list it in T-9.
- **M-6 Replay output `rev`** is the keyed entry's position (RG-208-9), but the descriptor says "Number of history entries now" (`:223`, `:446`). Align the text.
- **M-7 Unbound transitions stay public**: `Chantier::decide`, `reopen`, `submit`, `submit_with` (deviation 1, about 85 test sites). No production caller left (grep), but nothing stops a new one from bypassing `rev`. A one-line doc warning on each, or `#[doc(hidden)]`.
- **M-8 Stale comment** `transition.rs:2` ("Skeleton: bodies in phase 7").
- **M-9 Proptest `every_validated_entry_of_a_pilot_phase_is_a_pilot_event`**: `zip(who.iter().cycle())` runs zero steps when `who` is empty; use `0u8..3` per op instead (`prop::collection::vec((op(), 0u8..3), ..)`).

## Per rule group

**A. History, `rev`, attempt (RG-208-1..5).** Correct. `rev = history.len()`; `attempt()` is the 1-based position of the latest `{created, validated, resumed, reopened, amended}` while a phase is current, 0 otherwise (`chantier.rs` `attempt`); `stamp` writes the copy on new entries only; `event` on the last entry. Tests able to fail: `attempt_after_resume_is_entry_position`, `amend_readding_a_run_phase_gets_a_new_attempt` (reusing the round fails it), `empty_history_attempt_is_zero`, `decode_roundtrip_of_new_fields`, proptest `rev_only_grows_and_no_entry_is_rewritten` (prefix equality catches an edited old entry).

**B. Pilot events (RG-208-6..10).** Key `<rev>:<option>:<64-hex sha256 of canonical()>` (DA O-4) built in the wiring (`pilot_apply`), compared by exact equality; a refused key is re-evaluated (`refused_key_is_not_a_replay`); same rev, other payload gives `rev_stale` (`same_rev_other_payload_is_rev_stale_not_already`); rev 0/absent refused (`stale_rev_is_refused_with_state` with 0, 1, 3); `rev_stale` carries `{rev, state}` (`stale_rev_via_the_route_returns_current_state`); lazy digest (`old_entry_with_empty_digest_gets_lazy_expected_digest`, `s1_item_without_stored_digest_validates_with_the_lazy_digest`); `gesture_changed` before specifics and after the table (`digest_mismatch_is_gesture_changed_before_table_message`). INV-A2: `no_non_pilot_event_validates_a_pilot_phase` plus the proptest. Open: B-1, M-1, M-2.

**C. Table (RG-208-11..15).** `transition::cell` is an exhaustive match; `table_cells_match_rg_208_11` pins every cell literally (changing one cell fails it); `generated_state_by_event_matrix_matches_table` checks `apply`/`submit_as`/`launch_allowed` against `cell()` in both directions (36 pairs, Rebind is PR 2). `phase_waiting` before the role check (`launch_while_to_validate_is_phase_waiting`). Back on `AllValidated` refused: consistent with RG-208-12 (`back-q` is a decision on `to_validate`). Note: `back-q` now goes through `reopen_with`, which admits `q` equal to the current phase (old `decide_in` required `q` strictly before); harmless (it reopens the phase it is on), but RG-208-11 says "ok if q before p". Open: B-2 (RG-208-13).

**D. Fence, session record, `launch_gate` (RG-208-16..20).** `fenced` is right (`Some(a) if a == cur && cur != 0`; final; released); `fenced_table` covers current/old/None/released/final/ahead, and `>=` fails it. `Rec.attempt` parsed as `Option<u32>`, written from `Gate.attempt`. `launch_gate` refuses `phase_changed` on a stale expected attempt before the role check, and keys `launch_exists` on `r.attempt == Some(attempt)`; the driver treats both as nothing to do (`launch_next`). `resume_then_reopen_sheet_before_driver_gives_only_the_sheet_launch` (AC-9) and `second_launch_of_same_attempt_is_the_same_launch` fail on a round key. The check and the write of a launch run under the same lock as pilot events (`sessions.lock`, `every_write_of_a_work_item_waits_for_the_launch_lock_rg_1_11`); the driver runs after unlocking. The pilot `review` change appends `reviewed` with `rev` and a key (arbitration 7); a session's review goes through `session_fence`.

**E. Two-step submit, closing push (RG-208-21..24).** Step 1 fences, reads `rev0` and the head once, prechecks outside the lock; step 2 re-reads the record, `submit_as` refuses `session_fenced` then `phase_changed` then role/state, and stores the step-1 head (never re-read). The `handed over; stop` push is in the same batch as the entry, keyed by the new `rev`: exactly one per accepted submit, none on refusal (`accepted_submit_queues_exactly_one_closing_push`, `refused_submit_queues_none`). Seams order competing events deterministically (`reopen_between_precheck_and_transition_is_phase_changed` with a `law_saved` entry; deviation 3 accepted: a reopen fences first). Open: M-3.

**F. `end`, `abandon` (RG-208-25, 26).** Session callers get `not_pilot_action` before any write (`session_end_is_not_pilot_action_and_writes_nothing`, `end_names_session` rewritten to the new rule with a real assertion); the system end (`close_merged`) passes `Actor::System`, no `rev`, no key (`reconciler_end_needs_no_rev`); the pilot end/abandon carry the key; outside-cycle writes two entries with the key on the last.

**K. Compatibility, outputs, UI, law (RG-208-48..51).** Old entries decode with defaults (`actor` from `by`); old session records hold no attempt and are fenced, and do not block a launch (`record_without_attempt_holds_no_attempt_and_is_fenced`, `old_shape_records_read_with_defaults`). `show`/`list` gain `rev`, `attempt`, `digest`. UI sends `rev` (and `digest` on validate) and shows `staleLine` on `rev_stale`/`gesture_changed`; the `npm test` case checks the literal input and the rendered revision. Open: B-3, B-4.

## Skeleton deviations (06_skeleton.md, 14)

All 14 accepted as reasonable, with these remarks: 1 (`submit_as` beside `submit`) see M-7; 2 (`Call` carries the hash) fine, `anvil-agents` keeps no sha2; 3 and 4 are correct readings of the spec's order (fence before `phase_changed` and before the table); 5 (`input_invalid` for 21 cites) matches RG-208-45; 9 (`reviewed` entry) accepted by arbitration 7, should be named in the T-9 contract; 10 (law ids TR-04/INV-04/REF-04, `RecordRow`) fine as ids, but see B-4 for content; 12 (mechanical updates) verified below; 13, 14 pre-existing.

## Coder flags

- Cites not declared in descriptors: confirmed, blocking (B-3).
- Validate without digest not compared: confirmed, minor (M-1).
- Replayed sheet validate not `already`: confirmed, blocking (B-1); root cause is the server-derived payload.
- `launch_carries_the_attempt` defect: fixed by the story session (`9de8cb1d`); the new assertion still fails on a wrong `next_launch` (system-last gives `None`, pilot-last gives 5).

## Test migration (no assertion weakened)

Read with `git show` on `3eaa0dd8`, `e6f05e35`, `650e4cf8`, `9de8cb1d`:
- `pilot_rev` injects the current `rev` only when a test sends none; explicit stale values are honoured.
- `end_names_session` now asserts `not_pilot_action` and no `ended` entry (stronger, matches RG-208-25).
- `a_restart_does_not_launch_a_second_time_launch_exists`: `launch_refused` goes from `launch_exists` to empty (RG-208-20); it still asserts no new launch and the session count.
- Round bumps replaced by a real submit and resume, or by `attempt = 1000` on planted sessions: the tests still count launches against a non-current key.
- `plant("chantier", scoped("p", c), ...)` fixes a planting on an unscoped key; no assertion removed.
- `Fx::submit_as` sets the session's attempt to the current one before every legacy submit: old submit tests no longer exercise the fence, which the bound tests cover.
The implementation commits (`04985279`, `541f0b80`, `8fa7b25a`) touch no test file (`git show --name-only`). Test changes live only in the four commits above; only `3eaa0dd8` and `9de8cb1d` say "story session" in their message, so the PR body should say who wrote `e6f05e35` and `650e4cf8` (AC-26).

## Ponytail review (over-engineering)

- `chantier.rs:228, :797`: yagni: `Entry.actor` is always `Actor::of_by(by)` in every writer, so the encode branch never fires. Keep `actor()` as a method over `by` until an entry needs to differ.
- `chantier.rs:1036` and `agents_chantier.rs:734`: shrink: two finders of "latest `submitted` of the current phase". One `pub fn last_submitted` in `anvil-agents`, used by both.
- `agents_chantier.rs:221, :341, :377, :413`: shrink: `moved_out()` built twice per action and indexed `[0]`/`[1]`. `outputs.extend(moved_out())`.
- `agents_end.rs:39` and four copies of the same `rev` property text in `agents_chantier.rs`: shrink: one shared `rev_input()`.
- `agents_chantier.rs:1161`: shrink: `cites_in` exists only because `cites_of` refuses a missing key; make `cites_of` return empty when the key is absent (or drop both, B-3 option 2).
- `transition.rs:2`: delete: the stale skeleton remark.

net: -40 lines possible.

## Fixes

Red tests first (commit "test"), then the fix; the red tests failed for the stated reason before it.

- **B-1 fixed.** `decide_write` looks the replay key up before any sheet check, and a `validate` is keyed by what the pilot sent (`digest`, `cycle`, `size`), not by the server-derived confirm (`pilot_apply_text`). Tests: `a_repeated_sheet_validate_is_already_one_entry_one_launch` (two shapes: with `cycle`/`size`, and digest only).
- **B-2 fixed.** `idle` counts the non-released session records of the current attempt only (none: not idle; a live one of an older attempt does not block). Tests: `resume_idle_is_keyed_by_the_current_attempt_rg_208_13` (current ok; older only, released only, live current refused; live older ignored). Five old tests planted records of a past attempt and expected `resume` to pass: they now plant records of the current attempt (`on_current_attempt`), as RG-208-13 requires.
- **B-3 fixed.** The catalogue forbids an object list and an optional list in an input, so `cites` is a required list of strings, one JSON line per citation (`cite_line`/`cite_from_line`, `cites_in` and the object parser removed), declared on `decide` and `reopen`, and returned in the `show` history rows. Test: `cites_go_through_the_catalogue_input_check_and_show_returns_them` goes through `dispatch::prepare`. Contract change for T-9: input and row form of `cites`.
- **B-4 fixed (by removal).** INV-04 was a tautology and REF-04 could not fire: both deleted. The compiler cannot state REF-04 over `released` (`submitter` is ambiguous with `Chantier::submitter`) and INV-A1/A2/A5 need the session record and history as law entities. `laws/cycle.law` keeps TR-04, now with `InProgress -> AllValidated` (submit of a last session phase, amend to nothing); its header names what lands with S-A5 PR 1 (INV-A1, A2, A4, A5). The law-sync test maps the new move. `anvil law compile --check` is clean.
- Minor done: M-6 (descriptor text), M-8 (stale comment), `cites_in` ponytail cut. Left: M-1 (refusing a missing `digest` breaks ~85 test sites: T-9 contract row or follow-up), M-2, M-3, M-4, M-5 (T-9), M-7, M-9 and the other ponytail cuts (`Entry.actor`, `last_submitted`, `moved_out`, `rev_input`).

# Phase 8 review of PR 2a (validated change, pure core), 2026-12-22

Independent Opus reviewer (skill `reviewer`, then `ponytail-review`), read-only, on `bf4c432f`. **Verdict: approve with changes.** It read the specs, plan and ST-199 contract, ran the code against real git 2.56.1 (800 `CANON` diffs, no collision between two different trees), and linked a scratch program against the crate to reproduce F1 and F3.

| Id | Severity | Finding | Answer |
|---|---|---|---|
| F1 | high, reproduced | `validated_change` took the latest submission even when the pilot had not accepted it: reject, then `amend []`, and the gate passed the rejected change | fixed: a `submitted` entry counts only while its phase is in the cycle and validated; RG-208-36 corrected; test on three variants |
| F2 | medium, reasoned | with no locator on the work item, the gate ignored the PR facts it was given | fixed: facts given are compared; RG-208-40 corrected; the test that pinned the old answer is rewritten |
| F3 | low, reproduced | `rebind` stored an empty hash or merge base, which made the record undecodable | fixed: `patch_unreadable` |
| F4 | low, reasoned | the carried anchors may belong to another validated change if the record moves between the read and the gate | duty written on `PrChange`; PR 2b re-checks `rev` under the lock |
| F5 | low, reasoned | `rebind` compares only the head with what the pilot saw; retargeting the PR changes the patch under the same head | open, PR 2b |
| F6 | process | `LineMap::anchors()` needs the pilot's signature before this PR merges | signed 2026-12-22, with a condition on numeric bounds, met (`docs/contract/ST-208.md`) |
| F7 | trivial | stale comment on `Entry.head`; `line_map.rs` not named in `zones.toml` | fixed |
| P1 | ponytail | an assertion repeated through the inner function | removed |
| P2 | ponytail | `NOT_REQUIRED_YET` is a named empty list | kept: it marks where S-A5 PR 2 plugs in, as planned |

Not covered by the review: clippy, formatting, mutation testing, `make graph`, F-ATLAS fixtures, other git versions, hostile configuration, a rebase as a separate operation, and the fixes themselves (written after it). About 8 % of clean merges of `main` in its deliberately ambiguous repositories were refused as `patch`; `rebind` is the way out.

For PR 2b: the same empty-value refusal where `Submission.change` is written; `rebound` in the declared history kinds of `agents.chantier.show`; `Ok(None)` is "no PR", never a permission to merge; F4 and F5; whether a rebind clears the alert.

## Wrong cases tried

Eleven breakages caught by `crates/agents/tests/change.rs`: binary `index` line dropped, unreadable read as unchanged, anchor counts ignored, anchor path ignored, `rebound` entry ignored, non-UTF-8 path accepted, check refusals dropped, `end_with` inverted, rebind on another head, rebind of an unchanged patch, anchor end off by one. A twelfth had no effect because the code was dead; that code was deleted.

After the review fixes, seven more, all caught: an unaccepted submission counts, a phase dropped from the cycle counts, a PR without a locator unchecked, `rebind` storing an empty merge base or an empty hash, an invalid range kept, a range end rounded.

# Phase 8 review of PR 2b (the fixed merge call and its card), 2026-12-22

Independent Opus reviewer (skill `reviewer`, then `ponytail-review`), by reading only, on `6802e23a`. **Verdict: approve with changes.** It found no path that merges another pull request or another head, and none that gives a merge to a shell. The fixes below were written after it and were not reviewed again by it; the story session read their whole diff.

| Id | Severity | Finding | Answer |
|---|---|---|---|
| I-1 | high, read not tried | `gh pr merge` itself refuses "blocked" and "behind" without `--admin` (cli/cli, `merge.go`, `blockedReason`); the raw REST call skips that program, so an account allowed to bypass the rules could merge a pull request its branch holds back, against the signed "no `--admin`" | fixed: `anvil_prs::held_back` at the go and at the run, the reading of `prs.merge` without its checks rows. Two contract rows, signed 2026-12-22. On this repository `enforce_admins` closes the bypass (told by the orchestrator session) |
| I-2 | medium | after `pr_head_moved` the card kept the old head, and the refusal blamed the agent | fixed: the refresh is offered before every merge go; neutral words with the server's message |
| I-3 | medium | no alert followed a merge into another branch when no work item is tied | fixed: the pull request is read once after every call; an alert names both branches |
| M-1 | low | a failed call and an open pull request give `failure`, though GitHub may finish later | kept, written as a known limit: a new run is bound to the same head |
| M-2 | low | an object deposited with a version cannot be authorized once the pull request moves | kept, known limit: deposit again |
| M-3 | low | the locked text gave no way out for a closed pull request | fixed |
| M-4 | low | the head of the last refresh was shown on finished gestures | fixed: only while the go is still to give |
| M-5 | low | locators compared with their case | fixed |
| M-6 | low | `GH_HOST` and `GITHUB_ENTERPRISE_TOKEN` reached `gh`, and the call ran in the copy an agent writes | fixed in both callers of `gh`; the call runs in `/` |
| M-7 | low | a critical target was matched on the words of the command, which a merge no longer has | kept, known limit: the declared `target` still counts |
| M-8 | low | `MergeCall` derived `Debug` with a token inside | fixed |
| P | ponytail | `grant` took an array it rebuilt; `token_of` returned an option every caller turned into the same error | fixed |
| P | ponytail | `cycle_gate` returns a head nobody reads | left |

The card shows what `blocker` said at the last refresh, checks included, with its age: with checks missing it says so and does not also say "behind". It is information; the refusal reads GitHub again.

## Second look, on the fixes (`34dd1794`)

Another independent Opus reviewer, by reading only, together with the `prs.merge` change. **Verdict: approve with changes.** Its other findings are recorded with `prs.merge`.

| Id | Severity | Finding | Answer |
|---|---|---|---|
| F3 | medium | a pull request merged or closed since the go read "not computed yet, try again" | fixed: `pr_not_open` first, same id and words as `prs.merge` |
| F4 | medium | the call succeeds but the pull request cannot be read back: no alert | fixed: the alert says the branch could not be checked |
| F5 | medium | the second read of a run saw the target branch and ignored it | fixed: another branch there is `patch_unreadable`, nothing starts; the next run says where it went |
| F6 | minor | "a review is probably missing" when a required check fails | fixed |
| F8 | minor | the contract claimed more variables removed than the code does | fixed: the contract names them, one list for both callers |
| F9 | minor | the agent's request was matched to its pull request with the case | fixed |
| P | ponytail | `match merging`, `Shown` rebuilt, reversed "unstable" test | done |

## Third review: the fixed merge call and the merge of `main` (2026-12-23)

Independent Opus reviewer, reading only, over `68ed8908`, `b8922a40` and the merge of `main` (`084c8155`, `1c682a9f`). No bypass of the go found.

- **Fixed. A project with two repositories ended a validated merge `outside_cycle`.** The change is recorded from the submitting session's clone and was read back from the work item's repository. `change_root` now gives the five readers the same clone (close, manual `end`, merge go, `show`, rebind). The older test passed because it simulates the change; `the_validated_change_is_read_in_the_session_s_clone_not_the_work_item_s_repository` uses real git and fails with `Outside` when the helper returns the item's repository.
- **Open, not in this PR. The new review page (`ReviewG3.tsx`) still follows a pull request moved to another branch:** `prs.merge` binds the old list only. The server still refuses a branch other than the one sent.
- Two expectations of tests that had never run were wrong (`timed_out` for `timeout`; a draft go with no `h1` anywhere, while its fingerprint now holds the copy's head). No product code changed for them.
- Wrong cases tried after the merge: each of the six refusals removed from `held_back` fails the rules test; the check removed at the go, or just before the run, fails three tests each.

# Phase 8 review of `prs.merge` bound to its branch (M-a to M-c), 2026-12-22

The same second reviewer, by reading only. **Verdict: approve with changes.** The answers were written after it and nobody else has read them.

| Id | Severity | Finding | Answer |
|---|---|---|---|
| F1 | blocking | the gate's test sent no `base` | fixed; that test has not run yet |
| F2 | major | after a retarget the box armed Merge, or an open confirmation or reason, for the new branch | fixed: another branch starts a new box, and the old list does not refresh on `pr_target_moved`. Wrong case tried: `render/review-live.mjs` fails without either half |
| F7 | minor | a merge that lands elsewhere is silent without a tied work item | known limit in the contract |
| F10 | minor | the refusal repeats the server's words | left |

Since then (2026-12-23): the F1 test ran and passes, with the targeted tests of the handoff. The third review found the same branch move still followed on `ReviewG3.tsx` (`review-reading`'s file): open.
