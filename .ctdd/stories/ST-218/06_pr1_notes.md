# ST-218 PR 1 notes (skeleton and red tests)

## Exclusion-list measurement (RG-ST218-13, 2026-12-21)

Both listed tests were run INSIDE a git checkout, with nothing committed changed: the old `tmp()` reads `std::env::temp_dir()`, so `TMPDIR=<dir inside the main checkout>/mtmp/ cargo nextest run -p anvil --all-features --test diff --test agents_exec -E 'test(a8_...) | test(a_copy_git_...)'` (`git -C $TMPDIR rev-parse --show-toplevel` succeeded). Control run with the default `TMPDIR`: both pass.

| Test | Inside the checkout | Result |
|---|---|---|
| `diff.rs:197` `a8_module_off_outside_repository_and_subdirectory` | FAIL | `support/mod.rs:80` "no hang": `anvil diff check` found the outer repository and did not finish within the 10 s bound (instead of exit 3, "not inside a git repository") |
| `agents_exec.rs:491` `a_copy_git_cannot_read_decides_nothing` | FAIL | `left: "gesture_revision_stale"`, `right: "gesture_copy_unreadable"`: git climbed past the garbage `.git/HEAD` to the outer repository |

Neither entry can be dropped: both fail inside a checkout. The list is unchanged.

## Skeleton state (what is red, what is not)

- `Drop` of `Tmp` is empty; `tmp_guard` and `make` are the amendment's final text; `outside_repo_in` has no ancestor check; `scripts/check-tmp-guard.sh` prints nothing and exits 0.
- Red for the drop: `removes_the_tree`, `removes_after_panic`, `does_not_follow_symlinks`, `names_are_unique_across_threads`, `a_scope_leaves_no_directory_behind`, `the_outside_guard_has_no_repository_ancestor_and_is_removed_on_drop`.
- Red for the ancestor check: `the_outside_check_fires_inside_a_repository`.
- Red for the detector: `the_detector_flags_every_category_with_its_line`, `the_allow_list_silences_only_its_function`.
- Green on the skeleton (they pin behaviour the skeleton already has, or can only fail on a wrong implementation): `a_guard_lies_under_cargo_target_tmpdir` (wrong case c), `never_deletes_a_preexisting_directory` (a `create_dir_all` without the `AlreadyExists` branch fails it), `a_sibling_with_the_same_prefix_survives` (wrong case d), `drop_after_manual_removal_does_not_panic`, `drop_with_an_undeletable_entry_does_not_panic`, `the_guard_derefs_to_a_path_and_prints_its_name`, `the_exclusion_list_names_the_two_tests`, `the_detector_is_silent_on_clean_code_and_skips_fixtures_dirs` (the last passes on the stub, it fails a detector that flags clean code or scans `fixtures/`).

## For the coder

- Detector contract: `scripts/check-tmp-guard.sh [--list FILE] [--allow FILE] DIR...`, output `file:line: category: text` sorted by file then numeric line, exit 1 when non-empty; categories `chained`, `discarded`, `moved`, `returned`, `outside-unlisted`, `outside-missing`; lists are `file::function reason` (first token is the key, `#` comments); prunes directories named `fixtures`; rule (e) ignores files under `support/`; rule (d) flags a call in a function whose `->` type has no `Tmp`; rule (c) is line-based (`spawn(`/`move |` with a guard call on the same line, or a struct field other than `_dir` initialised by a guard call). Expected output on `crates/cli/tests/fixtures/tmp-guard/` is the literal list in `tmp_guard.rs`.
- Real scans will flag `support/agents.rs::ctx_bare` (returns a `Ctx` that holds the guard): add one `scripts/tmp-guard-allow.txt` line for it (key `agents.rs::ctx_bare`), or accept `Ctx` in the rule-(d) type test.
- Slow filesystem note: `never_deletes_a_preexisting_directory` makes 512 filesystem operations, about 11 s on this machine's temp location (about 20 ms per operation), a property of the machine, not of the code.

## Deviations from the plan

- `outside_repo_in(root, tag)` is public (`tmp_outside_repo` is its one-line wrapper) so the fixture test can use a private root without touching the process environment.
- `ctx_bare` moves to `tmp_guard` and `Ctx` gets `_dir: Tmp` in PR 1 (needed to hold the guard in `ctx_bare_in`), so `agents_exec.rs:491` uses `ctx_outside_repo("git")` in PR 1 (one line, file already Gen in `zones.toml`); the other `agents_*` tests now run under `CARGO_TARGET_TMPDIR`.
- `conformance.rs` `fresh`/`copy` are NOT changed in PR 1: their 10 callers must change with them, so they go in the batch that owns them (the plan allows this).
- `a_scope_leaves_no_directory_behind` makes 30 live guards plus one that panics inside `catch_unwind` (30 live after the unwinding, 0 after the scope).
