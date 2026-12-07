# Architecture: ST-52, C-TDD progress and task status

Phase 3 applied by hand (`architecte` method). Zone: **Std**: a read-only action and screens, no authorization, presence, executor or frozen-contract change (add-only action name and output fields). **`crates/agents/` is not touched** (one writer at a time across sessions): the store is read through `Chantier::decode` and the wiring's `load`, as `show` does.

| File | Role | Change |
|---|---|---|
| `crates/cli/src/wiring/agents_progress.rs` | descriptor `agents.progress.list`; pure `read_state(text) -> Result<Story, Unreadable>` (steps, tasks; no counts); the two readers (store records, repo directories); merge | new |
| `crates/cli/src/wiring/agents.rs` | register the descriptor, dispatch the name (two lines, like `chantier::NAMES`); file stays `Full` by omission, the diff is registration only | extend |
| `crates/cli/tests/agents_progress.rs` | end to end through the binary: the open read `list` over a real store, a planted work item and temp repos | new |
| `crates/cli/src/wiring/agents_progress_tests.rs` | in-process, as `agents_chantier_tests.rs`: `decide validate` and `resume` on a plan to_validate, refusal when nothing waits (pilot-only actions have no binary surface) | new |
| `AGENTS.md` | the `tasks` entry gains optional `pr`; a step awaiting the pilot is `to_validate` in `state.json` | extend |
| `crates/web/ui/src/progress.ts` (+ test) | pure: rows from the action output, review grouping, buttons offered | new |
| `crates/web/ui/src/screens/Progress.tsx` | the Progress page: stories, steps, tasks, plan review with approve and request changes | new |
| `crates/web/ui/src/screens/Project.tsx`, `App.tsx`, `greyed.ts` | the same stories on a project home (filtered by its repos); page becomes real when the catalogue offers the action; `progress` greyed entry reduced | extend |
| `crates/web/dist/` | rebuilt interface, committed | rebuild |

Decisions
1. **One action, not two**: the UI cannot read `.ctdd/` or the data dir; `agents.progress.list` is the one reader (PL-16), so `show` and `list` of ST-39 stay untouched. Tasks are not in the store: the agent writes them in the copy's `state.json` (AGENTS.md), so even a store story reads its tasks from a file. The phases of a store story never come from a file.
2. **Parser in the CLI wiring**, not `arbitre-agents`: the crate has a single writer today. `ponytail:` move `read_state` to `arbitre-agents` when it is free; the function is pure and moves unchanged.
3. **Reuse `decide`** for approve (`validate`) and request changes (`resume`): same lock, same history, same decision item closed in the same batch. No new pilot action, no new gate. **The pilot route does require the open presence window**: `pilot_route` -> `gate::go` -> `window(ctx)` for every pilot action (`crates/cli/src/serve/gate.rs`), so approve is not window-free; no go and no confirmation are asked (arbitration A-6). The UI shows `presence_required` and the existing Settings pointer. Making approve window-free would change the presence rules (frozen contract, full cycle): out of this story.
4. **Store wins** on a name clash (lowercase compare): story ids in the repo are `ST-52`, work item names are `[a-z0-9-]`.
5. **Mapping of `state.json` statuses** is lossy on purpose (`done` -> validated, else in_progress for the current step, else closed); `to_validate` is the one new value agents write when a step waits for the pilot, noted in AGENTS.md.
6. **No cache, no watcher**: the page re-reads with the store generation (`useRead`), like Sessions. Cost: a directory listing and a few small JSON files per call. `ponytail:` per-call scan of `<data>/worktrees`, an index if a machine holds hundreds of copies.
7. **The note of "Request changes"** has no field today; the decision is deferred to arbitrations A-3 (default: no note in this story).
8. **Trust boundary of `repo`**: the action is an open read, callable by the UI and by agent sessions through the tool server, and takes paths from the caller. It opens one fixed leaf per story (`.ctdd/stories/<dir>/state.json`), as a regular file only, size and count capped, output reduced to fixed fields with a cut note. A caller can still probe whether a path holds a `.ctdd/stories` directory. `ponytail:` no allow-list of known projects (it lives in the memory module, modules do not depend on each other); an allow-list if the read ever returns more than steps and task lines.
9. **Task counts live in the screen** (`progress.ts`), not in the action: one place, no server test of arithmetic the screen redoes.
12. **Worktrees (A-7)**: the repo source also scans `<repo>/.claude/worktrees/*` (epic sessions work there), latest mtime wins per story, store rows win over all; same file bounds as the checkout; one cap of 200 story directories per repo, worktrees counted, checkout first. `ponytail:` a stale worktree with a newer mtime than the checkout can shadow it; per-call scan, no index.
13. **`skipped` is a step state** (frame 09.2), with a `reason`; it neither blocks `current` nor counts as validated.
11. **Merge key**: `ponytail:` store rows match `state.json` rows by story name only, not by repo (two repositories with the same story id collapse onto one store row); key by (repo, name) if that happens. The rows core is `agents_progress::rows(view, data, repos)` (`pub(super)`, ST-63 calls it in-process).
10. **Task source of a store story** is the copy's `.ctdd/stories/<work item uppercase-insensitive>/state.json`; no "only directory" fallback (a copy holds every story). Work item named after the story id is a stated convention (AGENTS.md).
