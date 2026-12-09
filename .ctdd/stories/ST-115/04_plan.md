# ST-115: plan

## T-1 Algebra
Brief: AC-1, AC-4. Files: `crates/diff/src/zones.rs` (`Zones` keeps two sides: `Zones::strictest(base, head)`, `zone_of` takes min of both sides' defaults), `crates/diff/src/lib.rs` (`zones_at`), `crates/diff/src/extract/risk.rs` (comment). Reuse: `covered_zone`, `summarize`.
RED TESTS (`crates/diff/tests/zones.rs`): 
- `head_cannot_lower_an_uncovered_path`: base `Std=["crates/**"]`, head `Std=["crates/**"] Gen=["docs/**"]`, `zone_of("docs/a.md")` is `Full`.
- `head_cannot_lower_a_covered_path`: base `Std=["a/**"]`, head `Gen=["a/**"]`, `zone_of("a/x.rs")` is `Std`.
- `head_can_raise`: base `Gen=["a/**"]`, head `Full=["a/**"]`, `zone_of("a/x.rs")` is `Full`.
- `first_zones_file_in_a_pr_cannot_lower`: base undeclared, head `Gen=["**"]`, `zone_of("a.rs")` is `Full`.
- `deleted_zones_file_raises_to_full`: base `Gen=["a/**"]`, head undeclared, `zone_of("a/x.rs")` is `Full`.
- `neither_declared_is_unrated`: `summarize(strictest(none, none), ["a"])` is `[]`.
- `summary_zones_of_a_lowering_pr` (`crates/diff/tests/summary.rs` or `base.rs` with a two-commit repo): `summarize` over a head that adds `Gen=["docs/**"]` and changes `docs/a.md` reports zones `[Full]`.
- `base_tip_is_the_third_side` (B3): base commit `Gen=["a/**"]` (lenient, caller-chosen), tip of `default_base` `Std=["a/**"]`, head same as base: `zone_of("a/x.rs")` is `Std`.
- `zones_lowered_new_story_file` (B1): base `Std=["crates/**"]`, head adds a story `zones.toml` with `Gen=["crates/agents/**"]`: `summarize` gives `zones_lowered == ["crates/agents/src/launcher.rs"]` for a head tree holding that file (and nothing else listed).
- `zones_lowered_trimmed_full_paths` (B1): base `scripts/full-paths.toml` `Full=["crates/x/lock.rs"]` and `Std=["crates/**"]`, head empties the list: `zones_lowered == ["crates/x/lock.rs"]`.
- `zones_lowered_empty_when_raising`: head only raises: `zones_lowered == []`.
Wrong case (T-1): restore `concat`; `head_cannot_lower_an_uncovered_path` fails. Also compute `zones_lowered` as `[]` always; the two `zones_lowered_*` tests fail.

## T-2 full-paths native
Brief: AC-2. Files: `crates/diff/src/checkout.rs` (`zone_files` also returns `scripts/full-paths.toml` of the base, or `full_paths_at(root, sha)`), `lib.rs` `zones_at`. Reuse: `checkout::blob_at`, `zones::parse`.
RED TESTS (`crates/diff/tests/checkout.rs` + `zones.rs`): `full_paths_win_over_zones_toml`: base full-paths `Full=["crates/x/lock.rs"]`, zones `Gen=["crates/x/**"]`: `zone_of("crates/x/lock.rs")` is `Full`, `zone_of("crates/x/o.rs")` is `Gen`. `head_full_paths_edit_is_ignored`: head empties the list, path stays `Full`. `unreadable_full_paths_makes_everything_full`: malformed base list: every path `Full` (same rule as `facts_of`, `agents_chantier.rs:653`).
- `gate_files_are_full` (B2): with the repo's real `scripts/full-paths.toml` as base and `Gen=["crates/diff/**"]` in head, `zone_of` is `Full` for `crates/diff/src/zones.rs`, `checkout.rs`, `lib.rs`, `summary.rs`, `bounds.rs` and `scripts/full-paths.toml`; `crates/diff/src/rust/x.rs` is `Gen`.
Wrong case (T-2): ignore the base full-paths; `full_paths_win_over_zones_toml` fails. Remove one gate file from the list; `gate_files_are_full` fails.

## T-3 Linear glob
Brief: AC-3. File: `zones.rs` `glob`. Replace the two recursions by a DP over (pattern segment, path segment), O(|p|·|s|), and a two-pointer wildcard per segment. A trailing `/` in a pattern means "the files under that directory".
RED TESTS (`zones.rs`): `many_double_stars_are_fast`: pattern `"**/**/**/**/**/**/**/**/**/**/**/**/x"` vs path `"a/"` x 60 + `"y"` is `false` and returns in under 1 s (`Instant`). `many_stars_in_a_segment_are_fast`: `"*a*a*a*a*a*a*a*a*a*a*b"` vs `"a"` x 60 is `false` in under 1 s. `same_answers_as_before`: the existing cases of the file (`**` last needs one segment; `a/**/b` matches `a/b`; `?` stays in a segment) keep their literal expectations.
Added literals: `a/**/**/b` vs `a/b` is `true`; `**/**` vs `a` is `true`; `**/x` vs `x` is `true`; `"scripts/ci.d/"` matches `scripts/ci.d/10-fmt.sh` and does not match `scripts/ci.sh`.
Wrong case: keep the recursion; the two speed tests time out. Also treat `**` as one-or-more segments; the `a/**/**/b`, `**/**` and `**/x` cases fail.

Coder: B1 (Sonnet) T-1 and T-2; B2 (Haiku) T-3 (glob). The coder receives: this plan, `zones.rs` stubs with the new signatures, the three test files; a rule not to touch `scripts/lib/judge.py` (CI judge, `ci-change` is the pilot's).
