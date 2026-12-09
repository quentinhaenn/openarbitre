# ST-122: plan

Files: `crates/cli/src/wiring/arbitre_memory.rs` (rewritten), `arbitre_memory_vocab.rs` (deleted), `crates/memory/src/` (v1 knowledge modules deleted). Zone Full for `crates/memory`, Std for the wiring.

### T-1 Actions (AC-1, AC-2)
- RED (`crates/cli/src/wiring/arbitre_memory_tests.rs`, through the Dispatcher): each action conforms to its schema with an input omitting optional keys; `node.add` of a Finding without `concerns` refused with ST-120's id; `read {hops: 1}` lists a neighbour; an agent of P does not see Q's node in `search`; `question.answer` by `LocalCli` refused `pilot_only`; `context_for` with the worked example returns the three picks with `reason` and `freshness`.

### T-2 Questions from catch-up (AC-3)
- RED: two writes that each pass but together make `a -> b -> a` (written with the check bypassed by writing raw facts, as a merge would): after catch-up, exactly one open Question that `raises` `a` and `b`; a second catch-up adds none; answering it with a Decision that withdraws one triple closes it.

### T-3 Removal (AC-4, AC-5)
- Delete the modules and actions of AC-4; `crates/memory/tests/{incremental,ops,reads,reconcile}.rs` and `crates/cli/tests/memory*.rs` except what covers registry and membership (`memory_launch.rs`, `memory_seed.rs` checked one by one).
- Check: `cargo check --workspace --all-targets`; the plan, forecast and pilot tests that use membership pass unchanged.

Coder: Sonnet. Receives the red commit, this plan, both documents.
