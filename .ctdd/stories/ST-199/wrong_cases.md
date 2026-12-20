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

Every break turned at least one test red. Wrong-case runs used the lists of failing test names printed by the first four `----` lines.
