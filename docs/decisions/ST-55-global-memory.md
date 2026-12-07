# Decision: global memory (ST-55)

- Date: 2026-12-07 · Story: `.ctdd/stories/ST-55/` · Rules RG-ST55-1.1 to 3.3.

## Decision

- **Global scope**: a scope `global:<environment>` beside project scopes, one per environment so the employer/personal isolation (RG-35.2) holds. It is a synthetic `Project::global(env, repos)`: every `ops` function takes a `Project` and only uses its scope, so nothing in `ops` changed. The name `global` cannot be declared as a project.
- **Read rule** (`crates/memory/src/reach.rs`, one function called from `project_of`, the single choke point of the scope-taking actions): a launched session proven by its token writes its own project and reads it plus the global scope of its environment (Quentin, 2026-12-07, so that transverse knowledge reaches every session); it never writes global and never reads another project or the other environment's global. Any other caller names one scope per call, as before (ST-42 D-3): AC-10.5 is enforced on the callers OpenArbitre can identify.
- **Gesture link**: a third locator `gesture:<id>`, keyed like a session, never stale (no path), searched through the existing `concerns` filter (ids carry no `/`, so a prefix match is equality). Memory never reads gesture records.
- **Vocabulary**: the base vocabulary gains the class `gesture` (13 entries) so a gesture individual is typed.

## Consequences

- A project note and a global note about the same file are two individuals (the partition differs), by design.
- Scope check on withdraw, restore and withdraw-edge by id is not part of this story: a separate security fix.
- Left out, with the reason: the "my agent" chat of `01a-overview.png` (item 2, ST-50 transport); the overview keeps its greyed part. The global scope is visible in the Knowledge screen and in the request panel of a request with no project.
