# ST-119: coder brief (widened; three Sonnet runs, in order)

Three fresh runs, one after the other (each needs the previous one in the worktree): C1 codegraph, C2 diff, C3 CLI. Each: record the start commit first, read only this brief, `01_story.md`, `06_red.md`, the files it names and its tests, make its tests green without touching any test, run its checks, report. The owner lists the changed files since the start commit after each run (no test file, only allowed files) and commits it before dispatching the next. No new dependency. `arbitre-diff` must never gain `rusqlite`.

## Rules (all runs)

- Never edit a test. A test you think is wrong: stop and report the test and the reason.
- Spec tests are the authority; OLD tests are only a net. If an old test blocks, stop and report it; the owner classifies it: (a) a real regression, fix the code; (b) it pins the old contract: it must cite the spec rule (or the widening decision of 2026-12-09, `06_red.md`) it contradicts, then the owner rewrites it; (c) it forces a design compromise (duplicate, exception, workaround): the PILOT decides, you stop and list it. Never keep or bend code just to satisfy an old test.
- Never restore a file with its old mtime (`cp -p`, `git stash`): cargo would keep a stale build.
- Comments: one line saying what, no history. No new trait. Boring code. Remove each "skeleton" comment and `allow(dead_code)` you make obsolete.
- Checks use `PATH` with `~/.cargo/bin`, `cargo test -q`, no workspace run.

## C1: codegraph (files: `crates/codegraph/src/rust/mod.rs`, `rust/items.rs` or a new `rust/public.rs`, `model.rs`, `cache.rs`, `lib.rs`, `scripts/full-paths.toml`)

Tests: `cargo test -q -p arbitre-codegraph --all-features` (`facts_st119`, `cache_st119`, `rust_symbols`), and `cargo test -q -p arbitre-diff --test zones_st119`.
1. `extract_rust`: `facts` = the `parse_file(text)` it already computes (one parse); `public` = the items walk moved from `crates/diff/src/rust/structure.rs` (`Walk`, `is_pub`, `items`, `item`, `members`, `signature`, `tokens`; same rules: bare `pub`, `#[cfg(test)]` skipped via `cfg_requires_test`, empty when the tree has an error), `kind` as a `String`. Do not edit diff in this run (the old copy stays until C2).
2. `EXTRACTOR_VERSION = 3`. `cache.rs` `encode`/`decode`: add `facts` (refs, calls, uses, typed, inline, error) and `public`; a row missing them decodes to `None` (a miss).
3. `scripts/full-paths.toml`: add `crates/codegraph/src/rust/**`, `crates/codegraph/src/lib.rs`, `crates/codegraph/src/cache.rs`, `crates/codegraph/src/tree.rs`.
Checks: fmt, `cargo clippy -p arbitre-codegraph --all-targets --all-features -- -D warnings`, the tests above, plus `cargo test -q -p arbitre-diff` (the old reader is untouched, so diff tests stay green).

## C2: diff (files: `crates/diff/src/lib.rs`, `radius.rs`, `rust/mod.rs`, `rust/structure.rs`, `crates/diff/Cargo.toml`)

Tests: `cargo test -q -p arbitre-diff --all-features` (`summarize_st119`, `one_analyser`, and every old test).
1. `rust/mod.rs`: `pub struct Indexed<'a>(pub &'a dyn Fn(&str) -> FileIndex)` implements `Reader`; today's `Rust` reader body moves there and reads `text -> FileIndex`, using `index.facts` where it used `parse_file(&text)` (`Parsed.facts`). `Rust` (unit, kept for old tests) delegates to `Indexed(&extract_rust)`. `structure()` builds the `PublicItem`s from `index.public` (map `kind` to the `&'static str` label) with the file and module it already knows; delete `Walk` and the tree-sitter imports.
2. `lib.rs`: `readers_with(index)`; `readers()` = `readers_with(&extract_rust)`; `check_report` and `derive` take the index; `summarize_with` holds today's `summarize` body and uses `readers_with(index)` wherever `readers()` was called; `summarize` = `summarize_with(.., &extract_rust)`. `radius::radius` and its `index` fn take `index` instead of calling `extract_rust`.
3. `Cargo.toml`: remove `tree-sitter` and `tree-sitter-rust` (first check that nothing else in `crates/diff` uses them).
Checks: fmt, `cargo clippy -p arbitre-diff -p arbitre-codegraph --all-targets --all-features -- -D warnings`, the tests above, `cargo test -q -p arbitre-codegraph --all-features`, and `cargo tree -p arbitre-diff -e normal | grep -c rusqlite` prints 0.

## C3: CLI (files: `crates/cli/src/wiring/diff.rs`, `crates/cli/src/wiring/code.rs` only to make `cache_db` `pub(super)`)

Tests: `cargo test -q -p arbitre --all-features` (`modules::diff::tests` and the rest).
1. `summarize_cached`: `Cache::open(db, EXTRACTOR_VERSION).ok()`, a `Cell<Stats>`; the indexer closure: `sha = blob_sha(text.as_bytes())`, `cache.get(&sha, "rust")` (hit: `hits += 1`), else `extract_rust(text)`, `put`, `parsed += 1`. Call `arbitre_diff::summarize_with(root, head, base, &indexer)`, return `(computed, stats.get())`. A failing cache means parse everything.
2. `diff.summarize` and `diff.summary` call it with `&code::cache_db()` and drop the stats; remove the skeleton `allow(dead_code)`.
Checks: fmt, `cargo clippy -p arbitre-diff -p arbitre-codegraph -p arbitre --all-targets --all-features -- -D warnings`, `cargo test -q -p arbitre-diff -p arbitre-codegraph -p arbitre --all-features`.
