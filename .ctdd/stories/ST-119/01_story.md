# ST-119: incremental blob cache for `diff.summarize`

Light cycle (`docs/decisions/light-cycle.md`), size S, chantier 2. Zones: `lib.rs` of `arbitre-diff` is Full through `scripts/full-paths.toml`; the wiring is Std. It touches neither the frozen contract nor authorization, presence or the executor (add-only: one new `pub fn`, no change of any output key).

## Need

The pilot's goal for chantier 2 is a SQLite cache indexed by Git blob sha ("0 ms on unchanged files or files shared between worktrees"). `diff.summarize` (ST-118) re-parses every Rust file of the head on every call for the impact radius (`radius::index`): about 4 s with the dev-profile optimizations, 14 s without. The codegraph cache exists (ST-112, feature `cache`, `Cache`, `blob_sha`, `Stats`) but `arbitre-diff` must not depend on `rusqlite`: it is the light pre-push hook. So the cache is injected from the CLI, which already builds `arbitre-codegraph` with `cache`.

## Design (minimal)

- `arbitre_diff::summarize_with(cwd, head, base, index: &dyn Fn(&str) -> FileIndex)`: a function parameter, no trait. `summarize` = `summarize_with(.., &extract_rust)`: the hook path stays uncached and unchanged. `index` takes the source text of one file; `radius::radius` calls it where it called `extract_rust`.
- CLI `wiring/diff.rs`: `summarize_cached(root, head, base, db) -> (Computed, Stats)` opens `Cache` at `db` (the `code.*` location: `code::cache_db()`, made `pub(super)`), builds the indexer (`blob_sha(text.as_bytes())`, `Cache::get`/`put` with lang `"rust"`, counting into a `Cell<Stats>`), calls `summarize_with`. `diff.summarize` and `diff.summary` call it. `prs.merge` recomputes through the `diff.summarize` action (ST-118 decision 1), so it is covered without its own change.
- Cache failures never fail a summary (an unopenable db means parse everything, as `index_tree`).

## Not in scope (named, not hidden)

The decision extraction and the invariant check read Rust through `arbitre-diff`'s own tree-sitter reader (`rust/`), a different structure from codegraph's `FileIndex`: it stays uncached and keeps costing a parse of the head files. Caching it needs a serialisable form of the reader's `Extraction`; a follow-up story once this one is measured.

## Acceptance criteria

- AC-1: a second `diff.summarize` on an unchanged repository, through the CLI wiring, parses 0 files (`Stats.parsed == 0`) and returns the same summary.
- AC-2: after one file changes, it parses exactly the files whose blob is new.
- AC-3: the uncached path (`arbitre_diff::summarize`, the hook) returns the identical summary.
- AC-4: `summarize_with` uses the injected indexer for the radius (counted calls).
- AC-5: `arbitre-diff` gains no dependency (`cargo tree -p arbitre-diff` has no `rusqlite`).

## Tasks

- T-1: `radius::radius` and `derive` take the indexer; `summarize_with` threads it; `summarize` passes `&extract_rust`.
- T-2: `summarize_cached` in the CLI wiring; `diff.summarize` and `diff.summary` use it.
- T-3: the follow-up (reader cache) is noted in the PR body.
