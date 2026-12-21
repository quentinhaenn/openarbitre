# ST-206 PR 1: wrong cases tried (each restored afterwards)

| # | Break | Failing test |
|---|---|---|
| R1 | from review: dropped `--literal-pathspecs` | `git_floor::st206_canon_env_exact` (argv shape) only; behaviour covered since by fix 5 |
| R2 | from review: floor removed (any version accepted) | `st206_the_floor_refuses_below_2_45_0_and_junk_and_accepts_from_2_45_0`, `st206_the_refusal_id_is_git_unsupported`, `st206_git_2_44_on_path_refuses_every_read_and_names_the_binary` |
| R2b | from review: floor check skipped in `read_run` | `st206_git_2_44_on_path_refuses_every_read_and_names_the_binary` |
| R3 | from review: declared check removed from `call::execute` | 4 of 5 `gate_repo_reads` tests |
| R4 | from review: `--no-lazy-fetch` / `GIT_NO_LAZY_FETCH` removed | `st206_a_partial_clone_refuses_a_missing_blob_and_fetches_nothing`, `st206_canon_env_exact` |
| R5 | from review: `HYPHEN_VALUES` disabled | `st206_repo_file_refuses_with_the_contract_ids`, `st206_refusals_and_the_schemas_own_invalid_value` |
| R6 | from review: `READS` removed from `gate::needs_declared_repo` | none (F-4); the gate addition is now deleted |
| 1 | F-1: `git_binary` takes any `is_file` entry (no exec bit) | `reads::st206_the_binary_probed_is_the_binary_run` |
| 2 | F-1: `read_run` spawns `"git"` instead of the probed path | `reads::st206_the_binary_probed_is_the_binary_run` (relative `PATH` entry `.`) |
| 3 | F-2: `list_files_under` ignores `under` (whole tree listed, then capped) | `reads::st206_the_list_cap_counts_the_files_listed_not_the_whole_tree`, `st206_the_listing_keeps_regular_files_only_byte_sorted_under_a_whole_component` |
| 4 | F-6: `--literal-pathspecs` dropped | `reads::st206_a_name_that_looks_like_pathspec_magic_is_found_literally` (file named `:x`) |
| 5 | `declared()` skipped for a session principal in `call::execute` | `call_tests::st206_declared_in_execute::st206_a_session_is_refused_on_an_undeclared_repository_and_passes_on_a_declared_one` |

Session path: no shipped card lists `repo.file`, `repo.files` or `diff.excerpt`, so today `confined` answers first (`inbox-triager`: `triage_forbidden`, `planner`: `role_forbidden`; `dispatch_tests::st206_a_proven_session_of_a_shipped_role_is_refused_the_three_reads_by_its_card`). That test and row 5 together cover the session path; a future card listing the reads is covered by row 5.

Byte cap derivation (F-2): `MAX_LS_BYTES = 100 MiB` = 20 000 entries x (4 096-byte path + 64 bytes of metadata) = 83.2 MB, rounded up; over it the child is killed and the read is `list_too_large`.

## PR 2 (T-8, T-19, T-9), tried by hand on 2026-12-21

| # | Wrong case | Result |
|---|---|---|
| P2-1 | `attributes_guard`: an unreadable `info/attributes` treated as empty (`_ => Ok(())`) | red: `st206_an_unreadable_info_attributes_is_refused_not_treated_as_empty` (plus the 1-byte, canon_diff and linked-worktree tests, as the arm also covers non-empty) |
| P2-2 | `attributes_guard` reads `<root>/.git/info/attributes` instead of the common dir | red: `st206_the_common_git_dir_is_checked_from_a_linked_worktree` only |
| P2-3 | `segment` sorts on the lossy `block.path` | red: `st206_distinct_non_utf8_paths_sort_on_raw_bytes_and_never_collide` only |
| P2-4 | build script compares VALIDSIG field 3 (signing subkey) instead of the primary | red: `..._matches_the_primary_fingerprint_not_the_signing_subkey`, `..._accepts_a_maintainer_signature...` |
| P2-5 | build script verifies the `.tar.xz` instead of the `.tar` | red: `..._verifies_the_tar_not_the_compressed_archive`, `..._accepts...` |
| P2-6 | build script ignores the fingerprint (always true) | red: `..._refuses_a_valid_signature_by_another_primary_key`, `..._matches_the_primary...` |

The script tests use a fake `gpg` shim (real gpg is absent here); the real gpg path is not exercised until the real 2.45.0 run.

## PR 2 review fixes (2026-12-21)

| # | Wrong case | Result |
|---|---|---|
| R-1 | `segment` size floor compared to `usize::MAX` | red: `st206_long_paths_times_many_fragments_are_refused_before_the_ids_are_built` |
| R-2 | `attributes_guard` maps every error (GitUnsupported too) to `unsafe_attributes` | red: `st206_git_below_the_floor_is_git_unsupported_never_unsafe_attributes` |
| R-3 | `rev-parse` without `--no-lazy-fetch` | red: `st206_every_comparison_git_call_pins_no_lazy_fetch_and_no_replace_objects` |
| R-4 | `merge-base` without `--no-replace-objects` | red: `st206_merge_base_ignores_replace_refs` |
| R-5 | `build` without the length check of the 40-hex test | red: `st206_build_refuses_a_revision_that_is_not_40_lowercase_hex` |
| R-6 | common dir decoded lossily | red: `a_non_utf8_common_dir_is_kept_as_raw_bytes` |
| R-7 | read cap `take(cap+1)` replaced by `take(u64::MAX)` | red (2026-12-21, after the cap became observable): `st206_a_git_that_outputs_over_the_cap_is_killed_not_waited_for` (stub git writes 100 bytes then sleeps 30 s; cap 10; the read waited 30 s instead of cutting; also asserts the process is gone after the refusal) |
| G-1 | `build` keys from `Versions::of(&[])` instead of the analyzers run | red: `st206_the_key_follows_the_analyzers_that_run`, `st206_the_key_is_of_the_requested_base_not_of_the_merge_base` |
| G-2 | duplicate-name check disabled | red: `st206_two_analyzers_with_one_name_are_refused_before_any_runs` |

## Folded from #533 (path encoding), 2026-12-21

| # | Wrong case | Result |
|---|---|---|
| E-1 | `encode_path` writes lowercase hex (`%ff`) | red: the 5 path-id tests, incl. `st206_an_invalid_byte_a_literal_percent_sequence_and_a_real_fffd_never_share_an_id` |

## T-1 / T-7 report fixtures and types, 2026-12-21

| # | Wrong case | Result |
|---|---|---|
| F-1 | `Fields::finish` accepts unknown keys | red: `types_are_strict_about_keys_and_optionals_stay_absent` |
| F-2 | ex2 evidence range `1-7` on a 6-line file (one past the end) | red: `evidence_ranges_stay_inside_their_files` |
| F-3 | ex2 marker code renamed | red: `review_fields_are_explicitly_unavailable_until_b3` |
| F-4 | ex4 `reason: null` | red: 6 tests (decode refuses null), incl. `fixtures_hold_no_null_and_the_types_refuse_one` |
| F-5 | missing file, empty dir, extra file; id reused; unresolved fragment; wrong residual | red: the `wrong_case_*` tests (each runs its check on a broken input) |

## Row 10: partial clones refused, 2026-12-21

Wrong cases to run after the guard lands (each one breaks the code once, the named test must go red); results are filled in below.

| # | Wrong case | Expected red |
|---|---|---|
| P-1 | signal (a) check removed | `st206_signal_a_extensions_partial_clone_alone_refuses` |
| P-2 | signal (b) treats every `promisor` value as false | `st206_signal_b_a_remote_promisor_true_alone_refuses` |
| P-3 | signal (c) removed (only (b) kept) | `st206_signal_c_a_remote_partial_clone_filter_alone_refuses` |
| P-4 | signal (d) reads the work-tree `.git/objects/pack` instead of the common dir | `st206_signal_d_is_read_from_the_common_dir_of_a_linked_worktree` |
| P-5 | (d) matches the name lossily or with `contains` instead of the raw suffix | `st206_signal_d_a_non_utf8_promisor_name_refuses_and_a_near_miss_does_not` |
| P-6 | guard removed from `canon_run` only | `st206_signal_*` (canon_diff, section_count lines) |
| P-7 | guard removed from `build` only | `st206_signal_*` (`build` line) |
| P-8 | guard removed from `resolve_commit` | `st206_signal_*`, `hostile` reads scenario |
| P-9 | guard moved before `rev_safe` | `st206_a_malformed_revision_is_invalid_rev_before_the_partial_clone_guard` |
