# ST-149: architecture

| From | To |
|---|---|
| `diff/src/summary.rs` decisions (chantier 2) | each decision gets `digest`; `to_value` writes `review`, `reason`, `reviewed_head` when resolved |
| `diff/src/verdict.rs` (dead) | used as is: `Review::to_body`, `from_body`, `key`, `prefix`, `resolve`, `valid_reason` |
| `cli/src/wiring/diff.rs:337-401` four actions | `diff.review` added (`pilot_only`, mutating); `summary` reads the reviews of the PR and resolves |
| `cli/src/serve/gate.rs:292-314` `read_summary` | reads `decisions[].review`, adds the rejected ones to `rules` |
| `cli/src/wiring/prs.rs:513-518` | unchanged: it reads `decision_state` and `decision_rules` only |

Crates: diff, cli. The `diff` module of the wiring owns the `review` category; `arbitre-diff` stays I/O free for the model.
