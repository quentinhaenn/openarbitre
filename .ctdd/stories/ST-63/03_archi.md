# Architecture: ST-63, Epics and roadmap in the tool

Inputs: `02_specs.md`, `docs/decisions/ST-39-chantier.md`, `crates/cli/src/wiring/agents_chantier.rs` (record pattern, lock, `CAT`), `crates/cli/src/wiring/arbitre_project.rs` (project derivation), `crates/web/ui/src`.

## Decisions

1. **An epic is a record of the `agents` module, not an item** (A-1). `agents/epic/<name>`, fields canonical JSON, add-only: `title`, `milestone`, `repo`, `stories` (list of `[id, title]`), `created_at`, `updated_at` (the author is in the store's write log). Same pattern as `agents/chantier/<name>` (one record, whole list in one field, one write, one decoder). No item means no change to `ItemType`, no entry in the stack or the `blocks` graph (ladder rung 2: the pattern already exists).
2. **No `crates/agents/` change.** The record, its codec and the actions live in a new wiring file `crates/cli/src/wiring/agents_epic.rs` (cli crate), plugged into `agents.rs` by three lines (module declaration, descriptors chain, dispatch arm), exactly like `agents_chantier.rs`. The codec is 40 lines of pure functions with no port, so it does not earn a crate file; the cost is that it cannot be reused outside `arbitre-cli`, and nothing else needs it. `arbitre-agents` (one writer at a time, busy) is untouched.
3. **The story link is the story id, and the work item is named after it** (A-2). Nothing is stored for the link: `lower(id)` names the work item; the same id names `.ctdd/stories/<id>/` in the epic's repository. Both keys are already how a story is known, so a declaration needs only `ID=Title`. Stories not launched by OpenArbitre have no work item: ST-52's reader falls back on the story files of the epic's `repo`.
4. **Progress is ST-52's, called through one function.** `agents_epic.rs` has one private `progress_rows(repos) -> Result<Vec<Row>>` that forwards to the in-process core of `agents.progress.list` (`wiring/agents_progress.rs`, ST-52; same `agents` module, same crate, no HTTP); `list` calls it **once** with the distinct epic repos and indexes the rows by lowercase `story`. A rename or shape change touches that function and `join` only. PR 1 ships it absent. No second reader of `agents/chantier`, no read of `state.json` here (DRY: ST-52 owns both). `finished(row)` is the one derivation added (all steps validated).
5. **Project is derived in the interface, not stored and not by the module**: an `agents` action gets a `ModuleStore` whose fields are private and whose `records` read only the `agents` namespace (`crates/core/src/module.rs:72-130`; AGENTS.md: modules never depend on each other), so it cannot read `arbitre/project/*`. `roadmap.ts` matches the epic `repo` against the `repos` of `arbitre.project.list` (trimmed, no trailing `/`; exactly one project or "No project"). Ceiling: no symlink resolution; the server's `same_dir` is not available there.
6. **One lock, one write.** `open` runs under the launch lock like every work item write; `list` takes none (a read of whole records).
7. **UI: one screen, ST-52's.** The `progress` route is ST-52's `Progress.tsx`. This story adds `roadmap.ts` (pure: parse `agents.epic.list`, group by project, drop from the flat list the stories an epic carries) and `Roadmap.tsx` (the epics section: cards, the Drop button), mounted at the top of `Progress.tsx`; story rows reuse ST-52's story row component and `progress.ts` parse (no second row, no second page). Data through the existing `read`, `pilot`, `useStore().gen` and `projects.ts` (`toProjects`, `NO_PROJECT`). `crates/web/dist` rebuilt in the UI PR only. Needs ST-52's UI merged (PR 3).
8. **`drop` is interface-only and has a button.** `pilot_only` actions are absent from the CLI (`cli/mod.rs:20`) and the tool server (`mcp/tools.rs:12`); only `POST /api/pilot/` reaches them. Without a button the action would be unreachable.
9. **`repo` is validated once, at `open`**: absolute, no `..`, existing directory. It is the only path `list` hands to ST-52's reader (a file-read selector in an open read).

## Components and files

| File | Change | Zone |
|---|---|---|
| `crates/cli/src/wiring/agents_epic.rs` (new) | `NAMES`, `descriptors()`, `Epic` (record, `decode`, `encode`), `parse_stories`, `validate` (incl. repo), `open`, `list`, `drop`, `progress_rows`, `join`, `finished` | Std |
| `crates/cli/src/wiring/agents_epic_tests.rs` (new) | rule and action tests of the cases table | Std |
| `crates/cli/src/wiring/agents.rs` | `#[path] mod epic;`, `.chain(epic::descriptors())`, one dispatch arm; no other change | existing (not in this story's zones: three lines) |
| `crates/cli/src/modules.rs`, `mcp/`, `cli/` | none (catalogue-derived surfaces) | none |
| `CONTRIBUTING.md` | frozen contract bullet, `agents.epic.drop` in the pilot action list, glossary rows (epic, story entry, roadmap) | docs |
| `docs/decisions/ST-63-epics.md` (new) | the why: record not item, naming convention, ceilings | docs |
| `crates/web/ui/src/roadmap.ts`, `roadmap.test.ts` (new) | parse of `agents.epic.list`, grouping by project, flat list minus epic stories | UI |
| `crates/web/ui/src/screens/Roadmap.tsx` (new) | epics section: cards, story rows (ST-52's component), Drop button | UI |
| `crates/web/ui/src/screens/Progress.tsx` (ST-52's file) | mounts `<Roadmap />` on top, passes the filtered flat list; a few lines | UI |
| `crates/cli/tests/` or `agents_epic_tests.rs` | a CLI listing test: no `epic drop` command | Std |
| `crates/web/dist/**` | rebuilt (`scripts/ci.d/63-st46-web-build.sh` checks it) | build output |

`crates/agents/`: **not touched.** `crates/core/`, `crates/memory/`, `crates/sqlite/`: not touched.

## Data flow

```
session --agents_epic_open(name,title,milestone,story ID=Title...)--> agents_epic::open
    validate -> lock -> read record? -> repo rule (RG-1.3, 1.4) -> apply_local(agents/epic/<name>)
pilot UI --GET /api/agents.epic.list--> agents_epic::list
    records -> decode (bad -> unreadable)
    one call: progress_rows(distinct repos) (ST-52 core) -> index by lower(story) -> join, finished
UI: Progress.tsx = Roadmap (roadmap.ts groups by arbitre.project.list repos) + ST-52 flat list minus epic stories
UI Drop button --POST /api/pilot/agents.epic.drop--> agents_epic::drop
```

## Output shape (add-only, read by the UI and the main session)

`agents.epic.list` → `epics: [{name, title, milestone, repo, created_at, updated_at, stories_finished, stories_total, finished, stories: [{id, title, finished, progress?}]}]`, `unreadable: [{record, reason}]`, `reason?`. `progress` is ST-52's row verbatim (`story, source, current, review, steps, tasks, done, total, blocked, decision, unreadable`), absent in PR 1 and when no row matches; the UI parser treats it as optional from the start, so PR 2 adds no shape change for it.

## Errors and failure modes
- Refusals `epic_invalid`, `epic_repo_mismatch`, `epic_unknown`: defined in `agents_epic.rs` as the wiring does for work item refusals that need no shared type (the typed `Refusal` list lives in `arbitre-agents` and is not extended: no `crates/agents/` change; the ids are plain `ActionError` refusals built in the wiring file).
- Undecodable record: `unreadable`, never fatal (same stance as `BadRecord`).
- ST-52 reader failing for the call: `progress` absent everywhere, `reason` on the result; a row `unreadable` is shown as such.

## Ceilings (`ponytail:` comments, one line each, pointing to `docs/decisions/ST-63-epics.md`)
- `list` calls ST-52's core once per call (one directory listing per distinct repo plus its store read), on every store generation the page sees; a cache when it measures slow.
- Story files are read by ST-52's reader in the declared repo and in `<repo>/.claude/worktrees/*` (A-7 answered (b) by Quentin, 2026-12-07; implemented in ST-52, not here): a story in progress in an epic session shows its phases live. A worktree outside `<repo>/.claude/worktrees` shows no files.
- A store row is matched by name only (not scoped to the epic's repo): a work item of another project with the same name would show.
- The work item link is by naming convention: a work item named otherwise shows no progress; an explicit work item name per story can be added later (add-only).
- Last declaration wins; no history of an epic's changes.
- No milestone entity: the milestone is text on the epic; two epics with the same text are not linked.

## Risks
| # | Risk | Mitigation |
|---|---|---|
| R-1 | ST-52's merged core differs from `st-52/story` (name, row, whether the core is callable in process) | PR 2 starts by re-reading ST-52's merged archi; `progress_rows` and `join` absorb it; findings addressed to ST-52 in `05_da_review.md` |
| R-2 | `agents.rs` is edited by another epic-2 story at the same time (ST-50, ST-52) | the edit is three lines; rebase before T-2 |
| R-3 | A session never calls `open`: the roadmap is empty | not a code risk: the instruction lives with the orchestrator's prompt; follow-up A-5 for the launch line |
| R-4 | an unproven caller declares someone else's repository, or re-declares an epic by typing its repo | display and grouping only (INV-ST63-5); `repo` validated (absolute, no `..`, existing); the store log names the author; the pilot drops a wrong epic |
| R-5 | Typed `Refusal` list in `arbitre-agents` is the usual place of refusals | plain `ActionError` in the wiring file keeps `crates/agents/` untouched; moving them is trivial later |
