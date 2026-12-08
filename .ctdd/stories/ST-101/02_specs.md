# ST-101: specifications

Words: *stored project* = field `project` of `plan/item/<item id>`; *derived project* = project that owns the repository of the item's gesture record (`agents/gesture/<id>.repo`), by `membership::owner`; *basis* = `set`, `repo` or `none`.

## RG-ST101-1: stored project `@Invariant`
`plan/item/<id>` gains the optional text field `project` (a project name; empty or absent = none). Written with the item in the same `apply_items` as `plan.add` (existing `own_changes`); `plan.edit` writes it only when the input says so. Records written before ST-101 decode unchanged.
- Wrong cases: add with `project: "X"` then list gives `X`; add without gives empty; edit `remove_project: yes` gives empty; edit without the input leaves it; a record with no `project` field decodes (no `item_invalid`).

## RG-ST101-2: inputs `@Behavior`
`plan.add` and `plan.edit`: optional `project`, a string of 1 to 100 characters with no control character; else refusal `project_invalid` (id exists since ST-50). `plan.edit` also `remove_project` (`yes`); giving both is `project_invalid`. The plan module does not check that the project exists (it depends on the foundation core only); an unknown name is kept and reads as RG-ST101-3.
- Wrong cases: empty string, 101 characters, `\n`, both inputs.

## RG-ST101-3: resolver `@Property`
One pure function `item_project(items, projects, gesture_repos, same)` in `crates/cli/src/wiring/item_project.rs`: per item, the stored project if any (basis `set`; environment from the project of that name; absent project: environment empty, `project_unknown`), else `owner(projects, repo, same)` for an item with a gesture repo (basis `repo`), else basis `none`. Rows sorted by id.
- Wrong cases: stored beats derived; derived with two matching projects gives `none`; stored name of a removed project gives `project_unknown`; an item with an empty repo gives `none`; a project whose environment is edited changes the answer with no item write.

## RG-ST101-4: read action `@Behavior`
`arbitre.item.project` (read-only, open, foundation, wiring): optional input `id` (one item; unknown: `item_not_found`), else all active items of the pile. Output `{items: [{id, project, environment, basis, project_unknown}]}`. Same visibility as `plan.list`.

## RG-ST101-5: interface `@Behavior`
Today: select "Project" beside the title (options: "No project" first and default, then the projects, each with its environment); the row shows `<project> · <environment>` or nothing; a row select changes it through `plan.edit`; greyed with the reason when the server lacks `arbitre.item.project`. Project page: "Add a task" posts `plan.add` with that project. Mappers in `model.ts` take the new fields add-only (a server without them gives none).

## Not changed
`Item`, `ItemOp`, `Edge`, the `arbitre/item/<id>` layout, the filters, the stack order, any other module. Contract text: `docs/contract/ST-101.md`, glossary lines.

## Wrong cases to try (AGENTS.md)
Derived read ignoring the stored value; `remove_project` not clearing; the environment copied onto the item; a guess on two matches; an edit without `project` wiping it.
