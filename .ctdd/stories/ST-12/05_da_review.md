# Devil's Advocate review: ST-12, Plan the week

Phase 5. The `devil-advocate` skill returned its instructions only (no independent agent was run); they were applied by hand, critically, by the session that wrote the documents, so this is **not** an independent read: Quentin or the review phase should treat it as a first pass. Read: `01_story` to `04_plan`, `arbitrations`, `zones.toml`; code `crates/plan/src/{day,dayplan,item,lib,actions}.rs` on main, `agenda.rs`, `day.rs` (`read_days`) on `st-09/capacity`, `crates/core/src/catalog.rs` (`LoggedAs`, `Schema::Date`), `CONTRIBUTING.md` (frozen contract, zones), `AGENTS.md`.

## Iteration 1: PASSES WITH RESERVATIONS

The frozen contract holds (no change to `Context`, `Module`, `Store`, `Clock`; new records in the module's namespace; error ids add-only; no new dependency). The pure/IO split and the reuse of ST-59's guard and ST-09's capacity are sound. The reservations are one under-specified conformance detail, two edge rules the specs leave open, one silent overwrite, and the size of PR 1.

### [MAJOR] F-1: `plan.block.remove` writes a `Delete` and its descriptor says nothing about it
- **Axis**: Régressions. **Source**: `crates/plan/src/lib.rs` descriptor of `plan.delete` (`logged_as: LoggedAs::Delete`); `crates/core/src/catalog.rs` `LoggedAs`; conformance replays every action (`crates/cli/tests/conformance.rs`). **Tasks**: T-4.
- **Description**: RG-ST12-5 says `plan.block.remove` "deletes the record" (`Change::Delete`) but neither specs nor plan state its `logged_as`. `plan.delete` declares `LoggedAs::Delete`; an action that deletes a record with another declaration is the class of defect conformance catches late.
- **Proof**: T-4 lists "descriptors and output schemas" without the logging kind; the case matrix has no case that reads back a removed block through the log.

### [MAJOR] F-2: Replan with `from` after today moves items planned before the window
- **Axis**: Edge cases. **Source**: RG-ST12-4 (replan: "every placeable item", placeable = planned up to `to`), cases 20 and 28. **Tasks**: T-2.
- **Description**: Friday evening with `from` = next Monday, `replan: yes`: items planned today and on the days between today and `from` are placeable and are pulled into next week. Case 28 covers fill mode only; whether replan may take today's items out of today is not stated.
- **Proof**: AC-2.3 says "every item of the window", the glossary says "up to `to`": the two disagree.

### [MAJOR] F-3: A malformed planned day is treated as no day and overwritten silently
- **Axis**: Cas d'erreur. **Source**: ST-59 AC-1.3 (a malformed stored day reads "not planned", `revalidate` reports it); `Pile::planned` returns `None` on a decode error; RG-ST12-4. **Tasks**: T-2, T-4.
- **Description**: such an item is placeable in both modes; apply writes a valid day over the bad one. The specs do not say whether that is intended (a repair) nor how it shows in the answer.
- **Proof**: no case in the matrix; `from` is absent from the line since the old day does not decode.

### [MAJOR] F-4: PR 1 is larger than "M" and mixes two reviewable halves
- **Axis**: Over/Under-engineering. **Source**: `04_plan.md` PR split; `.ctdd/cadre/04_plan.md` epic 5 (≈ 2.5 h, "Per rule"); AGENTS.md ("A PR too complex to review is split"). **Tasks**: T-1 to T-6.
- **Description**: PR 1 adds two pure modules, five actions, a change of the capacity used by three existing actions, a record category and `revalidate`, all in Full zones. The blocks half (declare, list, remove, capacity) is useful and testable without the week planner.
- **Proof**: the plan itself lists seven risks and thirty-four of forty cases for PR 1.

### [MAJOR] F-5: Urgent and overdue items are never placed and nothing resolves them until ST-13
- **Axis**: Cohérence. **Source**: RG-ST12-3 (`due-late`), SPEC-US-13 RG-13.3, `04_plan.md` epic 5 order (ST-13 after ST-12). **Tasks**: T-2.
- **Description**: an item whose due date is before the first day that fits (an overdue item always is) is skipped by every run, with the same warning, until the question exists. Between PR 1 and ST-13 the only way out is `plan.edit --planned`. This is intended by the v3 split but is a visible limit of the shipped story, not stated as one.
- **Proof**: AC-1.3 lists `urgent` as a warning reason; no AC or note says what the pilot does with it.

### [MINOR] F-6: Concurrent declaration of one block on two devices merges per field
- **Axis**: Sécurité et intégrité. **Source**: architecture decision 6 ("two devices converge by the merge rules"); the log merges per field. **Tasks**: T-4.
- **Description**: two devices setting `review-prs` with different `minutes` and `days` converge on a mix of both writes, possibly one nobody wrote; a set against a delete is a conflict. The mix always decodes (each field is valid alone), so capacity stays correct, but the claim "converge" hides it.
- **Proof**: `RG-ST12-5` has no case for it.

### [MINOR] F-7: The Today header and the week view can disagree
- **Axis**: Cohérence. **Source**: ST-59 (no weekend rule without a calendar), ST-09 F-8 (error fallback has no weekend rule), RG-ST12-2 (week plan closes the weekend always). **Tasks**: T-3.
- **Description**: on a Saturday, no calendar, `plan.day` gives the setting and the week view gives 0. Story mentions it; specs' "Known consequences" does not.
- **Proof**: story bullet "Without a calendar the week plan still closes Saturday and Sunday".

### [MINOR] F-8: `days` names three things
- **Axis**: Cohérence. **Source**: RG-ST12-1 (input `days`, a count), RG-ST12-6 (output `days`, a list), RG-ST12-5 (block `days`, a set of weekdays). **Tasks**: T-4, T-7.
- **Description**: the same word is an integer, a list of objects and a weekday text in the same action family; descriptors and the derived CLI flags (`--days`) become ambiguous to read.

### [MINOR] F-9: `plan.week` is declared read only but ranks first-sight items
- **Axis**: Cohérence. **Source**: `actions::first_sight` writes ranks; `plan.day` already does so with `mutating = false`. **Tasks**: T-4.
- **Description**: precedent exists, but the specs say "read only" with no mention of it, and the window-refusal path (`week_window_invalid`) must not rank anything.

### [MINOR] F-10: Year-end and long-window dates are untested
- **Axis**: Edge cases. **Source**: RG-ST12-1 (`to = from + days − 1`), cases 1 to 40. **Tasks**: T-2.
- **Description**: no case crosses 31 December or a month end; date arithmetic is on `jiff` dates but the boundary is not in the matrix.

## Axes without a fault found
- **Frozen contract**: RAS. Only the module's namespace and add-only error ids.
- **Idempotence and kept days (INV-54)**: RAS. Rem only shrinks, so an item unplaced once stays unplaced; the second proposal is empty (case 23, property in T-5).
- **Device independence**: RAS beyond F-6. The pure function reads no device-local record (`plan/view/<device>` is not read).

## Changes applied (plan v2)
- **F-1**: `plan.block.remove` declared `logged_as: delete` (specs RG-ST12-5, archi, T-2); case 42.
- **F-2**: replan moves only what lies inside `[from, to]` (plus unplanned and slipped); glossary, RG-ST12-4, story AC-2.3, A-3 aligned; cases 28 and 44.
- **F-3**: a malformed planned day is no day and is overwritten by apply; RG-ST12-4, case 41.
- **F-4**: PR 1 split into 1a (blocks, net capacity) and 1b (week plan); `04_plan.md` rewritten, `blockact.rs` added.
- **F-5**: written as a known consequence and in the story (urgent or overdue items wait for ST-13; `plan.edit --planned` meanwhile).
- **F-6, F-7**: stated in RG-ST12-5 and "Known consequences".
- **F-8**: input renamed `span`. **F-9**: window check before ranking, case 45. **F-10**: case 43.
No blocking finding was open after iteration 1; no second iteration run (same author: an independent read is still owed at phase 8).

## Recommendation (iteration 1, before the changes above)
Return to the Planner for F-1 to F-5: state the logging kind and a read-back case, fix replan versus a later `from`, decide the malformed-day overwrite, split PR 1 in two, and write the limit of urgent items. F-6 to F-10 are one-line folds.
