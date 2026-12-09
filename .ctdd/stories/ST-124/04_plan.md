# ST-124: plan

### T-1 Cross-scope edges (Full)
- Rules: AC-1. Files: `crates/memory/src/ops.rs` (`build_assert` `:237-261`), `crates/memory/src/vocab.rs` (five relations next to `rel("contradicts", ..)` `:54`), `validate.rs` (`CROSS_EDGES` const). Reuse: `Scope::global`, `knowledge()` lookup already in the loop.
- RED (`memory/tests/ops.rs`; projects `P` and `Q` employer, `R` personal; notes `p1` in P, `g1` in `global:employer`, `q1` in Q, `x1` in `global:personal`):
  - `a_project_note_can_apply_a_global_note`: assert in P with link `("applies", g1)` -> `Ok`; `read` shows the edge `applies` P-note -> `g1`.
  - `all_six_names_are_accepted`: loop over `applies, refines, overrides_locally, contradicts, motivated_by, promoted_to` -> all `Ok`.
  - `other_names_cross_nothing`: link `("depends_on", g1)` from P -> `memory_edge_cross_name`; the same name P -> P note `Ok` (unchanged).
  - `global_cannot_point_at_a_project`: assert in `global:employer` with link `("refines", p1)` -> `memory_scope_mismatch`.
  - `the_wall_between_environments_holds`: from P link to `x1` (global personal) -> `memory_scope_mismatch`; from R to `g1` -> `memory_scope_mismatch`.
  - `a_project_cannot_reach_a_sibling_project`: from P link to `q1` -> `memory_scope_mismatch` (also the global path of Q is not reachable through it).
  - `vocab_v1_types_the_five_names`: `Tbox::base()` has relations named exactly those five, none single-valued.

### T-2 Contradictions on project union global (Full)
- Rules: AC-2, AC-4. Files: `crates/memory/src/reconcile.rs` (`pairs` `:256-281`, `live_edges` `:227`), `ops.rs` (`commit` choice), `part.rs` (route to full when the touched scope is global or an edge crosses scopes). Reuse: `contradictions`, `Node.key` comparison, `commit_full` (`reconcile.rs:595`).
- RED (`memory/tests/reconcile.rs`):
  - `a_project_and_its_global_contradict_on_one_key`: relation `owner` declared single-valued (vocabulary entry added by the test); the keyed individual `r1:src/db` in P has `owner -> team-a`, the individual `r1:src/db` in `global:employer` has `owner -> team-b` (two ids, one key text) -> exactly one open contradiction question, motif `single_valued`.
  - `explicit_contradicts_across_scopes_is_found`: edge `contradicts p1 -> g1` -> one pair `{motif: Explicit, a: min(p1,g1), b: max(..)}`.
  - `two_projects_of_one_environment_do_not_contradict_each_other`: same data as the first test but `p1` in P and `q1` in Q, nothing global -> zero questions.
  - `the_same_pair_is_reported_once`: P and Q both contradict `g1` -> two questions (one per project), none duplicated by re-running reconcile (idempotent: second run writes no event).
  - `personal_and_employer_never_meet`: global:personal note on `r1:src/db`, P employer note -> zero questions.
  - `writing_on_global_reconciles_in_full`: a write on `global:employer` that creates a contradiction with a note of P -> the question exists right after the write (not "reconcile: pending").

### T-3 Sides of a question (Std)
- Rules: AC-3. Files: `crates/memory/src/answer.rs` (`by_scope`, `side_ids`, a new `sides(snap, pair)`), `crates/cli/src/wiring/arbitre_memory_vocab.rs` (`question.show` output `:~190-430`, descriptor property `sides`). Reuse: `Snap::shown`.
- RED (`arbitre_memory_vocab.rs` tests and `memory/tests/reads.rs`):
  - `sides_follow_pair_order_for_an_explicit_pair`: knowledge `k1`("use A") and `k2`("use B") contradicted -> `sides[0].id == "k1"`, `sides[1].id == "k2"`, statements `["use A"]` and `["use B"]`.
  - `sides_of_a_cross_scope_pair_name_both_scopes`: P note and global note -> `sides[0].scope == {project:"P", environment:"employer"}` or global by id order, and the two scopes differ; both statements present.
  - `sides_of_an_edge_motif_are_the_edge_ends`: single-valued pair on edges `e1`,`e2` -> side kind `edge`, statements are the statements of `from` and `to` of that edge.
  - `keep_first_drops_the_second_side`: answer `keep_first` -> `sides[1].id` withdrawn (explicit) or edge retired; `sides[0]` untouched.
  - `question_show_conforms_to_its_schema`: the output validates against the descriptor (INV-10 `conforms`).

Epic 3C coder receives (ST-124, ST-125, ST-126 as one batch): red-test commit with skeletons (`CROSS_EDGES`, `sides`, `propose_promotion`, `neighbours`, `context_for` stubs with docstrings), the three plans, order ST-124 -> ST-125 -> ST-126; same guards as epic 3A.
