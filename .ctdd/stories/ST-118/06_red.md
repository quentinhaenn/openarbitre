# ST-118: red tests (2026-12-09)

Commit "ST-118: skeleton and red tests". Pilot goal (chantier 2): extract -> coverage -> verdict plus the `code.impact` radius in `diff.summary` AND `prs.merge`.

## Skeleton

- `crates/diff/src/summary.rs`: types `SummaryDecision`, `Caller`, `Radius`; `Summary` gains `decisions: Option<Vec<SummaryDecision>>`, `decisions_error: Option<String>`, `impact: Option<Radius>` (all `None` in `from_report` and `from_body`; `to_value` emits nothing new, `output_schema` lists nothing new: the stubs).
- `crates/cli/src/serve/gate.rs`: one line, `#[cfg(test)] mod st118_tests;` (file `crates/cli/src/serve/gate/st118_tests.rs`).
- No `compute_decisions` stub: an unused private fn fails `clippy -D warnings`; the brief names where it goes (`summarize`, after the report).

## Decisions taken at skeleton time (not in the plan, written here so the coder does not re-decide)

1. **Recompute path of `prs.merge`.** The gate's `with_decision` calls `diff.summarize` (`{pr, head}`, recomputes) instead of `diff.summary` (stored first). A catalogue without `diff.summarize` still gives no verdict (as today for `diff.summary`).
2. **`review` on a decision.** The gate reads an optional `review` key on each recomputed decision: `rejected` fails the merge (`decision_state = fail`, rule line `decision <id>`, after the violated rules); `accepted`/`to_review`/absent do not; any other word is `unreadable` (fail closed, like an unknown rule state). `diff.summarize` does not emit `review` today (no action writes a `Review`: ST-118 `02_specs.md`); the gate is ready for the writer (chantier 5/6). `decisions_error` never fails a merge.
3. **Impact in the merge.** The gate sets `decision_impact` = `untouched_callers=<n> tests=<m>` when the recomputed summary has `impact`; `prs.merge` gets the key in its input schema (optional, "set by the gate, never by the caller"); the gate drops a client-sent value like `decision_state`.
4. **`decisions_unreadable`** = the Rust reader reports an unreadable file among the changed files of the head (extraction itself has no failure but `change_too_large`).
5. **Changed symbol** (T-4) = a symbol of the head project, in a changed `.rs` file, whose source text (its span) differs from the base's symbol with the same id, or that the base lacks. `untouched_callers` = non-test dependents (codegraph `impact`) in files the PR does not change; `tests` = test dependents in files the PR does not change. `impact` is `Some` iff the head has at least one readable Rust file (a changed file with no changed symbol gives `Some` with empty lists).
6. Plan literals `a.rs`/`b.rs` kept: the T-4 fixture has `Cargo.toml` (`name = "fx"`) at the root and `a.rs`, `b.rs` beside it, as the ST-113 fixture.

## Tests (red seen)

| File | Tests | Red | Pin (green today) |
|---|---|---|---|
| `crates/diff/tests/summary_st118.rs` (T-1) | 11 | 10 | `old_body_without_decisions_decodes` |
| `crates/diff/tests/summarize_st118.rs` (T-2 to T-4, real git repos) | 14 | 14 | none |
| `crates/cli/src/serve/gate/st118_tests.rs` (T-5) | 9 | 8 | `undecided_or_failed_decisions_do_not_fail_the_merge` |

Per task:
- T-1: `body_roundtrips_decisions`, `body_encodes_decisions_literally`, `every_risk_coverage_and_category_roundtrips`, `empty_list_is_not_absent`, `error_roundtrips`, `error_and_list_are_exclusive`, `an_unknown_error_or_malformed_decision_is_refused`, `impact_roundtrips_and_encodes_literally`, `output_schema_has_the_new_keys`, `a_full_value_conforms_to_the_schema`; pin `old_body_without_decisions_decodes`.
- T-2: `summarize_lists_a_new_public_fn`, `no_structural_change_gives_empty_list`, `too_large_is_an_error_key`, `unreadable_reader_keeps_rules`. After T-1/T-2 these also go green: `file_outside_every_rule_is_uncovered`, `no_zones_declared_is_unrated`, `head_without_rust_has_no_impact_key` (they pin defaults that T-3/T-4 must keep).
- T-3: `violating_file_marks_the_decision`, `covered_file_respects`, `risk_comes_from_the_strictest_zone`, `risk_cannot_be_lowered_by_the_head`.
- T-4: `untouched_callers_are_listed`, `callers_changed_by_the_pr_are_not_listed`, `an_unchanged_symbol_has_no_radius`.
- T-5: `merge_recomputes_the_summary`, `a_recomputed_pass_beats_a_stored_fail`, `merge_reads_decisions_and_impact`, `no_impact_leaves_no_client_value`, `rejected_decision_fails_the_merge`, `rejected_decision_and_violated_rule_are_both_named`, `an_unknown_review_is_unreadable`, `the_merge_input_lists_decision_impact`; pin `undecided_or_failed_decisions_do_not_fail_the_merge`.

Every test carries its wrong case in a `// wrong case:` line. The T-1/T-2 ones from the plan: `from_body` dropping `decisions` fails `body_roundtrips_decisions`; accepting both keys fails `error_and_list_are_exclusive`; `Some([])` without `extract` fails `summarize_lists_a_new_public_fn`; letting the unreadable file fail the summary or listing it anyway fails `unreadable_reader_keeps_rules`; trusting the stored summary fails `merge_recomputes_the_summary`.

Fixtures were checked against the real code (scratch run, deleted): coverage of the three `src/core` and `src/outside.rs` decisions (`Violates`, `Respects`, `Uncovered`, line 2 for `bad.rs`), the head's syntax-error file is reported unreadable by `Rust::read` with a module scope outside the rule (the report stays readable, so `summarize` still returns), and `Project::impact(reconcile)` = `b::run`, `b::runs`.

## Old tests that block the coder (rule of 2026-12-09)

None found at skeleton time. Predicted, to classify when the coder reports:
- `crates/cli/tests/diff_summary.rs:189` pins the full `diff.summarize` output (`want = json!({... "zones_lowered": []})`): once `decisions` (and `impact` for a Rust fixture) appear it fails. Expected class (b): it contradicts `02_specs.md`, first paragraph ("`diff.summary` output gains, add-only, ... `decisions` ... `impact`"). The owner rewrites the expectation to the new keys in its own commit after reading the real output; the coder stops and reports it, never edits it.
- Any other exact-output pin of a summary body in `crates/cli/tests/` or `crates/diff/tests/` is handled the same way. A test that forces a compromise (duplicate, exception, workaround) is class (c): the pilot decides, the owner lists test, compromise and proposal here and stops.
