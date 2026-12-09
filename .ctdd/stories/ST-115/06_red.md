# ST-115: skeleton and red tests

Run: `cargo test -p arbitre-diff --all-features --no-fail-fast --test zones --test zones_st115 --test zones_summary --test summary --test extract_coverage`; `cargo test -p arbitre --test diff_summary` is green (38). Clippy `-D warnings` and fmt are clean on the stubs.

## Skeleton (stubs, `crates/diff/src`)
- `zones.rs`: `Zones::union` renamed `Zones::strictest(&self, &Zones)` (still concatenates: STUB), `Zones::with_full_paths(self, Option<&str>)` (STUB, returns self), `lowered(base, head, files) -> Vec<String>` (STUB, `[]`).
- `summary.rs`: `Summary.zones_lowered: Vec<String>`, key `zones_lowered` in `to_value`, `from_body` (absent = `[]`), `output_schema` (required), `from_report(.., zones, zones_lowered)`.
- `lib.rs`: `zones_at` uses `strictest`; `summarize` passes `&[]` as `zones_lowered` (STUB).
- Existing tests updated by the owner: `union` renamed in `tests/zones.rs`, `tests/extract_coverage.rs`; `from_report` call sites and the `zones_lowered` key in `tests/summary.rs` literals and `crates/cli/tests/diff_summary.rs` (case01).
- Changed meaning, owner-decided: in `tests/zones.rs` `strictest_of_base_and_head_cannot_lower_a_zone`, an undeclared base with a declared head `Gen` is now `[Full]` (was `[Gen]`), AC-1.

## Red (19 fail, with the stubs)
| Test | File | Wrong case it catches |
|---|---|---|
| strictest_of_base_and_head_cannot_lower_a_zone | tests/zones.rs | concat; undeclared side ignored |
| head_cannot_lower_an_uncovered_path | zones_st115 | concat |
| first_zones_file_in_a_pr_cannot_lower | zones_st115 | undeclared base = no opinion |
| deleted_zones_file_raises_to_full | zones_st115 | undeclared head ignored |
| full_paths_win_over_zones_toml | zones_st115 | list ignored |
| full_paths_survive_the_strictest_merge | zones_st115 | list dropped on merge |
| unreadable_full_paths_makes_everything_full | zones_st115 | bad list ignored, or non-Full key honoured |
| gate_files_are_full | zones_st115 | a gate file missing from `scripts/full-paths.toml` (data, B1) |
| lowered_lists_what_the_head_lowers | zones_st115 | `[]` always |
| lowered_sees_a_trimmed_full_paths | zones_st115 | `[]` always, or list read on one side only |
| many_double_stars_are_fast | zones_st115 | recursion (no answer in 1 s) |
| many_stars_in_a_segment_are_fast | zones_st115 | recursion |
| trailing_slash_means_the_files_under_the_directory | zones_st115 | trailing `/` as an empty segment |
| summary_zones_of_a_lowering_pr | zones_summary | concat, through `summarize` |
| base_tip_is_the_third_side | zones_summary | tip of `default_base` ignored when `--base` is given |
| zones_lowered_new_story_file | zones_summary | `[]` always |
| zones_lowered_trimmed_full_paths | zones_summary | `[]` always |
| head_full_paths_edit_is_ignored | zones_summary | list read on the head |
| base_full_paths_win_over_zones_toml | zones_summary | list not wired in `zones_at` |

## Pins (green now, must stay green)
head_cannot_lower_a_covered_path, head_can_raise, neither_declared_is_unrated, three_sides_chain (weak with concat: it bites only once sides are real), absent_full_paths_changes_nothing, lowered_ignores_a_pattern_under_a_stricter_one, zones_lowered_empty_when_raising, double_star_edges (`a/**/**/b` vs `a/b`, `**/**` vs `a`, `**/x` vs `x` stay true: `**` is zero or more segments), and the existing `glob_table_matches_the_judge`, `case*` tests.

## Deviations from `04_plan.md`
- `zones_lowered_new_story_file`: the plan's base `Std=["crates/**"]` lowers nothing, because inside one side the strictest covering pattern wins (`Std` beats the new `Gen`). The fixture is base `Std=["crates/other/**"]` (launcher.rs uncovered, so `Full`), head adds `Gen=["crates/agents/**"]`. `lowered_ignores_a_pattern_under_a_stricter_one` pins the plan's case as "nothing lowered".
- New tests live in `tests/zones_st115.rs` and `tests/zones_summary.rs` (not `zones.rs`/`summary.rs`/`base.rs`): no collision with the locked files.
- Trailing slash: `dir/` is `dir/**` (any depth, not the directory itself); owner decision, no plan literal.
