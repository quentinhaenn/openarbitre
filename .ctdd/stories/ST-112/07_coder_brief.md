# ST-112: coder brief (Haiku, A3)

Make the red tests green. You read only this brief, `crates/codegraph/src/{cache,tree,lib,model}.rs` and the two test files.

## Rules
- NEVER edit a test file (`crates/codegraph/tests/*`). A test you think is wrong: stop and report the test and the reason.
- Allowed files: `crates/codegraph/src/cache.rs`, `crates/codegraph/src/tree.rs`, `crates/codegraph/Cargo.toml`, `Cargo.lock`, `docs/decisions/ST-01-dependencies.md` (one amendment line each for `sha1` and the second `rusqlite` user), `.ctdd/stories/ST-112/state.json` (tasks T-1..T-3 status). Nothing else; not `parse.rs`, not `model.rs`, not `lib.rs`.
- Comments: one line saying what; English.
- Keep `rusqlite` and `sha1` optional behind feature `cache`.

## Tests (all under `--features cache`)
`tests/cache.rs`: put_then_get_roundtrips, key_includes_lang, key_includes_extractor_version.
`tests/tree.rs`: blob_sha_equals_git_hash_object, first_index_parses_every_file, second_index_hits_everything, one_changed_file_reparses_only_it, identical_content_in_two_paths_is_one_parse, linked_worktree_shares_hits, untracked_file_is_indexed, key_is_the_content_hash, version_bump_invalidates, deleted_db_is_rebuilt, garbage_row_is_reparsed, unwritable_db_still_answers, busy_write_is_swallowed, two_handles_write_concurrently.

## Change per site
- `cache.rs`: `Cache` holds a `rusqlite::Connection` and the version. `open`: `busy_timeout` 100 ms, `CREATE TABLE IF NOT EXISTS entries(blob_sha TEXT NOT NULL, lang TEXT NOT NULL, extractor INTEGER NOT NULL, body BLOB NOT NULL, PRIMARY KEY(blob_sha, lang, extractor))` (the garbage test updates `entries.body`: keep these names); map errors to `String`. `get`: select by (sha, lang, version); decode; `None` on miss, db error or undecodable body. `put`: `INSERT OR REPLACE`, error ignored (incl. SQLITE_BUSY). Encode/decode `FileIndex` by hand (the model has no serde and must not get any; a line format, or `serde_json::Value` built manually with `serde_json` workspace dep made optional under `cache`). Decode must be exact for every field (symbols, edges, `error`) and must reject `b"xx"`.
- `tree.rs`: `blob_sha` = `sha1("blob <len>\0" + bytes)`, lowercase hex (crate `sha1`). `index_tree`: open `Cache` (on `Err`, run with no cache); for each `.rs` file read the bytes ONCE (`root.join(path)`; skip unreadable), hash, `get(sha,"rust")`: hit -> `hits+=1`; miss -> `extract_rust(&String::from_utf8_lossy(bytes))`, `put`, `parsed+=1`. Results in input order as `(path.to_string(), FileIndex)`. No git call. Cache errors never panic or fail the call.
- `Cargo.toml`: feature and optional deps already declared; add `serde_json` only if used.

## Checks (quiet outputs, tail failures only)
1. `cargo fmt --check`
2. `cargo clippy -p arbitre-codegraph --all-targets -- -D warnings`, and again with `--features cache`
3. `cargo test -p arbitre-codegraph`, and again with `--features cache`
4. `cargo clippy -p arbitre-diff --all-targets -- -D warnings`, `cargo test -p arbitre-diff`, and `cargo tree -p arbitre-diff | grep -c rusqlite` must print 0.
5. `git diff --name-only <start>..HEAD` lists nothing under `crates/codegraph/tests/`.
