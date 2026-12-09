# ST-115 coder brief B1 (Sonnet): T-1 algebra and T-2 full-paths

Self-contained. Read `AGENTS.md` ("Comments and docs", "Git and PRs"), this brief, `crates/diff/src/zones.rs`, `crates/diff/src/lib.rs`, the test files below. Do not read the `.ctdd` story.

## Goal
Make these tests green without touching any test, in `crates/diff`:
- `tests/zones_st115.rs` (all, except the three glob tests `many_double_stars_are_fast`, `many_stars_in_a_segment_are_fast`, `trailing_slash_means_the_files_under_the_directory`: those are brief B2, another agent edits `glob` in the same file `zones.rs`, so do not touch `glob`, `segments`, `segment`, `chars`).
- `tests/zones_summary.rs` (all), `tests/zones.rs` (all), `tests/summary.rs`, `tests/extract_coverage.rs`, and `cargo test -p arbitre --test diff_summary` stay green.

## Start commit
Record `git rev-parse HEAD` first. At the end `git diff --name-only <start>..HEAD` plus the working tree must show no file under `tests/` and no `*_tests.rs`.

## Changes, by site
1. `crates/diff/src/zones.rs`, `Zones`: hold a list of sides, each `{declared, patterns}`, plus `full: Vec<String>` (patterns from the full-paths list) and `all_full: bool`.
   - `parse` yields one side (`declared = !files.is_empty()`). `Zones::default()` is one undeclared side (no patterns).
   - `zone_of(path)`: if `all_full` or a `full` pattern matches, `Full`; else the strictest over all sides of (`covered_zone` of that side, default `Full`). So an undeclared side makes every path `Full`.
   - `strictest(&self, other)`: sides concatenated, `full` concatenated, `all_full` or-ed. It never starts from a fresh `Zones::default()` (that side would force `Full` everywhere).
   - `declared` (used by `summarize`): any side declared. `covered_zone(path, zones)` keeps its signature and meaning on a single side (min over all patterns is fine).
   - `with_full_paths(self, text: Option<&str>)`: `None` = unchanged. `Some(text)`: parse it with the existing `parse`; only the key `Full` is accepted (any other key, malformed TOML or a bad list sets `all_full = true`); its patterns go to `full`. The list is not "declared zones" (does not change `declared`).
   - `lowered(base, head, files)`: files whose `zone_of` under `head` is less strict than under `base` (`Zone` order: `Full < Std < Gen`, so lowered means `zone_of(head) > zone_of(base)`); sorted, no duplicates.
2. `crates/diff/src/lib.rs`: `zones_at` returns one `Zones` per call; combine with `strictest` starting from the first. In `summarize`:
   - tip = `checkout::commit_sha(&root, &checkout::default_base(&root)?)`; sides are head, `base_sha`, and tip when it exists (also when the caller gave `--base`; the tip is never a caller input).
   - full-paths list via `checkout::blob_at(&root, sha, "scripts/full-paths.toml")` on `base_sha` and on the tip, **never on the head**; an `Err` (not UTF-8) means every path `Full` (you may add a small `Zones::all_full(self)`; keep it private-minimal).
   - `zones_lowered`: files = `git ls-tree -r --name-only -z <head>` (add one small `checkout::tree_files` helper, same style as `zone_files`); base side = zones of `base_sha` with its full-paths; head side = zones of `head` with the head's own full-paths (needed to see a trimmed list); `zones::lowered(&base_side, &head_side, &files)`; pass it to `summary::from_report` in place of `&[]`.
   - The comments of `zones_at` and `extract/risk.rs` already name `strictest`; keep them one line.
3. Data, not a test: `scripts/full-paths.toml`, add to the `Full` list: `crates/diff/src/zones.rs`, `crates/diff/src/checkout.rs`, `crates/diff/src/lib.rs`, `crates/diff/src/summary.rs`, `crates/diff/src/bounds.rs`, `scripts/full-paths.toml`. Update its header comment in one line: native in `arbitre-diff` (ST-115), read on the base. Do not edit `scripts/lib/judge.py`.

## Allowed files
`crates/diff/src/zones.rs` (not `glob` and below), `crates/diff/src/lib.rs`, `crates/diff/src/checkout.rs`, `crates/diff/src/summary.rs` (only if a test needs it), `crates/diff/src/extract/risk.rs` (comment), `scripts/full-paths.toml`. Nothing else.

## Rules
- Never edit a test (`tests/**`, `*_tests.rs`, fixtures). A test you think is wrong: stop and report the test and the reason; do not work around it.
- Comments: one line saying what, with a pointer (`ST-115`); the why goes nowhere in code.
- No new dependency.

## Checks (touched crates only; no workspace run)
```
cargo fmt --check
cargo clippy -p arbitre-diff --all-targets --all-features -- -D warnings
cargo test -q -p arbitre-diff --all-features
cargo test -q -p arbitre --all-features --test diff_summary
```
`many_double_stars_are_fast` and friends are B2's: they may still fail when you finish; say so. Report: start sha, the failing tests left (if any), files changed.
