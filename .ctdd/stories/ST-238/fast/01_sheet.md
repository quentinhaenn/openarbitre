# ST-238, fast Verify: run only the tests the laws name

Light sheet. Design: `01_story.md` section 9 (branch `story/st-238-async-verify`). Tests are written and red; the code is a fresh session that changes no test.

## Need

`law.verify` runs about 3 000 tests to read 50. Running only the named ones must lose no guarantee: the verdict of a rule stays the same function of the same inputs, except that traces and interference of tests no law names are gone.

**Contract line, signed by the pilot on 2026-12-23:** `law/verdict/…` field `commands` now holds, per crate, `cargo test -p <crate> --no-fail-fast --color never [--features <f>] -- --list`, then, when a named test is listed, the same with `-- --exact <names>` (names sorted, each once). No field added or removed.

## Acceptance criteria

| # | Criterion | Test (`law_tests.rs` unless said) |
|---|---|---|
| 1 | A named test missing or renamed is `MISSING` | `a_named_test_cargo_does_not_list_is_missing_and_nothing_is_run` |
| 2 | A named test ignored is `MISSING`, "did not run", also when it is the only one | `an_ignored_named_test_alone_is_missing`, `ignored_check_is_missing_not_pass` (guard) |
| 3 | One name in two programs: one failure gives `FAIL` | `a_name_in_two_programs_fails_when_one_of_them_fails` (guard) |
| 4 | A name that could mean two tests in a `#[path]` module answers as today | `a_mounted_name_that_could_mean_two_tests_stays_missing`, `a_mounted_check_with_a_namesake_the_code_index_knows_keeps_its_verdict`, `a_check_in_a_path_module_is_matched_to_its_outcome` (guards) |
| 5 | No named test listed: the second command is not started | `a_named_test_cargo_does_not_list_is_missing_and_nothing_is_run` |
| 6 | A test of the crate that does not compile: `law_test_run_failed` | `a_test_no_law_names_that_does_not_compile_stops_the_verify` (guard) |
| 7 | A second command that starts no test program: `law_test_run_failed` | `serve_law.rs` `a_run_of_the_named_tests_that_starts_no_program_is_a_failed_run` |
| 8 | A failing test no law names changes no verdict and is not run | `only_the_tests_a_law_names_are_run_and_the_commands_say_so` |
| 9 | A trace of a test no law names does not count | `a_trace_of_a_test_no_law_names_is_not_counted` |
| 10 | `commands` hold the exact commands run | `only_the_tests…`, `the_commands_keep_the_declared_features`, `the_stored_record_names_its_time_and_its_commands` |
| 11 | A source changed between the list and the run: `revision_moved` | `a_source_changed_between_the_list_and_the_run_records_nothing` |

## Tasks

**T-1, `crates/cli/src/wiring/law.rs` (criteria 1-11).**

- `cargo_test`: take the harness arguments (`--list`, or `--exact <names>`) after `--`, and return the exit status with the merged output. Both commands go through it, so both get `Build::aim`, `LAW_HITS_DIR` and the features. Return (or build once) the command text from the same arguments, so that what is recorded is what ran.
- Listing: read `<name>: test` lines under the same `Running …` / `Doc-tests` prefixes as `test_lines` (share that prefix walk; do not copy it). A list command that exits non-zero is `law_test_run_failed`, with the tail (today's message). An exit of zero with no name is not an error.
- Selection, per crate, from the listed `(check id, runtime name)`: (a) every listed test whose id is a check of a spec; (b) for a check in a `#[path]` module (`mounts`, `mounted_name`, `index.files`), every listed test with the same last segment (`last`). The `--exact` names are the runtime names (no `tests::<file>::`).
- Why (b): `--list` does not say which tests are ignored, and `align` reads "ran" and "ignored" differently. Aligning on the list alone, or on the outcomes of one candidate only, can turn `MISSING` into `PASS`. With every namesake run, `align` keeps its code and gets the same inputs as today. It stays where it is, after the runs.
- No name selected: no second command.
- Second command: its exit status is not read (a failing test is non-zero). No `Running ` line at all is `law_test_run_failed`. An output with no `ok`/`FAILED` line is no longer an error (only ignored, or an abort: `MISSING`).
- Every early return keeps `remove_dir_all(hits)` and `build.close()?`. One `Build` covers both commands: `close` runs after the last one, so criterion 11 comes with it. Traces the list command could leave do not exist (it runs no test).

Nothing else changes: no new type, dependency, or edit of `crates/ctdd` or `law_build.rs`.

## Choices where the design is silent (stricter option)

- The list command's exit status decides "does not compile". A crate with no test at all is then `MISSING`, not `law_test_run_failed` (design table, last row).
- The list command is recorded too.

## Limits

- `--exact` matches the runtime name in every program of the crate, and rule (b) runs namesakes: such a test runs, and its traces count, as today.
- A test harness that does not know `--list` (`harness = false`) would stop the Verify. None in the workspace.
