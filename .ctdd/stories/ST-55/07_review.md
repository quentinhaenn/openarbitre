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
