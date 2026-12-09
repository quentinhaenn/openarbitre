# ST-122: plan

Files: `crates/cli/src/wiring/kg.rs` (new module `arbitre.memory` v2 actions; v1 wiring untouched until ST-123), `crates/memory/src/kg/ops.rs`. Zone Full for `crates/memory`, Std for the wiring.

### T-1 Actions (AC-1, AC-2, AC-4)
- RED (`crates/cli/src/wiring/kg_tests.rs`, through the Dispatcher): each action conforms with optional keys omitted; `node.add` of a Finding without `concerns` refused with ST-120's id; a cycle refused with ST-121's constraint id; `read {hops: 1}` lists a neighbour; an agent of P does not see Q's node in `search` nor in `read`; `question.answer` by `LocalCli` refused `pilot_only`; `context_for` on the worked example returns three picks with `reason`, and `to_recheck` after the symbol's body changes in a test repository.

### T-2 Questions from merges (AC-3)
- RED: two stores each write one half of a cycle; merging both ways yields, on each store, exactly one open Question with the same id that `raises` both nodes; merging again adds none; answering it with a Decision and unlinking one triple closes it.

Coder: Sonnet. Receives the red commit, this plan, both documents.
