# ST-113: red tests (2026-12-09)

Skeleton: `crates/codegraph/src/{project.rs,query/{mod,map,slice,impact}.rs}` (stubs, `unimplemented!`), exported from `lib.rs`. Tests: `crates/codegraph/tests/{project,map,slice,impact,rust_methods}.rs` + shared `tests/common/mod.rs` (fixture of the plan).

Run: `cargo test -p arbitre-codegraph --no-fail-fast`: **34 FAILED** (project 12, map 8, slice 5, impact 5, rust_methods 3, rust_symbols 1), the ST-110/112 tests still pass. clippy -D warnings clean, with and without `--features cache`. One test passes today by construction: `rust_methods::method_in_a_test_is_not_tested_by` (a pin: no method edge exists yet; it guards the change).

Red: ids_are_crate_qualified, module_path_comes_from_the_file_path, calls_resolve_through_use, uses_type_resolves_to_the_type, edge_resolution_kinds_are_literal, no_type_inference, ambiguous_method_is_flagged, arity_filters_method_candidates, method_of_a_type_that_is_not_imported_is_not_a_candidate, unresolved_target_is_kept_external, cross_crate_call_resolves, tested_by_edges_connect_project_ids; map_lists_only_pub_skeletons, map_prefix_filters, symbol_ranks_exact_first, symbol_ranks_prefix_before_substring, symbol_is_case_insensitive, symbol_matches_the_name_not_the_id, symbol_caps_at_20, map_is_smaller_than_source; slice_of_reconcile, slice_depth_0_has_no_skeletons, slice_unknown_symbol_is_an_error, slice_cap_truncates, slice_joins_several_targets; changing_a_type_reaches_callers_and_tests, leaf_has_empty_impact, cycles_terminate, unknown_symbol_is_listed, trait_impl_is_reached_through_implements; method_call_is_a_dotted_edge_with_arity, chained_method_calls_keep_each_call, turbofish_method_keeps_its_name; rust_symbols::extractor_version_is_bound_to_the_output.

## Choices the plan left open (fixed by the tests)

- `Project::build(files, crates: &[(crate name, dir prefix)])`: `cargo.rs` was NOT moved into codegraph (it stays in `arbitre-diff`, needs `toml_edit`; AC-1 of ST-110 keeps codegraph free of it), so the caller passes crate roots. Module path derives from the file path.
- Method calls have NO edge in the ST-110 extractor (`x.len()` gives nothing). The plan's `edge_resolution_kinds_are_literal` needs one, so the extractor now emits `Calls` `to = ".name/arity"` (receiver excluded) and the project resolves it. Output change, so `EXTRACTOR_VERSION` goes 1 -> 2.
- `slice.tests` = test symbols in the reverse closure of the targets (the plan's example needs it: `runs` calls `run` calls `reconcile`; no direct TestedBy edge on `reconcile`).
- Ambiguous edge: `to = ".len"`, `resolution = Ambiguous`, `candidates` sorted. No candidate: `to = "ext:.len"`, `Heuristic`.
- `symbol` matches the symbol's own name, never the crate or module part of the id.

## Old tests touched

- (b) `tests/rust_symbols.rs::extractor_version_is_bound_to_the_output`: `assert_eq!(EXTRACTOR_VERSION, 1)` became `2`. Spec rule contradicted: ST-110 AC-6 ("version of the extractor's output; bound to it by the golden test") with ST-113 Scope rule / AC-3b (method calls are edges, so the output changes). The digest pin itself is unchanged (its input has no method call). No (a) or (c) found so far; any other old test that blocks the coder must be classified as in the brief.
