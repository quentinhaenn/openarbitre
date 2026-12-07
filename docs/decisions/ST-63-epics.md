# Decision ST-63: an epic is a record of the `agents` module, not an item

- Date: 2026-12-07 · Story: ST-63 · Sources: `.ctdd/stories/ST-63/` (specs, archi, plan, devil's advocate, arbitrations A-1 to A-8).
- Status: adopted. Contract amendment by addition: error ids `epic_invalid`, `epic_repo_mismatch`, `epic_unknown`; actions `agents.epic.open`, `.list`, `.drop` (`pilot_only`); record `agents/epic/<name>`.

## Decision

An epic groups stories under a milestone. It is the record `agents/epic/<name>` (`title`, `milestone`, `repo`, `stories` = ordered `[id, title]`, `created_at`, `updated_at`), written by `agents.epic.open` under the launch lock in one `apply`, read by `agents.epic.list`, deleted by the pilot's `agents.epic.drop`. Code: `crates/cli/src/wiring/agents_epic.rs`; `crates/agents/` is untouched.

## Why a record, not an item (A-1, answered by Quentin)

`ItemType` is frozen and an item of a new type is a work item (`is_work` is "not knowledge"): an epic item would join the plan stack, `playable`, the `blocks` graph and the ranking, and `Item.parent` carries neither the milestone nor the story order. A record has none of that ripple. Cost: an epic cannot block or be blocked by an item; nobody asked for it.

## Why a story is linked by naming convention (A-2)

The work item of a story is the one named `lower(id)` (`ST-63` gives `st-63`), its files are `<repo>/.ctdd/stories/<id>/`. Both keys already exist, so a declaration needs only `ID=Title`. A work item named otherwise shows no progress; an explicit work item name per story can be added later (add-only).

## Who declares and drops (A-3, A-8)

Any caller may declare and re-declare (last declaration wins); another `repo` for a stored name is `epic_repo_mismatch`, so only the pilot's drop frees the name. `drop` is `pilot_only`, hence interface-only (a button on the epic card, PR 3). What a session declares is display, grouping and the path handed to the progress reader; it never feeds an authorization.

## How an orchestrating session declares

```
arbitre agents epic open --name epic-2-orchestration --title "Cockpit" --milestone "v4.3" \
  --repo /abs/path/to/checkout --story "ST-63=Epics and roadmap" --story "ST-52=C-TDD progress"
```

`--story` is repeatable (1 to 30), in display order. Repeat the call to edit: title, milestone and stories are replaced.

## Ceilings

- `repo` is validated once, at `open` (absolute, no `..`, an existing directory); symlinks resolved only to compare two repos (`arbitre_agents::resource::same_path`).
- The project of an epic is derived in the interface from `arbitre.project.list`, never stored (ST-49), with no symlink resolution in the browser.
- Progress of each story joins ST-52's reader in PR 2: once per `list`, matched by name only (not scoped to the epic's repo), no cache. A story is `finished` with at least one step, all `validated` or `skipped`, and no unreadable record; a story with no row shows no `progress`. At most 20 distinct repos go to the reader (epic order); stories of the others keep only store rows, and `list` says so in `reason`.
- Story files are read in the declared repo and in `<repo>/.claude/worktrees/*` by ST-52's reader (A-7 (b)).
- Last declaration wins; no history. No milestone entity: two epics with the same milestone text are not linked.
- At most 50 epics (`open` of a 51st name is `epic_invalid` on `name`; re-declaring and dropping are not capped).
