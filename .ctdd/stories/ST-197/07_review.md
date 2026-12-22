# Code Review — ST-197 PR 1, work state in the store

Reviewer: Opus, independent phase 8 pass (zone `Full`: authorization, submit gate). Skills invoked: `reviewer`, `ponytail:ponytail-review`.

- **Scope**: `git diff 8987547a..69705bd1` (merge base with `origin/main`), tree `eac3d373`. The review started at `407ec2d3`; `69705bd1` landed during it, changes documents only, and its contract text is the one reviewed.
- **Rules**: RG-197-1, 5..8, 10, 11, 16 (PR 1 part), 17 (task), 19, 23, 26, 28 (task), 29, 30. RG-197-24 dropped (strict cutover).
- **No test was run by this review.** Every finding comes from reading the code. The one measure (R-2) is read-only git commands.

## Verdict: CHANGES REQUESTED

Two majors: a code submit can pass with a task that is no longer done (R-1), and every code or review launch reads the whole tree file by file under the global session lock (R-2). No authorization hole was found: who may write, the fence, the scoping and the batches hold.

## Findings

### [MAJOR] R-1: a code submit passes with an undone task when the task moves after the prechecks

- **Ref**: RG-197-10, RG-197-26. File: `crates/cli/src/wiring/agents_chantier.rs:2858` (step 1), `:2863-2885` (step 2), task read in `check_submit`.
- **Why**: the tasks are read once, before `lock(&data)`. Step 2 re-reads the work item and the session, never the tasks. `submit_as` compares `rev`, and a task write does not move `rev` (the contract states this under "Limit", for the pilot only).
- **Scenario**: `T-1` is `done`; session `s-2` submits `code`; during the prechecks (seconds, see R-2) `s-2` calls `task.set T-1 in_progress` in a parallel tool call, or the pilot calls `plan.set` and adds `T-2`. Both take the free lock and are accepted. The submit then takes the lock, `rev` is unchanged, and `code` becomes `to_validate` with an undone task.
- **Note**: arbitration F-4 chose "read in step 1, once". It did not state this consequence.
- **Fix**: in `submit_by`, when `phase == "code"` and the precheck ran, read `tasks_of` again after `fence_under_lock` and refuse `precheck_failed` when the list is empty or one is not `done`. Test with the existing `prechecked` seam. Otherwise the pilot accepts the window and the contract states it.

### [MAJOR] R-2: code and review launches seal the whole tree under the session lock

- **Ref**: RG-197-26. File: `agents_chantier.rs:1435` (`reads_of`), called by `route_in` (`:1481`, from `launch_gate`, itself under `reserve`'s `lock(data)`) and again by `agents_pack.rs:143`.
- **Why**: `reads_of` used to read one `state.json`. It now calls `seal_at`, which calls `blob_at` for each `.rs` file: one `git ls-tree` and one `git cat-file` process per file. It runs for every launch once the skeleton is validated. `route_in` only uses `lock.is_some()`.
- **Measure**: 60 files took 1.21 s with the same two commands, so about 13 s for the 626 `.rs` files of this repository (machine loaded by a test run). A code launch does it twice, the first time holding `sessions.lock`.
- **Scenario**: the pilot launches the coder; every action that takes this lock (`submit`, `task.set`, `plan.set`, other launches, wake, reconcile) blocks for that time, in this process and in the others.
- **Fix**: read through `checkout::read_tree` in `seal_at` (one `ls-tree`, one `cat-file --batch`), as `fan_in_at` and `law_findings` already do. The `ponytail:` comment names this path; it is needed now. It also closes R-5 if `NotUtf8` is told apart from `CannotRead`.

### [MINOR] R-3: a story that cites no rule is now held to the lock's file bounds

- **File**: `agents_chantier.rs`, `check_submit`, code branch (`if let Some(e) = lock_at`).
- **Why**: on `main`, no cited rule meant no `skeleton_lock`, so `code_violations` did not run. It now runs with an empty lock, and its bounds are stricter than `precheck_code`: no exemption for `lib.rs`, `mod.rs`, `/tests/` or `crates/web/dist/`. `reads_of` treats the same empty lock as no lock.
- **Scenario**: a sheet with an empty `- Rules:` bullet (accepted by `precheck_sheet`) names `crates/a/src/x.rs`; the coder adds `mod x;` to `crates/a/src/lib.rs`. `main` accepts, this branch refuses `file_outside crates/a/src/lib.rs`.
- **Fix**: skip `code_violations` when the recomputed lock has no test and no file; or state the new bound in the contract.

### [MINOR] R-4: a `.spec` that does not parse leaves its law unlocked

- **File**: `agents_chantier.rs`, `seal_at`: `let Ok(spec) = parse(&text) else { continue }`. Same behaviour on `main`, but the function now claims to fail closed.
- **Scenario**: the skeleton commit holds a malformed `laws/pricing.spec` and cites `REF-01`; the lock has no file of that domain, the submit is accepted, and the coder may edit `pricing.law` if the sheet names it.
- **Fix**: return `Err` naming the file.

### [MINOR] R-5: one `.rs` file that is not UTF-8 blocks every skeleton and code submit

- **File**: `agents_chantier.rs`, `tests_at` (`blob_at(...)?`); `checkout.rs`, `utf8`.
- **Scenario**: a registered repository tracks a Latin-1 `.rs` fixture. `main` skipped it; now each skeleton submit, and each code submit after a skeleton, is refused `precheck_failed`, with no way out but changing the file. This repository has none.
- **Fix**: skip a non UTF-8 file, keep the error for a blob that cannot be read.

### [MINOR] R-6: contract text the code does not follow

File: `docs/contract/ST-197.md`, to correct before the pilot signs.

- `task_invalid` lists the fields `task`, `status`, `note`, `pr`. In `plan.set`, a note over 200 characters answers with the **task id** as field (`work.rs:133`, `&t.id`), and a `pr` out of range answers `task` (`agents_work.rs:148`). Fix the code: `note` as field, the id in the reason.
- The code submit is also refused `precheck_failed` when the skeleton commit has no `01_story.md`; the row only says "a commit that cannot be read".
- "A refusal writes nothing" has an exception: `write_stored` first adopts legacy records in its own `apply` (existing behaviour of every write).

### [MINOR] R-7: an ended or abandoned story locks its law in `law.status` for ever

- **File**: `law.rs:394` (`story_locks`). Nothing deletes a `story_lock`, and the reader does not look at the work item's `end`.
- **Scenario**: `st-12` is abandoned after its skeleton; the Laws screen says "Skeleton locked by st-12" from then on. On `main`, an abandoned branch's `state.json` never reached the checkout. Display only: no gate reads it.
- **Fix**: ignore the lock of a work item whose `end` is set.

### [MINOR] R-8: project isolation, two display cases

- `law.rs`, `story_locks` takes the **first** project that owns the repository; everywhere else two owners mean no project (`scope::of_repo`). With a repository shared by `p` and `q`, the locks of one are shown for both. Fix: require a single owner.
- `agents_progress.rs:543`, `rows` hides a hand-run story when **any** visible project has a work item of that name: with `st-9` in `p`, the pilot does not see the hand-run `ST-9` of `q`. Marked `ponytail:` and present on `main`; rows now carry `repo`, so the key can be made precise.

### [MINOR] R-9: test gaps

- No test reads the `field` of a refusal of `plan.set` or `task.set` (R-6 went through).
- No test for the `storage_corrupted` answer of `law.status` on a lock that does not decode, which the contract promises.
- `an_ended_work_item_takes_no_write`: the session half accepts any error (`expect_err` with no id); assert `session_fenced`.
- `law.status` is tested through `ANVIL_STORE` only. `--store` goes through the shared `store_path`, so this is read, not tested.

## Over-engineering (ponytail-review)

- `agents_progress.rs:403-413`: shrink: second decoder of `story_task` beside `agents_work::tasks_of`, and they disagree (a bad `pr` or `order` is an error in one, a default in the other). One decoder used by both.
- `agents_progress.rs:22`: delete: `TASK_STATUS` repeats the words of `TaskStatus`. `TaskStatus::parse(..).unwrap_or(Todo).word()`.
- `agents_work_tests.rs:21-60`, `agents_chantier_tests.rs` (`task_of`), `story_records_fixture.rs`: shrink: three helpers plant the same record, and the "reused by T-3, T-4, T-5" comment is wrong. Keep the fixture file.
- `agents_chantier.rs:1481`: delete: the full seal behind `has_skeleton` (R-2).

net: about -60 lines possible.

## Checked and holding

- **Who writes** (`agents_work.rs:290-320`): `LocalCli`, `UntrustedClient`, an agent with no session or an unstarted one are refused `phase_transition_refused`; a wrong token `identity_mismatch`. The pilot branch needs `Principal::Pilot`; a proven session never reaches it, and its `story`, `rev` and `project` are ignored.
- **Before and after the lock**: only the session id and the work item name survive from the first read. Role, attempt and release are re-read under the lock.
- **`fence_under_lock`**: the moved block is identical to the former `submit_by` one (same re-read, same released default, same `session_fence`).
- **Refusal order**: as the contract states, including a work item not named after a story and `chantier_ended`.
- **Seal, fail closed**: unreadable tree, blob or sheet at the skeleton base refuses the submit. In `code_violations`, a failed read of the head reports every sealed test. Its `changed_between(..).unwrap_or_default()` is covered: `added_lines` on the same two commits refuses first.
- **Atomicity**: `plan.set` and `task.set` do one `apply`, deletions of a replan included. Lock and zone are in the batch of the `submitted` entry.
- **Scoping**: `tasks_of` uses the project key and `<story>.`, so `st-9` never matches `st-90`; `store_work` keys by (project, story); `read_progress` passes the epic's project.
- **`law.status`** creates nothing (`open_existing`), and resolves a linked worktree to its main tree.
- **Interface**: the diff against `origin/main` removes nothing of ST-210/211; every screen calls `useStories()` with no input and filters by `repo`.
- **Tests since the red commits** (`41b63d2d`, `42406c57`, `da3285ce`): none weakened. No change to the Rust T-3 tests; in the UI, `progressInput` lost an argument it ignored, and the two abandon tests gone from `progress.test.ts` were removed by `main` (ST-210/211), not here; two tests added for T-5; in T-2, a card count (19 to 20), three clock reads moved before their assertion, a type alias, and the unstarted session with a token now expected `identity_mismatch`, which is what `identify` answers. `a_copy_reached_through_a_symlink_gives_no_tasks` was removed with the copy reader it covered.

## Conformance to the rules

| Rule | Status | Tests |
|---|---|---|
| RG-197-1 records | Covered | `tasks_of_reads_one_story_of_one_project_in_plan_order`, `the_planner_writes_the_tasks_and_the_meta_of_its_work_item`, `lock_json_has_the_story_lock_shape` |
| RG-197-5 `plan.set` | Covered, field names not (R-6) | `a_bad_plan_is_refused_and_nothing_is_written`, `the_limits_of_a_plan_are_accepted`, `a_replan_keeps_the_state_of_a_kept_id_and_drops_an_absent_one`, `plan_set_is_for_the_planner_while_the_sheet_is_in_progress` |
| RG-197-6 `task.set` | Covered | `a_task_walks_the_table_with_the_clock_in_at_and_started`, `a_bad_task_write_is_refused_and_nothing_is_written`, `task_set_is_for_a_role_of_the_skeleton_or_code_phase_in_progress` |
| RG-197-7 pilot route | Covered | `without_a_proven_session_only_the_pilot_may_write`, `a_session_writes_its_own_work_item_whatever_story_it_sends`, `the_pilot_writes_in_any_phase_and_leaves_the_work_item_as_it_was` |
| RG-197-8 progress | Covered | `a_store_row_shows_the_stores_tasks_and_reads_no_file_of_a_copy`, `two_projects_with_the_same_story_name_never_mix`, `a_store_story_waiting_for_the_sheet_case_1`; UI: `the sheet step fills the four sheet columns` |
| RG-197-10 tasks gate | **Partial** (R-1) | `the_tasks_of_the_store_gate_the_code_submit_not_the_state_json_of_the_commit`, `only_the_tasks_of_this_story_in_this_project_count`; nothing for a move between the two steps |
| RG-197-11 `locked_by` | Covered, except R-7, R-8 | `status_names_the_stories_of_the_project_whose_story_lock_holds_the_domain`, `status_from_a_linked_worktree_sees_the_locks_of_its_repository`, `a_later_skeleton_that_cites_no_rule_empties_the_lock_record` |
| RG-197-16 cards, launch lines | Covered | `the_planner_of_the_sheet_is_told_to_record_the_tasks`, `skeleton_and_code_are_told_to_move_their_tasks`, `allow_rules_are_one_per_action_in_card_order_...` |
| RG-197-17, 28 task law | Covered by tagged tests; `law verify` not run here | `every_cell_of_the_table_is_decided` (TR-01), `a_task_in_progress_or_done_has_a_start_time_after_any_legal_move` (INV-04), `todo_to_done_is_refused_and_names_the_id` (REF-04) |
| RG-197-19 fence | Covered | `a_release_between_the_call_and_the_lock_fences_task_set` (and `_plan_set`), `after_a_resume_only_the_new_session_moves_the_task`, `a_released_session_is_fenced_before_phase_and_input`, `a_session_record_without_attempt_is_fenced` |
| RG-197-23 zone | Covered | `strongest_zone_is_the_strictest_of_the_named_files_and_empty_when_none_is_listed`, `a_refused_sheet_submit_writes_no_zone_and_an_accepted_one_writes_it_with_the_entry`, `store_stories_are_calibrated_by_the_zone_of_their_plan_and_their_task_records` |
| RG-197-26 lock | Covered, except R-3, R-4 | `an_accepted_skeleton_submit_writes_the_lock_with_the_entry_and_nothing_in_the_copy`, `a_lock_record_that_matches_the_weakened_test_changes_nothing`, `seal_at_refuses_a_tree_or_a_blob_it_cannot_read`, `a_skeleton_base_without_its_sheet_refuses_the_code_submit` |
| RG-197-29 pilot `rev` | Covered | `a_stale_rev_answers_the_current_state_and_writes_nothing`, `the_pilot_twin_requires_story_and_rev` |
| RG-197-30 hand-run stories | Covered | `the_repositories_follow_the_scope_of_the_caller`, `a_session_reads_the_hand_run_stories_of_its_project_only`, `the_list_takes_no_repo_input` |

## Conformance to the plan

T-1 to T-6 conform. T-7: the `AGENTS.md` and `light-cycle.md` parts moved to T-22 (PR 2, pilot signature); until then `AGENTS.md` still tells a work item's agent to write tasks in `state.json`, one more reason to deploy the two PRs together. T-20: only the count is done; the drill is a pilot stop before the merge.

## Wrong cases worth trying (not run here)

| Family | Line to break | Test expected red |
|---|---|---|
| Fence (19) | `agents_work.rs:182`: use `by.clone()` instead of `fence_under_lock(..)` | `a_release_between_the_call_and_the_lock_fences_task_set` |
| Caller (7) | `agents_work.rs:294`: drop the `is_pilot()` refusal | `without_a_proven_session_only_the_pilot_may_write` |
| Pilot `rev` (29) | `agents_work.rs:175`: `if false` | `a_stale_rev_answers_the_current_state_and_writes_nothing` |
| Phase and role (5, 6) | `agents_work.rs:187`: drop `by.role == "planner"` | `plan_set_is_for_the_planner_while_the_sheet_is_in_progress` |
| Replan (5) | `agents_work.rs:219`: skip the `Delete` loop | `a_replan_keeps_the_state_of_a_kept_id_and_drops_an_absent_one` |
| Task machine (TR-01, REF-04) | `work.rs:90`: add `(Todo, Done)` to the table | `todo_to_done_is_refused_and_names_the_id` |
| Start time (INV-04) | `work.rs:102`: drop the `started == 0` condition | `started_is_never_overwritten` |
| Scoping (1) | `agents_work.rs:89`: prefix without the final `.` | `tasks_of_reads_one_story_of_one_project_in_plan_order` |
| Tasks gate (10) | `precheck.rs:109`: drop the empty-list finding | `no_task_at_all_is_refused` |
| Lock from the base (26) | `check_submit`: cite the rules of the sheet at `head`, not at `e.base` | `a_test_changed_after_the_skeleton_is_refused_with_no_lock_record` |
| Fail closed (26) | `tests_at`: `blob_at(..).ok().flatten()` instead of `?` | `seal_at_refuses_a_tree_or_a_blob_it_cannot_read` |
| Zone (23) | `submit_by`: do not push the `story_plan` zone | `a_sheet_submit_stores_the_strongest_zone_of_the_storys_zones` |
| `locked_by` (11) | `law.rs`: drop the `project` comparison | `status_names_the_stories_of_the_project_whose_story_lock_holds_the_domain` |
| Progress scope (8) | `agents_progress.rs:482`: look the work up by story only | `two_projects_with_the_same_story_name_never_mix` |
| Hand-run scope (30) | `hand_run_repos`: `Scope::Session(_) => true` | `the_repositories_follow_the_scope_of_the_caller` |

## Before the merge

1. Fix R-1 (or the pilot accepts the window in the contract) and R-2.
2. Correct the contract text (R-6), then the pilot signs it.
3. R-3 to R-5 are small and sit in the functions R-1 and R-2 touch: same PR. R-7 to R-9 may follow.

## Resolution (stream lead, after the review)

| Finding | Decision | Where |
|---|---|---|
| R-1 | fixed: `submit_by` reads the tasks again under the lock | `a_task_reopened_or_added_during_the_prechecks_refuses_the_code_submit` |
| R-2 | fixed: `seal_at` reads through `checkout::read_tree` (one `ls-tree`, one `cat-file --batch`) | existing `seal_at` tests |
| R-3 | fixed: a story that cites no rule has no file bounds (corrected by the second pass, F-1) | `a_story_that_cites_no_rule_keeps_the_glue_files_free` |
| R-4, R-5 | fixed: a malformed `.spec` refuses, a source that is not UTF-8 is skipped | `seal_at_refuses_a_malformed_spec_and_skips_a_source_that_is_not_utf8` |
| R-6 | fixed: `note` and `pr` as fields; contract text completed | `a_bad_plan_is_refused_and_nothing_is_written` |
| R-7 | fixed: an ended work item locks nothing | `status_ignores_an_ended_work_item_and_refuses_a_lock_that_does_not_decode` |
| R-8 | `law.status`: left: a repository has one project (`memory_repo_taken`, `crates/memory/src/ops.rs:121`), except when the same folder is registered under two spellings (F-4); display only. Hand-run story hidden by a same name in another project: left, known limit of `main` (`ponytail:` comment), hand-run stories end with the MVP | |
| R-9 | fixed, except `--store`, read only | same tests |
| Over-engineering | one `story_task` decoder, `TASK_STATUS` deleted; the three test helpers stay | |

## Second pass (same reviewer, the fixes only, `69705bd1..2b8f4467`): CHANGES REQUESTED, then fixed

| Finding | Decision | Test |
|---|---|---|
| F-1 [MAJOR] the fix of R-3 looked at the lock, not at the cited rules: a cited rule with no tagged test left the coder without file bounds | fixed: the bounds follow the cited rules | `a_cited_rule_with_no_tagged_test_still_bounds_the_code_submit` |
| F-2 a story that cites no rule was stuck by a malformed `.spec` at the skeleton commit | fixed by F-1 | `a_story_that_cites_no_rule_keeps_the_glue_files_free` |
| F-3 contract wording of that case | fixed | |
| F-4 `memory_repo_taken` compares strings: `/r` and `/r/` may belong to two projects; `law.status` then shows the first | left, display only; the guard belongs to `anvil.memory.project.set` | |

R-1, R-2, R-7 and the single decoder were confirmed. The fixes of this pass were not reviewed again.
