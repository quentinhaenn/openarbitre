# ST-112: devil's advocate (2026-12-09, all decided)

- **Cache key without git.** `git hash-object --stdin-paths` meant a process, a hash/read race (file edited between hashing and parsing) and a git dependency. Decision: read the bytes once, key on their SHA-256 (`sha2`), parse the same bytes. No git call.
- **Concurrent writers.** Several sessions share one `code-index.sqlite`. Decision: set `busy_timeout`; a `SQLITE_BUSY` on write is swallowed (the cache never fails a query). Red test `busy_write_is_swallowed`.
- **Hook weight.** `rusqlite` is behind the feature `cache` (ST-110 AC-1) so `arbitre-diff` does not pull it.
- **Literals added:** `untracked_file_is_indexed` now has exact stats and node; `key_is_the_content_hash` proves no git is needed.
- **Dependency on ST-111 dropped** (TypeScript pending, ordered last).
- Coder A3 Haiku (closed brief, mechanical); T-4 measure stays with the owner.
