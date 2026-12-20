# ST-200 — Devil's advocate review of the plan (light cycle, K0.2, fixture F-476)

Independent read of `01_story.md`, `zones.toml`, `state.json` against AGENTS.md, `light-cycle.md`, `tests-first-coder.md`, CONTRIBUTING.md (judge, zones), `scripts/ci.d`, `.github/workflows`, `crates/diff/src/{repo,checkout}.rs`, scenario S3, decision-diff 04-architecture (examples 1, 2, 5) and RB-B6. Claims below were checked with real git commands in a scratch directory (`.../scratchpad/da`), not by reading.

## Verdict

**GO WITH CHANGES.** The light cycle is justified and the design is sound: I reproduced the pinned numbers (8 hunks plain and hostile, 6 for plain `-U0` under hostile config, header without `a/`, numstat of AC-3, `h2 = 55109469…`, `h3 = d208152e…`, `tree(main) = 318daf56…`, empty `git diff main h3`, clone in 36 ms). One major objection (SHA determinism leaks the machine's Git config) must be fixed before T-2; the rest are amendments to the brief, none requires the full cycle.

## Light-cycle qualification: holds

- Size M, no `src/`, no `Cargo.toml` change (`crates/diff/Cargo.toml` has no JSON dependency and none is added).
- `zones.toml` parses (checked with `tomllib`): three `Gen` patterns, all new files, so no "lowers an existing `.rs` zone" case. Nothing under `scripts/`, `.github/`, `.anvil/`: the judge does not fire, no `ci-change`.
- Mutation gate uses `--in-diff` (`50-st01-mutation.sh`): a test-only diff has no mutants. Q-5 is right.
- `10-st01-tests.sh` runs `cargo test --workspace`: the new test runs in CI. No lint in `60-st02-lint.sh` forbids `todo!()` in a skeleton, `include_str` or fixtures.
- No path restriction on `crates/*/tests` found. Not frozen contract, not authorization/presence/executor.

## Objections

### 1. MAJOR — Synthetic SHAs depend on the machine's Git config; the brief sets only author/committer env

Evidence: I built `h2`/`h3` with exactly the brief's plumbing and env. With a clean config I get the pinned ids. With a global `[i18n] commitEncoding=ISO-8859-1` (and `commit.gpgsign=true`, no failure) the same commands gave `h3 = 08203930…` and `h2 = 5860ada4…`: an `encoding` header is added to the commit object. A pilot or agent with such a setting (or `GIT_COMMITTER_*` leftovers, `GIT_CONFIG_*`, `core.*`) gets red AC-6 and AC-7 on a correct generator, and T-2 would "fix" it by editing the pinned ids. The brief's own `repo.rs::git` convention is cited for the tests but not required of the generator.

Change requested: every `Command` the generator spawns (clone, update-ref, read-tree, hash-object, update-index, write-tree, commit-tree, config) starts from `env_clear`-equivalent hygiene: remove all `GIT_*`, set `GIT_CONFIG_NOSYSTEM=1`, `GIT_CONFIG_GLOBAL=/dev/null`, then the author/committer variables. Say so in T-2's brief and add one wrong case: run the build with a hostile `GIT_CONFIG_GLOBAL` (commitEncoding) and require the same ids. Same hygiene for the test-side `git` runs of AC-3 to AC-5: `eval_support::git` neutralises nothing (it only passes `-c user.*`), so a global `diff.renames`/`diff.algorithm`/`diff.context` changes "plain" counts. T-1 says the pinned runs neutralise; make it explicit for the numstat and `-U0` runs too, with one private helper in `f476_support`.

### 2. MAJOR — The hostile configuration proves only one of its four knobs

Evidence, under the hostile config, on `main..h1`: no flags → 6 hunks; `--inter-hunk-context=0` alone → 8; `--diff-algorithm=histogram` alone → 6; all four algorithms (default, minimal, myers, histogram) give 8 once the context is 0. The change contains no rename, so `diff.renames=false` is unobservable. `diff.noprefix` is observable only in the header text, which AC-4 does not assert (AC-5 asserts the `no a/` header on the *unpinned* command only). So S3-V1 "still 8 blocks and 39 changed lines" cannot fail for a B.1 that forgets `--diff-algorithm`, `--find-renames` or the explicit prefixes. A fixture whose point is "hostile configuration is an automated counterexample (RB-M2)" should be able to fail for each pinned flag it claims to cover.

Change requested: (a) strengthen AC-4 so the pinned run's literal output is compared, not only the count: put in `expected.json` the eight hunk headers I obtained (`@@ -0,0 +1,6 @@`, `-44 +44`, `-55 +55`, `-2 +2`, `-6 +6`, `-353,8 +353,4`, `-68,2 +68,2`, `-71,8 +71`) and the `diff --git a/<path> b/<path>` lines (this also pins `--src-prefix/--dst-prefix`); (b) state in the story, as a known limit, that `diff.algorithm` and `diff.renames` are not exercised by this change (do not claim S3-V1 is fully covered by K0.2); (c) if the pilot wants them covered, one extra synthetic head with a renamed file is a separate unit, not this one. Option (a) is cheap and kills the cases above for prefix and context.

### 3. MAJOR — "Empty working tree" is compatible with B.1's reads but leaves a repository that looks fully deleted, and with leaked future refs

Verified: `repo.file`/`diff.excerpt` read git objects (XR-17: `checkout::tree_files`/`blob_at`; `read_tree` uses `ls-tree` + `cat-file --batch`), so reads work. But:

- `git status --short` in the scratch lists every tracked file as `D` (index empty). `repo.rs::list` (`ls-files --cached --others`, then `symlink_metadata` on disk) returns an empty list and `read_file` reads the disk. Any B.1/C.3 code path that still uses `repo::list/read_file` (the existing `anvil diff check` flow does) or a "clean working tree" precondition sees an empty or dirty repository. The story asserts "B reads blobs, never the disk" as a design fact but no AC checks it.
- `git clone --shared` also copies the source's current branch and **all tags** (checked: a clone of this worktree has `story/st-200` and the tag set). After `update-ref main <base>` those refs still reach the future of the repository (#495 and later). `git log --all`, `for-each-ref`, "main tree"/"origin" detection in `checkout.rs`, or a merge-base against a stray ref can see them. The brief only removes `origin`.

Change requested: (a) after clone, delete every ref except `refs/heads/main` and `refs/heads/pr-476` (`for-each-ref` + `update-ref -d`; drop `packed-refs` entries) and add an AC: `git for-each-ref` equals exactly those two refs; (b) add one AC that the scratch supports the B read path with no working tree: `git cat-file -p <h1>:.ctdd/stories/ST-04/02_specs.md` line 205 contains "subsets" and `git diff main h1` works (cheap, and it is exactly what B.1/S3 step 5 needs); (c) record in the story, for B.1's plan, that `repo::list`/`read_file` return nothing on this fixture, so B.1's comparison and `repo.file` must go through the tree readers; if the B.1 plan wants the disk path, the generator gets an optional `git read-tree -u`-style materialisation, decided there. Not worth building now.

### 4. MAJOR (process) — Dependence on this repository's own history is a single point of failure for a fixture meant to live for the whole MVP

Verified: a `--depth 5` clone lacks `87f4fefe` (so the AC-1 panic is real and reachable: shallow CI jobs, fork PRs without fetch-depth 0, `cargo mutants --copy-vcs` copies `.git` so it is fine). `ci.yml`, `diff-check.yml`, `judge.yml` use `fetch-depth: 0` where tests run, good. The unaddressed risk: a future history rewrite. The pilot's rule is "nothing to save before users, nuke and rebuild", so a rewrite is plausible; `2ee6b939` and `87f4fefe` are reachable only from `main`; the clone then panics for everyone and C.3/S3 lose their data with no record of where the content went.

Change requested (smallest sufficient): pin both commits by two lightweight tags (`fixture/f476-base`, `fixture/f476-head`) created by the orchestrator, so they survive a rewrite of `main` and are fetched by `fetch-depth: 0`. The generator checks the sha, not the tags. Document the remedy in the AC-1 panic line (`git fetch --unshallow --tags`). No vendoring of blobs. Mark Q-4-style risk as accepted otherwise. If the pilot refuses tags, say explicitly "fixture dies with a history rewrite" in the story.

### 5. MINOR — `forge.json` ad-hoc format versus `SimPullForge`

Six fields without `Pr`'s other fields: C.3 and S3-V5 must write a mapper that is not tested here and will drift from `Pr`. Acceptable (a new dev-dependency is a graph change; I agree with the recommendation). Requested: name in the story the one place the mapping will live (C.3's plan owns it), and add `forge.json` to AC-2 as "snapshot state `open`, `head` equals `heads[0]` of `expected.json`" so the two files cannot disagree silently. Also note the title in the file must be byte-equal to the PR #476 title; it is hand-written, so the test compares to a literal.

### 6. MINOR — Does h3 faithfully realise B example 5 and S3-V3? Yes, with two caveats to write down

Example 5: "a further head reverts the whole change: `d-subsets` `withdrawn(change_removed)`, `last_state: stale`, `outstanding_rejection` set". The rule in 04-architecture: "all fragments of d unmatched and the base side of every former block is no longer changed → `withdrawn(change_removed)`". A tree equal to the base tree gives an empty diff against `main` (confirmed: 0 bytes), so every block's base side is unchanged: consistent. The diff base the framing expects is the PR's base (`main`, here the merge-base `87f4fefe`), and `h3`'s tree equals it. Sequence `h1 → h2 → h3` also yields `last_state: stale` as the example requires (S3-V2 then S3-V3). `h2` really changes the block's content (`(0..n)` → `(1..n)`) inside the same `-71,8 +71` hunk, with the rationale comment l.68-69 untouched, which is what makes it `stale` and not `withdrawn`. Caveats:

- An **empty comparison** may be taken by B (or C) as "nothing to review/unavailable" before reaching the lineage rule. The fixture cannot prove otherwise; B.3's test on `h3` must assert `withdrawn(change_removed)` is reported, not an empty or `unavailable` report. Put this in the "Out of scope / for B.3" lines of the story so it is not lost.
- The fixture offers only the extreme "whole change removed" case and no h1→h3 direct step (decision never made stale). Fine for S3-V3 as written; do not describe it as covering "partial removal".

### 7. MINOR — `expected.json` is a duplicate of the literals in the test, so it can drift from what the tests check

T-1 says tests "read the two files as text and compare against literal expected strings built in the test from the same literals (a `contains` check)". AC-8 says the opposite ("compare git's output with the file's literal values"). With the T-1 approach the file's only guard is a substring check on the test's own copy of the numbers: two sources of truth until B.1 parses it. It can fail (wrong case in T-1 changes `changed_lines` to 40 and the check goes red), so it is not hollow, but make it precise: the `contains` check must cover every value of AC-8 including each `per_file` and `numstat` entry and the two synthetic ids, and AC-8 must be reworded to the T-1 mechanism. A small string extraction of `"key": value` lines from the file is acceptable and removes the duplicated literals; no JSON dependency needed.

### 8. MINOR — "8 blocks" versus "8 hunks"

Q-3 is correctly flagged; RB-B6 and S3 say "blocks", and the pinned run gives 8 hunks. The 8 hunks come from 5 files (1, 2, 2, 1, 2); an unpinned reading (e.g. B.1 splitting a hunk by enclosing symbol, since `-71,8 +71` spans `subsets` and the docstring) could produce another number. The fixture is safe because it states hunks only; but the PR/B.1 handoff must say "B.1 confirms or amends 8", and the "39 fragments" of RB-B6 equals the changed-line count (17 + 22), not hunks: say that next to `changed_lines` so nobody confuses the two.

### 9. MINOR — The pinned command is a `const` in the test file, not B's code

AC-4 tests git with a const copied from RB-B6; it validates the fixture, not B. That is the right scope, but when B.1 lands it must reuse B's exported constant or one will drift from the other (DRY: two copies now, one more in B). Add a one-line note to the story: B.1's plan replaces the test constant by B's.

### 10. MINOR — Test cost and flakiness

Measured: clone 36 ms; plumbing for `h2`/`h3` is a handful of git calls; eight tests each building their own scratch (unique `tmp` tag, pid + counter) stay parallel-safe and well under 2 s total. Temp directories are never removed by `eval_support::tmp`; add removal at the end of each test (or accept: the existing eval tests do the same). The alternates path points at the checkout the tests run in: if that worktree is deleted mid-run (an agent removing it after push) the test fails; not relevant to CI.

### 11. MINOR — Wrong cases and "asserting on source text"

T-1's wrong case (`changed_lines` 40, one `per_file` entry) and T-2's (commit date +1 s; remove `make_hostile`) can fail. Add the one from objection 1 (hostile global config) and, once objection 2 is accepted, "drop `--inter-hunk-context=0` from the const → hostile test reads 6". No test asserts on production source text; the `contains` on `expected.json` is a data-file check (objection 7). `h2`'s `(1..n)` check reads a blob from git, not a source file: fine.

## Summary of requested changes to `01_story.md`

1. T-2 brief and tests: sanitised Git environment for every generator/test `git` run (objection 1) with a hostile-global-config wrong case.
2. AC-4/AC-8: pin the eight hunk headers and the `a/`,`b/` header lines in `expected.json`; state which hostile knobs are not exercised (objection 2).
3. New AC: refs are exactly `main` and `pr-476`; `cat-file` read of ST-04 `02_specs.md` l.205 works with no working tree; note about `repo::list/read_file` (objection 3).
4. Orchestrator: two pin tags for the real commits, or an explicit acceptance of the rewrite risk (objection 4).
5. Minor edits: objections 5 to 11.

## Disposition

All 11 objections accepted; none rejected (each was checked against the repository: the 8 hunk headers and the `a/` `b/` lines and the ST-04 specs line 205 were re-run with `git` before pinning).

| # | Objection | Disposition | Folded in |
|---|-----------|-------------|-----------|
| 1 | Synthetic SHAs leak the machine's Git config | Accepted | Design "Hermetic Git"; AC-11; T-1 hermetic helper; T-2 brief and wrong case |
| 2 | Hostile config proves one knob | Accepted: (a) and (b); (c) left as a separate unit | Design "Hostile configuration" known limit; AC-4 (headers pinned); AC-8 `diff_headers`, `hunk_headers`; T-1 wrong case |
| 3 | Empty working tree, leaked refs | Accepted (a), (b), (c) | Design "Source of commits"; AC-9; AC-10; note for B.1 on `repo::list`/`read_file` |
| 4 | History dependence | Accepted: two pin tags, orchestrator, pilot go to push | Design "History pin"; T-0; AC-1 remedy `--unshallow --tags`; Q-6 |
| 5 | `forge.json` format | Accepted | Design "PR snapshot" (mapper owned by C.3); AC-2 (`head` equals `heads[0]`, title literal) |
| 6 | h3 caveats | Accepted | Design `h3` (extreme case only); Out of scope, note for B.3 (empty comparison is not `unavailable`) |
| 7 | `expected.json` duplicated in the tests | Accepted: one source of truth, line extractor | AC preface and AC-8; T-1 |
| 8 | Blocks versus hunks | Accepted | Design "Measured today" (B.1 confirms or amends 8; 39 is a line count) |
| 9 | Pinned command const | Accepted | Out of scope note (B.1 reuses B's constant) |
| 10 | Test cost, temp dirs | Accepted: scratch directories removed at the end of each test | T-1 |
| 11 | Wrong cases | Accepted | T-1 and T-2 wrong cases (hostile global config, dropped context flag, no sanitisation, no ref deletion) |
