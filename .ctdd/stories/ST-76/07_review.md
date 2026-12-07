# Code review: ST-76 Deterministic C-TDD cycle (closing review, PR 3 #292 on top of PR 0-2)

## Verdict: APPROVED after fixes (pilot, 2026-12-07)

Initial verdict on `2365dbd`: CHANGES REQUIRED. All findings fixed in `27074d93` (see "Fixes after review").

Reviewer: phase-8 reviewer (did not write the code), reviewer method plus a ponytail pass. Head reviewed: `st-76/pr3` at `2365dbd`.

## Summary

The launch path is sound on the points that carry the most risk: a failed launch cannot remove a copy holding work (F-15 holds), only the pilot route can launch, the key and the caps are checked under the lock and survive a restart, and the contract additions are add-only and written down. Two defects in the launch path must be fixed before merge: the base of a launch after a fix round picks a stale commit, so the second review does not see the fix (R-1), and Light is inferred from the absence of a `skeleton` phase, which wrongly makes every legacy work item Light at `code` submit (R-2). The cap alert tells the pilot three ways out that all hit the cap again (R-3).

## Rule coverage (PR 0 to 3)

| Rule | Status | Implemented / tested |
|---|---|---|
| RG-76-1 two cycles | Covered | `chantier.rs` `builtin_full/light`; `tests/chantier.rs` names and roles, `the_repository_cycle_beats_the_default_which_beats_the_builtin_row_6` |
| RG-76-2 proposal, pilot confirms on the digest | Covered | `cycle.rs` (`size_l_is_full`, `zone_not_on_base`, full path / frozen), wiring `a_stale_or_missing_digest_is_refused_gesture_changed...`, `light_against_a_full_proposal_is_the_pilots_and_raises_cycle_lightened`, `the_sheet_inputs_are_optional_and_the_action_stays_pilot_only` |
| RG-76-3 one session per phase, launched by code | Partial | launch on validate / back / resume tested with literal model, round, base, message; base after a fix round wrong (R-1) |
| RG-76-4 pilot gates kept | Covered | `a_phase_waiting_for_the_pilot_launches_nothing`, `a_session_cannot_launch_the_next_phase_by_itself`, `launch_allowed("codeur")` refused in `tests/chantier.rs` |
| RG-76-5 prechecks at submit | Partial | sheet and code refusals with exact messages, `#[ignore]` at its line, lightened warning shown; Light wrongly inferred for legacy items (R-2); a deleted file reads as `/dev/null` (R-4) |
| RG-76-6 caps and idempotence | Covered, with R-3 | `a_restart_does_not_launch_a_second_time_launch_exists`, `the_fourth_da_launch_is_refused_cycle_cap_reached_and_alerts`, `a_reached_cap_launches_nothing_and_raises_the_alert`, `resume_on_an_idle_in_progress_phase_launches_a_new_round` |
| RG-76-7 alert kind | Covered | `the_alert_kinds_round_trip_through_the_record`; UI `alertsOf` / `alertWord` tests with literal texts |
| RG-76-8 Full-paths list | Covered | `scripts/lib/test_ci.py` `test_changed_zones_lowering_full_path_red`, `..._untouched_...`, `..._unreadable_red` |
| RG-76-9 no LLM transition | Covered | `machine.rs` pure (no store, clock, session read, `Ai` port); `only_a_pilot_entry_calls_for_a_launch` |

## Priorities checked

1. **Data loss (F-15): no loss found.** `undo` (`agents_session.rs:914`) removes `rec.copy`, a path built from a fresh random session id, so it never names the base's copy, another phase's copy or an existing session copy. `Git::worktree_remove` (`crates/sources/src/git.rs:233`) has no `--force` (a copy with changes is refused), removes only that path, and drops only the branch of the worktree at that exact path with `branch -d` (merged only). When `worktree_add_at` itself failed, the path is not a worktree: the remove errors and is ignored; `add_at` drops only a branch it created. `start` sits after `--`, and `base_of` checks hex. Tested by `a_failed_launch_keeps_the_existing_copy_and_leaves_the_phase_in_progress`.
2. **Pilot-only: holds.** `decide`, `reopen`, `amend` are `pilot(...)` descriptors (presence route); `submit` launches nothing; `machine: true` is set only by `launch_machine`, never from input (a hand `base` stays `base_unsupported`); `next_launch` needs the last history entry `by == "pilot"`. Only the pilot can `reopen`.
3. **Idempotence and caps: hold, two exits unclear** (R-3, R-5).
4. **Deviations:** fix round base, see R-1 (the deviation is right for `code` but wrong for the phase after it). precheck.rs fixes (story dir from `story_id`, excluded files outside the Light clause) are correct and tested by two new tests with literal ids. The private `git diff` helper is not a re-implementation: `crates/diff` has only `--name-only` readers (`repo::changed`), no added-line parser; acceptable with its `ponytail:` line, but see R-4. New outputs `launched`, `launch_refused`, `warnings`, `lightened` are add-only and listed in `CONTRIBUTING.md` and the glossary.
5. **Tests:** literal values, exact ids and messages; the UI tests assert the exact words. Two tests encode R-1 and must change with it.
6. **Frozen contract and module rule:** add-only (port method with default body, new outputs and fields). `crates/agents/src/machine.rs` depends on `crate::chantier` only; the wiring does the I/O.

## Findings

### [MAJOR] R-1: the phase after a fix round starts on its own stale submit, not on the fix
- **Ref**: RG-76-3 (Base), A-14 linear chain
- **File**: `crates/agents/src/machine.rs:42` (`stored_base(c, &phase.name).or_else(prev)`)
- **Description**: the phase's OWN last submit wins over the previous phase's. Reproduced on a Light item (probe test, then removed): sheet c1, code c2, review c3, `back-code`: code round 2 starts at c2 (the review's `07_review.md`, named in the message, is not in that copy); code round 2 submits c4, the pilot validates: **review round 2 starts at c3, without the fix c4**. The second review reviews the old code. Same for `skeleton` after a `back-da`.
- **Action required**: the line is linear (A-14), so the latest stored commit of the whole history is the tip: `c.history.iter().rev().filter(submitted|validated).map(base).find(non-empty)`. This also deletes the `prev` fallback. Fix `machine.rs` test `a_fix_round_starts_on_the_phases_own_last_submit...` (expected `c5`) and `agents_chantier_tests.rs:1384` (expects `c4`, encodes the bug); add one test: review round 2 starts at the code round 2 submit.

### [MAJOR] R-2: Light is inferred from "no `skeleton` phase", so legacy work items are Light at `code`
- **Ref**: RG-76-5 (Light clause), A-5 (existing items keep their phases)
- **File**: `crates/cli/src/wiring/agents_chantier.rs:1202` (`light: !phases("skeleton")`)
- **Description**: legacy ST-39 cycles (`story, specs, plan, da, code, review`) have no `skeleton` phase. A legacy work item named after a story gets the `code` precheck with `light = true`, so any changed Full-zone file is refused `full_zone_in_light`, and the pilot cannot override a refused submit.
- **Action required**: one condition: `light: phases("sheet") && !phases("skeleton")` (the built-in Light shape), or store the confirmed cycle on the record. One wiring test with the legacy fixture and a Full file.

### [MAJOR] R-3: the cap alert gives three ways out that all hit the cap again
- **Ref**: RG-76-6 ("the pilot decides"), T-9
- **File**: `crates/web/ui/src/progress.ts:200` (`ALERT_WORDS.cap_reached`), `crates/cli/src/wiring/agents_chantier.rs:1283-1284`
- **Description**: the counts are permanent (`launched("da")` counts every `da` session, `reopened("code")` every `reopened` entry). After `cap_reached`, `resume`, a new `back-code` and a hand `session start` all go through `launch_gate` and are refused again. The only exits are `amend` with a differently named phase (an `amend` that keeps the name `code` still counts the old entries) or `abandon`. The text on the screen sends the pilot round in circles.
- **Action required (smallest)**: say the real exits in `ALERT_WORDS` and in the refusal message (amend the remaining phases, or abandon). If the pilot should be able to continue past the cap, count only since the last `amended` entry; that is a spec decision for the pilot.

### [MINOR] R-4: a deleted file is read as `/dev/null`; an added line starting with `++ ` is read as a file header
- **File**: `crates/cli/src/wiring/agents_chantier.rs:707`
- **Description**: `+++ /dev/null` becomes the path `/dev/null`, so deleting dead code (boy-scout rule) refuses the submit with `file_not_planned /dev/null:0`; with `--unified=0` an added line whose text starts with `++ ` appears as `+++ ...` and opens a fake file.
- **Suggestion**: skip `/dev/null` and take the path from the `diff --git` line (or `--- a/`), and treat `+++ ` as a header only right after a `--- ` line.

### [MINOR] R-5: after a refused machine launch, `resume` can be refused when every session is released
- **File**: `crates/cli/src/wiring/agents_chantier.rs:888` (`idle` needs at least one unreleased session)
- **Description**: if the submitter has ended and been released, the phase is `in_progress` with no session and `resume` is refused; the exit is `reopen <current phase>` (which, for `code`, counts toward the cap). Not said on the screen or in `launch_refused`.
- **Suggestion**: `idle = mine().all(|(_, s)| !s.live())` once the phase has no live session, or say `reopen` in the refusal message.

### [MINOR] R-6: the story's `reopen` sentence is not what the code does
- **File**: `.ctdd/stories/ST-76/01_story.md` RG-76-3 ("A direct `reopen` of an earlier phase while a later one has a live session hits `launch_exists`")
- **Description**: the key is per phase, so reopening `da` while a `code` session is live launches a `da` session; the `code` session keeps running on a closed phase (its `submit` is refused). No data loss. Fix the sentence or ignore.

### [MINOR] R-7: two hex checks for one fact
- **File**: `crates/cli/src/wiring/agents_session.rs:764`, `crates/cli/src/wiring/agents_chantier.rs:684`
- **Suggestion**: one `is_commit(&str)` helper in the wiring, or rely on the port's `--` and git's own refusal.

## Ponytail

- `machine.rs` `Launch.phase` and `Launch.round`: the wiring uses neither (`launch_gate` recomputes the key from the record). Keep `round` only inside `message`, delete the two fields (tests assert on `role`, `base`, `message`).
- `machine.rs` `stored_base` + `prev` fallback: replaced by one `rev().find` over the history with the R-1 fix (fewer lines, one rule).
- `Chantier::submit_with` next to `submit`: fine (one caller each); no cut.
- `progress.ts` `CHANTIER_LIST` / `CHANTIER_SHOW` exported constants for one use each: inline the strings if nothing else imports them.
- `check_submit` (`agents_chantier.rs`, ~90 lines in a Full-zone file): the sheet and code branches are pure glue around `precheck_*`; acceptable, but the `has` / `full` zone closures belong next to `zones::covered_zone` if a second caller appears.
- Nothing to add: no new dependency, no trait with one implementation, the port method has a default body.

## Next step

Fix R-1, R-2, R-3 (and R-4 if cheap) in PR 3, then merge on green CI.

## Fixes after review

- **R-1**: `machine.rs` `tip()` takes the latest stored base of the whole history (no `prev` fallback); tests `a_fix_round_starts_on_the_branch_tip_with_the_note_and_the_review` (c5), `the_second_review_starts_on_the_fix_not_on_the_first_review_base` (c3 then c4) and the wiring test `back_code_..._on_the_branch_tip` (c5). Wrong case tried: forward iteration fails them.
- **R-2**: `agents_chantier.rs` light = `phases("sheet") && !phases("skeleton")`; test `a_legacy_work_item_is_never_light_at_code_submit`. Wrong case tried: the old condition refuses the submit.
- **R-3** (pilot decision 2026-12-07: caps never reset on their own): pilot-only input `extend_cap` on `decide` with `resume` or `back-<phase>`; the cap offset is stored add-only (`cap_da`, `cap_code` on the record) and `launch_gate` counts since it; the alert clears with the launch. UI: "Allow one more round" on the cap alert (`progress.ts`, `screens/Progress.tsx`). Tests: a plain resume at the cap is refused again, with `extend_cap` it launches; `extend_cap` on `validate` is `phase_invalid`; a session is refused `pilot_only` (decide is pilot-only). Wrong case tried: without the offset the extend test fails.
- **R-4**: diff reader skips `+++ /dev/null` and reads `---`/`+++` as headers only before the first hunk of a file; test `the_diff_reader_skips_a_deleted_file_and_keeps_a_plus_plus_line_as_content` (fails with the old reader).
- **R-5**: `resume` condition is now "a session ran and none is live" (released ones count as having run); "no session ever ran" stays refused (existing rule); asserted in the resume test with a released session.
- **R-6**: story sentence aligned with the code (key per phase).
- **R-7**: one `is_commit` in `agents_session.rs`, used by `base_of` and the diff reader.
- **Ponytail**: `Launch.phase`/`round` and the `prev` fallback deleted (unused). `CHANTIER_LIST`/`CHANTIER_SHOW` kept: imported by `Progress.tsx`.
