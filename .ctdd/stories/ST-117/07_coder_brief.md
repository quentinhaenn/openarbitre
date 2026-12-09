# ST-117: coder brief (B4, Sonnet)

Make the red tests green without touching any test. Read only: this brief, `crates/diff/src/bounds.rs`, `crates/codegraph/src/rust/items.rs`, `crates/diff/tests/bounds.rs`, `crates/codegraph/tests/rust_items.rs`. Do not wire `verify_task_bounds` anywhere (chantier 4). No new dependency (`sha2` and tree-sitter are already in both crates).

## Rules

- Never edit a test. A test you think is wrong: stop and report the test and the reason.
- Tests written from the spec are the authority; OLD tests are only a net for behaviour the spec keeps. If an old test blocks, stop and report it; the owner classifies it in `06_red.md`: (a) real regression, fix the code (the owner's call); (b) pins the old contract: it must cite the spec rule the old test contradicts, then the test is rewritten to the spec; without that citation it is a (c); (c) forces a design compromise (duplicate, exception, workaround): decided by the PILOT ONLY. The owner may propose a (c) (test, compromise forced, proposal, listed in `06_red.md`) but never rewrites or deletes such a test, and stops and reports it. Never keep or bend code just to satisfy an old test.
- Allowed files: `crates/codegraph/src/rust/items.rs`, `crates/diff/src/bounds.rs`. In codegraph stay within `top_level_items`/`Item`; no other codegraph file (another session works there).
- Comments: one line saying what, no history. Boring code.

## Tests to turn green

- `cargo test -p arbitre-codegraph --test rust_items` (7 tests).
- `cargo test -p arbitre-diff --test bounds` (24 tests, `glob_allows_a_subtree` is already green and must stay so).

## Change per site

1. `top_level_items(text)` in `items.rs`: parse with tree-sitter-rust (same `Parser` setup as `rust/mod.rs::extract_rust`); for each named child of the root that is not a comment: `Item{key, hash}`.
   - key: `function_item`/`macro_definition`/`const_item`/`static_item`/`struct_item`/`enum_item`/`trait_item`/`type_item`/`mod_item` = its `name` field text; `use_declaration` = the bound name (alias after `as`, else the last path segment; a `use a::{b, c}` group gives one `Item` per bound name, all with the hash of the whole declaration; `*` glob = the declaration text); `inner_attribute_item` = its text with whitespace removed (`#![cfg(any())]`); `impl_item` = its header text up to the body, whitespace-normalized; anything else = kind name.
   - hash: lowercase hex SHA-256 of the item's token stream: walk the leaves of the node, skip `line_comment`/`block_comment`, join leaf texts with a single space. Outer attributes (`#[test]`, `#[ignore]`) are separate preceding siblings in tree-sitter: fold each run of `attribute_item`s into the hash of the item that follows (the attributes are not items of their own). Source order.
2. `verify_task_bounds` in `bounds.rs`:
   - scope: for each change (and the `from` of a `Renamed`): a path with a `..` segment or starting with `/` gives `BadPath`; else not matching any of `allowed_files` with `arbitre_diff::zones::glob` gives `Outside` (empty list allows nothing).
   - lock, for each `Locked::Items(f)` whose file is the path of a change: `Renamed{from == f.file}` gives `LockedFileMoved{file}`; `Deleted` gives `LockedRemoved` per item; else `top_level_items(after)` compared with `f.items`: an old key missing gives `LockedRemoved`, same key with another hash gives `LockedChanged{file, name: key}`, a key not in the lock gives `LockedChanged` unless the item is a new `#[test]` fn (its attributes include `test`), which is free. Same key twice in the lock (duplicates): compare as multisets by (key, hash) and report the key. `Locked::Bytes(b)`: SHA-256 hex of `after` differing gives `LockedChanged{file, name: "<file>"}`.
   - a locked file absent from the diff is not read. Collect every bound, sort by path (then key), return `Err(vec)`, `Ok(())` when empty.
   - `Display`: `Outside` = `file not allowed for this task: <path>`; `LockedChanged` = `locked test changed: <file>::<name>`; `LockedRemoved` = `locked test removed: <file>::<name>`; `BadPath` = `path not allowed: <path>`; `LockedFileMoved` = `locked test file moved: <file>`.

## Checks (run from the worktree, `PATH` has `~/.cargo/bin`; no workspace run)

```
cargo fmt --check
cargo clippy -p arbitre-codegraph -p arbitre-diff --all-targets --all-features -- -D warnings
cargo test -q -p arbitre-codegraph --all-features
cargo test -q -p arbitre-diff --all-features
cargo clippy -p arbitre --all-targets --all-features -- -D warnings
cargo test -q -p arbitre --all-features
```

Then `git diff --name-only <start>..HEAD` must list no file under `tests/` and only the two allowed files. Report: tests green, checks run, any test you contested.
