# ST-233 phase 8 review

Independent review, 2026-12-22, of `origin/main...14260370`. Read only; cargo was not run.

## Verdict

**Changes requested.** No blocker, six majors. The core is sound: the 200-folder cap is gone, the phase states are read as signed, notes are never parsed, and no gate reads `by: pilot`. But the rule choosing the copy already fails on this machine, stories can still vanish or be called "Done" wrongly, and several new behaviours have no test.

## Findings

### Major

- **F-1 An untouched worktree copy still beats an edited one.** `crates/cli/src/wiring/agents_progress.rs:19,416-425`.
  - Measured: `ux-review-2212/.git` dates from 14:42:54, its `ST-52/state.json` from 14:44:17 (83 s) and its `AGENTS.md` from 14:44:27 (93 s). The 60 s slack is too short. A simulation of R-3 on the real checkout gives this untouched worktree as the winner of about 80 stories.
  - Scenario: an agent edits ST-52 in the checkout at 14:43:30; the untouched copy dated 14:44:17 wins and the old state is shown. This is the ST-223 bug the story set out to fix.
  - A merge of `main` in any worktree re-dates files in the same way.
  - Today these copies have the same content as the checkout, so nothing wrong is visible yet.
  - Fix: a much larger slack (10 min, say), with a `ponytail:` comment naming the merge ceiling; or compare with the worktree's `HEAD`. Correct R-3 in the sheet.
- **F-2 Deferred and unknown steps vanish from "what is left".** `agents_roadmap.rs:157-161,176-179`. The story is counted as left, but its only remaining step is skipped by the loop. ST-140 (all done, review deferred) in an epic gives "1 story left (ST-140): ; 0 tasks left", with no reason. This is a silent disappearance. Fix: add `unknown` and `deferred` to `STEP_STATES`, to `STEP_WORDS` in `left.ts:43`, and to the contract.
- **F-3 Two repositories with the same story name: one disappears.** `agents_progress.rs` `rows` (`known` holds names only) and `crates/web/ui/src/work.ts` `buildRows` (`byStory` keyed by name when no view is served).
  - Run: ST-1 to validate in project a and ST-1 done in project b give one row; depending on order, Needs you shows 0 or 1 request.
  - In Rust, a store item `st-1` of project A hides the file story ST-1 of repository B.
  - It predates this story, but R-2 promises every story, and `repo` is now there to tell them apart. Fix: key by repository and name (a store row with no `repo` keeps matching by name), or record it as a named follow-up and correct R-2.
- **F-4 Four states look identical.** `crates/web/ui/src/screens/Story.tsx:24-36,41-51`. `admin`, `deferred`, `abandoned` and `skipped` share `bg-hover text-soft` with no mark. The legend shows the same grey square with different words; the difference exists only in the tooltip and for screen readers, so not on touch. Fix: one mark per state, repeated in the legend, which today also omits the existing marks.
- **F-5 A fully abandoned story is "Done".** `progress.ts` `stateOf`, `roadmapView.ts:15-23`, `agents_epic.rs:468-482`. Run: three `abandoned` steps give the badge "Done", the bar "Done" and `finished` true. It counts in "n stories done", closes its inbox items and finishes its epic. The same holds for a story with only `admin_closed` or only `skipped` steps. Fix: at least "Abandoned" when no step was finished; the pilot decides whether it finishes an epic.
- **F-6 New behaviours without a test.** `agents_epic_tests.rs`, `agents_roadmap_tests.rs`, `work.test.ts` and `roadmapView.test.ts` are unchanged. By reading, these mutations survive:
  - `finished`: drop `&& x != "deferred"`;
  - `story_left`: count `abandoned` tasks again;
  - `phaseBar`: drop "Deferred", `unknown` or the new `PASSED` states;
  - `work.ts`: `liveTasks` keeps abandoned tasks, `stepOf` loses "Remaining steps deferred";
  - `repo_rows`: on equal dates a worktree wins (R-3 says the checkout); drop `.filter(|m| m.is_file())`;
  - `store_step`: drop `.rev()` (a phase validated twice by different actors).

### Minor

- **F-7 A silent cap remains.** `progress.ts:56`, `absolute` keeps 20 repositories and says nothing. With 21, every story of the last one is missing. R-4 says nothing is left out. Fix: several calls, or a visible line.
- **F-8 Other silent losses in the reader.**
  - Phase keys not shaped `<n>_name` are dropped: ST-226 (`sheet`, `code`, `review`, all done) shows no step and "Not started"; `5b_…` and `1b_ux` also go. A `to_validate` there would ask nobody.
  - A phase written as a plain string (`"1_story": "done"`) reads "not started" instead of `unknown`.
  - A folder without `state.json` is not listed: ST-212, ST-221, ST-222, ST-228, ST-37b, three of them from this week. A folder that cannot be entered is dropped the same way (`candidate`, `.ok()?`), not shown unreadable.
  - Fix the first two and the permission case; ask the pilot about folders without a state, or say it in R-2.
- **F-9 A deferred story gets a finish date.** `anvil_forecast.rs:281-291`. Zero minutes still goes through `fc::spans`, which gives it a day (day 0 when first in the pool). Stories whose only open step is a deferred review also leave the measured samples, since `finished` is now false. Fix: list it as deferred, with no date.
- **F-10 An unknown step makes a nearly finished story "Not started".** `roadmapView.ts:21-22`. Run: seven steps done and one `unknown` give the bar "Not started" beside the badge "In progress". Four old stories are reopened this way: ST-01, ST-02 (`passe_avec_reserves`), ST-10 (`approved`), ST-A1 (`done_pr1`, `done_pr2`); ST-52 case 16 had decided the opposite. Fix: say "Unknown status"; migrate the records, `approved` with the pilot.
- **F-11 The contract omits changed outputs.** `agents.epic.list` `finished` (a deferred or unknown step now keeps a story and its epic open) and the forecast have no row in `docs/contract/ST-233.md`. The descriptor still says "all validated or skipped" (`agents_epic.rs:355`). The pilot signed without seeing this. Fix: add the rows and have them signed.
- **F-12 The raw unknown status can be hidden.** `agents_progress.rs` `step_of`. `{"status":"parked","reason":"waiting for the tool"}` is shown as: unknown status “waiting for the tool”. R-7 says `reason` holds the raw value; the contract says the recorded reason wins. Fix: for `unknown`, always serve the raw value, and align both texts.
- **F-13 The list and the documents can read different copies.** `agents_phase_docs.rs` `newest` still takes the latest date alone. A fresh `st-223…` worktree can offer "Approve plan" on an old copy while the list shows the plan finished. The "another copy differs" line limits the harm. Fix: share the choice of R-3.
- **F-14 Dead exception that contradicts R-6.** `workScope.ts:12,28-29` keeps a file story of no project under any project filter. Its inline comment ("names none") and the test at `workScope.test.ts:53` describe the old behaviour. Fix: delete all three.

### Nit

- **F-15 Records.** ST-169 T-3 is `abandoned` as asked, but its note is out of date: it says `Needs.tsx` and `Questions.tsx` are kept, while `65bbc025` (ST-175, ST-176) deleted both. The task was done elsewhere; tell the pilot and correct the note. ST-217 `4_plan` cites #614, the PR that wrote the closure, not evidence of the work (#567, #571, #574). The deferrals of ST-160/161/162 have no `ref`, and I found no other trace of that decision in `.ctdd` or `docs`. ST-233 `state.json` lacks T-4 and T-5.
- **F-16 Documents.** `AGENTS.md` does not list `abandoned` for a task nor the phase words, so agents will keep writing `validated` with no name. `ST-52/02_specs.md`, which the module header cites, still describes the cap of 200 and the latest-date rule.
- **F-17 To delete (ponytail).** `Step.by` in `progress.ts` is parsed and never shown. The second `regular(&file)?` in `story_row` repeats `candidate`. The epoch date of a symlink only orders copies that are all unreadable.

## The three open points

- **`unknown` missing from `STEP_STATES`:** yes, it is a silent disappearance, and `deferred` has the same problem (F-2).
- **`precheck.rs` and `abandoned`:** keep the refusal here. It is a gate fed by a file the agent writes: accepting `abandoned` would let an agent pass by abandoning its own tasks. A cut task therefore blocks the code phase until the pilot has a way to accept it; that belongs with ST-236, in the full cycle.
- **Forecast at 0 minutes:** the amount is right, the date is not (F-9).

## `by: pilot`: every reader

No gate or transition reads it, nor a `validated` read from a file.

- Rust: `agents_epic::finished`, `agents_roadmap`, `anvil_forecast` and `agents_phase_docs` treat `validated` and `done` alike. Recording a verdict requires `to_validate` in the file, and then asks the pilot. Launch prerequisites use the store's `end`; `precheck` reads task statuses only.
- Interface: `validated` changes a cell and its words. `canReview` requires a store story.
- Remaining risk: agents allowed to call `agents.progress.list` read "validated, by pilot" as text. The descriptor of `by` should say it is only declared.

## Records checked

- The values are as required (see F-15 for the ST-169 note): ST-196 (three phases), ST-217 `4_plan`, ST-86 T-10, ST-169 T-3, ST-200 and ST-201 `5_plan`, ST-160/161/162, ST-200 `8_review`.
- Evidence found: the wave 0 row of 2026-12-20 in `mvp/README.md:192` names ST-200 (#499) and ST-201 (#497); `ST-200/07_review.md` says Approve; the merges #478, #497, #499, #567, #571, #574 and #614 exist.

## Checked, not checked

- Run: `npx tsc --noEmit` clean; `npm test` 971 of 971 pass; the interface functions on hand-made stories (F-3, F-5, F-10, F-12).
- Cost: a script making the same kind of metadata reads on the real checkout (29 roots, 205 stories, 10,350 reads) took 1.24 s on the first run, then 0.12 s and 0.03 s. Not measured in Rust, nor at 1,000 stories in 29 worktrees.
- Not run: any cargo command, so no Rust test, clippy or mutation. The Rust findings and the surviving mutations come from reading. The screens were not opened in a browser.

## Answers

| Finding | Answer |
|---|---|
| F-1 | Fixed: 5 min instead of 60 s, the merge limit named in the code and in R-3. |
| F-2 | Fixed: `deferred` and `unknown` are listed in what is left. Signed. |
| F-3 | Not here: ST-237 (pilot). Named in the sheet. |
| F-4, F-10, F-12, F-14, F-17 | Fixed. |
| F-5 | Fixed, with the pilot's words: "Abandoned", "No applicable step"; both finished for the epic. |
| F-6 | Tests added in `agents_epic`, `agents_roadmap`, `agents_progress`, `agents_phase_docs`, `work`, `roadmapView`. `.rev()` in `store_step` has no test of its own. |
| F-7 | Fixed: asked in groups of 20. |
| F-8 | Fixed: `5b_x` phases (11 records), phases written as a word, folders that cannot be entered, folders without a `state.json`. A record none of whose phases can be placed is unreadable (ST-226). |
| F-9 | Not here: the forecast keeps its date. Named in the sheet. |
| F-11 | Rows added and signed on 2026-12-22. The forecast has no new output. |
| F-13 | Partly: the same order of copies, but the documents still read only the checkout and the worktrees named after the story (`own_root`), so the two can differ. Kept (pilot): a verdict must not be read on another story's worktree. The name is now matched whole, and the difference is served (`progress_source`) and said on screen. |
| F-15 | ST-169 T-3 is done by `65bbc025` (pilot); ST-217 cites its PRs. The deferrals of ST-160, 161 and 162 are the pilot's word of 2026-12-22, recorded here for the first time. |
| F-16 | `AGENTS.md` updated. ST-52's specs are history; `docs/contract/ST-233.md` replaces them on these points. |

Added since, on the pilot's request: a story whose steps are all over but which still has open tasks stays visible and says so (20 real stories).

## Second and third passes (2026-12-22)

The second pass (R2-1 to R2-10) led to `1cd02c0c` and `cd282c9c`: one implementation of the grouped read, "Abandoned" only when every step is abandoned or skipped, no "Done" over an open step, an unnumbered phase kept, a copy only dated again by a merge set aside. Not done: a finished epic with open tasks can read "overdue" (R2-8).

The third pass looked at the pilot's two conditions on the documents. Condition 1 (`st-20` never reads `st-200`) held. Three findings, all fixed, each with a test seen failing first:

| Finding | Answer |
|---|---|
| D-1, major: with one story name in two repositories, the page showed the progress of one and offered a verdict on the other, unannounced | The page asks for the documents, the verdicts and the decision in the repository whose progress it shows (`render/needs.mjs`). |
| D-2: a copy dated again by a merge could hide the edited one from the documents | Set aside when its state and documents are the checkout's. |
| D-3: a failed group of repositories vanished without a word | First answer: keep "Loading" until every group has answered. Replaced after the orchestrator's review: the groups that answered are shown, and a line names the repositories not read, with the reason (`storiesNotRead`), on Needs you, Work, Roadmap, the project page and the story page. |

Known limit, left as is: a worktree edited after the page was read is not announced; the verdict stays bound to the digest and the source that were read.
