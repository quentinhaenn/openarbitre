# ST-115 coder brief B2 (Haiku): T-3 linear glob

Self-contained. Read `AGENTS.md` ("Comments and docs"), this brief, the bottom of `crates/diff/src/zones.rs` (`glob`, `segments`, `chars`, `segment`) and `crates/diff/tests/zones_st115.rs` (section "T-3 glob") and `crates/diff/tests/zones.rs` (`glob_table_matches_the_judge`).

## Goal
Replace the backtracking in `glob` so these tests pass, and the old ones keep passing:
- red: `many_double_stars_are_fast` (12 `**/` then `x` vs 60 `a/` then `y`, `false` in under 1 s), `many_stars_in_a_segment_are_fast` (`*a*a*a*a*a*a*a*a*a*a*b` vs 60 `a`, `false` in under 1 s), `trailing_slash_means_the_files_under_the_directory`.
- pins that must stay green: `double_star_edges` (`a/**/**/b` vs `a/b` true; `**/**` vs `a` true; `**/x` vs `x` true; `a/**/**/b` vs `a/c/d/b` true; `**/**` vs `a/b/c` true; `a/**/**/b` vs `a` false), `glob_table_matches_the_judge`, every other test of `tests/zones.rs`.

## Change (only `glob` and the helpers below it in `crates/diff/src/zones.rs`)
- Semantics are unchanged: `*` and `?` stay inside a segment; a `**` segment covers zero or more segments, but at least one when it is the last pattern segment; every other character is literal.
- New: a pattern ending in `/` means the files under that directory: `"dir/"` behaves as `"dir/**"`. Literals: `scripts/ci.d/` matches `scripts/ci.d/10-fmt.sh` and `scripts/ci.d/sub/20-x.sh`; it does not match `scripts/ci.sh`, `scripts/ci.d` or `other/scripts/ci.d/10-fmt.sh`.
- Segments: a boolean DP table over (pattern segment index, path segment index), O(|p| x |s|). `**` at pattern index i: `dp[i][j] = dp[i+1][j] || (j < n && dp[i][j+1])`, with the last-`**` rule (needs one segment) kept as is.
- Inside one segment: the classic two-pointer wildcard match for `*` and `?` (remember the last `*` position and the text position to retry from), O(|p| x |s|) worst case, no recursion.
- Do not add a dependency or an option. Keep `glob`'s signature `pub fn glob(pattern: &str, path: &str) -> bool`.

## Allowed files
`crates/diff/src/zones.rs`, the functions `glob`, `segments`, `chars`, `segment` and anything you add right below them. Not the `Zones` type or anything above `glob`: brief B1 edits those in parallel. Nothing else.

## Rules
- Never edit a test (`tests/**`, `*_tests.rs`). A test you think is wrong: stop, report the test and the reason, do not work around it.
- Comments: one line saying what, with a pointer (`ST-115 T-3`). No essay.
- Record `git rev-parse HEAD` first; at the end no test file may differ from it.

## Checks (touched crate only)
```
cargo fmt --check
cargo clippy -p arbitre-diff --all-targets --all-features -- -D warnings
cargo test -q -p arbitre-diff --all-features --test zones --test zones_st115
```
In `zones_st115` only the glob tests are yours; the others belong to B1 and may still fail. Report: start sha, the glob tests' result, files changed.
