# ST-101: specifications

Words: *stored project* = field `project` of `plan/item/<item id>`; *derived project* = project that owns the repository of the item's gesture record, by the ST-49 rule `membership::request_owner` (the verified session's repo first, then the declared repo); *basis* = `set`, `proven`, `declared` or `none`. A project name is opaque text, matched exactly (no case folding).

## RG-ST101-1: stored project `@Invariant`
`plan/item/<id>` gains the optional field `project` (a JSON string, like `planned_day`; empty or absent = none; `project_of`, `project_change`). `Extension` is untouched. Written with the item in the same `apply_items` as `plan.add` (existing `own_changes`); `plan.edit` writes it only when the input says so. Records written before ST-101 decode unchanged.
- Wrong cases: add with `project: "X"` then list gives `X`; add without gives empty; edit `remove_project: yes` gives empty; edit without the input leaves it; a record with no `project` field decodes (no `item_invalid`).

## RG-ST101-2: inputs `@Behavior`
`plan.add` and `plan.edit`: optional `project`, a string of 1 to 64 characters, not blank, no control character; else refusal `project_invalid` (reused from ST-50, same limit). `plan.edit` also `remove_project` (`yes`); giving both is `conflicting_options`. `plan.add` with `project` is open to any caller (it files its own item); `plan.edit` with `project` or `remove_project` is pilot-only: refusal `pilot_only` when the author is the assistant or a session calls (`ctx.caller`). A project-only edit is a change (not `nothing_to_change`) and that message lists `--project`, `--remove-project`. The plan module does not check that the project exists (it depends on the foundation core only); an unknown name is kept and reads as RG-ST101-3.
- Wrong cases: empty string, 65 characters, `\n`, both inputs, an MCP author editing the project, a project-only edit.

## RG-ST101-3: resolver `@Property`
One pure function `item_project(items, projects, gesture_repos, same)` in `crates/cli/src/wiring/item_project.rs`: per item, the stored project if any (basis `set`; environment from the project of that name; absent project: environment empty, `project_unknown`), else `membership::request_owner` over the gesture's facts (basis `proven` for a verified session, else `declared`) when it finds one project, else basis `none`. Rows sorted by id.
- Wrong cases: stored beats derived; derived with two matching projects gives `none`; a declared repo with a verified session in another repo follows the session; a repo removed from its project gives `none`; stored name of a removed project gives `project_unknown`; an item with an empty repo gives `none`; a project whose environment is edited changes the answer with no item write.

## RG-ST101-4: read action `@Behavior`
`arbitre.item.project` (read-only, open, foundation, in `wiring/arbitre_item.rs`): no input, every item of the pile that is not deleted. Output `{items: [{id, project, environment, basis, project_unknown}]}`. Same visibility as `plan.list`.

## RG-ST101-5: interface `@Behavior`
Today: select "Project" beside the title (options: "No project" first and default, then the projects, each with its environment); the row shows `<project> · <environment>` or nothing; a row select changes it through `plan.edit`; the add select is greyed when `plan.add`'s input schema has no `project`, the row label when the server lacks `arbitre.item.project`. Project page: "Add a task" posts `plan.add` with that project. Mappers in `model.ts` take the new fields add-only (a server without them gives none).

## Remove and recreate
Removing a project and declaring another with the same name moves its items silently (the name is the key); accepted, see the ceiling in 03.

## Not changed
`Item`, `ItemOp`, `Edge`, the `arbitre/item/<id>` layout, the filters, the stack order, any other module. Contract text: `docs/contract/ST-101.md`, glossary lines.

## Wrong cases to try (AGENTS.md)
Derived read ignoring the stored value; `remove_project` not clearing; the environment copied onto the item; a guess on two matches; an edit without `project` wiping it; an MCP author changing a project.
