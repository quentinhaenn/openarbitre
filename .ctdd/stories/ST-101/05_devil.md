# ST-101: devil's advocate on the plan

One pass on `04_plan.md`, 2026-12-08. Every finding accepted by the pilot the same day; each is folded into 02, 03 and 04.

1. **Name matching.** The project name is opaque text, matched exactly, no case folding (RG-ST101-1, 3).
2. **Derive path.** The first draft read the gesture's declared `repo` only. ST-49 already decides this: the verified session's repo first, then the declared repo (`membership::request_owner`, made `pub`). The basis is split `proven` / `declared`; derived reads reuse it (RG-ST101-3). Wrong case: a declared repo with a verified session in another repo follows the session.
3. **Who may change a project.** Q-1 changed: `project` on `plan.add` stays open (the caller files its own item); CHANGING the project of an existing item (`plan.edit` with `project` or `remove_project`) is pilot-only: refused `pilot_only` when the author is the assistant (MCP) or a session calls (RG-ST101-2). Test: an MCP author is refused.
4. **Refusal ids.** `project_invalid` is reused (same 1-64 limit as the agents module, no new id); `project` with `remove_project` is `conflicting_options`, as `check_edit` does for the other pairs (RG-ST101-2).
5. **Storage.** `Extension` is `Copy` and stays untouched. The project is a separate field of the record, as `planned_day` is: JSON string, empty means none, `project_of(st)`, `project_change(Option<&str>)` (RG-ST101-1).
6. **Remove-and-recreate.** Removing a project and declaring another of the same name moves its items silently; named in the specs and in the ponytail ceiling.
7. **Tests added.** An edit that changes only the project is not `nothing_to_change` and the message lists `--project`; an edit without `project` keeps the value; a repo removed from its project gives none; the refusal of point 3; the declared-vs-session case; one binary test with real directories so `same_dir` runs.
8. **UI.** The add select is greyed from `plan.add`'s input schema (has `project`); the row label from the read action.
9. **Simplify.** The single-item `id` input of `arbitre.item.project` is dropped; the action lives in `wiring/arbitre_item.rs`, the pure resolver in its own Std file. Kept on request: the project page's "Add a task".
