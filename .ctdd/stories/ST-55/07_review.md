# Review: ST-55, Global memory

Phase 8: `reviewer` skill (conformity to specs and plan) and `ponytail:ponytail-review` (complexity), both applied to the diff by the implementing session (the skills return instructions only; no independent reviewer was available). Verdict after fixes: **APPROVED**.

## Conformity to specs

| Rule | Status | Test |
|---|---|---|
| RG-ST55-1.1 global scope per environment (INV-4) | Covered | `memory_global::the_pilot_keeps_global_notes_apart...`, `ops::a_global_note_is_in_no_project_and_in_no_other_environment` |
| RG-ST55-1.2 `global` reserved | Covered | `ops::a_project_cannot_be_named_global` |
| RG-ST55-1.3 files yes, sessions no | **Found missing in review, fixed**: `Locator::parse` accepted `session:` in global; now refused in `locator()` (wiring) | `a_global_note_cites_a_declared_file_but_no_session` (rows 6, 7) |
| RG-ST55-2.1 read rule (INV-1), denied cases | Covered | `reach::tests` (4 scopes x read/write), `a_launched_session_reads_global_never_writes_it_nor_reads_another_project` (rows 8, 8b, 9, 10, 11) |
| RG-ST55-2.2 one scope per query | Covered | rows 14, 15 in `the_pilot_keeps...` |
| RG-ST55-3.1 gesture locator, no path, exact search | Covered | `key::tests::gesture_locator`, `a_gesture_link_finds_the_note_exactly_and_is_never_stale` (rows 16 to 19) |
| RG-ST55-3.3 panel as `01c-decide.png` item 8 | Done (two titles folded, "Show the summaries", a title opens its card); vitest covers the scope choice (`scopesOf`) | `projects.test.ts` |

Plan deviations, all documented in `03_archi.md` and `docs/decisions/ST-55-global-memory.md`: scope named `global:<environment>` in the existing `project` input (no descriptor field); `concerns` filter reuses `(repo, prefix)` (no `Concerns` enum); `reach` property test is an enumeration over five scopes (the domain is five values, a proptest adds nothing). T-5 by-id scope check is not here (own security-fix PR).

## Findings and what was done

- R-1 (MAJEUR, fixed): spec row 6 not implemented, see above.
- R-2 (MINEUR, kept): the vocabulary gains `gesture`, so base vocabulary v1 changes (13 entries). Intentional, recorded in the decision file; stored knowledge is unaffected.
- R-3 (MINEUR, open): the panel's "What is known" is not covered by a component test (no DOM test harness in `crates/web/ui`); only the pure scope choice is. Visual check left to Quentin.
- Not reproduced here: the overview "My agent" chat (ST-50), and a global-notes entry on the overview.

## Ponytail

- `project_of` builds a dummy `Project` for another named project of a bound session only to feed `reach::allowed`. Kept: one rule decides every case. `net: -0 lines possible` otherwise; no abstraction with a single user was added (`Access` has two callers each, `listed` one helper for two messages).

## Wrong cases tried (memory crate and CLI)

1. `reach`: read-only global clause made true for writes: `reach::tests` (2 failures) fail.
2. `Locator::has_path` true for gestures: the gesture freshness CLI test fails.
3. `set_project` without the `global` check: `ops::a_project_cannot_be_named_global` fails.
4. `assert_action` checking `Access::Read` instead of `Write`: the session test fails (global write allowed).
(An equivalent mutation, `!= Write` for `== Read`, was spotted: only two variants.)

## Independent review

Fresh adversarial read by a second session (`reviewer` and `ponytail:ponytail-review` applied to `git diff origin/main...HEAD`, `crates/web/dist` skipped). Scope: authorization of the memory scopes (RG-ST55-2.1, decision D-3).

**Verdict: merge after the fix below (done).**

### Authorization trace

- Single dispatch: every `arbitre.memory.*` action reaches `memory::execute` or `memory_vocab::execute` (`wiring/arbitre.rs`); no web or MCP route reads the store on its own.
- Scoped actions (assert, classify, search, read, confirm, correct, reconcile) all call `project_of(.., Access)`, which ends in `reach::allowed` after the target is built. Nothing reads or writes before it.
- Locators: `session:` and `gesture:` are keys inside the caller's own scope; `ops` filters by `k.scope == scope` on read, classify, concerns and edges (`memory_scope_mismatch` for a link to another scope), so a locator or an edge cannot reach global or another project.
- Crafted names, for a bound session: `Global`, ` global`, `global `, `global:`, `global:employer:x`, `global:personal` all fall to the dummy-project branch or the environment check and end in `memory_scope_forbidden` or `memory_invalid`; only exactly `global` or `global:<own environment>` reads. For an unbound caller they are `memory_project_unknown` or `memory_invalid`. `set_project` refuses `global` and any `:`.
- Pilot-only actions (answer, question list and show, seen, vocabulary set and remove, project.set) are not available to a launched session. Withdraw, restore and withdraw-edge by id are out of scope (PR #177).

### Findings

- R-1 (MAJEUR, fixed, commit `ST-55: test that a session cannot confirm, correct or reconcile global`): mutation `Access::Write` to `Access::Read` in `confirm`, `correct` and `reconcile` (`arbitre_memory_vocab.rs`) survived every existing suite, so a session could confirm or correct a global note unnoticed. New test `a_launched_session_neither_confirms_nor_corrects_nor_reconciles_global` kills it.
- R-2 (MINEUR, left): a declared repository named `gesture` would make `concerns: gesture:x` ambiguous in `search_action` (same pre-existing hole for `session`). `set_project` could refuse both names.
- R-3 (MINEUR, left): frame 01c item 8 is met (two titles folded, "Show the summaries", a title opens its detail) but there is no hover card, and a request with a project shows only that project's notes, the global ones only for a project-less request (RG-ST55-3.2 as written). The panel has no component test (R-3 of the author, still open).
- Ponytail: nothing to cut beyond what the author already weighed. `net: -0 lines possible`.

### Wrong cases tried (each reverted)

1. `reach.rs`: `requested == own` replaced by `requested.project == own.project` (environment ignored): `reach::tests` fail (2).
2. `reach.rs`: global clause `*requested == Scope::global(&own.environment)` replaced by `requested.project == "global"`: `bound_session_scopes` fails.
3. `project_of`: `(Some(n), Some(o)) if n == o.name` replaced by `(Some(_), Some(o))`: `memory_global` fails.
4. `Access::Write` to `Access::Read` in confirm, correct, reconcile: survived before R-1, now fails `memory_global`.
