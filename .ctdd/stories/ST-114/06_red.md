# ST-114: red tests (2026-12-09)

Skeleton: `crates/cli/src/wiring/code.rs` (`Code` module registered in `modules.rs`, `actions()` empty, `run` and `execute` are `todo!`), `crates/codegraph/src/query/locate.rs` (`Location`, `Project::locate`, `Project::ids_in_file`, `todo!`, exported), `arbitre-codegraph` (feature `cache`) added to `crates/cli/Cargo.toml`.

Tests: `crates/cli/src/wiring/code_tests.rs` (23, one moved to the Dispatcher group; fixture repo: `git init`, `Cargo.toml` of crate `fx`, `src/a.rs`, `src/b.rs` = the ST-113 fixture) and `crates/codegraph/tests/locate.rs` (3).

Run: `cargo test -p arbitre --all-features --bin arbitre code::`: **23 FAILED / 23**; `cargo test -p arbitre-codegraph --all-features --test locate`: **3 FAILED / 3**. The other tests are unchanged (only the new ones fail).

Red (cli): four_actions_all_read_only, input_and_output_schemas, slice_schema_has_depth_and_cap, module_is_registered; map_of_the_fixture, map_refuses_parent_path, map_refuses_absolute_path, symbol_finds_by_name, unknown_symbol_name_gives_no_match, repeat_call_hits_cache, an_unusable_cache_is_not_an_error; slice_of_a_symbol, slice_depth_0_and_cap, slice_of_a_file, slice_needs_one_target_kind, slice_unknown_symbol, slice_depth_3_refused_by_the_dispatcher, slice_refuses_a_bad_file_path, impact_of_a_type, impact_lists_unknown, outside_a_repo_is_unreadable; the_dispatcher_refuses_a_missing_or_undeclared_key, the_dispatcher_carries_the_actions_own_refusals.
Red (codegraph): locate_gives_kind_file_and_line, locate_unknown_is_none, ids_in_file_are_sorted_and_scoped.

## Choices the plan left open (fixed by the tests)

- Testable core: `run(action, input, cwd, db)` (no process state; `execute` only adds the working directory and the cache path). Tests call it directly, so none changes the process cwd or env.
- `code.symbol` needs kind, file and line, and `code.slice --files` needs the symbols of a file: `Project` exposes neither, so ST-114 adds `locate` and `ids_in_file` to `arbitre-codegraph` (library code, no new dependency).
- `stats {parsed, hits}` is in all four outputs (AC-5 only needs it on `code.map`; one shape is simpler).
- `slice.bodies` is one string (the library's `body`, joined by `\n`); key name from the spec.
- `depth` is bounded 0..2 in the schema; the Dispatcher refuses depth 3 (`Input`), the action does not range-check. `code_*` ids stay for semantic failures (unknown symbol, bad path, both/neither target kind, not a repo).
- Fixture ids: crate `fx` from `Cargo.toml`; `src/a.rs` gives module `a`.
- Checked by running the library on the fixture: slicing `src/b.rs` gives `tests` empty (the test symbol is itself a target), so that test does not assert `tests`.

## Old tests touched

None.
