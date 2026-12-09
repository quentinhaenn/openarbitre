# ST-110: devil's advocate (2026-12-09, all decided)

Findings applied in `01_story.md`, `04_plan.md`.

- **Cache dependency leaks into the hook.** AC-1 said "tree-sitter, tree-sitter-rust, sha2 only", but ST-112 adds `rusqlite` to the same crate, and `arbitre-diff` (the pre-push hook) depends on codegraph. Decision: the cache sits behind a cargo feature `cache`, off by default; diff uses codegraph without it.
- **macro_definition parse change in two places.** ST-110 T-3 and ST-116 T-2 both replaced the `Skip`. Decision: one place, ST-116 T-2. ST-110 T-3 loses the two macro-body tests and keeps only the invocation edge.
- **`extractor_version` can lie.** Nothing tied it to the output. Decision: golden test pairing the digest of a fixture's serialized index with the version (AC-6).
- **`cfg(test)` exactness was unnamed.** Algorithm fixed in AC-2: predicate evaluated with test=false, other atoms unknown, three-valued logic; test-only iff false. `is_test` = `#[test]`, `#[*::test]` or inside a test-only module.
- **Missing literal.** The broken-file offset is pinned to an exact byte, not `>= 10`.
- **False claim.** "Full by omission" for the moved diff files: `crates/diff/src/rust/**` is Std today; the gate files get Full from ST-115 (`scripts/full-paths.toml`), which lands first.
- Coder split: A1 Haiku T-1 (pure move), A2 Sonnet T-2/T-3. Wrong-case lines added for T-3.
