# ST-118: plan

Files: `crates/diff/src/{summary.rs,lib.rs}`, `crates/cli/src/wiring/diff.rs` (schema only), `docs/contract/ST-118.md`. Reuse: `extract::extract`, `coverage::coverage`, `Covering::from_report`, `extract::risk::risk`, `facts::Snapshot`, `check::run_detailed`, `checkout::with_checkout`.

## T-1 Type and body
RED TESTS (`crates/diff/tests/summary.rs`): `body_roundtrips_decisions`: a `Summary` with one decision `{id:"d1",category:public_api,summary:"New endpoint",files:["a.rs"],risk:high,coverage:violates}` encodes and `from_body` decodes equal. `old_body_without_decisions_decodes`: a body from today's encoder decodes with `decisions == None`. `error_and_list_are_exclusive`: both set is refused at decode. `output_schema_has_the_new_keys`: `output_schema()` lists `decisions`, `decisions_error`, `impact`, none required.
Wrong case (T-1): make `from_body` drop the `decisions` key; `body_roundtrips_decisions` fails. Accept both `decisions` and `decisions_error`; `error_and_list_are_exclusive` fails.

## T-2 Compute
RED TESTS (`crates/diff/tests/base.rs`-style two-commit fixture repo): `summarize_lists_a_new_public_fn`: commit adds `pub fn f() {}` to `src/lib.rs` of crate `fx`: `decisions` has one entry, category `public_api`, files `["src/lib.rs"]`. `no_structural_change_gives_empty_list`: a comment-only commit gives `decisions == Some([])`. `too_large_is_an_error_key`: 1001 changed files give `decisions == None`, `decisions_error == "change_too_large"`, rules still present. `unreadable_reader_keeps_rules`: head with a Rust syntax error: `decisions_error == "decisions_unreadable"`, rules present.
Wrong case (T-2): return `decisions: Some([])` without running `extract`; `summarize_lists_a_new_public_fn` fails. Let an extraction error propagate; `unreadable_reader_keeps_rules` fails.

## T-3 Coverage and risk
RED TESTS: `violating_file_marks_the_decision`: the changed file is in the report's violations: `coverage == violates`. `covered_file_respects`: file in the scope of a declared invariant: `respects`. `risk_comes_from_the_strictest_zone`: zones `Std=["src/**"]`, changed `src/lib.rs`: `risk == medium`; no zones declared: `unrated`. `risk_cannot_be_lowered_by_the_head` (ties ST-115): head adds `Gen=["src/**"]`: still `high` for a path uncovered at base.

## T-4 Impact
RED TESTS: `untouched_callers_are_listed`: commit changes `pub fn reconcile` signature in `a.rs`; `b.rs` (unchanged) calls it: `impact.untouched_callers == [{symbol:"rust:fx::b::run", file:"b.rs"}]`. `callers_changed_by_the_pr_are_not_listed`: the PR also edits `b.rs`: `[]`. `head_without_rust_has_no_impact_key`.
Wrong case: list all callers (changed too); `callers_changed_by_the_pr_are_not_listed` fails.

## T-5 prs.merge wiring
Brief: AC-6. Files: `crates/cli/src/wiring/prs.rs` (`verdict_of`, merge gate), `serve/gate.rs` (`decision_input`). Reuse: T-2/T-4 compute. RED TESTS: `merge_recomputes_the_summary`: a stored summary with `verdict: pass` and a base chosen by the caller is ignored, the recomputed one decides. `merge_reads_decisions_and_impact`: both reach the gate input. `rejected_decision_fails_the_merge`: a recomputed decision with `review: "rejected"` gives `decision_state == "fail"`. `client_decision_state_is_ignored`. Wrong case: trust the stored summary; `merge_recomputes_the_summary` fails.

Coder B5 (Sonnet): first T-1/T-2, then T-3/T-4 in a second pass. The coder receives: `02_specs.md`, this plan, the stubs (`Summary` fields, `compute_decisions`), four test files; instruction: add-only, no change of existing summary test expectations except where a key is added.
