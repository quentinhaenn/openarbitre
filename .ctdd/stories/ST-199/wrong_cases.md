# ST-199 wrong cases tried

Each break was made in `crates/core/src/line_map.rs`, `cargo test -p anvil-core --test line_map -q` run, then reverted.

| Break | First failing test | Failed |
|---|---|---|
| (a) insertion vs Range end: `first >= hi` to `first > hi` | `insertion_after_line_1_with_range_1_1_is_after` | 2 |
| (b) After vs insertion at its line: `first < lo` to `first <= lo` (touch becomes before) | `after_touched_by_insertion_at_its_line_is_unmapped` | 3 |
| (c) carry sum ignores negative deltas (`h.d.max(0)`) | `after_shifts_with_hunks_before_it` | 4+ |
| (d) no tab cut in `---`/`+++` paths | `fixture_paths_patch_pins_the_tab_rule_and_unquoting` | 4+ |
| (e) drop the `P(h2) >= P(h1)+B1` order check | `overlapping_hunks_are_hunk_order` | 1 |
| (f) main_edit touch classified as before (`last <= hi`) | `copy_source_with_its_own_modification_uses_that_section_only` | 4+ |
| (g) accept `@@ -0,2 +1 @@`: drop `(a == 0 && b > 0) ||` in `hunk()` | `bad_hunk_headers_carry_their_line` | 1 |
| (h) `carry` unwraps the `u32` conversion (panic instead of `Overflow`) | `carry_beyond_u32_is_overflow`, `generated_diffs_never_panic` | 2 |

For (f) the fixture test was re-run after the arm merge: 6 tests fail, among them `fixture_carried_anchors_per_scenario`, `fixture_h1_and_h2_have_the_same_body_and_their_old_sides` and `fixture_renames_patch_matches_expected_json`; the first listed is a copy test. Every break turned at least one test red. Wrong-case runs used the lists of failing test names printed by the first four `----` lines.
