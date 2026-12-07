# Architecture: ST-52, C-TDD progress and task status

Phase 3 applied by hand (`architecte` method). Zone: **Std**: a read-only action and screens, no authorization, presence, executor or frozen-contract change (add-only action name and output fields). **`crates/agents/` is not touched** (one writer at a time across sessions): the store is read through `Chantier::decode` and the wiring's `load`, as `show` does.

| File | Role | Change |
|---|---|---|
| `crates/cli/src/wiring/agents_progress.rs` | descriptor `agents.progress.list`; pure `read_state(text) -> Result<Story, Unreadable>` (steps, tasks, counts); the two readers (store records, repo directories); merge | new |
| `crates/cli/src/wiring/agents.rs` | register the descriptor, dispatch the name (two lines, like `chantier::NAMES`) | extend |
| `crates/cli/tests/agents_progress.rs` | end to end through the binary: list, decide validate and resume, refusal | new |
| `AGENTS.md` | the `tasks` entry gains optional `pr`; a step awaiting the pilot is `to_validate` in `state.json` | extend |
| `crates/web/ui/src/progress.ts` (+ test) | pure: rows from the action output, review grouping, buttons offered | new |
| `crates/web/ui/src/screens/Progress.tsx` | the Progress page: stories, steps, tasks, plan review with approve and request changes | new |
| `crates/web/ui/src/screens/Project.tsx`, `App.tsx`, `greyed.ts` | the same stories on a project home (filtered by its repos); page becomes real when the catalogue offers the action; `progress` greyed entry reduced | extend |
| `crates/web/dist/` | rebuilt interface, committed | rebuild |

Decisions
1. **One action, not two**: the UI cannot read `.ctdd/` or the data dir; `agents.progress.list` is the one reader (PL-16), so `show` and `list` of ST-39 stay untouched. Tasks are not in the store: the agent writes them in the copy's `state.json` (AGENTS.md), so even a store story reads its tasks from a file. The phases of a store story never come from a file.
2. **Parser in the CLI wiring**, not `arbitre-agents`: the crate has a single writer today. `ponytail:` move `read_state` to `arbitre-agents` when it is free; the function is pure and moves unchanged.
3. **Reuse `decide`** for approve (`validate`) and request changes (`resume`): same lock, same history, same decision item closed in the same batch. No new pilot action, no new gate. The pilot route checks the origin only, no presence window (ST-36 RG-ST36-5.1; the plan checks this in T-3), which fits "not a go".
4. **Store wins** on a name clash (lowercase compare): story ids in the repo are `ST-52`, work item names are `[a-z0-9-]`.
5. **Mapping of `state.json` statuses** is lossy on purpose (`done` -> validated, else in_progress for the current step, else closed); `to_validate` is the one new value agents write when a step waits for the pilot, noted in AGENTS.md.
6. **No cache, no watcher**: the page re-reads with the store generation (`useRead`), like Sessions. Cost: a directory listing and a few small JSON files per call. `ponytail:` per-call scan of `<data>/worktrees`, an index if a machine holds hundreds of copies.
7. **The note of "Request changes"** has no field today; the decision is deferred to arbitrations A-3 (default: no note in this story).
