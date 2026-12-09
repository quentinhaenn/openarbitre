# ST-121 coder brief, part 1 (T-1 index and upkeep, T-2 constraints)

Make green, without editing any test: `cargo test -p arbitre-sqlite --all-features --test edge` (14 red) and `cargo test -p arbitre-memory --all-features --test kg_decl` (`ref_classes_agree`). If a test looks wrong, stop and report it.

Allowed files: `crates/core/src/edge_index.rs` (bodies of `scope_key`, `ref_class`; do not change the declarations), `crates/core/src/sim_store.rs` (the `EdgeIndex` impl, upkeep and constraint checks on `apply_local` / `apply`), `crates/sqlite/src/edge.rs`, `crates/sqlite/src/lib.rs` (wire `edge::ensure` on open beside `facet::ensure`, `edge::upkeep` beside `facet::upkeep` in `apply_local` and `apply`, the `EdgeIndex` impl, `edge_rows`, `rebuild_edges`), `.ctdd/stories/ST-121/state.json`. Nothing else.

Read: `.ctdd/stories/ST-121/{01_story,04_plan}.md`, `.ctdd/cadre/kg-model/kg-traversal.md` sections 2 and 7, `crates/core/src/edge_index.rs` (the contract, with its doc comments), `crates/sqlite/src/facet.rs` (the pattern to copy: versioned table name, `ensure`, `upkeep`, `reindex_all`, `state` via `load_record` + `rebuild`).

Rules (from the contract and the spec):
- Two rows per present triple, one per direction; `scope` of the other end is its stored `scope` text, or for a referenced end the environment of the triple's stored end (`scope_key(env, None)`); `class` of the other end is its node's `class`, or `ref_class`. A triple whose stored end has no node record yet gets its rows when the node arrives.
- Bucket order: triple's first-write HLC `(l, c)` descending, then `other` ascending. `next(after)` resumes strictly after `after`.
- Every relation except `supersedes` is keyed under heads: `adj.node` is the head of the end we stand on; `supersedes` rows use the real ends. `node_info.head` follows `supersedes` (newer supersedes older) to the chain's end.
- A node whose latest trace (highest HLC) is `withdrawn: true` has no rows in either direction; restoring brings them back.
- SQLite schema per `kg-traversal.md` 2.1 (`key`, `node`, `adj`, integers, `WITHOUT ROWID`, recency in the key); versioned names like `index_facet_v1` so a layout change rebuilds.
- Constraints (`CONSTRAINTS`) checked inside the write's transaction against the resulting state: `apply_local` returns `ApplyError::Violated` and writes nothing (the transaction rolls back); `apply` (merge) keeps the writes; `violations()` lists every current violation, triple record ids sorted. `OneActiveIn` counts present triples whose subject is not withdrawn.
- `SimStore` must behave identically (the same tests run on both); its implementation may scan its projection instead of keeping tables.

Checks: `cargo fmt`, `cargo clippy -p arbitre-core -p arbitre-sqlite --all-targets --all-features -- -D warnings`, `cargo test -p arbitre-core -p arbitre-sqlite -p arbitre-memory --all-features`, `make graph`. One commit "ST-121: index and constraints (part 1)", no Co-Authored-By trailer, no push. Never restore a file with an old mtime. Report: files changed, test results, any test you found wrong, anything in the contract you could not honour.
