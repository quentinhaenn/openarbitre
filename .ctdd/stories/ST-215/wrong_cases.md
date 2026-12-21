# ST-215 wrong cases

Each break applied to `run_in`/`read_stream`, `test(/claude_code/)` run, then restored.

| Behaviour | Break | Test that failed |
|---|---|---|
| Files are unlinked | `scratch` no longer calls `remove_file` | `output_goes_to_unlinked_files_never_listed_in_the_temp_root` |
| The daemon is never killed | KILL sent to the group after a normal exit | `a_daemon_that_keeps_writing_neither_blocks_nor_grows_the_answer` |
| Over the cap is an error | `len` clamped to `CAP` (silent truncation) | `an_answer_over_the_cap_is_an_error_not_a_truncation` |
| Cap boundary, exact | `len > CAP` became `len >= CAP` | `an_answer_of_exactly_one_mebibyte_is_returned_verbatim` |
| Cap boundary, +1 | `len > CAP` became `len > CAP + 1` | `an_answer_one_byte_over_the_cap_is_unreadable` |
| Missing binary stays `SpawnFailed` | spawn error mapped to `Unreadable` | `a_missing_binary_is_a_spawn_failure_not_unreadable` |
| Unwritable root stays `SpawnFailed` | file-creation error mapped to `Unreadable` | `an_unwritable_temp_root_is_a_spawn_failure` |
| Non-zero exit with short output stays `Done` | `Unreadable` when `!status.success()` | `a_failing_exit_with_short_output_is_done_not_unreadable` |

Read to EOF instead of fstat length: not a killable mutant. On a regular file EOF is only the current end, so the answer differs by a few bytes of a descendant's output; the design relies on fstat for determinism, and the 4096 bound in the writer test would not catch it. Recorded, not tested.

The last five tests were added after the pilot's cap decision and were green on first run (the implementation already met them), so each was proven by its break above.
