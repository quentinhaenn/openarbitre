# ST-119: one analyser, cached by blob sha, for `diff.summarize`

Light cycle (`docs/decisions/light-cycle.md`), widened by the pilot on 2026-12-09 to size M; it touches the judge's input, so codegraph's extraction becomes Full (AC-7), but not the frozen contract (add-only). Zones: `lib.rs` of `arbitre-diff` is Full through `scripts/full-paths.toml`; the wiring is Std. It touches neither the frozen contract nor authorization, presence or the executor (add-only: one new `pub fn`, no change of any output key).

## Need

The pilot's goal for chantier 2 is a SQLite cache indexed by Git blob sha ("0 ms on unchanged files or files shared between worktrees"). `diff.summarize` (ST-118) re-parses every Rust file of the head on every call for the impact radius (`radius::index`): about 4 s with the dev-profile optimizations, 14 s without. The codegraph cache exists (ST-112, feature `cache`, `Cache`, `blob_sha`, `Stats`) but `arbitre-diff` must not depend on `rusqlite`: it is the light pre-push hook. So the cache is injected from the CLI, which already builds `arbitre-codegraph` with `cache`.

## Pilot decision (2026-12-09, widened)

`crates/diff` CONSUMES codegraph's result; it runs no parse of the same files itself. Before: the radius called `extract_rust`, the Rust reader called `parse::parse_file` (plus a second tree-sitter parse in `rust/structure.rs` for public items), so one file was parsed three times per call and the cache could only skip one.

## Design

- **One analyser.** `FileIndex` (codegraph) gains `facts: FileFacts` (refs, calls with positions, `use` leaves with aliases, typed bindings, inline modules, first error: what `parse_file` returns, unchanged) and `public: Vec<PublicItem>` (the walk moved from `arbitre-diff`'s `structure.rs`; `#[cfg(test)]` skipped; empty when the file does not parse). `extract_rust` fills both from one parse. `EXTRACTOR_VERSION` becomes 3; the cache codec stores both; the key stays (blob sha, lang, extractor version).
- **Injection.** `arbitre_diff::summarize_with(cwd, head, base, index: &dyn Fn(&str) -> FileIndex)`: a function parameter, no trait. The Rust reader reads files through it: a new `rust::Indexed<'a>` reader holds the `&dyn Fn`, `Rust` (unit, kept) is the uncached default (`extract_rust`), both share one implementation. `readers_with(index)` builds the list; `readers()` = `readers_with(&extract_rust)`. `check_report`, `derive` and `radius` all take the same `index`. `summarize` = `summarize_with(.., &extract_rust)`: the hook path stays uncached and `arbitre-diff` pulls no `rusqlite`.
- **Diff drops tree-sitter**: no `tree_sitter` or `parse_file(` under `crates/diff/src`, the dependency leaves `crates/diff/Cargo.toml`. `public_items` in `structure.rs` maps `FileIndex.public`.
- **CLI.** `summarize_cached(root, head, base, db) -> (Computed, Stats)` (`wiring/diff.rs`): the indexer is `Cache` + `blob_sha` + `extract_rust` on a miss, counting parses; location `code::cache_db()` (made `pub(super)`). `diff.summarize` and `diff.summary` call it; `prs.merge` recomputes through the `diff.summarize` action (ST-118 decision 1).
- Cache failures never fail a summary (as `index_tree`).
- **Full zone.** codegraph extraction is the judge's input: `crates/codegraph/src/rust/**`, `lib.rs`, `cache.rs` and `tree.rs` (the key code) join `scripts/full-paths.toml`.

## Acceptance criteria

- AC-1: a second `diff.summarize` on an unchanged repository, through the CLI wiring, performs ZERO parses in total (radius, invariant check and extraction together: every indexer miss is counted) and returns the same summary; the first call on a cold cache parses each distinct blob once (4 in the fixture).
- AC-2: after one file changes, exactly one parse (its new blob).
- AC-3: the uncached path (`arbitre_diff::summarize`, the hook) returns the identical summary.
- AC-4: the reader and the radius both consume the injected indexer (an empty indexer removes the violation and the radius; the real one gives them).
- AC-5: `FileIndex` carries `facts` and `public`; they round-trip the cache; `EXTRACTOR_VERSION == 3`; the golden digest covers them.
- AC-6: source guard: no `tree_sitter`, no `parse_file(` in `crates/diff/src`; `extract_rust` only in `lib.rs` and `rust/mod.rs`; no `tree-sitter` in `crates/diff/Cargo.toml`; `cargo tree -p arbitre-diff -e normal | grep -c rusqlite` is 0.
- AC-7: the codegraph extraction and cache-key files are Full (`scripts/full-paths.toml`, read by a test).

## Tasks (three coder runs, in order; `07_coder_brief.md`)

- C1 (codegraph): fill `facts` and `public`, move the public-items walk, cache codec, version 3, `full-paths.toml`.
- C2 (diff): `Indexed` reader, `readers_with`, `summarize_with` threading, `structure.rs` on `FileIndex.public`, drop tree-sitter.
- C3 (CLI): `summarize_cached` and its two call sites.
