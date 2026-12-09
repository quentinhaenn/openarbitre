# ST-114: plan

Wiring only: logic stays in `arbitre-codegraph`. File `crates/cli/src/wiring/code.rs` (+ `code_tests.rs`), `crates/cli/src/modules.rs` (one line). Reuse: `prop`, `string`, `object` of `wiring/foundation`; `descriptor` and the `Module` impl pattern of `wiring/diff.rs`; `ActionError::refusal`.

## T-1 Module and schemas
RED TESTS (`code_tests.rs`): `four_actions_all_read_only`: action ids `["code.impact","code.map","code.slice","code.symbol"]` sorted, each `mutating == false`, none `pilot_only`. `slice_schema_has_depth_and_cap`: `code.slice` input props include `depth` and `max_bytes`, neither required. `module_is_registered`: `modules()` contains a module named `code`.

## T-2 map and symbol
RED TESTS (fixture repo `git init` with two files): `map_refuses_parent_path`: `path_prefix: "../x"` is refused `code_path_invalid`. `map_refuses_absolute_path`: `/etc` refused `code_path_invalid`. `symbol_finds_by_name`: `query: "reconcile"` gives `matches[0].id == "rust:fx::a::reconcile"`, `line == 2`. `repeat_call_hits_cache`: second `code.map` has `stats.parsed == 0`.

## T-3 slice and impact
RED TESTS: `slice_needs_one_target_kind`: both `symbols` and `files` refused `code_input_invalid`; neither refused likewise. `slice_unknown_symbol`: refused `code_symbol_unknown`. `slice_depth_3_refused`: `depth: 3` refused `code_input_invalid`. `impact_lists_unknown`: `changed_symbols: ["rust:fx::zz"]` gives `unknown == ["rust:fx::zz"]`, `symbols == []`. `outside_a_repo_is_unreadable`: cwd is a plain dir: refused `code_repo_unreadable`.
Wrong case: skip the `..` check; `map_refuses_parent_path` fails.

Coder A5 (Haiku). `crates/cli` enables codegraph's `cache` feature. The coder receives: `02_specs.md`, this plan, stubs of `code.rs`, `code_tests.rs`; ST-113 library already green.
