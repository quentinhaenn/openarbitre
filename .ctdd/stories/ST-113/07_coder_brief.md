# ST-113: coder brief (Sonnet, A4)

Make the red tests green. You read only this brief, `crates/codegraph/src/**`, `crates/codegraph/tests/**` and `01_story.md` (Scope rule).

## Rules
- NEVER edit a test file (`crates/codegraph/tests/*`, including `tests/common/mod.rs`, and the `#[cfg(test)]` modules of `src/rust/parse.rs`). A test you think is wrong: stop and report the test and the reason.
- Tests written from the spec are the authority; OLD tests (ST-110/112, everything not new in this story) are only a net for behaviour the spec keeps. If an old test blocks you, classify it, stop, and report; do not edit it:
  - (a) a real regression: fix the code (yours).
  - (b) it pins the old contract: it must cite the spec rule it contradicts; the owner rewrites it.
  - (c) it forces a design compromise (a duplicate, an exception, a workaround): decided by the PILOT only. You may PROPOSE a (c) (test, compromise forced, proposal); never rewrite or delete it, never bend the code.
  - Never keep code just to satisfy an old test: stop and report.
- Allowed files: `crates/codegraph/src/project.rs`, `crates/codegraph/src/query/{map,slice,impact}.rs`, `crates/codegraph/src/rust/edges.rs`, `crates/codegraph/src/lib.rs` (`EXTRACTOR_VERSION` = 2 and exports only), `.ctdd/stories/ST-113/state.json` (tasks status). Nothing else. No new dependency, no `arbitre_*` import, no `unsafe`.
- Comments: one line saying what, English; a deliberate ceiling gets `ponytail:` naming the ceiling and the upgrade path.
- Scope rule (no rustc bis): no type inference, traits, generics or deref chasing. Exact only for module structure, skeletons, explicit types, `use`/aliases and qualified calls.

## Tests (all in `crates/codegraph/tests/`)
`project.rs`: ids_are_crate_qualified, module_path_comes_from_the_file_path, calls_resolve_through_use, uses_type_resolves_to_the_type, edge_resolution_kinds_are_literal, no_type_inference, ambiguous_method_is_flagged, arity_filters_method_candidates, method_of_a_type_that_is_not_imported_is_not_a_candidate, unresolved_target_is_kept_external, cross_crate_call_resolves, tested_by_edges_connect_project_ids.
`map.rs`: map_lists_only_pub_skeletons, map_prefix_filters, symbol_ranks_exact_first, symbol_ranks_prefix_before_substring, symbol_is_case_insensitive, symbol_matches_the_name_not_the_id, symbol_caps_at_20, map_is_smaller_than_source.
`slice.rs`: slice_of_reconcile, slice_depth_0_has_no_skeletons, slice_unknown_symbol_is_an_error, slice_cap_truncates, slice_joins_several_targets.
`impact.rs`: changing_a_type_reaches_callers_and_tests, leaf_has_empty_impact, cycles_terminate, unknown_symbol_is_listed, trait_impl_is_reached_through_implements.
`rust_methods.rs`: method_call_is_a_dotted_edge_with_arity, chained_method_calls_keep_each_call, turbofish_method_keeps_its_name, method_in_a_test_is_not_tested_by (must stay green).
`rust_symbols.rs`: extractor_version_is_bound_to_the_output.

## Change per site
- `rust/edges.rs`: for each `call_expression` whose `function` is a `field_expression`, push `Calls` from `owner(at)` to `.<field>/<args>` (field without turbofish; arity = number of arguments, receiver excluded); chained calls each give one edge. Never emit `TestedBy` for such a target (skip it in the TestedBy push). Method calls inside macro bodies stay out (`ponytail:`). `lib.rs`: `EXTRACTOR_VERSION` = 2.
- `project.rs`, build: map each file to (crate, module path) by the longest matching prefix in `crates`; strip the prefix, a leading `src/`, `.rs`; `lib`/`main` = no segment, `mod` = its directory. Global id = `rust:<crate>::<module...>::<local symbol_id>`. Resolve each raw edge of a file:
  - target starting `crate::` (root of the file's crate), `self::`/`super::` (relative to the file's module), or a crate name of `crates` (cross-crate): look up the id by the full path; found = `Exact`. A bare name is looked up in the file's module (same-file symbols), then not found.
  - `Imports` edges (from `""`) are kept for the method heuristic but need not appear in `edges()`.
  - not found = `ext:<path as written>`, `Exact`, kept (never dropped).
  - raw `.name/arity` (method): candidates = `Fn` symbols whose local path is `[Type, name]` (a method) with the same arity (count parameters of `signature_skeleton` excluding `self`), whose `Type` is imported by the file (an `Imports` target resolving to that type) or defined in it. 1 candidate: `Heuristic`, `to` = its id. Several: `Ambiguous`, `to` = `.name`, `candidates` = ids sorted. None: `to` = `ext:.name`, `Heuristic`.
  - `from` = global id of the local `from` (`""` stays `""`); `TestedBy`, `UsesType`, `Implements` resolve like calls; `candidates` empty unless ambiguous. `Resolution::as_str` = `"exact"` / `"heuristic"` / `"ambiguous"`.
  - `Project` holds symbols (with their file path and global id), edges, and what the queries need; replace `Project(())`. `ids()` sorted; `edges()` stable order.
- `query/map.rs`: files sorted by path, filtered by `starts_with(prefix)`; per file, symbols with `vis == Pub`, kind not Impl/Module, not `is_test`, in source order; skeleton on one line (doc comments and attributes removed, whitespace runs collapsed). Format `"<path>\n  <skeleton>\n"`, files without a line omitted. `symbol`: rank by the symbol's last path segment, lowercase: exact 0, prefix 1, substring 2; sort (rank, id); take 20.
- `query/slice.rs`: unknown target = `Err(Unknown(id))`. `body` = `read(path)[span.start_byte..span.end_byte]` of each target, joined by `\n`; truncated at `max_bytes` on a char boundary with `truncated = true`. Depth >= 1: `skeletons` = skeletons of used types (UsesType targets in the project), then called functions (Calls targets in the project), each sorted by id, deduplicated, targets excluded. `callers` = direct Calls sources, sorted. `tests` = `is_test` symbols in the reverse closure over Calls/UsesType/Implements (same walk as impact), sorted. `notes`/`rules` empty.
- `query/impact.rs`: reverse BFS over Calls, UsesType, Implements with a visited set; the changed symbols excluded; `symbols` sorted, `files` = sorted distinct paths of those symbols, `tests` = the `is_test` ones, `unknown` = requested ids not in the project (not walked).

## Checks (quiet outputs, tail failures only)
1. `cargo fmt --check`
2. `cargo clippy -p arbitre-codegraph --all-targets -- -D warnings`, and again with `--features cache`
3. `cargo test -p arbitre-codegraph`, and again with `--features cache`
4. `cargo clippy -p arbitre-diff --all-targets -- -D warnings` and `cargo test -p arbitre-diff`; `cargo clippy -p arbitre --all-targets -- -D warnings` and `cargo test -p arbitre` (the direct dependents; if the cli crate has another name, take it from `crates/cli/Cargo.toml`). `cargo tree -p arbitre-diff | grep -c rusqlite` must print 0.
5. `git diff --name-only <start>..HEAD` lists nothing under `crates/codegraph/tests/`.
