## ci: allow the `arbitre-memory` crate edge (needs the `ci-change` label)

Branch `st-41/ci`, one commit on `main`. Opened for ST-41 (shared memory), which adds the crate `crates/memory` (`arbitre-memory`).

### What changes
- `scripts/lib/graph.py`: `ALLOWED` gets `arbitre-memory -> {arbitre-core}` and the `arbitre` binary may reach `arbitre-memory`. Without the row, rule (a) of the dependency graph fails on any workspace crate missing from the table ("workspace crate missing from the allowed table").
- `scripts/lib/test_ci.py`: `test_memory_edges` (memory reaches core only; sqlite, sources or plan through it is refused).

The rest was already there: `MODULE_FORBIDDEN` already lists `arbitre-memory` (module crates must not depend on it), and `62-sta1-wasm.sh` already builds it for `wasm32-unknown-unknown` once the crate exists.

### Why a separate PR
Anything under `scripts/ci.d/` or the CI helpers needs your `ci-change` label. The story branch `st-41/story` is based on this branch: `scripts/ci.sh` cannot pass on the story without the row, so merge this PR first (or let the story PR carry it until then).

### Wrong case tried
Row removed from `ALLOWED`: `test_memory_edges` fails. Row kept: 56 tests pass.

### Open points
None.
