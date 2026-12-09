# ST-134: plan

Light cycle (Std, no authorization, no executor). Owner writes the skeleton and red tests; one fresh coder.

## T-1 Scoped key helper
- Rules: RG-134-1, RG-134-2
- Files: `crates/agents/src/key.rs`, `crates/agents/src/refusal.rs` (add `PROJECT_UNKNOWN`)
- Reuse: `crate::chantier::word` (`[a-z0-9-]`, 32), `crate::session::valid_name`. Trace first: how `agents_chantier.rs` resolves a project today (`of_project` is the orchestrator path only); the owner records the finding in the story file before writing tests.
- Red tests (`key.rs` tests):
  - `scoped_joins_project_and_name`: `scoped("mon-saas","st-76") == Ok("mon-saas/st-76")`.
  - `a_slash_in_either_part_is_refused`: `scoped("a/b","x")` and `scoped("a","x/y")` are `Err`.
  - `an_empty_part_is_refused`: `scoped("","x")`, `scoped("a","")` are `Err`.
  - `a_part_over_32_characters_is_refused`: 33 `a` is `Err`, 32 is `Ok`.
  - `unscope_splits_once`: `unscope("mon-saas/st-76") == Some(("mon-saas","st-76"))`; `unscope("st-76") == None` (legacy).

## T-2 chantier and phase_verdict
- Rules: RG-134-2, RG-134-3, INV-134-1
- Files: `crates/cli/src/wiring/agents_chantier.rs`, `crates/cli/src/wiring/agents_phase_docs.rs`, their `_tests.rs`
- Reuse: T-1; the existing record helpers `record(CAT, name, ..)`, `present(view.state(CAT, name))`: only the key changes.
- Red tests:
  - `two_projects_hold_a_chantier_named_st_1`: project `a` and `b` each propose `st-1`; `show` per project returns its own phases (distinct sheet commits `c1` and `c2`).
  - `list_returns_only_the_callers_project`: `a` has `st-1`, `b` has `st-2`; `a`'s list is `["st-1"]`.
  - `a_verdict_of_project_a_is_not_visible_to_project_b`: `phase_verdict` key `a/st-1.sheet` absent from `b`'s read.
  - `no_project_is_refused_project_unknown`.

## T-3 epic and milestone
- Rules: RG-134-1, INV-134-1
- Files: `crates/cli/src/wiring/agents_epic.rs`, `crates/cli/src/wiring/agents_dates.rs`, tests
- Reuse: T-1.
- Red tests: `two_projects_can_each_have_an_epic_named_v1`; `a_milestone_text_is_per_project`; `the_epic_end_date_of_a_does_not_move_b`.

## T-4 Legacy adoption
- Rules: RG-134-4
- Files: the four wiring files above (one shared `adopt` helper in `agents_chantier.rs`), tests
- Red tests:
  - `a_single_project_adopts_its_legacy_record`: legacy key `st-1`, one project `a`: after a read, key `a/st-1` holds the same fields and `st-1` is deleted.
  - `with_two_projects_a_legacy_record_is_left_and_listed`: output lists `legacy_unscoped: ["st-1"]`, nothing rewritten.
  - `adoption_is_idempotent`: a second read changes nothing (store version unchanged).

Closing line for epic E4.2 (ST-134, 135, 136): the coder receives the three committed skeletons, every red test of ST-134..136 in the order 134, 135, 136, and "make green, touch no test"; ST-136 additionally waits for chantier 1's Principal and Dispatcher on `main` (the coder is not started before).

Wrong case: skip `unscope` split on first `/` only; `unscope_splits_once` must fail.
