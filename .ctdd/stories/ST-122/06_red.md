# ST-122: skeleton and red tests

## Skeleton
- `crates/cli/src/wiring/kg.rs` (new, registered in `wiring/arbitre.rs`: `mod kg`, `kg::descriptors()`, dispatch arm on `kg::NAMES`): the 13 descriptors under `arbitre.kg.*` (real, with schemas), `NAMES`, `execute` (`todo!()`), `StoreFacts` (`Facts`), `CodeAnchors` (`Anchors`), `question_id`, `raise_questions`: all bodies `todo!()`. The `#[allow(dead_code)]` on the three adapters and the two functions go when the coder uses them.
- `crates/cli/tests/pilot_only/ST-122.txt`: `arbitre.kg.question.answer` (the per-story pilot-only list).
- `.ctdd/stories/ST-122/zones.toml`: `kg.rs` added to Std; `state.json`: phase 6 done.
- Nothing under `crates/memory`, `crates/core`, `crates/sqlite` (the plan's `crates/memory/src/kg/ops.rs` is not needed: the wiring holds the glue).

## Decisions the plan did not settle (the tests pin them)
- Action names: `context-for` (kebab: a catalogue name segment cannot hold `_`), the rest as in AC-1.
- Scope of a write: input `project` (registry name) or `environment` (environment level); none named: a bound agent defaults to its project, anyone else is refused `kg_scope_required` (`reach::may_write`); an agent naming another project: `kg_scope_forbidden`.
- Bound project of an agent: the project of the v1 registry (`arbitre.memory.project.*`) whose `repos` hold the proven session's repository (`memory::session`, `memory::same_dir`).
- A node outside the caller's reach is refused `kg_not_found` on `read` (existence is not revealed).
- `link` / `unlink` take `s`, `rel`, `o`; the scope of the triple comes from its stored ends. `node.add` writes its triples from `links`: `<relation>:<object id>`, this node as subject.
- A `<repo>` in `sym:` / `file:` ids is the repository entry exactly as the registry declares it (a directory here).
- `question_id` = `q-` + first 16 hex digits of SHA-256 of the sorted triple ids joined by `\n`.
- No store hook exists for merges: `execute` calls `raise_questions` first on every action; it is idempotent (a Question with that id, answered or not, is never written twice).
- "Closed": a Question is answered by an active `answers`; the violation itself ends when a triple is unlinked or a node withdrawn.

## Red tests (`crates/cli/src/wiring/kg_tests.rs`, 15)
Run: `cargo test -p arbitre --all-features --bin arbitre kg::` (14 red, 1 green).
| Test | Red because |
|---|---|
| `the_catalogue_names_the_thirteen_actions_and_only_one_is_pilot_only` | green at once: the descriptors are real |
| `the_write_actions_run_with_optional_keys_omitted` | `execute` is `todo!()` |
| `the_read_actions_run_with_optional_keys_omitted` | same |
| `a_finding_without_concerns_is_refused_and_nothing_is_written` | same |
| `a_cycle_is_refused_with_the_constraint_id` | same |
| `read_with_hops_lists_the_neighbours_by_distance` | same |
| `an_agent_bound_to_p_never_sees_a_node_of_q` | same |
| `an_agent_writes_only_into_its_project` | same |
| `the_cli_and_the_pilot_write_only_into_a_named_scope` | same |
| `only_the_pilot_answers_a_question` | same (the `pilot_only` refusal itself is the Dispatcher's) |
| `context_for_the_worked_example_reports_reasons_and_real_freshness` | same |
| `the_question_id_is_the_hash_of_the_sorted_triple_ids` | `question_id` is `todo!()` |
| `a_merged_cycle_becomes_one_question_with_the_same_id_on_both_stores` | same, via `execute` |
| `merging_again_adds_no_second_question` | same |
| `answering_and_unlinking_one_triple_closes_the_question` | same |

Checks at the red commit: `cargo fmt --check`, `cargo clippy -p arbitre --all-targets --all-features -- -D warnings` clean, `cargo check -p arbitre --all-targets` clean. Wrong cases are named in comments at the end of each test.
