# ST-112: plan

## T-1 Store
Brief: AC-1. Files: `crates/codegraph/src/cache.rs`, `Cargo.toml` (`rusqlite` bundled, same version as `crates/sqlite`, optional, behind feature `cache`; tests run with `--features cache`), `docs/decisions/ST-01-dependencies.md` (amendment line). Reuse: serialization of `FileIndex` (serde-free: a small line format, or `serde_json` workspace dep if ST-110 already pulled it; choose the latter: already shared).
RED TESTS (`tests/cache.rs`, temp dir per test): `put_then_get_roundtrips`: a `FileIndex` with one Fn node comes back equal. `key_includes_lang`: same sha stored for `rust` is a miss for `ts`. `key_includes_extractor_version`: open with 1, put, reopen with 2: miss.

## T-2 index_tree
Brief: AC-2, AC-4. File: `src/tree.rs`. Reuse: `extract(path,text)` of ST-111; `sha1` (new dependency, absent from Cargo.lock) for the key `sha1("blob <len>\0" + bytes)` (no git call: read bytes once, hash, parse the same bytes).
RED TESTS (`tests/tree.rs`, `git init` in a temp dir): `blob_sha_equals_git_hash_object`: for a fixture file the key equals the literal output of `git hash-object <file>`, a 40-hex literal written in the test (computed once at red time by the owner; the test never calls git). `first_index_parses_every_file`: 3 files give `Stats{parsed:3,hits:0}`. `second_index_hits_everything`: same call again gives `{parsed:0,hits:3}`. `one_changed_file_reparses_only_it`: edit one file gives `{parsed:1,hits:2}`. `identical_content_in_two_paths_is_one_parse`: two files with the same text give `{parsed:1,hits:1}`. `linked_worktree_shares_hits`: `git worktree add` copy of the repo gives `{parsed:0,hits:3}`. `untracked_file_is_indexed`: after indexing committed `a.rs`, an uncommitted `n.rs` containing `fn n() {}` is added; indexing `["a.rs","n.rs"]` gives `Stats{parsed:1,hits:1}` and the result holds path `n.rs` with exactly one node `(Fn,"n",Priv)`. `key_is_the_content_hash`: the same bytes under two different paths in a directory that is not a git repository give `{parsed:1,hits:1}` (no git needed).

## T-3 Rebuild and corruption
Brief: AC-3. Same files. RED TESTS: `deleted_db_is_rebuilt`: remove the file, index again, the returned `FileIndex`es equal the first run's. `garbage_row_is_reparsed`: overwrite a body with `b"xx"`, index gives `{parsed:1,hits:2}` and no error. `unwritable_db_still_answers`: db path inside a read-only dir: the call returns the indexes, `Stats.parsed` equals file count. `busy_write_is_swallowed`: a second connection holds `BEGIN EXCLUSIVE` on the db; `index_tree` on 3 files returns them with `Stats{parsed:3,hits:0}` and no error, within 5 s (`busy_timeout` set low in the test).

## T-4 Measure
Brief: AC-5. No test: run on this repo cold and warm, write both numbers in the PR body. Wrong case for the epic: make the key `(blob_sha)` only; `key_includes_lang` fails.

The coder receives: this plan, the stubs, `cache.rs` and `tree.rs` test files; T-4 stays with the owner.
