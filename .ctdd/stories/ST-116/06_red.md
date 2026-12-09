# ST-116: red tests (2026-12-09)

Commit "ST-116: skeleton and red tests". No skeleton stubs needed: every site exists. Deviation from the plan: the T-1 and T-2 diff tests sit next to their helpers (`crates/diff/tests/extract_facts.rs` has `items`, `crates/diff/tests/rules.rs` has `check`/`found`), not in `rust_reader.rs`; the plan's `macro_body_edges_in_codegraph` is split into three named tests.

## Red (7), seen failing

| Test | File | Failure |
|---|---|---|
| `macro_rules_body_call_is_a_codegraph_edge` (AC-2b) | `crates/codegraph/tests/rust_edges.rs` | calls `[]`, want `[("m","helper")]` |
| `leading_colons_in_a_macro_body_is_an_edge` (AC-4) | same | `[]`, want `[("d","std::process::exit")]` |
| `forbidden_call_in_a_macro_body_is_a_violation` | `crates/diff/tests/rules.rs` | 0 violations, want 1 at line 1 |
| `unused_macro_still_counts` | same | 0, want 1 |
| `leading_colons_in_a_token_tree_is_a_violation` (AC-4) | same | `dbg!(::std::process::exit(1))`: 0, want 1 |
| `cfg_all_test_module_is_hidden_from_public_api` | `crates/diff/tests/extract_facts.rs` | `t` and `t::a` listed, want none |
| `doc_text_is_not_a_cfg` | same | `f` hidden, want `f` |

## Pins (4), green today, must stay green

- `macro_metavariable_call_is_no_edge` (codegraph), `metavariable_call_is_no_violation` (diff): guard the `$metavar` rule once macro bodies are read.
- `cfg_not_test_module_is_kept`, `cfg_any_test_is_kept`: guard the three-valued evaluation.

Run: `cargo test -p arbitre-codegraph --test rust_edges`, `cargo test -p arbitre-diff --test rules --test extract_facts`.
