# ST-121 coder brief, part 2 (T-3 search, T-4 automata and context_for, T-5 full text)

Make green without editing any test: `cargo test -p arbitre-memory --all-features --test kg_search` (10 red) and `cargo test -p arbitre-sqlite --all-features --test kg_text` (1 red). If a test looks wrong, stop and report it.

Allowed files: `crates/memory/src/kg/{automata,search,context}.rs`, `crates/core/src/sim_store.rs` and `crates/sqlite/src/{lib,edge}.rs` (only `refs_with_prefix`), `crates/sqlite/src/index.rs` and the `upkeep` call sites it needs in `lib.rs` (T-5), `.ctdd/stories/ST-121/state.json` (T-3, T-4, T-5). Nothing else; `crates/memory` stays `#![no_std]`.

Read: `.ctdd/cadre/kg-model/kg-traversal.md` sections 3 to 6 (definitions, the table 3.4, algorithm 2 with its correctness note, algorithm 3), `crates/core/src/edge_index.rs` (the port: buckets, rows in stamp order, `node_info` with `head`, `refs_with_prefix`), the doc comments of the three skeleton files.

Rules:
- `search` is algorithm 2: a min-heap keyed by `(cost, newer first, id)`; a bucket enters as a cursor and yields one row per pop (lazy: never read a whole bucket); `(node, state)` settled once; a node reported once at its cheapest accepting state with `λ`; stored nodes resolved to `node_info(..).head` before settling; only buckets with `scope` in `readable` are opened. Seeds are not reported unless their state accepts.
- Bucket of a step from node `u`: `rel`, `dir`, each class of `classes` (`Class::name`), each scope key of `readable`.
- `context()` per table 3.4, with initial states `SEED_SYMBOL` (concerns in at cost 0, reason `symbol`) and `SEED_FILE` (cost 1, reason `file`): a node reached first from a symbol seed is reported `symbol`, from a file seed `file`; give them separate accepting states with the same outgoing steps as Hit. Symmetric relations (`contradicts`, `complements`) are followed in both directions.
- `context_for`: seeds `SEED_SYMBOL` for `symbols`, `SEED_FILE` for `files` and for every `refs_with_prefix(dir + "/")` plus the exact `dir`, `SEED_PROJECT` for `project`; then `search`; then freshness per pick from its `concerns` triples (read the triple records with `fact::decode_triple` for `revision`).
- `refs_with_prefix`: referenced ids present in the index starting with `prefix`, sorted.
- T-5: index `kg-node` records in the existing FTS table: id = node id, partition = the stored `scope` text, text = `statement`, withdrawn = latest trace of the node; a trace write re-indexes its node.

Checks: `cargo fmt`, `cargo clippy -p arbitre-memory -p arbitre-sqlite -p arbitre-core --all-targets --all-features -- -D warnings`, `cargo test -p arbitre-core -p arbitre-sqlite -p arbitre-memory --all-features`, `make graph`. One commit "ST-121: search, automata, context_for, full text (part 2)", no trailer, no push. Never restore a file with an old mtime. Report: files changed, results, any wrong-looking test, any rule you could not honour.
