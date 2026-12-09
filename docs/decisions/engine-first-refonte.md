# Decision: engine-first rebuild, CI off, contract thawed until v2

- Date: 2026-12-09 · Decided by Quentin · Source: the full-repo audit "OpenArbitre — Audit complet du dépôt & plan de refonte fondamentale" (2026-12-09), kept verbatim in `.ctdd/cadre/audit-2026-12-09.md`.

## Context

A full-repo audit found real defects in the foundation (verified samples: vacuous truth in `core::graph::parents_to_confirm`; a PR can lower its own zone through `Zones::union`; `macro_rules!` bodies are skipped by the Rust reader; `plan.capacity.show` refuses the UI's input). It also found that four pillars of the vision exist only as shells: the C-TDD compiler, the code graph, the project/global knowledge graph, and routing agents by task difficulty. Patching add-only around a frozen contract, behind a 25-minute CI, is what let these defects pile up in `crates/cli/src/wiring`.

The pilot does not depend on arbitre day to day yet, so the interface can wait.

## Decision

1. **Engine first, interface last.** The rebuild follows the audit's order: 0 (cut friction), 1 (core and sqlite), 2 (codegraph and decision-diff), 3 (memory v2), 4 (C-TDD compiler and agent router), 5 (serve and the business modules), 6 (interface), 7 (CI back, fast). Each chantier starts by checking the audit's findings in its scope against the code (confirmed, false, by design), then fixes the confirmed ones at the root.
2. **CI is off during the rebuild.** The GitHub workflows are disabled (`gh workflow disable`, reversible). A PR merges when the local scoped checks pass and its body lists them: `cargo fmt --check`, plus clippy `-D warnings` and tests for each touched crate (`npm test` for the UI). Tests still must fail when the code is wrong. Chantier 7 brings back a CI under 2 min 30.
3. **The contract is thawed until v2.** Add-only no longer binds: a chantier may change a type, record or action of the frozen contract when it states the change and the migration in its PR. The contract is frozen again, as v2, once the engine is stable; that freeze is its own pilot decision.
4. **Unchanged:** pilot presence and pilot-only actions; devil's advocate on plans in `Full` zones; tests first, then a fresh coder (`tests-first-coder.md`); one PR per story; merge commits.

## Consequences

- Faster iteration, no remote safety net: a regression outside the touched crates can land unseen until chantier 7.
- Existing `docs/contract/ST-*.md` stay as history; v2 replaces them.
- Supersedes for the rebuild: "merge only on green" (`remote-ci-gate.md`) and the add-only rule of `CONTRIBUTING.md` "Frozen contract".
