# Implementation plan: ST-49, Project as a server notion (v2)

v2 folds DA iteration 1 (`05_da_review.md`): F-1 (report points attributed through their session), F-2 (bound project computed here, not by calling ST-42's filter), F-3 (exposure stated), F-4 (T-1 wording), F-5 (T-2 refactor guard).

Phase 4 applied by hand: the `planner` skill returned instructions only; its format and rules were followed.

## Traceability
- Inputs: `01_story.md`, `02_specs.md` (RG-ST49-*, INV-ST49-*, PROP-ST49-*), `03_archi.md` (decisions 1 to 8); frame `.ctdd/cadre/04_plan.md` v4.2 (ST-49: M, arbitration strong, about 3 h).
- Mutation testing is **suspended this sprint** (`AGENTS.md`); catch-up on `crates/memory/src/membership.rs` (Full). Tests assert exact values and boundaries; each test is tried against one broken variant and the PR says so ("wrong case tried").
- Estimates are human-scale (agents are faster; the bottleneck is arbitration). Sum of tasks: 340 min against 180 in the frame (+90%: the frame did not count the interface wiring, the acceptance test through the binary, or the shared-accessor work). Two PRs keep each reviewable; A-4 asks whether the interface half is a separate story.
- **Starts after ST-42 PR 3 is merged** (A-6): T-3 reuses its identity function and bound-session filter. Phases 1 to 5 are written now and touch no production code.
- Tasks marked **[A-n]** depend on an arbitration; the plan holds the recommended option.

## Technical context
- **Codebase**: `arbitre-memory` (one new pure file), cli wiring (`arbitre_project.rs` new, small edits to `arbitre.rs`, `agents.rs`, `agents_session.rs`, `arbitre_memory.rs`), `crates/web/ui/src`.
- **Stack**: Rust 2024, `no_std` + alloc in the memory crate, `proptest`; React and TypeScript with the existing test runner (`card.test.ts`, `model.test.ts` style); **no new dependency, no new crate**.
- **Patterns**: pure rule plus thin wiring; derived at reading; one reader action open to all callers; add-only contract.

## Pre-plan analysis

### Over-engineering detected
- A `project` field stored on requests, sessions and items (the frame's wording "carry it"): not built, derived at reading (A-1). Saves a core port or a resolver in every module, and a migration.
- One action per view (`show`, `requests`, `sessions`): not built, one `list`.
- A memory of "the project at deposit time": not built (no story needs it).
- A project rename, removal or per-project settings: not built (out of scope).
- A paged or incremental result: not built (hypothesis: a few hundred requests).

### Under-engineering detected
- `gesture list` and `session list` build their rows inline: T-2 extracts the fact accessors from them so "waiting" and "live" keep one definition; otherwise the new counts could drift from the lists (AC-2.4).
- `set_project` compares entries by text: ambiguity must be handled by the reader (CONFLICT-1), done in T-1.

### Risks identified
| # | Risk | Probability | Impact | Mitigation |
|---|---|---|---|---|
| R-1 | ST-42 PR 3 is not merged or changes `same_dir` / the bound filter after this plan | Medium | T-3 rework | A-6: start after the merge; T-1 is independent and can be done first |
| R-2 | `critical` cannot be shared with `gesture show` in one small change | Medium | scope | A-5: drop `critical`, ship `waiting` |
| R-3 | Cost grows with done requests kept in the store | Low | slow overview | filter on `active` first; measure in T-4 |
| R-4 | Interface lists and `project list` read at different instants | Medium | flicker | RG-ST49-3.1 rule, tested in T-5 |
| R-5 | The React work is larger than 90 min (overview cards, menu, project home, two filters) | Medium | PR size | PR 2 alone; A-4 |

## Tasks

### T-1 : Pure membership rules
- **Zone**: Core / Full. **Refs**: RG-ST49-1.1, 1.4; INV-ST49-1, 2.
- **Dependencies**: none.
- **Description**: `crates/memory/src/membership.rs`: `owner(projects, text, same) -> Option<&Project>` (none for an empty text, none when zero or two or more projects match); plain input structs `Request { id, verified, session_repo: Option<String> (repo of the session record it names, when that record exists), declared_repo }`, `Session { id, repo, live }`; `partition(projects, requests, sessions, same) -> Buckets` giving each request its project and basis by the first-match order of RG-ST49-1.3 (a matching rule with no owner stops, no fall-through) and each session its project; counts are lengths. `no_std`.
- **Deliverable**: the file, one `mod` line in `lib.rs`.
- **Completion**: literal-value tests of matrix rows 1 to 9, 11, 15, 25 to 27; proptest: any permutation of projects, requests and sessions gives the same buckets (INV-ST49-1); every subject lands in exactly one bucket (INV-ST49-2); two projects matching gives none; `same` injected as a closure over strings in the tests (`/w/a` equals `/w/a/`).
- **Effort**: M (60).

### T-2 : Fact accessors over requests and sessions
- **Zone**: Supporting / Std. **Refs**: RG-ST49-2.1; INV-ST49-3.
- **Dependencies**: none.
- **Description**: in `agents.rs`, a `pub(crate)` function returning the waiting requests as plain facts (id, verified, session id, repo, target, command; report points included), built from the same filter `gesture list` uses (item `active`, recipient pilot) and the `critical_targets` setting; in `agents_session.rs`, one returning the sessions (id, repo, live via `state_now`) from the code of `session list`. `gesture list` and `session list` are refactored to build their rows from the same accessors only where it is a pure move; where it is not, they stay as they are and a test asserts that the accessor's set of waiting ids equals the waiting rows of `gesture list` (one definition, checked); a record that does not decode is skipped.
- **Deliverable**: the two accessors, no change to the result documents of the existing actions.
- **Completion**: the existing `gesture list` and `session list` tests pass untouched; new tests: waiting excludes done and agent-addressed requests (row 13), `live` equals the `agents session list` state, a corrupt record is skipped (row 17).
- **Effort**: M (50).

### T-3 : `arbitre.project.list`
- **Zone**: Supporting / Std. **Refs**: RG-ST49-2.1 to 2.3, 4.1; INV-ST49-3, 5; PROP-ST49-3.
- **Dependencies**: T-1, T-2, ST-42 PR 3 merged (only for `proven` and `same_dir`).
- **Description**: `wiring/arbitre_project.rs`: descriptor (read only, no input, not `pilot_only`), dispatch arm in `arbitre.rs`, reserved word `project`; builds facts via T-2, projects via `ops::projects`, calls `partition` with the identity function of ST-42 (made `pub(super)`), renders `projects`, `unassigned`, `reason`; computes the bound project from `proven` and `owner` and returns only that row. Canonicalisation once per distinct text.
- **Deliverable**: the file and the small edits; the action appears on CLI (`arbitre project list`), MCP (`arbitre_project_list`) and the interface catalogue.
- **Completion**: unit tests with the in-memory store: rows 1 to 5, 10, 12, 14, 15, 16, 18, 19, 25; `agents` disabled gives empty lists with projects listed (row 16); the call writes nothing (row 22, INV-ST49-3); a counting store shows the same number of reads for 5 and for 200 requests (PROP-ST49-3).
- **Effort**: L (90).

### T-4 : Acceptance through the real binary, and cost
- **Zone**: Supporting. **Refs**: US-1, US-2, US-4 nominal paths; rows 2, 3, 7, 10, 18, 19, 20, 21.
- **Dependencies**: T-3.
- **Description**: `crates/cli/tests/project.rs`: a real temporary repository declared as a project, simulated launched sessions (real records and tokens, as ST-42 T-7), requests deposited by verified and unverified callers, a symlinked spelling; a repository moved from A to B; the unverified request authorizes exactly as before (INV-ST49-4). The conformance test picks the new action up on every surface (no change expected beyond the catalogue). Measure 300 requests and 50 sessions, report in the PR (threshold 100 ms; `#[ignore]` with a reason and `ST-49` if it needs a big fixture).
- **Completion**: the whole flow passes; the numbers are recorded with machine and date.
- **Effort**: M (50).

### T-5 : Interface
- **Zone**: Generic / Gen. **Refs**: RG-ST49-3.1; US-3; rows 23, 24. **[A-4]**
- **Dependencies**: T-3 (the contract of the result).
- **Description**: `projects.ts` (mapper: result to buckets, `idsOf`, `byProject`), `screens/Project.tsx` (sections 2 and 3 on real data, section 1 stays greyed `orchestrator`), `App.tsx` (menu counts, route), `Overview.tsx` (project cards with counts and the top 2 requests; "my agent", progress and the "projects that need you now" ranking by risk stay greyed; a project needs you now when `critical > 0`), `Needs.tsx` and `Sessions.tsx` (project filter and label, text "not grouped yet" removed), `greyed.ts` (narrow `overview`). `availability` greys all of it on a server without the action. A request with `basis: declared` carries the label "placed by what the agent said" (DA F-7).
- **Completion**: unit tests of `projects.ts` (filter keeps the order of `plan.list`, an unknown id is ignored, counts are the server's, "no project" bucket); keyboard reachability and states (empty, loading, service down) as in ST-46; no path or repository string is read to pick a project.
- **Effort**: L (90).

### T-6 : Docs and bookkeeping
- **Zone**: Generic. **Refs**: all.
- **Dependencies**: T-5.
- **Description**: `CONTRIBUTING.md` (reserved word `project`, action, glossary: owner, basis, bucket, `unassigned`); a short `docs/decisions/ST-49-project.md` (derived rather than stored, the stored alternative's cost, the cost measure); the frame row in `.ctdd/cadre/04_plan.md` marked done; zones file; README line if the commands list exists; `state.json`.
- **Completion**: docs link-check of the CI passes.
- **Effort**: S (30).

## Order

```
T-1 ─┐
     ├─→ T-3 ─→ T-4        PR 1 = T-1..T-4 (server, after ST-42 PR 3)
T-2 ─┘     └──→ T-5 ─→ T-6  PR 2 = T-5..T-6 (interface, docs)
```
(T-1 and T-2 are independent and may start before ST-42 PR 3 lands; T-3 may not.)

## Invariants and properties by task

| Invariant / Property | Task(s) | Verification |
|---|---|---|
| INV-ST49-1 | T-1 | proptest over permutations and spellings |
| INV-ST49-2 | T-1, T-3 | partition test, then through the action |
| INV-ST49-3 | T-2, T-3 | counts equal lengths; no write in the log |
| INV-ST49-4 | T-4 | an unverified request declaring another project authorizes as before |
| INV-ST49-5 | T-3, T-4 | a bound session's result contains no other name, repo or id |
| PROP-ST49-1 | T-4 | repository moved A to B between two reads |
| PROP-ST49-2 | T-3, T-4 | verified follows session, unverified follows `repo` |
| PROP-ST49-3 | T-3, T-4 | counting store; measure |
