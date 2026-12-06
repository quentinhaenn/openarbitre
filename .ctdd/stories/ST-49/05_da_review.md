# Devil's Advocate review: ST-49, Project as a server notion

Phase 5 applied by hand: the `devil-advocate` skill returned instructions only; its 7 axes and severities were followed. Code read: `crates/cli/src/wiring/{agents,agents_session,agents_reply,arbitre_memory}.rs` (`gestures`, the report builder, `proven`, `caller_with`, `evidence`), `crates/agents/src/gesture.rs` (`is_critical`), `crates/memory/src/{record,ops}.rs` (`set_project`, `projects`), `crates/core/src/module.rs` (`ModuleStore`), `crates/web/ui/src/` (`Needs.tsx`, `Sessions.tsx`, `App.tsx`, `greyed.ts`).

## Iteration 1 (plan v1): BLOCKED

### [BLOCKING] F-1 : Report points can never be attributed
- **Axis**: Complétude, Cohérence. **Source**: specs RG-ST49-1.3 (attribution by `verified` session, else declared `repo`); `agents.rs` report builder (fields `chantier`, `session`, `verified = "0"`, no `repo`); story AC-1.2, AC-1.5. **Tasks**: T-1, T-2.
- **Description**: the requests created by `agents.report` (framing points, `p-` ids, the ones the pilot answers most often) carry the caller's `session` but are never `verified` and have no `repo`. Under RG-ST49-1.3 every one of them lands in "no project", even when a proven launched session wrote it, so the project home would miss a whole class of requests.
- **Proof**: the report builder's field list above; no matrix row covers a report point.

### [MAJOR] F-2 : The bound-session filter relies on code that does not exist
- **Axis**: Cohérence, Régressions. **Source**: specs RG-ST49-4.1 ("same filter as `project list` of the memory (ST-42)"); archi decision 6 ("applied by calling it"); ST-42 `03_archi.md` decision 6 and plan T-5 (what ST-42 builds is `proven` and `project_of`, not a reusable filter); main today has `Proven { repo, copy }` only. **Task**: T-3.
- **Description**: the plan calls a function that is not specified anywhere and whose shape may change before this story starts.
- **Proof**: no signature for it in the ST-42 documents.

### [MAJOR] F-3 : An unlaunched caller reads every project, undeclared in the specs
- **Axis**: Sécurité. **Source**: matrix row 20 ("sees everything, as the pilot"); story US-4 ("a session sees only its project"); `CONTRIBUTING.md` glossary ("`gesture list` and `gesture show` stay open: accepted risk"). **Task**: T-3, T-4.
- **Description**: US-4 reads as a guarantee for sessions; row 20 silently makes it a guarantee for launched sessions only. The reason (nothing new is exposed) is not written where a reader looks.
- **Proof**: row 20 cites ST-42 row 51 as the only justification.

### [MINOR] F-4 : A plan completion line is garbled
- **Axis**: Complétude. **Source**: plan T-1 completion ("rows 1 to 9, 11, 15, 24-free"); matrix rows 4 (assigned) and the new report-point rows. **Task**: T-1.

### [MINOR] F-5 : Refactoring the two list actions has no guard
- **Axis**: Régressions, Over/Under-engineering. **Source**: plan T-2 ("refactored where it is a pure move"); specs RG-ST49-2.2 and story AC-2.4 (totals equal the existing lists). **Task**: T-2.
- **Description**: if the accessor and the list action keep two copies of "waiting", they can drift; the plan says "pure move" but names no test that would catch a drift.

Axes without flaw: Edge cases of identity (spellings, plain names, two matching projects are rows 7 to 9), Cas d'erreur (agents disabled, corrupt record, no project declared: rows 14, 16, 17), Over-engineering of the story (no stored field, one action, no paging: each rejected option is argued), Régressions on the frozen contract (nothing frozen changes; an add-only action and a reserved word).

## Changes applied (iteration 1)

Specs v2: RG-ST49-1.3 first-match order with the session claimed by a request (F-1), rows 25 to 27, basis definition widened; RG-ST49-4.1 bound project computed by this action from `proven` and `owner`, exposure paragraph (F-2, F-3). Archi: decisions 4 and 6, risk row. Plan v2: T-1 `session_repo` input and rows 25 to 27 (F-1, F-4), T-2 equality test between accessor and list (F-5), T-3 dependency narrowed to `proven` and `same_dir` (F-2).

## Iteration 2 (plan v2): PASS WITH RESERVATIONS

- F-1 to F-5 closed on re-reading: a report point of a launched session is under its session's project (row 25); a matching rule with no owner stops (no fall-through, so a claimed session cannot be bypassed by a declared `repo`, row 27); the filter has one owner; the exposure is stated with its precedent; T-2 has its equality test.
- [MINOR] F-6 : the shape of `Proven` at the time of T-3 is unknown (main has `{ repo, copy }`, ST-42 plans `{ id, tool, repo, copy }`). **Source**: ST-42 `03_archi.md` decision 6. Reservation for T-3: use only `repo`, present in both.
- [MINOR] F-7 : a depositor that claims another session's id moves its request to that session's project (row 27 makes the session win). **Source**: specs RG-ST49-1.3 (b), CONFLICT-2. Reservation: accepted as display only and shown by `basis: declared`; the interface labels a `declared` request ("placed by what the agent said"), a one-line text in T-5.

No iteration 3.
