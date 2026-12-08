# ST-101: plan

One PR (size M). One fresh agent per task, Sonnet; T-1 and T-2 are Full zone. Each brief: rule ids, files, helpers to reuse.

- **T-1 stored project** (RG-ST101-1, 2). Files: `crates/plan/src/item.rs`, `crates/plan/src/lib.rs`, tests in `crates/plan/tests/plan.rs` and `props.rs`. Reuse: `Extension`, `own_changes`, `check_edit` and the `remove_due` pattern for `remove_project`, refusal id `project_invalid` (ST-50, `ActionError::refusal`). Tests: wrong cases of RG-ST101-1 and 2, an old record without the field.
- **T-2 resolver** (RG-ST101-3). File: `crates/cli/src/wiring/item_project.rs` (pure function and its unit tests). Reuse: `arbitre_memory::membership::owner`, `record::Project`, how `agents.rs` reads `agents/gesture/<id>.repo`, the `same` repository comparator used by `arbitre.project.list`. Tests: stored beats derived, two matches, removed project, edited environment.
- **T-3 read action** (RG-ST101-4). Files: `item_project.rs`, the wiring list and `crates/cli/src/modules.rs` if foundation actions are declared there, one test over the real binary in `crates/cli/tests/` (add, edit, read). Reuse: the `arbitre.project.list` wiring for projects, the pile loader for items.
- **T-4 interface** (RG-ST101-5). Files: `crates/web/ui/src/model.ts`, `projects.ts`, `screens/Today.tsx`, `screens/Project.tsx`, node tests next to them. Reuse: `toProjects`, `post`, `say`, `greyed.ts` availability. Zone Gen.
- **T-5 contract text**. Files: `docs/contract/ST-101.md` (add-only: field `project` of `plan/item/<id>`, inputs `project` and `remove_project`, output field, action `arbitre.item.project`; no error id, no frozen type), `docs/glossary.md` (item project, basis). The ST-15b and ST-86 sheets name the resolver in their own PRs.

Wrong case run before done (AGENTS.md): invert stored-over-derived, watch T-2 fail, say so in the PR. Mutation is suspended in sprint v4.1. Task status goes in `state.json` as the work runs. Next phase: one devil's advocate pass on this plan (rule of 2026-12-08).
