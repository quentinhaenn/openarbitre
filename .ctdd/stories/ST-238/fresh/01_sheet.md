# ST-238: Verify builds what is on the disk

Light cycle, size S. The pilot said yes on 2026-12-22 (A-06) on one condition, the proof of a real false PASS: T-1 gives it. The contract row stays to sign (#639). The defect, the options and the measures: `docs/decisions/verify-stale-build.md`.

## Need

Cargo compares dates, not contents. A source file replaced by an older one is not built again, its old test passes, and `law.verify` records PASS for code it never ran. T-1 reproduces it with the real action.

Found while reading: when the build folder is **outside** the repository, `law.verify` already runs `cargo clean -p` on the tested crates. That removes the programs of any other run in the same folder. The new dates do not replace it: two checkouts give the same artefact name to the same crate, so the clean stays.

## Acceptance criteria

- AC-1 A source replaced by an older file is built again, in any crate of the checkout.
- AC-2 Every file git lists or does not ignore gets the current date, and nothing else: no other worktree, no submodule, no ignored file, nothing that resolves outside the checkout (a linked file or folder), nothing in the build folder. A link that stays inside reaches its target, ignored or not.
- AC-3 A date that cannot be written: `law_unwritable`, which names the file. Nothing is built, nothing is recorded.
- AC-4 A verify refused before the tests changes no date.
- AC-5 removed: it dropped the clean, and another checkout's build in a shared folder then passed for ours.

## Design

- `wiring/law.rs`, `verify`: just before the loop over the crates, renew the dates of `repo::list(root)` (tracked and untracked, already without submodules and deleted files). The standard library is enough: `File::open`, then `set_modified`.
- Keep the `cargo clean -p` of the loop for a build folder outside the checkout. A build folder inside is skipped by the renewal.
- `law_unwritable` exists already, for a `.spec` or a hits folder that cannot be written. It has no row in `docs/contract/`: this adds a case, not an id.

## Red tests (`wiring/law_tests.rs`), all seen to fail on 2026-12-22

T-2 removed with AC-5: it required the clean to be gone.

| # | Test | Fails today because |
|---|---|---|
| T-1 | `a_source_replaced_by_an_older_file_is_built_again` | the verdict recorded for the commit is PASS: the old program ran. Control in the same test: the same broken file with today's date reads FAIL |
| T-3 | `a_date_that_cannot_be_renewed_refuses_before_any_build`, hits folder gone | the verify goes on |
| T-4 | `only_the_files_of_the_checkout_get_a_new_date`: linked file and folder outside, ignored file, link inside | no date changes; a file behind a linked folder is renewed |
| T-5 | `a_build_folder_git_does_not_ignore_is_not_renewed` | cargo's files get the date of the sources: the old program runs |
| T-6 | `a_build_of_another_checkout_in_a_folder_outside_is_not_taken` (the other build dated ahead) | without the clean, the other checkout's program runs |

Wrong cases tried, all caught: every link followed (T-4), a failed date ignored (T-3), tracked files only (T-3, T-4), dates renewed before the checks (AC-4, in T-4), the clean removed (T-6), the build folder renewed (T-5), only the last part of a path checked (T-4).

## Cost

One rebuild of our crates at each verify: 43 s and 48 s in two tries on a loaded Mac, against about 0 s today when nothing changed. The next build in the checkout is longer once.

## Limits left

A link to an old file outside the checkout; a `path` dependency outside the repository; an ignored file that the code includes.
