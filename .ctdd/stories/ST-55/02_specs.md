# Specifications: ST-55, Global memory

- Source: `01_story.md` (this folder); frame `.ctdd/cadre/02_specs.md` RG-26.7 (INV-178), RG-35.2, RG-35.5, RG-35.6; `.ctdd/stories/ST-41/02_specs.md` (scope, locators), `ST-42/02_specs.md` (RG-ST42-4.1, session binding).
- Status: DRAFT. Rule ids `RG-ST55-n.m`; invariants `INV-ST55-n`; cases in the matrix at the end.

## Rules

**RG-ST55-1.1 : The global scope** `@Invariant`
- Ref: AC-1.1, AC-1.2, AC-1.5.
- `global(env) = Scope { project: "global", environment: env }`, `env ∈ {employer, personal}`. A scope is `partition()`-distinct from every declared project (RG-ST55-1.2), so every filter on `scope` already isolates it.
- Actions on it take `project = "global:employer"` or `"global:personal"` (one input, no new field; `:` cannot be in a project name). A bound session may write `global` for its own environment. Plain `global` from an unbound caller, or an unknown environment: refusal `memory_invalid`.
- Errors: unknown environment → refusal, nothing written.

**RG-ST55-1.2 : `global` is reserved** `@Invariant`
- Ref: AC-1.3. `set_project` refuses the name `global` (`memory_invalid`), as it refuses an empty name.

**RG-ST55-1.3 : Citing files from the global scope**
- Ref: AC-1.4. For the global scope, the repositories a locator may name are all declared repositories of the same environment; `session:<id>` is refused (`memory_locator_invalid`). Any other scope keeps RG-ST41-1.3.

**RG-ST55-2.1 : The read rule** `@Invariant` (INV-ST55-1)
- Ref: AC-2.1, AC-2.2, AC-2.4, RG-26.7.
- `reach(caller, scope, access ∈ {read, write})`: a **bound** caller (a session whose token matched, ST-38a) **reads** `scope(project(repo(session)))` and `global(environment of that project)`, and **writes** only the first (decision A-2). Any other caller (the pilot's interface, the pilot's agent, an unproven CLI) reaches any project scope and the global scope of either environment, **one scope per call**.
- A bound caller naming any other scope, or writing global: refusal `memory_scope_forbidden`, message names the scope it may use (AC-2.5). Applies to every action that takes a scope (assert, classify: write; search, read: read), before any store access. Actions by id (withdraw, restore, withdraw-edge) are out of this story: moved to its own security-fix PR (DA F-1).
- The rule is a pure function of `(bound project?, requested scope)` so it can be tested without a store.

**RG-ST55-2.2 : One scope per query** `@Invariant` (INV-ST55-2)
- Ref: AC-2.3. The `project` input is one name. Absent → `memory_scope_required` with the list of projects and the two global scopes. A name that is not exactly a declared project or `global` (including a list or `a,b`) → `memory_project_unknown`. No action reads two scopes; results never mix scopes (INV-ST41-scope kept).

**RG-ST55-3.1 : Gesture locator**
- Ref: AC-3.1, AC-3.2, AC-3.5. `gesture:<id>` is a third locator: `kind() = "gesture"`, non-empty id without control character, `text() = "gesture:<id>"`. It is keyed like a session (one individual per scope and key). It carries no path: it is excluded from freshness the way `session:` is (never "to recheck", never read from git) and from `split_key` callers.
- `concerns` filter of search accepts `gesture:<id>` beside `<repo>:<prefix>`; the id has no `/`, so the component-wise prefix match is equality.
- A missing gesture is not checked: the id is opaque to memory (INV-ST55-3); notes outlive the gesture, and the screen shows "gesture gone" only when the reading side cannot find it.

**RG-ST55-3.2 : Where a gesture's notes live** (display rule, no storage rule)
- Ref: AC-3.2. The reader asks the scope of the gesture's project (ST-49 attribution); for a gesture with no project, the global scope of the current environment (arbitration A-3). A note asserted about a gesture is asserted in the scope the writer names, with the same rule as any other.

**RG-ST55-3.3 : Catalogue and interface**
- Ref: AC-3.3, AC-3.4; wireframe `01c-decide.png` item 8: "What <project> knows about this", folded to two titles ("Show the summaries"), a title opens its card. The memory actions are in the catalogue already; no new action. The interface lists notes through `arbitre.memory.search` and is greyed only when the catalogue lacks it (`availability`).

## Invariants

- INV-ST55-1: a bound caller writes exactly one scope and reads that scope plus the global scope of its environment.
- INV-ST55-2: no query returns records of two scopes.
- INV-ST55-3: memory never reads gesture records; `gesture:<id>` is data only.
- INV-ST55-4: the global scope of one environment is invisible from the other (same partition rule as projects).

## Matrix

| # | Case | Type | Input | Result | Rule |
|---|---|---|---|---|---|
| 1 | Assert and search global | Nominal | pilot asserts in `global/employer`, searches it | found, scope `global` | 1.1 |
| 2 | Global not in project | Edge | note in global; search project P | not returned | 1.1, INV-2 |
| 3 | Other environment | Error | note in `global/employer`; search `global/personal` | empty | INV-4 |
| 4 | Missing environment | Error | unbound `project: global` | refusal `memory_invalid` | 1.1 |
| 5 | Reserved name | Error | `project.set name=global` | refusal, nothing written | 1.2 |
| 6 | Session cited in global | Error | concerns `session:s1` in global | refusal `memory_locator_invalid` | 1.3 |
| 7 | File of project-less repo in global | Edge | concerns `r:src/a.rs`, r declared in env | accepted | 1.3 |
| 8 | Bound session reads global | Nominal | proven session of A (employer), search `global`, environment employer | answered | 2.1 |
| 8b | Bound session reads other environment's global | Denied | same, environment personal | `memory_scope_forbidden` | 2.1 |
| 9 | Bound session asks other project | Denied | proven session of A, `project: B` | `memory_scope_forbidden` | 2.1 |
| 10 | Bound session writes global | Denied | assert or classify with `project: global` | `memory_scope_forbidden`, nothing written | 2.1 |
| 11 | Bound session, own project | Nominal | `project: A` or absent | accepted, unchanged | 2.1 |
| 12 | Pilot's agent reads B then global | Nominal | two calls | two separate answers | 2.1 |
| 13 | Unproven CLI names global | Edge | `project: global`, environment | accepted (today's behaviour) | 2.1 |
| 14 | No scope | Error | no `project` | refusal lists projects and `global` | 2.2 |
| 15 | Two names | Error | `project: "A,B"` | `memory_project_unknown` | 2.2 |
| 16 | Gesture link | Nominal | assert concerns `gesture:rq1`; search concerns `gesture:rq1` | found | 3.1 |
| 17 | Gesture prefix | Edge | search concerns `gesture:rq` | not found (exact) | 3.1 |
| 18 | Gesture never stale | Edge | note concerns `gesture:rq1`, any repo state | freshness `no_path` | 3.1 |
| 19 | Empty gesture id | Error | `gesture: ` | refusal `memory_locator_invalid` | 3.1 |
| 20 | Gesture gone | Edge | search after the request was answered | note still returned | 3.1 |

## Conflicts and ambiguities

- [CONFLIT-ST55-1] AC-10.5 says "only the pilot's own agent reads across projects"; ST-42 D-3 lets any unproven caller name any project. Default: keep D-3 (rule enforced on bound sessions only, AC-2.4; sessions also read global, A-2) and say so; tightening unproven callers is arbitration A-4.
- [CONFLIT-ST55-2] RG-35.2 ties a scope to a *declared* project; global is not declared. Resolved by RG-ST55-1.1: a synthetic scope, no record.
