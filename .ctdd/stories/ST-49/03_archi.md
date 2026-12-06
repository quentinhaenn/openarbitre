# Architectural framing: ST-49, Project as a server notion

Sources: `02_specs.md` (RG-ST49-*), `.ctdd/cadre/04_plan.md` v4.2 (ST-49 and the rows of ST-50, ST-54, ST-55), ST-41 and ST-42 (`03_archi.md`, `docs/decisions/ST-41-memory.md`), code at `ae8c29c`. Descriptive: the plan decides the how. Phase 3 applied by hand: the `architecte` skill returned instructions only.

## Where the project lives today (read before deciding)

- **Server**: `arbitre/project/<name>` (`environment`, `repos`), written by `arbitre.memory.project.set` (`pilot_only`), read by `arbitre_memory::ops::{project, projects}`; repositories disjoint across projects. Only the memory uses it (`Scope = (project, environment)`).
- **Requests**: `agents/gesture/<id>` carries `session` (caller), `verified`, `tool`, `repo` (a repository **name** as the depositor wrote it), `copy` (working-copy path), `chantier`, `target`, `command`. No project.
- **Sessions**: `agents/session/<id>` carries `repo` (the **path** it was launched on) and `copy`. No project. ST-42 PR 3 adds a `proven(view, caller)` accessor and the canonical-path repository match (RG-ST42-4.1) to bind a session's memory.
- **Interface**: `crates/web/ui/src` derives nothing: `Needs.tsx` and `Sessions.tsx` say "not grouped by project yet (ST-49)"; `App.tsx` lists projects from `arbitre.memory.project.list`; `greyed.ts` greys `overview` and `orchestrator`. The only place that guessed a project from the copy name was the throwaway prototype (`review_proto_v5.md` section 5), not carried over.
- **Module boundary**: `ModuleStore` (what a module sees) reaches only the module's own namespace plus `item` and `edge`; the agents module cannot read `arbitre/project`, and may not (modules depend on the foundation only). The foundation wiring (`wiring/arbitre_memory.rs`) can build a `ModuleStore` for `agents` (it already does for `proven`) and reads `arbitre/project` directly.

## Codebase scope

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/memory` (`no_std` + alloc) | project record and ops, pure rules | new pure file `membership.rs`: `owner(projects, text, same)`, `bucket` and `partition` over plain views of requests and sessions | extension (one file, no edit of ST-42 files except `lib.rs` module line) |
| `crates/cli/src/wiring/arbitre_project.rs` (new child of `arbitre.rs`) | none | foundation action `arbitre.project.list`: reads projects, builds views of requests and sessions, calls the pure partition, renders | new file |
| `crates/cli/src/wiring/agents.rs`, `agents_session.rs` | gesture list and session list rows | one `pub(crate)` accessor each returning plain facts (`RequestFact { id, verified, session, repo, target, command }` for waiting requests, `SessionFact { id, repo, live }`), built from the code `gesture list`/`session list` already run (`state_now`, `items`, `records`) | extension (two small accessors, no behaviour change) |
| `crates/cli/src/wiring/arbitre_memory.rs` | ST-42: `same_dir`, bound-session `project list` filter | the identity function and the bound-session filter become `pub(super)` and are **reused**, not copied | extension (visibility only) |
| `crates/cli/src/wiring/arbitre.rs` | foundation descriptors and dispatch | one descriptor and one dispatch arm; command word `project` reserved | extension |
| `crates/core` | frozen contract | none | none |
| `crates/agents` | rules of requests and sessions | none (`is_critical` reused through the wiring) | none |
| `crates/web/ui/src` | React interface (ST-46) | read model `projects.ts` (mappers, filter by id), `Project.tsx` (project home sections 2 and 3), `App.tsx` (menu counts, route), `Overview.tsx` (project cards), `Needs.tsx` and `Sessions.tsx` (filter and project label), `greyed.ts` (narrow the greyed `overview`; `orchestrator`, "my agent", progress stay) | extension (lane U territory; see A-4) |
| `crates/plan`, `crates/sqlite`, `crates/sources`, `crates/diff` | | none | none |

```
crates/memory/src/membership.rs              pure: owner, partition (Full)
crates/cli/src/wiring/arbitre_project.rs     arbitre.project.list (Std)
crates/cli/src/wiring/{agents,agents_session}.rs   two fact accessors (Std)
crates/cli/src/wiring/{arbitre,arbitre_memory}.rs  descriptor, dispatch, visibility (Std)
crates/cli/tests/project.rs                  acceptance through the real binary
crates/web/ui/src/{projects.ts,screens/Project.tsx,...}   interface (Gen)
```
New dependency: none. New crate: none (CI crate-edge rows unchanged).

## Existing patterns to respect

| Pattern | Where | Notes |
|---|---|---|
| Pure rules in `arbitre-memory`, I/O in `wiring/` | ST-41, ST-42 | `owner` takes `same` as a parameter; the filesystem lives in the wiring |
| Foundation reads other namespaces through the wiring, a module never does | ST-42 decision 6 (`proven`) | the join of requests, sessions and projects happens in the wiring |
| Derived at reading, never stored | ST-41 (`untyped`), ST-42 (freshness, D-5 live bind) | the project of a request or session is not copied onto it |
| Reader actions open to every caller, bound sessions filtered | ST-42 `project list` | same filter reused |
| Error ids add-only, frozen types untouched | `CONTRIBUTING.md` | none added here |
| Interface reads the catalogue and greys what the API lacks | ST-46 `greyed.ts` (`availability`) | project parts become real when `arbitre.project.list` is in the catalogue |

## Decisions

1. **Derived at reading, not stored (A-1).** No field is added to `Item`, to gesture or session records, nor to any disposition. The project of a request or session is `owner(projects, repository text)` computed when `arbitre.project.list` runs. Consequences: no write path changes (so no module needs to know projects); moving a repository moves its open requests and sessions (ST-42 D-5); history of "what project was this request in when asked" is not kept (it is not needed by any story; ST-54 stores its own context at capture). The alternative, a `project` field written at deposit and launch, needs a port in `arbitre-core` for a module to resolve a repository (frozen contract) or a resolver injected into `Agents`, goes stale on a repository move, and cannot cover a request or session created before this story without a migration.
2. **One new foundation action, one reading.** `arbitre.project.list` returns buckets with counts, ids and the basis; no `show` per project (the interface needs the whole picture for the overview and filters it for one project; one read, a constant number of store reads). `arbitre.memory.project.list` and `.set` stay as they are (declaring a project is still `memory project set`, pilot only); the new word `project` is reserved for the read model so ST-50 and later add `arbitre.project.*` actions without touching the memory namespace. A rename or move of `project set` under the new word is not done here (churn, A-2).
3. **Identity of a repository: one function, shared.** The canonical-path match of ST-42 (RG-ST42-4.1; `same_dir` in `arbitre_memory.rs`) is the only implementation; ST-49 makes it `pub(super)` and passes it to the pure `owner`. Not matching on folder names (ST-41's `evidence` keeps its own folder-name match for the current directory only). Two matching projects give no owner.
4. **Attribution of a request.** First match wins (specs RG-ST49-1.3): a verified request follows its session's repository (`proven`); a request that merely names an existing session (every report point: `agents.report` stores `session` and `chantier`, never `repo`, and `verified = 0`) follows that session's repository (`declared`); otherwise the declared `repo` text (`declared`). The `copy` and the `chantier` are never used: a launched session's copy is a worktree under the data directory, not a repository of the project. Attribution is display only (INV-ST49-4).
5. **Facts through accessors, not through new reads of records.** The two accessors reuse what `gesture list` and `session list` already compute (active and recipient filter, `state_now` and `live`), so "waiting" and "live" have one definition. `critical` reuses the computation of `agents.gesture.show` (settings `critical_targets`, `target`, `command`) through one shared helper; if it cannot be shared in one small change, `critical` is dropped from this story and `waiting` alone ships (A-5, task T-3 risk).
6. **Bound sessions.** The reading uses ST-42's `proven` accessor for the caller's repository and this action's own `owner` (decision 3) to find the bound project; only that row is returned. It does not call into ST-42's `memory project list` filter (not a reusable function in the code as designed, and the rule is one line over `owner`).
7. **Interface.** `projects.ts` maps the result; the screens filter by id sets and count server numbers; ordering stays that of `plan.list`. `availability(catalogue, ['arbitre.project.list'])` greys the project parts on an older server. The project route `#/project/<name>` (already in `route.ts`) renders `Project.tsx`: section 2 sessions, section 3 Needs you; section 1 (orchestrator) stays a greyed part for ST-50.
8. **Room for the next stories (designed for, not built).**
   - ST-50 orchestrator: adds a field `orchestrator` to each project row and a role outside `N_sessions`; the project identity (name) and the repositories to launch on come from this notion. Result fields are add-only.
   - ST-54 friction inbox: reads project names from `arbitre.project.list` for its capture context and stores the name as text at capture (history, not a join). Nothing is required of this story.
   - ST-55 global memory: a global scope exists beside projects; the membership code treats "no project" as a normal bucket and never assumes every subject has a project, so a `global` scope does not break it. `Scope = (project, environment)` is untouched here.

## DDD classification

| Component | Zone | Rigour |
|---|---|---|
| `membership.rs` (`owner`, `partition`) | Core | Full: mutation >= 85% (suspended in sprint v4.1, catch-up later) |
| `arbitre_project.rs`, accessors in `agents.rs`/`agents_session.rs`, visibility edits | Supporting | Std |
| React files (`projects.ts`, screens) | Generic | Gen (the pure mapper `projects.ts` has unit tests like `model.ts`) |

## Dependencies

Internal: `arbitre-memory` (pure rule) and `arbitre-agents` stay independent; `arbitre` (cli) joins them in the wiring as ST-42 does. No edge forbidden by the CI crate-edge script. External: none (filesystem canonicalisation through std, as ST-42).

## Constraints and limits

- **Frozen contract**: nothing frozen changes. New: reserved word `project`, action `arbitre.project.list` (add-only, listed in `CONTRIBUTING.md`: this is the "strong" part of the frame row, a foundation amendment by addition).
- **Performance**: constant number of store reads (projects, items, gesture records, session records, settings); canonicalisation once per distinct repository text, not per request (cache per call). Measured in T-5 on 300 requests and 50 sessions, report in the PR; threshold 100 ms (as ST-41).
- **Concurrency**: read only; a request deposited between this read and `plan.list` is handled by the interface (RG-ST49-3.1).
- **Wasm**: `membership.rs` stays `no_std` (wasm32 check).
- **Bounded context**: agents and memory never see each other; the wiring passes plain facts.
- **Dependency on ST-42 PR 3**: the `proven` accessor and the identity function (`same_dir`) are written there (A-6).

## Anti-patterns and risks

| Item | Impact | Recommendation |
|---|---|---|
| Gesture `repo` is a free-text name, session `repo` a path, project entries "clone paths or names" (ST-42 A-6) | a request deposited with a name that is not an entry stays "no project" | by design (unknown stays unknown); the interface says "no project" and the pilot sees why on hover; no folder-name matching |
| `set_project` compares entries as exact text | two spellings of one directory in two projects | ambiguity gives no owner (CONFLICT-1); canonical disjointness check on `project set` is a follow-up |
| Gesture list and session list are not paged (ST-33, ST-38a) | read cost grows with history (done requests stay) | filter on `active` early; measured in T-5 |
| `arbitre_memory.rs` is the file ST-42 PR 3 edits | merge conflicts | ST-49 implementation starts after ST-42 PR 3 merges; edits there are visibility only |
| `critical` needs `target` and `command` of each waiting request | extra field reads | same extension record already read; no extra read |
| Depositor chooses its `repo` text | an unverified agent can place its request in another project's list | `basis: declared` shown; no authorization reads the project (INV-ST49-4); a verified request cannot (it follows its session) |
| Interface and server lists read at different instants | transient mismatch | RG-ST49-3.1 rule (ignore unknown ids, show server count) |
