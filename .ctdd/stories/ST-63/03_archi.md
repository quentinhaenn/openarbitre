# Architecture: ST-63, Epics and roadmap in the tool

Inputs: `02_specs.md`, `docs/decisions/ST-39-chantier.md`, `crates/cli/src/wiring/agents_chantier.rs` (record pattern, lock, `CAT`), `crates/cli/src/wiring/arbitre_project.rs` (project derivation), `crates/web/ui/src`.

## Decisions

1. **An epic is a record of the `agents` module, not an item** (A-1). `agents/epic/<name>`, fields canonical JSON, add-only: `title`, `milestone`, `repo`, `stories` (list of `[id, title]`), `by`, `verified`, `created_at`, `updated_at`. Same pattern as `agents/chantier/<name>` (one record, whole list in one field, one write, one decoder). No item means no change to `ItemType`, no entry in the stack or the `blocks` graph (ladder rung 2: the pattern already exists).
2. **No `crates/agents/` change.** The record, its codec and the actions live in a new wiring file `crates/cli/src/wiring/agents_epic.rs` (cli crate), plugged into `agents.rs` by three lines (module declaration, descriptors chain, dispatch arm), exactly like `agents_chantier.rs`. The codec is 40 lines of pure functions with no port, so it does not earn a crate file; the cost is that it cannot be reused outside `arbitre-cli`, and nothing else needs it. `arbitre-agents` (one writer at a time, busy) is untouched.
3. **The story link is the story id, and the work item is named after it** (A-2). Nothing is stored for the link: `lower(id)` names the work item; the same id names `.ctdd/stories/<id>/` in the epic's repository. Both keys are already how a story is known, so a declaration needs only `ID=Title`. Stories not launched by OpenArbitre have no work item: ST-52's reader falls back on the story files of the epic's `repo`.
4. **Progress is ST-52's, called through one function.** `agents_epic.rs` has a private `story_progress(repo, id, work_item) -> Progress` that forwards to the reader ST-52 merges; a rename or a shape change touches that function only. PR 1 ships it returning `none`. No second reader of `agents/chantier` and no direct read of `state.json` here (DRY: ST-52 owns both).
5. **Project is derived, not stored**: the same `arbitre_memory::membership::owner` call over `arbitre/project/*` that `arbitre.project.list` makes, with `same_dir` from the memory wiring. The repository of an epic that no project owns shows under "No project".
6. **One lock, one write.** `open` runs under the launch lock like every work item write; `list` takes none (a read of whole records).
7. **UI: one new read model and one screen, no new store.** `roadmap.ts` (pure: parse, group by project, fold tasks) and `Roadmap.tsx` replace the placeholder behind route `progress`; data comes through the existing `read`, `useStore().gen` re-read pattern and `projects.ts` `toProjects`. `crates/web/dist` is rebuilt in the UI PR only.

## Components and files

| File | Change | Zone |
|---|---|---|
| `crates/cli/src/wiring/agents_epic.rs` (new) | `NAMES`, `descriptors()`, `Epic` (record, `decode`, `encode`), `parse_stories`, `validate`, `open`, `list`, `drop`, `story_progress` | Std |
| `crates/cli/src/wiring/agents_epic_tests.rs` (new) | rule and action tests of the cases table | Std |
| `crates/cli/src/wiring/agents.rs` | `#[path] mod epic;`, `.chain(epic::descriptors())`, one dispatch arm; no other change | existing (not in this story's zones: three lines) |
| `crates/cli/src/modules.rs`, `mcp/`, `cli/` | none (catalogue-derived surfaces) | none |
| `CONTRIBUTING.md` | frozen contract bullet, glossary rows (epic, story entry, roadmap) | docs |
| `docs/decisions/ST-63-epics.md` (new) | the why: record not item, naming convention, ceilings | docs |
| `crates/web/ui/src/roadmap.ts`, `roadmap.test.ts` (new) | parse of `agents.epic.list`, grouping, task folding | UI |
| `crates/web/ui/src/Roadmap.tsx` (new) | the page | UI |
| `crates/web/ui/src/App.tsx` | the `progress` placeholder becomes `<Roadmap />`, title "Roadmap" | UI |
| `crates/web/dist/**` | rebuilt (`scripts/ci.d/63-st46-web-build.sh` checks it) | build output |

`crates/agents/`: **not touched.** `crates/core/`, `crates/memory/`, `crates/sqlite/`: not touched.

## Data flow

```
session --agents_epic_open(name,title,milestone,story ID=Title...)--> agents_epic::open
    validate -> lock -> read record? -> repo rule (RG-1.3, 1.4) -> apply_local(agents/epic/<name>)
pilot UI --GET /api/agents.epic.list--> agents_epic::list
    records -> decode (bad -> unreadable) -> project (membership::owner)
    per story: work item name = lower(id) -> story_progress (ST-52 reader) -> Progress
UI: roadmap.ts groups by arbitre.project.list order -> Roadmap.tsx
```

## Output shape (add-only, read by the UI and the main session)

`agents.epic.list` → `epics: [{name, title, milestone, repo, project, by, verified, created_at, updated_at, stories_done, stories_total, done, stories: [{id, title, work_item, source, current, reason, phases: [{name, state}], tasks: [{id, status, note}], done}]}]`, `unreadable: [{record, reason}]`. In PR 1 the progress keys are present and empty (`source` `none`), so PR 2 and the UI never see a shape change.

## Errors and failure modes
- Refusals `epic_invalid`, `epic_repo_required`, `epic_repo_mismatch`, `epic_unknown`: defined in `agents_epic.rs` as the wiring does for work item refusals that need no shared type (the typed `Refusal` list lives in `arbitre-agents` and is not extended: no `crates/agents/` change; the ids are plain `ActionError` refusals built in the wiring file).
- Undecodable record: `unreadable`, never fatal (same stance as `BadRecord`).
- ST-52 reader error on one story: that story only (`source` `none`, `reason`).

## Ceilings (`ponytail:` comments, one line each, pointing to `docs/decisions/ST-63-epics.md`)
- `list` calls the reader once per story: N stories, N reads (each a store read or a file read). 4 epics of 8 stories is 32 reads; a cache or a batched reader when it measures slow.
- The work item link is by naming convention: a work item named otherwise shows `none`; an explicit `work_item` field per story can be added later (add-only).
- Last declaration wins; no history of an epic's changes.
- No milestone entity: the milestone is text on the epic; two epics with the same text are not linked.

## Risks
| # | Risk | Mitigation |
|---|---|---|
| R-1 | ST-52's reader shape differs from the assumption | PR 2 starts by re-reading ST-52's merged archi; the single forwarding function absorbs it; the UI shape of this story is already fixed |
| R-2 | `agents.rs` is edited by another epic-2 story at the same time (ST-50, ST-52) | the edit is three lines; rebase before T-2 |
| R-3 | A session never calls `open`: the roadmap is empty | not a code risk: the instruction lives with the orchestrator's prompt; follow-up A-5 for the launch line |
| R-4 | `ARBITRE_SESSION` unproven: a session declares someone else's repository | display and grouping only (INV-ST63-5); `verified` shown |
| R-5 | Typed `Refusal` list in `arbitre-agents` is the usual place of refusals | plain `ActionError` in the wiring file keeps `crates/agents/` untouched; moving them is trivial later |
