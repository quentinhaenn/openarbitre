# ST-112: blob_sha cache

Light cycle, zone Std, epic E2-A, size M. Depends on ST-110 (FileIndex serialization), ST-111 (second language).

## Need

Design B brick 1: parse each Git blob once per machine, whatever the worktree. Derived data, never in the CRDT journal, always rebuildable.

## Verdict table

| Finding | Verdict | Evidence |
|---|---|---|
| derived table `index_code_*` outside the journal | by design, location open | the journal store is `crates/sqlite`; a derived cache must not be a journal record. Choice made here: a separate file `code-index.sqlite` next to the store, not a table in the journal DB (a rebuild is `rm`). Revocable. |
| blob sha from `git ls-tree` / `hash-object` | confirmed feasible | `crates/diff/src/checkout.rs` already shells out to git; no sha1 crate in the workspace (`sha2` only), so git computes blob ids |
| 10 worktrees share 99% of blobs | plausible, to measure | T-4 measures it on this repo |
| rusqlite use | amendment | `crates/sqlite/Cargo.toml` is the only user, "local, not shared" (`ST-01-dependencies.md`); a second user makes it shared: foundation amendment, one line |

## Acceptance criteria

- AC-1: `Cache::open(path, extractor_version)`; key `(blob_sha, lang, extractor_version)`; body is the serialized `FileIndex`.
- AC-2: `index_tree(root, files) -> (Vec<(path, FileIndex)>, Stats{parsed, hits})`; blob shas via one `git hash-object --stdin-paths` (worktree content, not the index) call.
- AC-3: a bumped extractor version, a deleted db file or an undecodable row re-parses silently; the cache never makes a query fail.
- AC-4: two worktrees of one repo share hits.
- AC-5: cold and warm times of the repo recorded in the PR body (no threshold).

## Tasks
T-1 store; T-2 index_tree; T-3 rebuild and corruption; T-4 measure.
