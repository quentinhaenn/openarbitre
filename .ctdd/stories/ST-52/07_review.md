# Review: ST-52 PR 1 (T-1 to T-4, the reader)

Phase 8: the `reviewer` and `ponytail:ponytail-review` skills were invoked on `origin/main...st-52/pr1`. Both returned instructions only; their axes and formats were applied by hand. PR 2 (the interface, T-5 to T-7) is not reviewed here: the story ends with it.

## Verdict: APPROVED after one fix

## Conformity
| Rule | Status | Notes |
|---|---|---|
| RG-ST52-1 (sources, caps, merge, errors) | covered | binary and in-process tests: caps 20 / 200 / 1 MiB, exact-1-MiB boundary, `..`, relative path, symlinks at `.ctdd`, `<dir>`, file, worktree root and file |
| RG-ST52-2 (tasks of a store story) | covered after fix | newest copy, story name match, sort, unknown status; symlinked copy now refused (below) |
| RG-ST52-3 (steps of a repo story) | covered | recorded statuses, skipped and reason, `current_phase` types, key without prefix |
| RG-ST52-4, 5 | covered | `waiting` only for the step named `plan`; `decide validate`, `resume` and the refusal run through the existing action (cases 10 to 12) |
| Case 21 (presence window closed) | not in this PR | pilot route not touched; belongs to PR 2 with the buttons |

## Findings applied
- Reviewer: `store_tasks` checked `.ctdd` and `stories` for symlinks but not the session directory nor the story directory. The work copy is writable by the agent, so a symlinked `ST-xx` directory made the reader open any `state.json` on disk (only task fields come out, capped, but the spec says no symlink on the way). Both are now checked with `plain_dir`. Test `a_copy_reached_through_a_symlink_gives_no_tasks_case_18`.
- Ponytail: `object_of` was a one-line wrapper of `Schema::Object`; removed.

## Findings rejected
- Reviewer: check-then-read gap between `regular` and `read_to_string` (a file swapped for a symlink in between). Local single-user tool, the read is still size-bounded by the earlier check only; closing it needs `O_NOFOLLOW` and a bounded reader, a new dependency or `unsafe`. Left, named here.
- Reviewer: the story-directory cap counts non-directory entries (a stray file takes a slot). Cap stays a ceiling; the effect is at worst fewer rows, never more reads.
- Reviewer: `skippedfoo` reads as skipped with reason `foo`. No recorded status looks like this.
- Reviewer: case 23 asserts an empty `decision` on a record that has none, not the clearing by `end`; the clearing is tested in `agents_end` (ST-39).
- Ponytail: `Row`/`rows` core for ST-63, `Parsed`, `Task` struct: each has two callers or the next story's named caller; keep.

## Wrong cases tried
Per behaviour, the named test fails (see `pr_body_1.md`, 22 cases). Added in review: story-directory check removed, session-directory check removed, each fails `a_copy_reached_through_a_symlink_gives_no_tasks_case_18`.

## Mutation catch-up (suspended this sprint)
`crates/cli/src/wiring/agents_progress.rs`.

# Review: ST-52 PR 2 (T-5 to T-7, the interface)

Phase 8: `reviewer` and `ponytail:ponytail-review` invoked on `origin/main...st-52/pr2`. Both returned instructions only; their axes and formats were applied by hand, plus a visual check on the real screens.

## Verdict: APPROVED after two interface fixes (PR 3, the request-changes note, remains)

## Conformity
| Rule | Status | Notes |
|---|---|---|
| RG-ST52-6 (kind, title, repo, plan) | covered | `the_kind_is_the_strongest_listed_zone_ac_52_9`, `kind_and_plan_reach_the_row_...`; the kind rule is discussed below |
| RG-ST52-7 (columns, states, groups, strip) | covered | `progress.test.ts`, 47 tests |
| RG-ST52-8 (buttons and window) | covered | `canReview`, `windowMessage`, `OPTION` tested; the action itself is covered by the PR 1 `decide` cases |
| Plan T-5 to T-7 | conform | files match the plan table |

## Kind (zone rule)
`CONTRIBUTING.md` ("Zones"): a file's zone is the strictest that covers it, and an uncovered file gets `Full`. A story's `zones.toml` only lists the files it lowers, so the effective zone of a story needs the list of files it changes, which the server does not have. `kind` therefore reads "strongest zone listed in the story's `zones.toml`", empty when there is no file or no path. Kept, with the limit named in `zone_kind` (`ponytail:`) and here: a story reading Normal may still contain Full-by-omission files (ST-52 itself). Upgrade path: compute from the story's diff once a forge or git read exists (ST-53). Not changed to "no zones.toml means Full": a docs-only story would read Critical, which is wrong in the other direction.

## Findings applied
- Visual check: the Progress page showed "This server does not offer agents.progress.list" for a moment while the catalogue was unread (`can` is false for a `null` catalogue). `Progress` now shows the loading state until the catalogue is read. Checked on screen; the repo has no component test for TSX (Gen zone).
- Frame gap, cheap: the header progress bar of 09 and 01b (done / waiting / running as one bar with the count line) is added as `SummaryBar` in `Progress.tsx`, used by the Progress page and the project home.

## Findings rejected
- Reviewer: stale answer while a `useRead` key changes (the project home may briefly count zero stories when the projects arrive after the first read). `useRead` is shared by every screen; changing it is out of this story. The flash lasts one read (about 25 ms measured).
- Reviewer: "Plan review" entries counted twice in the project's waiting count. Checked: `waiting` in `agents.rs` counts gestures only, a phase decision is not one; no double count (seen on screen: 1 waiting for a plan review).
- Reviewer: waiting strip links to the story for a repo-source story, where the buttons are absent. Intended (RG-ST52-8, the screen says to answer in the orchestrator session).
- Reviewer: ST-64 reads "Unreadable" on this repository. Its `state.json` has no `phases` map (`phases_done` list), a different shape written by another session; the reader is right to refuse it (RG-ST52-3). Not this PR.
- Ponytail: `SummaryBar` is a new component used twice (page and home), keep. `Parsed::default()`, `ZONES`, `PLAN_ROWS` each have real callers. Nothing to delete: net: -0 lines.

## Visual check (frozen ST-45 wireframe, journeys 6 and 9, frame 01b)
Real screens: built binary `arbitre serve` on a temp store (module `agents` enabled, this repository declared as a project), headless Chrome driven by a throw-away script. A temporary `ST-90` story with a plan waiting was planted in the worktree to see the plan review, then removed. Screens seen: Progress page (35 stories, strip, table, legend, bar), project home (waiting entry "Review the plan", bar, table), plan review (steps, plan card, tasks by planned PR). All three match the frames apart from the gaps below.

Gaps left, with the reason:
| Frame | Missing | Why |
|---|---|---|
| 09 | Pull request column, "Open PR #n" | needs a forge read (ST-53) |
| 06 | Session and Pull request columns of the task table | not in `state.json`; the planned PR number is shown instead |
| 09 | "New story" button | no action to start a story exists |
| 06 | stepper as connected circles (squares here, as in the table) | cosmetic |
| 06 | "Waiting for you: Review the plan, Open the request" line under the title | the plan card says it; cosmetic |
| 06 | Approve / Request changes on repo-source stories | the server answers store stories only (`agents.chantier.decide`); the screen says where to answer |
| 09 | list filtered by the project of the breadcrumb | the page lists all declared projects |
| 01b | story progress on the Overview cards | the overview story (ST-55) |

## Wrong cases tried
No logic was added in review. The loading gate and the bar were seen on screen (before: the "does not offer" message flashed; after: the page waits).

## Mutation catch-up (suspended this sprint)
`crates/cli/src/wiring/agents_progress.rs` (`zone_kind`, `kind_in`, `store_copy`).

# Review: ST-52 PR 3 (T-8 to T-10, the note of "Request changes")

Phase 8: `reviewer` and `ponytail:ponytail-review` invoked on `origin/main...st-52/pr3`. Both returned instructions only; their axes and formats were applied by hand. Full cycle (phases 1 to 5 are the PR 3 addenda of `02_specs.md`, `03_archi.md`, `04_plan.md`, `05_da_review.md`).

## Verdict: APPROVED

## Conformity
| Rule | Status | Notes |
|---|---|---|
| RG-ST52-9 cleaning, cap, `resume` only | covered | `crates/agents/tests/chantier.rs`: cases 33, 35 to 38 and the order of refusals; boundary 500 / 501 in characters (multi-byte), whitespace padding |
| RG-ST52-9 stored, add-only codec | covered | key absent when empty (byte-identical record), old history decodes, non-string `note` refused (case 41) |
| RG-ST52-9 relay and no session to reach | covered | `agents_wake_tests.rs`: queued for the submitter, same batch, delivered by the existing `push_tick` with the exact text, 500 characters whole, no push for: no record, released, other work item, launcher without `SendReply` (cases 33, 34, 36, 39, 40, 42, 43) |
| RG-ST52-10 screen | covered | `progress.test.ts` (`decideInput`, `noteLine`); `Progress.tsx` is Gen: textarea, count, field kept on refusal and emptied on success checked by reading the code and by `tsc` (no component test in the repository) |
| DA F-10, F-11 | addressed | field state in the specs and code; 500-character delivery test |
| DA F-12 | accepted | note readable through `show`; screen line says sessions can read it |
| Plan T-8 to T-10 | conform | files match the plan table |

## Findings applied
- Self-review, caught by the new test: the first draft of `decide_with` refused a note before the option was known, so `nope` plus a note answered `phase_invalid` instead of `phase_transition_refused`; the spec orders the existing refusals first. Fixed (`bare()` per arm), test `a_note_goes_with_resume_only_case_38` caught it.
- Self-review: a test local `w` shadowed the fixture function `w`; renamed `w1`.

## Findings rejected
- Ponytail: `write_step` is now a 3-line wrapper of `write_step_with`. Kept: two other test files call `write_step` with five arguments, and ST-61 and ST-70 touch neighbouring files; folding it means editing those callers (rebase conflicts) for -6 lines.
- Ponytail: `decide` in the wiring repeats four lines of `transition`. Kept: `transition` takes a pure closure and returns the next record; the push needs the record before and after, under the same lock.
- Reviewer: a push for a submitter whose session has no tool reference stays pending and alerts after 10 minutes. Existing ST-38b rule (DA F-13), no new case.
- Reviewer: `maxLength` of the textarea counts UTF-16 units, the server counts characters: the screen is stricter for astral characters, never looser.

## Wrong cases tried
Each behaviour broken once, its test seen failing, then restored (see `pr_body_3.md`): cap `> NOTE_MAX + 1`; `bare()` removed in the `validate` arm and in the `back-` arm; `log_note` replaced by `log`; `.rev()` removed from `submitter`; `strip_control` removed; `note` written even when empty; `can_push` filter removed; session-of-this-work-item check removed; `!released` check removed; the push writes dropped from the batch; UI `decideInput` sending the note with Approve or untrimmed; `noteLine` branches swapped.

## Addendum: A-9 decided (T-11), recipient = the project's orchestrator
Re-review of the delta: `of_project` shared with `orchestrator_retire` (one lookup, ST-50 file touched by one function), `note_push` picks orchestrator, else submitter, else none; `project` and `sent_to` add-only; the screen derives the project with `projectOf` and says where the note goes before and after. Wrong cases tried, each seen failing then restored: the `!project.is_empty()` guard removed (notes went to ordinary sessions: 3 tests fail), `r.orchestrates == project` replaced by `true` (an orchestrator of another project used: 2 tests), `!r.released` removed (a retired orchestrator used), submitter preferred over the orchestrator (orchestrator test), UI `project` dropped from `decideInput`, `noteTarget` condition inverted, `noteLine` wordings swapped (`progress.test.ts`). Ponytail: no new layer; `Sent` is a 3-field result struct replacing a tuple that had grown to three parts.

## Mutation catch-up (suspended this sprint)
`crates/agents/src/chantier.rs` (`clean_note`, `decide_with`, `submitter`, the history codec), `crates/cli/src/wiring/agents_chantier.rs` (`decide`, `note_push`), `crates/cli/src/wiring/agents_orchestrator.rs` (`of_project`).
