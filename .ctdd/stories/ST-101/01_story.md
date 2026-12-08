# ST-101: tasks know their project

Pilot decision 2026-12-08. Size M, full cycle: it adds to the plan item and a foundation read, and the contract text is touched. Written in English.
Sources: `crates/core/src/item.rs` (`Item`, `ItemOp::Create`: no project, no generic attribute; edges are `blocks` between work items only), `crates/plan/src/{item,lib}.rs` (`plan/item/<id>` extension, `plan.add`, `plan.edit`), `crates/memory/src/{record,membership}.rs` (`Project { name, environment, repos }`, `owner`), `crates/cli/src/wiring/agents.rs` (gesture record `agents/gesture/<id>` carries `repo`), `crates/web/ui/src/screens/Today.tsx`, ST-95, `.ctdd/stories/ST-15b` (branch `origin/st-15b/plan`), `.ctdd/stories/ST-86/01_story.md`.

## Need
A task must say which project it belongs to, so that its environment (employer or personal, carried by the project) is known. Waiting on it: ST-15b (a calendar block goes to the calendar of its environment) and ST-86 PR 3 (forecast per project and environment). ST-95 had to leave "items carry no environment".

## Findings
- Items are created in 12 places (`ItemOp::Create`). Two matter here: `plan.add` (Today "Add a task", CLI, MCP; the only creator with a free choice) and the agents gesture deposit (`agents.rs`; the gesture record already stores `repo`).
- Everything else (inbox triage, sources, epics, questions, reconcile) creates items the pilot does not file by hand; they stay without a project unless derived.
- The foundation has no generic link: `Edge` is `blocks` only, between work items. Reusing it for a project would change its contract; rejected.
- `Item` and `ItemOp` are frozen types: a new field there breaks 12 constructors and is an amendment. The plan extension record `plan/item/<id>` is the precedent for a per-item attribute (priority, duration, urgent, rank, planned) and is not frozen.
- Agent requests and sessions already know their project through the repository (`membership::owner`): for them the project is derived, never stored twice.
- The filters "Mine / From agents" are `creator` tests in the UI (`model.ts`); a project does not change them.

## User stories
- US-1: as the pilot, I give a task a project when I add it, or later, or none.
- US-2: as a consumer (ST-15b, ST-86), I ask "which project and which environment is this item?" and get one answer, with its source.

## Acceptance criteria
- AC-1: `plan.add` and `plan.edit` take an optional `project` (name); `plan.edit` also `remove_project: yes`. The item then lists `project` in `plan.list` and `plan.show`.
- AC-2: an item with no project says so (`project` empty): the explicit "no project" state; it is the state of every existing item.
- AC-3: a new read `arbitre.item.project` gives, per item, `{id, project, environment, basis}`: `set` (stored), `repo` (derived from the gesture's repository), `none`. A stored project that no longer exists in the memory keeps `basis: set`, `environment` empty and `project_unknown: true`. Never guessed: two matching projects give `none` (`membership::owner`).
- AC-4: stored wins over derived; removing the stored project falls back to derived, then `none`.
- AC-5 (UI): Today's add form has a project select (default "No project", other projects listed with their environment); a project page has an "Add a task" that preselects it; each Today row shows its project and environment word, and lets the pilot change it.
- AC-6: nothing about the environment is stored on the item: it is read from the project at the time of the question, so a project whose environment changes moves its items.
- AC-7: no change to `Item`, `ItemOp`, `Edge` or any frozen record layout.

## Out of scope
The block-level rule (one environment per block or refusal) is ST-15b's; ST-101 gives the per-item answer. No bulk assign, no guess from the title, no project filter chip (a later story if wanted).

## Open questions for the pilot (each with its default)
- Q-1 Who may set a project: any caller of `plan.edit` (default) or the pilot only? Default open, as `plan.edit` is: the calendar write stays pilot-only and its preview names the environment per block.
- Q-2 A session calling `plan.add` without `project`: stays none (default) or inherits its own project? Default none; the plan crate cannot read sessions; an agent passes `project` itself.
- Q-3 Create from a project page: a second form there (default) or only the Today select?
- Q-4 Plan items already in the pile: stay without project (default); one `plan.edit` each, no migration job.
