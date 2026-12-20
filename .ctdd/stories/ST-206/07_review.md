# Phase 8 review — ST-206 PR 1 (repository reads)

Scope: `git diff origin/main...HEAD -- crates docs/contract` on `story/st-206-facts-evidence` (commits `f8572f3e`, `88487a28`, `179f81c9`). Two passes: (A) correctness against `02_specs.md` RG-ST206-1 to 14, 43, 47 duty 7, 49, 50, 54, 57; (B) ponytail (what to delete).

Runs (`CARGO_TARGET_DIR=target-b`, git 2.56.1): `anvil-diff` binaries `reads`, `git_floor`, `read_tree_st119`: 41/41 green. `anvil` binaries `repo_reads`, `gate_repo_reads`, `diff_excerpt`: 20/20 green. `cargo fmt --check` clean. `st206_the_partial_clone_refusal_holds_on_a_real_git_245` skipped (no `ANVIL_TEST_GIT_245`): allowed for PR 1, RG-56 gates PR 2.

## Verdict

**Approve with fixes.** No blocker. The security core holds and is tested: one shared door (`call::execute`) refuses an undeclared repo on CLI, serve and MCP-without-session before `rev` is read; rev and path injection are closed (strict `rev_safe`, `--end-of-options`, byte-equal entry match); no filter, textconv or attribute runs; no lazy fetch; the floor refuses 2.44 and accepts 2.45.0. Fix F-1 to F-3 before merge; the rest can ride along or follow.

## Findings

| Id | Sev | Where | Finding | Fix |
|---|---|---|---|---|
| F-1 | Medium | `crates/diff/src/checkout.rs:309-322`, `:328` (`read_run`), `crates/diff/src/repo.rs:17` | The binary probed is not the binary run. `git_binary()` picks the first `PATH` entry with `is_file()` (no exec-bit check, relative entries made absolute against the parent cwd); `read_run` then spawns `Command::new("git")`, resolved by `execvp`, which skips non-executable entries. A non-executable `git` early on `PATH`, or a relative `PATH` entry, makes the diagnostic (RG-54 "the git binary used") name one binary while another runs, and the floor guards the wrong one. | Make `git()` (or `read_run`) spawn `git_binary()?.path`, so the probed path is the run path by construction. |
| F-2 | Medium | `crates/diff/src/checkout.rs:430-441`, `crates/diff/src/reads.rs:187-197` | `MAX_LIST` is applied to the whole tree before `under` filters it: on a repo with more than 20 000 files, `repo.files {under: "small/dir"}` is `list_too_large` although it would list a handful. RG-9 says "more than 20 000 listed files"; the code counts files not listed. Untested either way (the boundary test only uses `under: ""`). | Filter by `under` first, then cap; or pass `under` to `ls-tree -r <oid> -- <under>` (literal pathspec already on). Add one test: 20 001 files, `under` naming 1, listed. If the whole-tree cap is intended, write it in RG-9 and the contract doc. |
| F-3 | Medium | `docs/contract/ST-206.md:19`, sign-off table `:40-49` | The flat `start`/`end` inputs of `diff.excerpt` amend RG-ST206-11 (`range: {start, end}`) but have no row in the sign-off table: the pilot signs rows, so this contract change would go in unsigned. Same for R-6 wording: "module `repo` off by default" does not cover `diff.excerpt`, which is on whenever `diff` is enabled. | Add a row "RG-11 input shape: flat `start`, `end`" (amends RG-11). Say in R-6 that `diff.excerpt` follows module `diff`. |
| F-4 | Low | `crates/cli/src/serve/gate.rs:257-258` | The gate addition (`READS` in `needs_declared_repo`) is unobservable: removing it leaves all 20 CLI tests green (wrong case 6). The shared door already refuses on the pilot route. RG-12 asks for both, but the gate copy is a second check on a different source (session-filtered `project.list`) with its own `same_dir`. | Either drop it (amend RG-12: the door is the check) or keep it and add one test that only it can fail. Prefer dropping. |
| F-5 | Low | `crates/cli/src/wiring/repo.rs:23-51`, `crates/cli/src/serve/gate.rs:260-263`, `crates/cli/src/wiring/anvil_memory.rs:149` | Third copy of "same directory by canonical path": `declared` inlines its own canonicalise-and-compare next to `memory::same_dir` and `gate::same_dir` (two slightly different fallbacks already). AGENTS.md: three copies call for one helper. | `declared` uses `memory::same_dir` (its text fallback is harmless: an existing-but-uncanonicalisable path then fails `repo::root` as `not_a_repository`). Delete `gate::same_dir` in favour of the same helper, in this PR or a boy-scout follow-up. |
| F-6 | Low | `crates/diff/src/checkout.rs:328`, test `crates/diff/tests/reads.rs:261` | `--literal-pathspecs` is guarded only by the argv-shape test `st206_canon_env_exact`: the byte-equal filter in `entry_at` already rejects `:/AGENTS.md`, `*.md` etc., so the behaviour test stays green without the flag (wrong case 1). The flag matters only for finding a file whose literal name looks like magic. | Add a positive case: commit a file literally named `:(top)x` (or `:x`) and assert `entry_at` finds it. Then the flag is defended by behaviour, not by argv text. |
| F-7 | Low | `crates/diff/src/checkout.rs:~368-372` (`resolve_commit`), `:~412` (`read_at`) | Error collapsing hides causes: any git failure in `resolve_commit` (dubious ownership, corrupt repo, not a repository) becomes `invalid_rev`; any failure of `cat-file -s` becomes `object_not_local`. A pilot seeing `invalid_rev` for `refs/heads/main` on a `safe.directory`-refused repo will look in the wrong place. | Map only "unknown revision / needed a single revision" to `invalid_rev` and "could not get object info / missing" to `object_not_local`; anything else `repository_unreadable` with the stderr line. |
| F-8 | Low | `crates/cli/src/wiring/repo.rs:23-51` | TOCTOU: the declared check canonicalises `repo`, the reads then use the raw input path. A symlink swapped between the two points the read elsewhere. Local, single-pilot threat: note only. | Pass the canonical `top` on to the read (e.g. replace `input.repo` with it), which also removes a second `canonicalize` later. |
| F-9 | Nit | `crates/diff/tests/read_tree_st119.rs:100` | The PR edited this test and left its remaining assertion, `checkout.contains("--batch")`, which asserts on source text (rejected by AGENTS.md "Tests must be able to fail"). Boy-scout: the PR touched it. | Delete the source-text test (or the file's guard function) rather than leave a comment explaining the relaxed half. |
| F-10 | Nit | `crates/cli/src/cli/mod.rs:69, 89-93` (`HYPHEN_VALUES`) | Not in the plan. Safe: keyed by `(action, property)`, so no other action's options change; tested (wrong case 5). Only side effect: `--rev --path x` takes `--path` as the rev value, which then fails `invalid_rev` or a missing required option: no widening. `--rev=-x` would already work without it; it exists so the CLI shows `invalid_rev` like the other surfaces (RG-1 example). Keep; mention it in the PR body as an unplanned change. | PR body line. |

Checked and fine: `rev_safe` (hex lower-case, non-zero; refs prefixes, charset, no `..`, no empty component, 200 cap) plus `--end-of-options` and `^{commit}`; `ls-tree`/`cat-file` only receive resolved oids; `git()` strips every `GIT_*` and sets `GIT_ATTR_NOSYSTEM`, `GIT_CONFIG_NOSYSTEM`, null global config; `cat-file blob` runs no filter (hostile-config test green); cap checked on `cat-file -s` before reading, inclusive; `classify` order (extension, then UTF-8 without NUL); base64 vectors; excerpt bounds and 2000-line window; `side` echoed only; declared check before `rev`, fail closed on a store error; `not_a_repository` for a declared non-top-level; `CARDS` lists none of the reads; the probe runs once per process (stub-counted).

## Wrong cases tried (each restored with `git checkout`)

| # | Broken | Tests that went red |
|---|---|---|
| 1 | Dropped `--literal-pathspecs` from `read_run` | `git_floor::st206_canon_env_exact` only (argv shape); every behaviour test stayed green — see F-6 |
| 2 | Floor removed (`Some(_) if success`, any version accepted) | `st206_the_floor_refuses_below_2_45_0_and_junk_and_accepts_from_2_45_0`, `st206_the_refusal_id_is_git_unsupported`, `st206_git_2_44_on_path_refuses_every_read_and_names_the_binary` |
| 2b | Floor check skipped in `read_run` (`git_binary()?` commented) | `st206_git_2_44_on_path_refuses_every_read_and_names_the_binary` |
| 3 | Declared check removed from `call::execute` | `gate_repo_reads`: `..._refused_on_every_path_before_rev_is_read`, `..._no_declared_project_at_all_...`, `..._not_a_top_level_is_not_a_repository`, `..._does_not_open_a_sibling` (4/5) |
| 4 | `--no-lazy-fetch` and `GIT_NO_LAZY_FETCH` removed | `reads::st206_a_partial_clone_refuses_a_missing_blob_and_fetches_nothing`, `git_floor::st206_canon_env_exact` |
| 5 | `HYPHEN_VALUES` disabled (`allow_hyphen_values(false)`) | `repo_reads::st206_repo_file_refuses_with_the_contract_ids`, `diff_excerpt::st206_refusals_and_the_schemas_own_invalid_value` |
| 6 | `READS` removed from `gate::needs_declared_repo` | **none** (20/20 green) — see F-4 |

## Ponytail cuts

1. `serve/gate.rs:258`: drop `|| READS.contains(...)` (F-4): the shared door is the check; the gate copy is untested and reads a different project list.
2. `repo.rs:23-51`: replace the inline canonical compare with `memory::same_dir`; delete `gate::same_dir` (F-5). Three copies to one.
3. `reads.rs:171`: `read_file` calls `rev_safe` and then `resolve_commit`, which calls it again: drop the first call.
4. `reads.rs:187-197`: check `valid_path(under)` before listing the whole tree, not after (cheap refusal first; also part of F-2).
5. `read_tree_st119.rs:100`: delete the source-text assertion instead of commenting its relaxed half (F-9).
6. `diff_read.rs:123-128`: `int()` duplicates the `Schema::Integer` literal also spelled out in `repo.rs:~110`: one `int` helper in `foundation` or inline both; minor.

Nothing else to cut: `base64` (ten lines, no crate) and `parse_git_version` are the minimum for their rules; `GitBinary` is needed for RG-54's diagnostic.

## Fixes

Applied in `fix(ST-206): PR 1 review fixes`; breaks in `wrong_cases.md`.

- F-1: `git_binary` takes the first executable `git` on `PATH` (as `execvp` does) and `read_run` spawns that exact path (`repo::git_prog`).
- F-2: `list_files_under` lists with an `ls-tree` pathspec so `MAX_LIST` counts listed files; the whole-tree output is capped at `MAX_LS_BYTES` = 100 MiB (derivation in `wrong_cases.md`); `valid_path(under)` runs before listing.
- F-3: sign-off rows added to `docs/contract/ST-206.md` (RG-11 flat inputs, RG-12 gate, R-6 note and question), still proposed.
- F-4: `serve/gate.rs` reverted to `origin/main`. F-5: `repo::declared` uses `memory::same_dir` (the `gate::same_dir` copy stays: gate.rs is Full and its caller is pre-existing). F-6: behaviour test with a file named `:x`.
- Ponytail: duplicate `rev_safe` in `read_file` dropped (a bad path and a bad rev together now answer `path_absent`), one shared `int` schema helper. Not touched: F-7, F-8, F-9 (`read_tree_st119.rs` off limits), F-10.
