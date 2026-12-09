# ST-112: red tests (2026-12-09)

Skeleton: `crates/codegraph/src/{cache,tree}.rs` (stubs), feature `cache` (`rusqlite`, `sha1` optional). Tests: `crates/codegraph/tests/{cache,tree}.rs`, both `#![cfg(feature = "cache")]`.

Run: `cargo test -p arbitre-codegraph --features cache --test cache --test tree --no-fail-fast`: 17 tests, **17 FAILED** (3 in `cache`, 14 in `tree`), as expected against the stubs.
Without the feature: 25 pass (ST-110 tests), the new files compile empty. clippy -D warnings clean with and without the feature. `cargo tree -p arbitre-diff | grep -c rusqlite` = 0.

Red: put_then_get_roundtrips, key_includes_lang, key_includes_extractor_version, blob_sha_equals_git_hash_object, first_index_parses_every_file, second_index_hits_everything, one_changed_file_reparses_only_it, identical_content_in_two_paths_is_one_parse, linked_worktree_shares_hits, untracked_file_is_indexed, key_is_the_content_hash, version_bump_invalidates, deleted_db_is_rebuilt, garbage_row_is_reparsed, unwritable_db_still_answers, busy_write_is_swallowed, two_handles_write_concurrently.

Literal: `git hash-object` of the 10 bytes `fn a() {}\n` = `ca05282d78fc4edbdc73e5ec2ce1fe1e16725e42`; empty = `e69de29bb2d1d6434b8b29ae775ad8c2e48c5391`.

Choices fixed by the tests (the plan left them open): `index_tree(root, files, db, extractor_version)` (db path and version explicit); `Cache::open(path, version) -> Result<_, String>`, `get(sha, lang) -> Option<FileIndex>`, `put(sha, lang, &FileIndex)`; table `entries(blob_sha, lang, extractor, body BLOB)` (the garbage test updates `body`); lang `"rust"` for `.rs`.
