# Phase 8 review: ST-206 PR 2 (T-8 blocks, T-19 unsafe_attributes + build script, T-9 comparison)

**T-7 (model types) and T-1 (fixtures) are written, local, unpublished: the wording of the B.3 review-unavailable marker awaits the pilot. T-10 open (real git 2.45.0 run).** This review covers what exists. The real git 2.45.0 run (RG-56) is NOT done: `PINNED_FINGERPRINT` is empty until the pilot confirms the candidate, so the script fails closed and no build ran. That run is a merge condition.

Passes: (A) fresh reviewer (Sonnet), (B) Opus at medium on `blocks.rs`, `comparison.rs`, `lib.rs` only, (C) ponytail pass inside A. Nothing was run by the reviewers; the full `anvil-diff` suite ran separately (see PR body).

## Fixed in this PR
| From | Finding | Fix |
|---|---|---|
| A R-3 | script never required GOODSIG, accepted expired or revoked keys | GOODSIG required; EXPKEYSIG, REVKEYSIG, EXPSIG, KEYREVOKED refused (test) |
| A R-8, B F-6 | FIFO or device of length 0 passed `attributes_guard` | `is_file() && len == 0` (test) |
| A R-5 | RG-56 text described the abandoned `sha256sums.asc` flow | `02_specs.md` RG-56 amended to the `.tar.sign` flow; `04_plan.md` T-19 text still names sha256sums (stale, plan history) |
| (task) | sort on lossy path | sort on raw bytes (test, wrong case P2-3) |
| A R-11 | n/a | the relaxed test was restored with hand-computed literals; nothing weakened (A recomputed the 11 rows) |

## Fixed in the follow-up commit (2026-12-21)
B F-2 (size floor `sum(path_len x (fragments+2))` over the 8 MiB cap is `comparison_too_large` before any id is built); A R-1 / B F-4 (`git_unsupported` is no longer mapped to `unsafe_attributes`); B F-3 first half (git stdout read with a 256 MiB cap, over it `comparison_too_large`); B F-8 (`merge-base`, `rev-parse`: `--no-replace-objects --no-lazy-fetch`); A R-2 / B F-9 (40 lowercase hex checked in `build`, `invalid_rev`); B F-5 (common dir read as raw bytes on unix).
**Held:** B F-3 second half (`--raw -z` still prints the patch: bounded by the cap now, `--name-status -z` would need a parser change).

## Fixed in the third commit round (2026-12-21)
- B F-7 / (g): `build(root, base, head, analyzers)` derives the versions from the analyzers it runs; duplicate names refused (`segmentation_failed`, no new id). Tests: `st206_the_key_follows_the_analyzers_that_run`, `st206_two_analyzers_with_one_name_are_refused_before_any_runs`.
- R-7: the cap is a parameter (`canon_diff_capped`, `run_git_output`); `st206_a_git_that_outputs_over_the_cap_is_killed_not_waited_for` is red when `take(cap+1)` becomes `take(u64::MAX)`.
- B F-1: folded from #533 (injective `%XX` id encoding, literal-percent distinctness test); the contract row stays "proposed, signature pending" until the lead confirms.
- B note: key omission of git version and `resolved` stated next to the key in the contract.
- A R-4: real gpg and real 2.45.0 run, see the PR body.

## Open (not fixed here), for the pilot / next round
| Id | Sev | Finding |
|---|---|---|
| B F-1 | High | FIXED (see above). |
| (was) B F-1 | High | `Block.path` is lossy; occurrences are counted per lossy path, so `\xFF.txt`, `\xFE.txt` and a real `\u{FFFD}.txt` share one counter and a valid file's ids depend on an unrelated non-UTF-8 file. Needs an injective encoding for `not_utf8` paths: a contract decision (RG-21/48). Raw-byte sort and distinct ids between the two non-UTF-8 paths are done. |
| B F-2 | High | The fragment cap bounds counts, not bytes: a very long path times 20 000 fragment ids is built before the 8 MiB cap is checked. Estimate size before building or cap path length. |
| B F-3 | Med | git output is buffered unbounded; `section_count` adds `--raw -z` to a `-U0` command so the patch is read to count sections (add `--no-patch`). |
| A R-1, B F-4 | Med | `attributes_guard` maps `GitUnsupported` to `unsafe_attributes`; git below 2.45.0 is mis-reported. Map only `SegError::Git`. Needs a stub-git test. |
| B F-5 | Med | `--git-common-dir` decoded lossily: guard bypass for a non-UTF-8 absolute path (Linux). |
| B F-7 | Med | FIXED. Was: key built from the `versions` argument, not the analyzers that run; duplicates collapse. |
| B F-8 | Med | `merge-base` and `rev-parse` run without `--no-lazy-fetch`, replace-refs off, RG-49 env. |
| A R-2, B F-9 | Med/Low | `base`/`head` not checked as 40-hex inside `build` (caller duty RG-29; defence in depth). |
| B F-10, F-11, F-12; A R-6, R-7, R-9, R-10 | Low | type change counts as 2 sections vs 1 raw entry; double `\ No newline` marker; `GIT_OPTIONAL_LOCKS` is a fourth `GIT_*` variable; xz decompresses before verification (documented); gpg socket path length; hunkless `content` ignores modes; `rename to` without `from`. |
| A R-4 | Med | FIXED by the real run (PR body). Was: script tests use a fake gpg shim: VALIDSIG parsing is unverified against real gpg until the real run. |
| B note | | The key omits the git version and `resolved`: say so next to RG-27's `comparison_conflict`. |

## Ponytail
Nothing speculative in the diff. Optional: `Malformed(String)` plus `bad()`; one-line wrappers `Versions::of`, `size_reason`, `encode` (check PR 3b use); merge `canon_diff` and `canon_run`.

## Verdict
Approve with changes: F-1 and F-2 (High) need a pilot decision before merge of this Full zone; the rest can be a follow-up commit in this PR. Pilot review of the Full zones is required before merge.

## T-7 / T-1 round (2026-12-21)
Tests first (red, `report_fixtures.rs`), fresh Haiku coder for `model.rs`; the coder touched no test file (`git diff --name-only`); one table row (`src/limit.rs` new) was missing in the test's own `LINES` and was added by the test author. Not Full-zone files, no Full review. Not reviewed by a fresh reviewer yet: `model.rs` `from_value`/`to_value` (about 600 lines) and the fixtures.

## Round 3 (2026-12-21): row 10 guard and model.rs/fixtures (paused before fixes)

Opus (effort medium) on the partial clone guard, open:
1. High, cheap: `read_run_capped` does not set stdin to null (`include.path=/dev/stdin` blocks); add `.stdin(Stdio::null())`.
2. Medium: no wall-clock timeout on guard git calls (FIFO include); fix or `ponytail:` note.
3. Low: guard's `config --list` and `--git-common-dir` uncapped; use `read_run_capped` (1 MiB).
4. Low: signal (d) ignores alternates' pack dirs; fix or say "common dir only" in the contract.
5. Low: `read_tree`, `zone_files`, `tree_files`, `blob_at` (checkout.rs) read blobs unguarded; guard them or note the exclusion.
6. Low: `build` runs the guard again inside `canon_diff` and `section_count` (extra spawns).
7. Tests: `assert_served_everywhere` never checks `section_count` value; no test for include/worktree-config/bare-key/mixed-case signals.

Sonnet on model.rs and the 9 fixtures: no fixture/code mismatch (keys, counts, ranges recomputed). Open:
1. `Block.after` not serialized but in `PartialEq` (model.rs:49,311): decode(encode(b)) != b; compare on encode or drop from `PartialEq`.
2. report_fixtures.rs:496: key checked from report pins, not the comparison's own fields; add key-of-comparison assert.
3. Enumerations, `schema`/`contract` == 1 never tested.
4. `interpret_failed` reason and limit code in ex3 missing from RG-46 list.
5. Contract line 85 vs 89 disagree on limit entry shape (`{code,text}` vs `{analyzer,code,text}`).
6. report_fixtures.rs:138 `check_ranges` skips evidence without a range; :324 redundant `contains("null")`; :534 asserts a constant; `context_revision` never asserted; unused fields not round-tripped.
7. Cleanups: model.rs `side_v`/`status_v`/`unreadable_v`, `lists_of`/`texts_of` merge, `Comparison::to_value` impls, `Ok(x.clone())` repeats, `parse_fragment_id` reuse `side_of`, duplicate `LINES` table, pointless sort at report_fixtures.rs:136.

## Round 4 (2026-12-21): independent phase 8 on the Full files, closed

Opus at effort medium on `blocks.rs`, `comparison.rs`, `checkout.rs`, `lib.rs` (fresh agent, read-only, not the author), ponytail pass inside it. No High finding. Refusal order matches the contract. Verdict: approve with changes.

| Id | Sev | Finding | Disposition |
|---|---|---|---|
| N-1 | Med | `section_count` rename branch (`R`/`C` = 2 paths) untested: mutated to 1 it undercounts, silent bypass of the 300 cap | FIXED: `st206_section_count_steps_over_both_paths_of_a_rename` (301 with a rename first); mutant tried, red |
| P-2 | Low | guard reads (`config --list`, `--git-common-dir`) uncapped | FIXED: `guard_run`, 1 MiB, refusal `Git("config too large")` (not `list_too_large`); test red first |
| P-1 | Low | no wall-clock timeout (FIFO `include.path` hangs a call; crate-wide) | `ponytail:` note in `read_run_capped`; no timeout machinery in this PR |
| P-3 | Low | signal (d) ignores alternates | contract line added (common dir only) |
| P-4 | Low | `Batch`, `tree_entries`, `run` (older features: `diff.check`, summary) lack `--no-lazy-fetch` and the guard | follow-up PR, not B.1's four entry points |
| P-5 | Low | `build` runs the guards 3 times (9 spawns for 3) | held: perf only, refactor in PR 3b |
| N-2 | Low | stderr drained after stdout: deadlock above 64 KiB of stderr | held, covered by the same ceiling as P-1 |
| N-3 | Low | `merge-base` and attributes `rev-parse` lack `GIT_NO_LAZY_FETCH`/`GIT_TERMINAL_PROMPT` | held: the flag and the guard (run first) cover it |
| N-4, N-5 | Low | Debug names in `SegError::Git` text; weak `is_ok()` in `assert_served_everywhere` | held |
| Ponytail | | `run_git`, `common_dir_attributes`, three canon layers, `Versions::of`, one-line wrappers | held for PR 3b (check use first) |

Round 3 items fixed in this PR: stdin null (S-1), `Block.after` equality (S-2), report key from the comparison's pins (S-3). Open from round 3 Sonnet (model.rs/fixtures, not Full): items 3 to 7 (enumeration tests, RG-46 list, contract limit shape wording, test cleanups).
