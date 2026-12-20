# ST-201 (K0.3 F-ATLAS) - phase 8 review

Diff: `git diff origin/main...HEAD` (20 files, all new, `Gen`). Skills run: `reviewer`, `ponytail:ponytail-review`. Local run: `cargo nextest run -p anvil-agents --test fixture_atlas`: 16 passed, 2 ignored (child process, slow cargo test).

## Verdict: CHANGES REQUESTED (one major, minors; nothing blocking)

## Criteria coverage

| # | Criterion | Test | Fails when code is wrong |
|---|---|---|---|
| 1 | stable SHAs | `shas_are_stable_across_two_runs`, `shas_are_pinned_in_expected_file` | yes (pinned literals; lead: changed author name red) |
| 2 | hermetic | `generation_ignores_hostile_global_config` | **no, see R-1** |
| 3 | base tree and pinned lines | `base_tree_and_pinned_lines` | yes (lead: shifted share.rs line red) |
| 4 | law compiles, span | `proposed_law_has_one_unresolved_symbol` (span only; `compile --check` run by hand, recorded in `pr_body.md`) | span yes |
| 5 | S1 heads | `s1_h1_has_grace_tests`, `s1_h2_is_a_merge_...`, `main_adds_a_caller_of_can_share` | yes |
| 6-8 | PR shapes, heads | `pr33_one_is_one_hunk`, `pr33_two_...`, `h2_shrinks_...`, `h2_moved_...`, `h3_removes_...` | yes |
| 9 | parentage and refs | `head_parentage_refs_and_tips` | yes |
| 10 | PR #37 | `pr37_has_no_at_branch_and_base_main_head` | yes |
| 11 | expected.json | `expected_file_matches_generated_structure` | yes |
| 12 | wrong cases | listed in story; lead tried two | see below |

DA table (15 objections): all addressed in the sheet; objections 1, 2, 3, 5, 6, 8, 11 are visible in the code (no dependency, `h2_moved`, edit table, child process, full git recipe, copy with `[workspace]`). Objection 5 is implemented but ineffective, see R-1.

## Findings

### [MAJOR] R-1: hostile-config test cannot fail (criterion 2, DA 5/6)
`fixtures/mvp/atlas/mod.rs:117-122` (`env_clear()` + `GIT_CONFIG_*`), `crates/agents/tests/fixture_atlas.rs:200-230`. `Repo::git` calls `.env_clear()`, so `HOME`, `XDG_CONFIG_HOME` and the hostile `GIT_CONFIG_GLOBAL` the child passes are never seen by git. Wrong cases tried, all 16 tests stayed green: (a) delete the three `GIT_CONFIG_GLOBAL/SYSTEM/NOSYSTEM` lines; (b) delete `env_clear()` and those three lines (the hostile `GIT_CONFIG_GLOBAL` of the child is then inherited: `init.defaultBranch=trunk`, `commit.gpgsign=true`, ... yet the explicit `-b main`, `-c commit.gpgsign=false`, `--template=`, `-c core.hooksPath` flags and the env identity still win, so SHAs do not move). Either the test is hollow or the recipe is redundant: criterion 2 requires the env lines, so the test should be able to see them. Action: make the hostile config bite what the recipe protects, e.g. set `user.name`/`user.email`/`core.autocrlf`/`core.filemode` or `merge.ff=only` in the hostile file AND drop an explicit flag/env in the generator to show the test goes red, or document that `env_clear` is the guard and accept deleting the child test. Pick one; do not keep a test that survives deletion of the thing it names.

### [MINOR] R-2: criterion 4 half-covered by tests
`laws/sharing.spec` in sync (`anvil law compile --check`) is proved only by the hand-run in `pr_body.md`; no test fails if the base law or spec drifts. Acceptable for a fixture (the check needs the `anvil` binary, and DA 14 sequenced it as a T-2 gate) but say so in the PR body, and S-A5 PR 1 must re-run it.

### [MINOR] R-3: the two edits of commit 2e74f8c1 (judged)
1. `strip_prefix("ATLAS_SHA ")` -> `split_once("ATLAS_SHA ")`: legitimate. `--nocapture` output prefixes the line with `test child_prints_shas ... `, so the original parser dropped every line. Not a weakening: the comparison `child == sha_map(a)` is unchanged and still strict.
2. Removed the shared `CARGO_TARGET_DIR` fallback, now `copy.0.join("target")`: legitimate (a shared target made the base and `s1.h1` copies collide on the crate name `atlas`; D-5). Slower, ignored test only. Neither edit weakens an assertion.
Both are test files edited by the story session; the commit message says so. Acceptable per the tests-first-coder rule provided the PR body names them (it does not: add one line).

### [MINOR] R-4: `Tmp::new` shares a name by pid only
`fixture_atlas.rs:16-22`. Two tests with the same `tag` in one process would collide; tags are unique today, fine. No action.

### [MINOR] R-5: `h3_removes_the_change` mixes two shapes
`fixture_atlas.rs` (`h3_removes_the_change`): the 33_two part asserts only `changed_lines == [42]` and `hunk_count == 1`; it does not assert that line 51 is back to the base text (it does for `h1` vs `h2` line 51 inequality only). Add `assert_eq!(line(h3,51), line(base,51))`. Wrong case I would expect to survive: `h3` of `33_two` keeping the L51B edit would change `changed_lines` to [42,51] and fail, so it is in fact caught; this is a clarity nit only.

## Checks

- Hermeticity: temp dirs only, no network, `git` run with `env_clear`, fixed identity and dates (`EPOCH + 60*n`), `--object-format=sha1 -b main --template=`, `core.hooksPath=/dev/null`, no `set_var` (child process). Tests' own `git()` sets `GIT_CONFIG_*` only; read-only, fine.
- Full zone: no `fixtures/` entry or any changed path in `scripts/full-paths.toml` (grep: 0 hits). Nothing under `scripts/` or `.github/`. No `Cargo.toml` change, no new dependency (`serde_json` already in `anvil-agents`).
- `#![allow(dead_code)]` in `mod.rs` is needed by the `#[path]` include (consumers use subsets).
- Comments: short, one line what. No `why` essays in code. OK.
- `proposed_law` is written to `.git/atlas/`, outside any tree: matches "not committed".
- The `Atlas`/`Pr`/`S1` public API matches the story; no extra option or CLI.

## Wrong cases tried (this review)

1. Removed `GIT_CONFIG_GLOBAL/SYSTEM/NOSYSTEM` from the generator: all green (R-1).
2. Removed `env_clear()` and those three: all green (R-1).
Lead's cases (not repeated): shifted `share.rs` line red; changed author name red. Worktree restored, `git status` clean.

## What ponytail-review would delete

- `fixture_atlas.rs` `child_prints_shas` + the hostile test (about 55 lines), unless R-1 is fixed by making it bite: `delete:` nothing replaces it once `env_clear` is the documented guard.
- `named()` and `sha_map()` overlap (both map b0/main_head/s1 heads to names, `fixture_atlas.rs:76,95`): `shrink:` one function over `entries`, about -15 lines.
- `strs()`/`names()` one-liners (`fixture_atlas.rs:143,147`): `names` is a `Vec<String>` split on lines used 5 times; keep. `strs` keep.
- `mod.rs` `Pr.title`/`Pr.base` plus the structure test lines asserting them: used by consumers (S-A6); keep.
- `L51B` const: needed for the h2 of 33_two; keep.

net: -70 lines possible (-55 if the hostile test is deleted, -15 merging `named`/`sha_map`). Fixture lean otherwise.

## Resolution (story session)

- R-1 fixed: the hostile config now sets `i18n.commitEncoding`, which changes commit SHAs. Wrong case tried: removing `env_clear()` and the three `GIT_CONFIG_*` lines turns `generation_ignores_hostile_global_config` red (15 passed, 1 failed); restored.
- R-2: `anvil law compile --check` is run by hand (recorded in `pr_body.md`); S-A5 PR 1 re-runs it.
- R-3: the two test edits (child output parse, one target dir per copy) are named in the PR body.
- R-4, R-5: no action.
