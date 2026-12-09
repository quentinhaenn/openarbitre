# ST-126: plan

### T-1 Neighbours, `read hops` (Full)
- Rules: RG-126-1, AC-1, INV-126-1/2. Files: new `crates/memory/src/graph_read.rs` (+ `lib.rs`), `ops.rs` (`read_with`, `View.neighbours`), `arbitre_memory.rs` (`read_action` `:825`, `view_value` `:764`, descriptor property `hops`). Reuse: `Pile::edges_from`, `edges` both directions, `knowledge()`.
- RED (`memory/tests/reads.rs`, chain in P: `a -refines-> b -applies-> c`, `c` global; also `q1` in Q with `q1 -applies-> c`):
  - `hops_zero_is_the_old_view`: `read(a)` equals today's `View` with `neighbours == []`.
  - `one_hop_lists_direct_neighbours`: `read(a, hops=1)` -> neighbours `[b]` (`hops:1, via:"refines", direction:"out"`).
  - `two_hops_cross_into_global`: `hops=2` -> `[b (1), c (2)]`, `c.scope == global:employer`.
  - `inbound_edges_are_followed`: `read(b, hops=1)` -> `a` (`direction:"in"`) and `c` (`"out"`).
  - `another_projects_note_is_never_reached`: `read(c-from-P, hops=3)` includes `a, b` but not `q1`; reading from Q's side includes `q1` but not `a`.
  - `hops_above_three_is_refused`: `hops=4` -> `memory_invalid`.
  - `the_cap_is_fifty`: a note with 60 neighbours -> `neighbours.len() == 50`, ordered by id.
  - `a_cycle_terminates`: `a -> b -> a`, `hops=3` -> `[b]` once.

### T-2 Search with inheritance (Full for ops, Std for wiring)
- Rules: AC-2. Files: `crates/memory/src/ops.rs` (`search_with` accepts a scope list), `arbitre_memory.rs` (`search_action` `:706`, `summary_row` `:603` adds `scope`, descriptor `inherit`). Reuse: `Search`, paging in `page.rs`.
- RED:
  - `search_inherits_the_global_notes_by_default`: P has "db trap", `global:employer` has "db convention"; `words:"db"` -> 2 rows, scopes `[P, global:employer]` sorted as the single list.
  - `inherit_false_keeps_one_scope`: -> 1 row.
  - `a_global_search_has_no_double`: project `global:employer` -> 1 row.
  - `the_other_environment_is_not_inherited`: R personal search sees no `global:employer` row.
  - `a_session_refused_on_global_gets_its_project_only`: a principal whose `reach` refuses the global read -> project rows, no error.
  - `paging_over_the_merged_list`: page size 1 over 3 rows -> three pages, no row repeated or lost.

### T-3 `context_for` (Full pure, Std wiring)
- Rules: RG-126-2, AC-3, AC-4, INV-126-1/2. Files: new `crates/memory/src/context.rs`, `arbitre_memory.rs` (action `arbitre.memory.context_for`, descriptor, `execute`). Reuse: T-1 `neighbours`, ST-123 `concerns` keys and `path_matches`, `freshness()`, ST-124 `CROSS_EDGES`.
- RED (notes in P: `n1` concerns `symbol:r1:rust:c::Bar`, `n2` concerns `r1:src/lib.rs`, `n3` concerns `r1:docs/x.md`, `n4` linked `n1 -refines-> n4`; global `g1` linked `n2 -applies-> g1`; Q's `q1` concerns `r1:src/lib.rs` is not P's):
  - `symbols_then_files_then_neighbours_then_inherited`: `{symbols:["rust:c::Bar"], files:["r1:src/lib.rs"], hops:1}` -> ids in order `[n1 (symbol), n2 (file), n4 (neighbour), g1 (inherited)]`, `why` values equal.
  - `a_directory_prefix_matches_its_files`: `files:["r1:src"]` -> `n2` with `why:"file"`, not `n3`.
  - `hops_zero_drops_neighbours_not_inherited`: `hops:0` -> `[n1, n2, g1]`.
  - `withdrawn_notes_are_excluded`: withdraw `n2` -> `[n1, n4]`.
  - `max_notes_cuts_by_rank`: `max_notes:2` -> `[n1, n2]`; `max_notes:51` -> `memory_invalid`.
  - `nothing_of_another_project_leaks`: `q1` never appears even though it concerns the same file.
  - `freshness_is_reported`: `n2` attested then its file changed -> row `freshness:"to_recheck"`, `reason:"different"`.
  - `same_input_same_output_no_write`: two calls equal; store record count unchanged.
  - `context_for_conforms_over_http_inputs`: omitted `files`, `symbols`, `hops` are filled (INV-10): input `{project:"P"}` -> `Ok` with the `hops` default 1.

Epic 3C coder receives (batch ST-124, ST-125, ST-126): the red-test commit; skeletons with docstrings for `graph_read::neighbours`, `context::select`, `propose_promotion`, `CROSS_EDGES`, `sides`; the three `04_plan.md`; order ST-124 -> ST-125 -> ST-126. It does not touch codegraph or the UI.
