# ST-62 - A memory write that does not scale with the store (issue #150)

Need: one memory assertion costs 135 ms on 1,000 pieces (ST-41: 25 ms) and grows with the store.
Goal: under 50 ms on 1,000 pieces, roughly flat from 1,000 to 5,000, behaviour unchanged.

Acceptance (draft, blocked on A-1):
- every ST-41 and ST-42 test stays green unchanged;
- a property test over random write sequences: incremental reconcile equals full reconcile;
- `memory reconcile` stays the full pass;
- `crates/cli/tests/memory_cost.rs` extended to 5,000; numbers in `docs/decisions/ST-42-memory-vocabulary.md`.

Status: stopped at phase 1. See `arbitrations.md` A-1.
