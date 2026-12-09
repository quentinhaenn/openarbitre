# ST-112: blob_sha cache

Light cycle, zone Std, epic E2-A, size M. Depends on ST-110 (FileIndex serialization, `EXTRACTOR_VERSION`). Not on ST-111 (TypeScript, ordered last). Coder A3 (Haiku), `05_devil.md`.

## Need

Design B brick 1: parse each Git blob once per machine, whatever the worktree. Derived data, never in the CRDT journal, always rebuildable.

## Verdict table

| Finding | Verdict | Evidence |
|---|---|---|
| derived table `index_code_*` outside the journal | by design, location open | the journal store is `crates/sqlite`; a derived cache must not be a journal record. Choice made here: a separate file `code-index.sqlite` next to the store, not a table in the journal DB (a rebuild is `rm`). Revocable. |
| blob sha from `git hash-object` | in-process (pilot, replaces the SHA-256 key of the devil's advocate, keeps its race fix) | a git call per index adds a process, a race between hashing and reading, and a git dependency in a pure-library path. The bytes are read ONCE, then keyed on `sha1("blob <len>\0" + bytes)`: the same value as `git hash-object`, no git call, no race. Two worktrees share hits because they share bytes. Dependency: Cargo.lock has `sha2` but NO `sha1` crate, so `sha1` (RustCrypto) is a NEW dependency: foundation amendment, one line in `ST-01-dependencies.md` |
| 10 worktrees share 99% of blobs | plausible, to measure | T-4 measures it on this repo |
| rusqlite use | amendment | `crates/sqlite/Cargo.toml` is the only user, "local, not shared" (`ST-01-dependencies.md`); a second user makes it shared: foundation amendment, one line |

## Acceptance criteria

- AC-1: `Cache::open(path, extractor_version)`; key `(blob_sha, lang, extractor_version)`, `blob_sha` = `sha1("blob <len>\0" + bytes)` (git blob id); body is the serialized `FileIndex`. Behind the cargo feature `cache` of `arbitre-codegraph` (ST-110 AC-1), off by default.
- AC-2: `index_tree(root, files) -> (Vec<(path, FileIndex)>, Stats{parsed, hits})`; each file's bytes are read once, hashed in-process (`sha1`, git blob format) and parsed from those same bytes (worktree content, no git call, no second read).
- AC-3: a bumped extractor version, a deleted db file or an undecodable row re-parses silently; the cache never makes a query fail. The connection sets `busy_timeout`; a `SQLITE_BUSY` on write is swallowed (the index is returned, the write is skipped).
- AC-4: two worktrees of one repo share hits.
- AC-5: cold and warm times of the repo recorded in the PR body (no threshold).

## Tasks
T-1 store; T-2 index_tree; T-3 rebuild and corruption; T-4 measure.
