# Devil's advocate: ST-55, Global memory

Read of `02_specs.md`, `03_archi.md`, `04_plan.md` against code at `368db29`, by the session that wrote them: not an independent read, so the points are about what the code does, with file references. Findings are folded into the phases above where marked.

| # | Finding | Verdict | Where folded |
|---|---|---|---|
| F-1 | Hole: **actions by id** (withdraw, restore, withdraw-edge) take no scope. A bound session could withdraw a global or other-project note by id. | Check, not assume: `arbitre.memory.withdraw` etc. are `mutating` but not `pilot_only` (`arbitre_memory.rs` descriptors); `live()` in `ops.rs` filters by scope, but the wiring passes the scope from `project_of`, which these actions do not call. **Risk real, confirmed at `trace_action` (no `project_of`) and `ops::withdraw` (record by id, no scope).** The plan must resolve the note's scope from the id and call `reach::allowed` before acting. | Moved to its own security-fix PR (Quentin, 2026-12-07); out of ST-55. |
| F-2 | Hole: reading **by id** (`memory.read`) takes `project`; same path as search, covered by `project_of`. Confirmed. | Ok | none |
| F-3 | Contradiction detection, promotion questions and examples work across projects (`answer.rs` groups by scope, filters by environment). A global note can contradict nothing in a project, but the "recurring name" counter counts distinct authors per project; the global scope adds a scope to it. | Acceptable: a global scope counts as one more scope; examples stay environment-filtered. Add one test: three authors in global promote a name once. | T-3 |
| F-4 | `Project::global` repos = every repo of the environment: a project's file note and a global note about the same file make two individuals (partition differs). | By design (scope isolation); say so in the decision record. | T-8 |
| F-5 | `has_path` replaces a `starts_with("session:")` literal at one place; other places may match `Session` by pattern. | Grep before T-2: `Locator::Session`, `"session:"`, `split_key` callers (`fresh.rs`, `ops.rs:705`, wiring). Skeleton must list them. | T-2 |
| F-6 | Overclaim in AC-2.2/AC-10.5: "only the pilot's own agent reads across projects". Today an unproven CLI caller reads anything (D-3). | Declared as CONFLIT-ST55-1 and arbitration A-4; the story says what is enforced (bound sessions). | `arbitrations.md` |
| F-7 | Interface cannot know a request's project if ST-49's field is missing on the request row. | Confirmed present in `arbitre.project.list` buckets; the panel needs the request's `project` field: check at skeleton; if absent, ask the server (one list call), never guess a project from a folder name (ST-49 rule). | T-7 |
| F-8 | Environment for the global scope: the web interface has no "current environment". | Open: the panel needs one value. Default: the environment of the request's repository's project, else `employer`... that is a guess. Better: the Knowledge screen asks the pilot, the panel for a project-less gesture shows both global scopes. | arbitration A-5 |
| F-9 | 20 matrix cases, but no test that a **mutation of the rule** (e.g. allowing `global` for bound) fails at the CLI level, only in the unit. | T-6 covers 8, 9, 10 through the binary. | T-6 |

Blocking for the skeleton: F-1 (moved out), F-8 (arbitration, reversible default).
