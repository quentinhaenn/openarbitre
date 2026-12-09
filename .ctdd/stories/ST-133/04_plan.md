# ST-133: plan

Light cycle. Owner writes the skeleton and red tests; one fresh coder makes them green.

## T-1 Compile
- Rules: RG-133-1, RG-133-2, RG-133-3
- Files: `crates/ctdd/src/compile.rs`, `crates/ctdd/tests/compile.rs`
- Reuse: `Contract` (ST-130), `Task.files`/`symbols`. Signature `compile(&Contract, story: &str, zone_of: impl Fn(&str)->Zone) -> CompiledContract`, `Zone { Full, Std, Gen }` local (ponytail: a third copy of this enum means it moves to core).
- Red tests:
  - `scope_files_are_the_sorted_union_of_task_files`: tasks with `[b.rs,a.rs]` and `[a.rs,c.rs]` give `["a.rs","b.rs","c.rs"]`.
  - `scope_symbols_are_deduplicated`: `[foo]`+`[foo,bar]` gives `["bar","foo"]`.
  - `rules_lists_rg_then_inv_in_line_order`: `["RG-9-1","INV-9-1"]` for lines 3 and 4.
  - `the_floor_comes_from_the_closure`: `zone_of` returns Full for `a.rs`, Gen otherwise gives `{"a.rs":Full,"b.rs":Gen}`.
  - `to_json_is_canonical`: literal `{"rules":["RG-9-1"],"scope_files":["a.rs"],"scope_symbols":[],"story":"ST-9","zone_floor":{"a.rs":"Full"}}`.
  - `any_task_file_change_changes_the_bytes`: two contracts differing by one file give different JSON.
  - `a_story_without_tasks_compiles_to_empty_scope`.

## T-2 Action
- Rules: RG-133-4
- Files: `crates/cli/src/wiring/ctdd.rs` (new module implementing the module trait the other `wiring/*` use), `crates/cli/src/wiring/ctdd_tests.rs`, module registration where `agents` is registered, `docs/contract/ST-133.md`
- Reuse: how `agents_progress.rs` reads a story dir (`plain_dir`, `regular`, `stories_of`); never re-implement the symlink checks.
- Red tests:
  - `ctdd_compile_returns_the_canonical_json_and_no_gap_for_a_traced_story` (temp repo with a small traced story): output field `contract` equals the literal from T-1 and `gaps` equals `[]`.
  - `ctdd_compile_lists_the_gaps_of_an_untraced_story`: `gaps` equals `[{"rule":"rule_not_planned","line":3,"id":"RG-9-2"}]`.
  - `ctdd_compile_refuses_an_unknown_story`: refusal id `story_unknown`.
  - `ctdd_compile_is_read_only`: the action descriptor is not `mutating` and not `pilot_only`.
  - `ctdd_compile_does_not_follow_a_symlinked_story_dir`: refusal `story_unknown`.

Closing line for epic E4.1: see ST-131.
