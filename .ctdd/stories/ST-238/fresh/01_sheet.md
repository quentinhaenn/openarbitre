# ST-238: Verify builds what is on the disk

Light cycle, size S. **Design replaced on 2026-12-23** after the study the pilot asked for (`02_study.md`): the forced dates are gone. The pilot said yes on 2026-12-22 (A-06) on one condition, the proof of a real false PASS: T-1 gives it. The contract row stays to sign (#639). The defect, the options and the measures: `docs/decisions/verify-stale-build.md`.

## Need

Cargo compares dates, not contents. A source file replaced by an older one is not built again, its old test passes, and `law.verify` records PASS for code it never ran. T-1 reproduces it with the real action.

## Acceptance criteria

- AC-1 A source replaced by another content with an older date is built again: in a crate, in a dependency inside or outside the repository, in a vendored package.
- AC-2 Nothing changed: nothing is built. An ordinary edit: cargo's incremental build.
- AC-3 Freshness that cannot be shown builds again: no usable record, a build by someone else in the folder, a file added, removed or not named by the compiler.
- AC-4 A file that changes while the tests run: `revision_moved`, nothing recorded.
- AC-5 The checkout is never written; the build folder of the user is left alone.

## Design

`wiring/law_build.rs`: `Build::open` before the crates, `Build::close` after them. The rule is in `02_study.md`. `law_unwritable` when the folder cannot be prepared: an existing id, not a new one.

## Red tests (`wiring/law_tests.rs`)

Run on 2026-12-23 against the forced dates. "Red" failed there; the others guard a case the forced dates already covered.

| Test | |
|---|---|
| `a_dependency_outside_the_repository_is_built_again` | red: false PASS |
| `a_vendored_dependency_is_built_again` | red: false PASS |
| `a_source_written_while_the_tests_run_records_nothing` | red |
| `an_unchanged_tree_is_not_built_again_and_keeps_its_dates` | red |
| `a_busy_folder_is_left_and_the_config_moves_nothing` | written after the code: `serve_law` showed that a run must not wait for another |
| `a_source_replaced_by_an_older_file_is_built_again` | red on `main` (2026-12-22) |
| `a_build_of_another_checkout_in_a_folder_outside_is_not_taken` | guard |
| `a_build_folder_git_does_not_ignore_is_left_out` | guard |
| `a_build_by_hand_between_two_verifies_is_not_taken` | guard |
| `a_second_file_for_the_same_module_stops_the_verify` | guard |
| `a_file_a_build_script_reads_without_saying_so_is_seen` | guard |
| `a_file_older_than_any_artefact_and_a_failed_build_do_not_hide_a_change` | written after the code, for a bug of the prototype |

WRONGCASES
