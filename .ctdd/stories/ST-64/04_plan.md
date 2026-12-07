# Implementation plan: ST-64, decision summary of a pull request (v2)

v2 folds the devil's advocate review (`05_da_review.md`, F-1 to F-20), marked `[DA F-n]`. Phases 2 to 5 applied by an agent; defaults pending Quentin in `arbitrations.md` (Q-3 to Q-6).

## Traceability
- Inputs: `01_story.md`, `02_specs.md` (RG-ST64-1 to 13, INV-ST64-1 to 7, cases 1 to 40), `03_archi.md`, `05_da_review.md`; frame `.ctdd/cadre/04_plan.md` v4.3 epic 3 order 4 (full cycle since the offline-first amendment, M+, about 4.3 h); `AGENTS.md`, `CONTRIBUTING.md`.
- **Start condition**: ST-24 merged for every task that runs `check_against` or reads its report (T-5 to T-7). T-1 to T-4 and T-9 need only git and hand-built `Value` fixtures shaped as ST-24's specs: they may start now (the `repo.rs` visibility edit rebases trivially over ST-24's changes to that file) `[DA F-2]`.
- **Completion**: `scripts/ci.sh` green on each PR (never run in full locally: `cargo test -p arbitre-diff`, `cargo test -p arbitre --test diff_summary`, `cargo test -p arbitre --test conformance`, `cargo clippy` per crate); the PR bodies list the wrong cases tried, Q-3 to Q-6 defaults and the mutation catch-up files; the dogfood run `arbitre diff summarize` on this repository prints a summary with `verdict` `pass` (pasted in PR 2).
- No frozen type or layout changes, no new crate or dependency (`03_archi.md`): not a foundation amendment, no `ci-change` label, no path under `.github/`, `scripts/` or `.arbitre/`.

## PR split
| PR | Content | Needs |
|---|---|---|
| **PR 1** | T-1, T-2, T-3, T-4, T-9: `crates/diff` pure and shell pieces, `crates/sources` locator; nothing wired to the catalogue | nothing (may open before ST-24 merges) |
| **PR 2** | T-5, T-6, T-7, T-8: wiring, tests through the binary, docs, greyed text, `AGENTS.md` line | ST-24 merged, PR 1 merged |
One owner per path. Merge commits, one at a time.

## Tasks (state in `state.json` `tasks`, updated at start and end of each)

### T-1: `summary.rs`, the pure summary (Full, 0.6 h, deps: none)
`Summary`, `Rule`, `State`; `from_report(&Value, &BTreeSet<String>, &[Zone]) -> Result<Summary, Unreadable>` (RG-ST64-2); `to_value`, `to_body`, `from_body(id, &[u8]) -> Option<Summary>` (RG-ST64-4); `output_schema()`. Fixtures are `Value`s written as ST-24's report (specs RG-ST24-7 shape).
- Completion: cases 1 to 4, 9 (unreadable part), 10, 11 and 29, 30 at library level with literal expected `Value`s; INV-ST64-5 as a property (random names and violations: sorted, unique, `fail` iff some `violated`); INV-ST64-6 (`from_body` with a head different from the id gives `None`); a made-up `kind` gives `weakened` `[DA F-18]`; a report with `unreadable[]` or without `base` gives `Unreadable` `[DA F-16]`; a body with an extra key still decodes (add-only).
- Wrong case tried: let `weakened` set `verdict` to `fail` (case 2 fails); count `violations` over the declared names instead of the entries (case 1 count fails); drop the `head == id` check (case 30 fails).

### T-2: `zones.rs`, the zones convention (Std, 0.4 h, deps: none)
`parse(&[(path, text)]) -> Result<Zones, ZonesError>`, `zone_of(&Zones, path)`, `summarize(&Zones, changed) -> Vec<Zone>` (order `Full`, `Std`, `Gen`; empty `Zones` gives `[]`), `glob` (`*`, `?`, `**`; `[` refused).
- Completion: cases 5 to 9 and the glob table of `scripts/lib/test_ci.py` T-9 re-expressed (same literal patterns and paths, as a cross-check against the judge's Python) `[DA F-17]`; a test that parses the repository's real `.ctdd/stories/*/zones.toml` without error.
- Wrong case tried: `*` crossing `/` (a segment test fails); strictest-wins reversed (case 8 fails); uncovered path given `Gen` (case 7 fails).

### T-3: `hook.rs`, the pre-push script and its install (Std, 0.5 h, deps: none)
`HOOK`, `MARKER`, `install(dir) -> Result<Installed, HookError>` (RG-ST64-10: fresh, same marker, foreign refused, mode `0755`).
- Completion: cases 31, 32; the real script run under `sh` with a shim `arbitre` that (a) succeeds, (b) exits 3, (c) exits 4, (d) is absent from `PATH`: always exit 0 `[DA F-6]`; stdin with a deleted ref and with `refs/tags/x` runs the shim zero times (case 36); stdin with two branch refs runs it twice with the right shas.
- Wrong case tried: remove the final `exit 0` (shim exiting 3 turns the push red: the test fails); drop the marker check (case 32 overwrites the foreign file).

### T-4: `checkout.rs`, git shell at a sha (Std, 0.5 h, deps: none; `repo.rs` `pub(crate)` edit)
`with_checkout` (RG-ST64-9), `zone_files(root, sha)`, `default_base(root)`, `main_tree(root)` (linked worktree gives the main one), `origin_repo(root)` (raw `remote.origin.url`; the four URL shapes; case-insensitive; non-GitHub gives `None`), `has_commit`.
- Completion: temp repositories: cases 16 (checkout shows only tracked content at the sha, `git status` of the original unchanged), 37, 38 (two concurrent `with_checkout` on one sha), leftover entry pruned `[DA F-10]`; table test of `origin_repo` (`git@github.com:O/R.git`, `https://github.com/o/r`, `ssh://git@github.com/o/r.git`, `https://gitlab.com/o/r` gives `None`, `https://github.com/o` gives `None`).
- Wrong case tried: read the working tree instead of the checkout (case 16's dirty edit leaks, test fails); `main_tree` returning the cwd (case 37 fails).

### T-5: `diff.summarize`, `lib::summarize`, the record (Full lib / Gen wiring, 0.7 h, deps: T-1 to T-4, **ST-24 merged**)
`arbitre_diff::summarize(cwd, head, base) -> Result<Computed, ActionError>` (RG-ST64-5 steps 1 to 6); wiring: descriptor with `--pr` (RG-ST64-7 write mode: clone entry re-verified, `has_commit`, `git fetch` with deadline and env `[DA F-12]`, head from `FETCH_HEAD`), `store_summary` / `stored_summary` (RG-ST64-4), default-base-only storing `[DA F-4]`, clone entry write (RG-ST64-8), `revalidate` problem `summary_unreadable`.
- Completion: cases 12 (summarize part), 13, 14, 15, 16, 17, 18, 19, 20, 21, 25, 26 (summarize part), 27, 28, 29 through the binary on temp repositories (human and `--json`); conformance and `network.rs` green with `diff` enabled (case 40) `[DA F-7]`.
- Wrong case tried: store when `--base` is given (case 18 fails); write unconditionally (case 14's log-gain assertion fails); skip the head existence check (case 20 fails); fetch before checking the clone's origin (case 24 runs the shim, fails); build the refspec with a destination (case 28 fails).

### T-6: `diff.summary`, a pure read (Gen wiring, 0.5 h, deps: T-5, T-9)
Descriptor; RG-ST64-1 with `pr_locator`; stored lookup; on a miss the clone path in read mode (RG-ST64-7): clone entry re-verified, `has_commit`, compute, answer; **no store write, no fetch**; errors in the spec's order.
- Completion: cases 22, 23, 24, 26 (read part), 30 and 41 through the binary; a fetch shim proves that `summary` never fetches, with the head present or absent (INV-ST64-4); case 41 compares the store (records and log) and the clone's object listing before and after, for a hit, a compute and a `head_unavailable` (INV-ST64-7).
- Wrong case tried: answer a record whose `head` differs (case 30 fails); call `store_summary` on the compute path (case 41's store comparison fails); run `git fetch` on a missing head (case 41's shim fails); check out the head into the clone's own object database instead of a temp checkout (the object listing changes, case 41 fails).

### T-7: acceptance through the binary and a real push (tests, 0.6 h, deps: T-3, T-5, T-6)
`crates/cli/tests/diff_summary.rs`: the G1 fixture, a bare remote, `arbitre diff hook install` then `git push` (cases 34, 35 with `ARBITRE_STORE` pointing at an unwritable file and with the module disabled), case 33, case 39 is T-8's.
- Completion: the whole matrix of `02_specs.md` is covered by a named test or by T-1 to T-6; a table at the head of the test file maps case number to test name.
- Wrong case tried: run case 34 with the hook not installed (no record: the test distinguishes the two states).

### T-8: greyed text, docs, push step line (Gen/doc, 0.3 h, deps: T-5 merged for the `AGENTS.md` line)
`greyed.ts` + `greyed.test.ts` (case 39); `docs/diff-check.md` "Decision summary" (command, hook, record, `summarize --pr`, limits of RG-ST64-13, that enabling module `diff` is what turns the gate on `[DA F-6]`, uninstall = delete the file); `CONTRIBUTING.md` glossary rows; **`AGENTS.md` bullet** (RG-ST64-11) last, after the command exists on `main`.
- Completion: `npm`/vitest of `crates/web/ui` for `greyed.test.ts` only; `docs.rs` test of `crates/cli/tests` green; the bullet reads: "Before every `git push`, run `arbitre diff summarize` (stores the decision summary of the head; a failure goes in the PR body and never stops the push; `arbitre diff hook install` makes git do it)".
- Wrong case tried: remove `ST-64` from the greyed text (the test fails).

### T-9: `pr_locator` in `arbitre-sources` (0.1 h, deps: none)
`pub fn pr_locator(&str) -> Option<(&str, &str, u64)>`, `forge::argv` uses it (behaviour unchanged).
- Completion: the existing `forge` tests unchanged and green; table for case 22's locators.
- Wrong case tried: accept `#01` (case 22 fails).

Review (phase 8, after PR 2 is green): `reviewer` and `ponytail-review`, `07_review.md` in PR 2 or its own PR.

## Execution order
T-9, T-1, T-2, T-3, T-4 in any order (PR 1), then, once ST-24 is merged: T-5 → T-6 → T-7, T-8 in parallel with T-7 except the `AGENTS.md` line (PR 2). **Can start before ST-24 merges: T-1, T-2, T-3, T-4, T-9 (about 2.1 h of 4.3 h).**

## Cut line (size M+, about 4.3 h)
If T-5 plus T-6 pass 1.8 h, cut in this order, each to a named follow-up: (1) the clone registry's re-verification beyond path-exists (keep origin match); (2) `revalidate` problem `summary_unreadable`; (3) case 33 (`core.hooksPath`) falls to `.git/hooks` only, documented. **Never cut**: the data-only checkout (F-1), default-base-only storing (F-4), `head == id` on read (INV-ST64-6), `exit 0` on every hook path, `unreadable` → `check_failed_unreadable` (F-16).

## Mutation (suspended during sprint v4.1)
Not run in CI or locally. Catch-up files for the end-of-sprint session: `crates/diff/src/summary.rs` (Full, threshold 85 %), `crates/diff/src/zones.rs`, `crates/diff/src/checkout.rs`, `crates/diff/src/hook.rs` (Std, 70 %); the Gen wiring is not mutated. Kill survivors with an exact-value test (state precedence, sort order, zone order, the glob boundary, the `head == id` check, the "only default base" branch). Run with `cargo mutants --copy-vcs=true --jobs 1`.

## Follow-ups named (no ids yet; the main session assigns them)
F-a: ST-24 report exposes `declared` (drops the second parse). F-b: prune records by age. F-c: bound a summarize run inside `arbitre` (the hook's missing timeout). F-d: `diff hook uninstall`. F-e: ST-53 passes `head` to `diff.summary` (Q-5) and shows `base` in the panel. F-f: foundation read of declared repos (Q-3 option P) replaces the clone registry. F-g: summary key `decisions` with `risk` and `files` once ST-26 lands. F-h: configurable trunk (default base) for repositories whose trunk is not `main`.

## Risks
| # | Risk | Mitigation |
|---|---|---|
| R-1 | ST-24 slips or its report shape moves | T-1 to T-4 and T-9 are independent; `from_report` reads six keys through accessors, one place to adapt |
| R-2 | Q-3 answered "amend the foundation" | the registry is behind one function (`clone_of`); T-6 changes one call, T-8 docs one paragraph |
| R-3 | Q-5 not fixed in ST-53: the gate's call fails, every merge refused | tell ST-53's owner now; keep module `diff` off for the interface until then (action absent = not available) |
| R-4 | Store contention: hook, agents and `arbitre serve` write one SQLite store | WAL and busy timeout exist in `arbitre-sqlite`; case 38 runs two writers |
| R-5 | Checkout cost on a large repository slows every push | stated (ceiling in `03_archi.md`); F-c and the sparse checkout are the upgrade path |
