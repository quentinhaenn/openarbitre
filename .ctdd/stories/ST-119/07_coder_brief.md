# ST-119: coder brief (Haiku or Sonnet)

Make the 4 red tests green without touching any test. Read only: this brief, `01_story.md`, `06_red.md`, `crates/diff/src/lib.rs` (`derive`, `summarize_with`), `crates/diff/src/radius.rs`, `crates/cli/src/wiring/diff.rs`, `crates/cli/src/wiring/code.rs` (`cache_db`, `index_tree`), `crates/codegraph/src/cache.rs` and `tree.rs` (`Cache`, `blob_sha`, `Stats`), and the two test files. Record the start commit first (`git rev-parse HEAD`). No new dependency; `arbitre-diff` must not gain `rusqlite`.

## Rules

- Never edit a test. A test you think is wrong: stop and report the test and the reason.
- Spec tests are the authority; OLD tests are only a net. If an old test blocks, stop and report it; the owner classifies it: (a) a real regression, fix the code; (b) it pins the old contract: it must cite the spec rule it contradicts, then the owner rewrites it; (c) it forces a design compromise (duplicate, exception, workaround): the PILOT decides, you stop and list it. Never keep or bend code just to satisfy an old test.
- Never restore a file with its old mtime (`cp -p`, `git stash`): cargo would keep a stale build.
- Allowed files: `crates/diff/src/lib.rs`, `crates/diff/src/radius.rs`, `crates/cli/src/wiring/diff.rs`, `crates/cli/src/wiring/code.rs` (only to make `cache_db` `pub(super)`). Nothing else. `lib.rs` is Full zone: smallest diff.
- Comments: one line saying what, no history. No new trait. Boring code. Remove the skeleton `allow(dead_code)` and the "Skeleton:" doc lines once wired.

## Change per site

1. `radius.rs`: `radius(head, base, changed, index: &dyn Fn(&str) -> FileIndex)`; its private `index` fn takes it and calls it in place of `extract_rust` (drop the now unused `extract_rust` import there).
2. `lib.rs`: `derive` takes `index` and passes it to `radius::radius`; `summarize_with` holds the body of today's `summarize` and uses `index`; `summarize(cwd, head, base)` = `summarize_with(cwd, head, base, &extract_rust)` (import `arbitre_codegraph::extract_rust`). Output unchanged.
3. `wiring/diff.rs`, `summarize_cached`: `let cache = Cache::open(db, EXTRACTOR_VERSION).ok(); let stats = Cell::new(Stats::default());` indexer closure: `sha = blob_sha(text.as_bytes())`; `cache.get(&sha, "rust")` hit increments `hits`, miss runs `extract_rust(text)`, `put`s it, increments `parsed`. Call `arbitre_diff::summarize_with(root, head, base, &indexer)`, return `(computed, stats.get())`. Cache failure = parse everything (as `index_tree`).
4. `diff.summarize` and `diff.summary` call `summarize_cached(.., &code::cache_db())` and drop the stats (`code::cache_db` made `pub(super)`). `arbitre diff summarize` as the CLI binary goes through the action, so it is cached too; only the library `arbitre_diff::summarize` (hook) is not.

## Checks (from the worktree, `PATH` has `~/.cargo/bin`; no workspace run)

```
cargo fmt --check
cargo clippy -p arbitre-diff -p arbitre-codegraph -p arbitre --all-targets --all-features -- -D warnings
cargo test -q -p arbitre-diff --all-features
cargo test -q -p arbitre-codegraph --all-features
cargo test -q -p arbitre --all-features
cargo tree -p arbitre-diff -e normal | grep rusqlite   # must print nothing
```

Then `git diff --name-only <start>..HEAD` must list no test file and only the allowed files. Report: tests green, checks run, any test you contested.
