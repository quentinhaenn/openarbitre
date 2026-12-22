# Wrong cases — ST-207 PR 1a

Each break applied to `crates/diff/src/interpret.rs`, the named test run, then restored.

## Review fixes (this pass)

| Fix | Break | Failing test |
|---|---|---|
| F-1 | drop the `path: None` refusal for fragment/excerpt | `f1_a_fragment_or_excerpt_without_a_path_is_withheld` |
| F-2 | range allowed on an item with no own range again | `f2_v10_range_only_on_an_item_that_has_a_range` |
| F-3 | remove `to_lowercase` (review M6) | `deny_list_withholds_each_listed_path` (rows `.ENV`, `Secrets.TOML`, `.Git/config`, `ID_RSA`) |
| F-5 | drop the duplicate-id check at build | `f5_duplicate_item_ids_fail_the_build` |
| F-5 | `validate` on a request without `items` panics again (reported as V2 instead of V1) | `f5_a_request_without_items_is_invalid_not_a_panic` |
| F-7 | unchecked `a + n` cost sum | `f7_a_cost_sum_overflow_is_unknown_not_a_panic` |

Rule chosen for F-2 (V10 says "inside the cited item's own range"): a `range` is accepted only on an item that has one (`context_excerpt`), bounded by it; on any other item (fragment, rationale, memory note, cycle doc) it is `V10` at `...evidence[i].range`. A fragment has a `line`, not a range, so there is nothing to lie inside.

## From review (07_review.md, M1-M10)

| # | Break | Failing test |
|---|---|---|
| M1 | `.env` prefix -> exact `.env` | `deny_list_withholds_each_listed_path` |
| M2 | V5 fragment membership check removed | 5 tests (`v5_*`, `v12_a_withheld_fragment_cannot_be_cited`, record mapping) |
| M3 | request cap `>` -> `>=` | `the_request_cap_is_200_000_bytes` |
| M4 | floor dropped | `floor_raises_...`, `i1_obeyed_injection_...` |
| M5 | floor lowers non-`Full` decisions | `floor_raises_a_full_zone_decision_to_high_and_never_lowers` |
| M6 | `to_lowercase` removed | survived in review; now killed (F-3 rows) |
| M7 | V10 range bound skipped | `v10_range_lies_inside_the_cited_excerpt` |
| M8 | memory-note kind gate off | 2 policy tests |
| M9 | V11 size cap off | `v11_the_answer_is_capped_at_262_144_bytes` |
| M10 | `measured` check off | `v7_measured_is_absent_or_false` |

## Questions for the pilot

- **F-4, deny-list (signed, not changed).** The signed list misses `id_ecdsa` and `id_dsa` (real private keys), and a directory named `.env/` (`.env/prod`: only the basename is tested for the `.env` prefix). Proposal: match `id_` + anything except `.pub`, and test `.env` as a path component too. Needs the pilot's signature on the list.
- **`Outcome::Failed.offline`.** A red test (`interpret_record.rs::failed`) constructs the field, so the ponytail cut (derive it from `id == "ai_unreachable"`) was NOT made. Cut it with the pilot's go to change that test.

## RG-ST207-22 amendment (deny-list: `id_ecdsa`, `id_dsa`, `.pub`, `.env` component)

| # | Wrong case | Caught by |
|---|---|---|
| M11 | code reverted to the signed list (no `id_ecdsa`/`id_dsa`, no `.pub`, `.env` not a component) | `deny_list_withholds_each_listed_path` red on `id_ecdsa` before the change |
| M12 | `.env` removed from `DENY_COMPONENTS` only | `deny_list_withholds_each_listed_path` red on `.env/key` |

## PR 1b review fixes (07_review.md, F-1..F-13)

Each break applied once, the named test seen red, the file restored.

| # | Break | Failing test |
|---|---|---|
| F-1 | `paid_allowed` accepts any set value | `only_the_exact_step_number_allows_a_paid_step` |
| F-2 (M7) | `exit_status` branch removed | `a_success_envelope_with_a_non_zero_exit_is_exit_status_and_not_retried` |
| F-3 (M13) | non-canonical answer passed on | `a_hostile_envelope_lands_on_the_exact_failure_and_never_on_an_answer` |
| F-3 | `is_error` as a string (or absent) read as `false` (real bug, found by the table, fixed: anything but a literal `false` is an error) | same test, red before the fix |
| F-5 (M17) | directory mode `0o755` | `the_attempt_directory_is_mode_0700` |
| F-13 (M11) | `Drop` does not kill the group | `a_panic_while_the_guard_is_live_kills_the_group_and_removes_the_directory_in_time` (red in 3 s, no 300 s wait) |
| F-6 | version cache bypassed | `the_version_is_cached_per_process_across_adapter_instances` and the older once-per-binary test |
| F-9 | `env_remove` of the credentials dropped | `the_probe_command_removes_the_runners_credentials` |

Not exercised by a test: F-7 (drain joins bounded by 1 s; needs a descendant outside the process group, no portable `setsid` in the fake). Not changed: F-10 (`/usr/bin` stays on the probe `PATH`: `probe_env_holds_no_credential_and_no_real_path` pins `<bin>:/usr/bin:/bin`; step 0 is the real gate).

## Questions for the pilot (PR 1b)

- **F-4, retry on unreadable stdout (not changed).** Stdout that is not one JSON object is `Unreachable` and retried, also on exit 0 and also when non-empty (garbage, truncated, nested past 128 levels). A binary that printed something probably reached the API, so the retry can bill twice (bounded by 2 x 1.00 USD). Recommended: amend RG-ST207-28 to no retry when stdout is non-empty (map it to a non-retried failure, e.g. `no_envelope`); retry only on empty stdout or a non-zero exit with no envelope. One test either way; the adapter test `a_stdout_nested_past_the_parser_limit_is_no_envelope_and_retried` pins today's behaviour.
- **F-10, keychain CLI on the probe PATH.** `/usr/bin/security` is reachable from `probe_env`. Say so next to the keychain caveat in the PR body; step 0 decides. Dropping `/usr/bin` needs the pinned PATH assertion changed.

## PR 1b pilot decisions of 2026-12-21 (F-4, budget, F-10, gates)

Tests written first and seen red (11 red before the code, one stale test `the_directory_is_removed_after_exit_one_too` found by the coder and corrected by the story session). Each break applied once, the named test seen red, the file restored.

| # | Break | Failing test |
|---|---|---|
| W1 | retry guard `remaining_budget(&attempts).is_none()` removed (a no-envelope attempt retried again, exit 0 included: F-4) | `unreadable_stdout_with_exit_zero_is_never_retried`, `a_connection_failure_is_not_retried_because_its_cost_is_unknown`, `a_repeated_connection_failure_still_makes_one_attempt`, `no_envelope_at_all_is_unreachable_and_never_retried`, two more |
| W2 | unknown cost counted as 0 in `remaining_budget` | `the_remaining_budget_is_what_the_cap_leaves_and_never_a_guess` |
| W3 | `step0_verdict` accepts a report without `loggedIn` | `step0_passes_only_on_a_positive_not_logged_in_report` |
| W4 | step 1 not gated on `ANVIL_LIVE_NETWORK` | `the_gates_name_the_variable_that_is_missing` |
| W5 | steps 3 and 4 not gated on `ANVIL_LIVE_NETWORK` | `the_gates_name_the_variable_that_is_missing` |
| W6 | `/usr/bin` back on the probe `PATH` | `the_probe_path_is_one_directory_holding_only_a_link_to_the_binary`, `probe_env_holds_no_credential_and_no_real_path`, `the_fake_confirms_the_isolation_from_the_inside` |

Tests that pinned the old behaviour were rewritten, not bent around: `a_connection_failure_is_retried_once_and_the_second_attempt_succeeds` and `two_connection_failures_end_unreachable_after_two_attempts` (now one attempt), `no_envelope_at_all_is_unreachable_and_retried_once`, `a_stdout_nested_past_the_parser_limit_is_no_envelope_and_retried`, `the_directory_is_removed_after_exit_one_too`, `ai_adapter::cut_mode_ends_unreachable_after_one_attempt`. Deleted: `the_retry_is_skipped_when_under_a_second_of_budget_remains` (nothing is retried, so it could not fail).

Not exercised by a test: the budget string actually reaching a second attempt's argv (no fake can produce a retryable attempt with a known cost: no envelope means unknown cost). `argv_carries_the_given_budget_and_only_that_differs` and `remaining_budget` cover the two halves.

## PR 1b round 2 (2026-12-21): one attempt per run, soft budget, closed auth-status list, SKIPPED report

| Change | Break | Failing test |
|---|---|---|
| RG-ST207-15 one attempt | a second `confined` call when stdout is empty | `a_connection_failure_makes_exactly_one_attempt` (counter 2) |
| RG-ST207-17 soft budget | clip the attempt cost to 1 000 000 micro-USD | `a_spend_past_the_soft_budget_is_reported_as_it_is_and_the_answer_stands` |
| RG-ST207-19 closed list | accept any extra key again (open list) | `step0_passes_only_on_a_positive_not_logged_in_report` (rows `apiKeySource`, `tokenSource`, `somethingNew`) |
| RG-ST207-19 report | print a skipped step as PASSED | `a_skipped_step_is_never_counted_as_passed` |

Deleted with the retry design: `remaining_budget` and its table test, `argv(budget)` and its "only the budget differs" test, the `Flaky` fake and the tests built on it (replaced by `Exit1Conn` tests). Not tried: the `argv_is_the_literal_vector` pin already fails when `BUDGET_USD` changes (existing test).

## Wave 2, PR 2a (2026-12-22)

One change at a time on the source, suites `compose`, `carry` and `revision` run (only `compose` for the third), then restored.

| Wrong case | Test that fails |
|---|---|
| a quote is `declared` whatever its passage's role | `st207_only_a_whole_passage_in_its_own_role_is_declared` |
| any substring counts as a quote (cuts a "not") | same |
| an observation without lines counts as fully cited | `st207_an_observation_without_fragments_is_never_addressed` (survived at first; the test was extended) |
| a decision is kept without comparing its evidence revision | `st207_identical_code_with_new_evidence_does_not_keep_its_text` |
| a cited line is followed by its rank in the block | `st207_a_decision_on_part_of_a_block_never_slides_to_a_line_it_did_not_cite` |
| two empty texts count as the same text | `st207_two_unrelated_additions_at_one_point_do_not_match` |
| callers left out of the evidence revision | `st207_a_new_caller_or_a_raised_zone_changes_the_revision_of_identical_code`, `st207_identical_code_with_new_evidence_does_not_keep_its_text` |

## PR 2b (2026-12-22)

Each was tried alone, made at least one test fail, and was restored.

- Stored report: id without the predecessor; base key without the sources; comparison never kept; withdrawn ids not counted; unknown key accepted.
- Action: `current` moved after a late result; `already_interpreted` skipped; `ai_for_in` ignoring its list; request left in the run record; the caller's `forge` kept; `taken` empty; no `started` record; no carry at a new head.
- After the review: no check that `current` moved; restore of withdrawn decisions only; no run record when storing fails; `with_forge` not called; `ai: None` in the dispatch; every failure treated as not sent; `unavailable` moving `decided`; a report's own comparison ignored.
- Display: alert on a claim of the model; quote equal to the text shown twice; a hidden character left out; "no stated role" first.
- After lot 2: "changed lines" said without "those of cycle documents included".
