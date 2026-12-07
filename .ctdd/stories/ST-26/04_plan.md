# Implementation plan: ST-26, structural decisions of a PR, with their coverage (v2)

v2 folds the devil's advocate review (`05_da_review.md`, F-1 to F-12), marked `[DA F-n]`. Phases 1 to 5 applied by an agent; defaults pending Quentin in `arbitrations.md`. Size L, about 4.3 h of agent work; zones in `zones.toml`.

## Traceability
- Inputs: `01_story.md`, `01b_ux.md`, `02_specs.md` (RG-ST26-1 to 12, INV-ST26-1 to 8, cases 1 to 38), `03_archi.md`; frame `.ctdd/cadre/04_plan.md` v4.3 epic 3, order 6; sheet `.ctdd/cadre/history/04_plan_v3.md` § ST-26; `AGENTS.md`, `CONTRIBUTING.md`. Never run the whole `scripts/ci.sh` while working: `cargo test -p arbitre-diff`, `cargo clippy -p arbitre-diff --all-targets`, `cargo fmt --check`; the PR's CI runs the rest.
- **Dependencies**:
  - **ST-25** (merged): T-1 onwards.
  - **ST-23 and ST-24 merged**: T-4 only (`check::run` and the report shape as they land; the specs are read from their sheets today).
  - **ST-64 merged** (its zone resolver, then its stored summary): T-5 and T-8 only. If it is not merged when T-5 starts, T-5 and T-8 wait, nothing else does; T-5 never writes a second resolver.
  - **G-3** (Quentin's labelling, after ST-25's own set PR, which itself needs ST-23): **T-6 and T-7 only**. T-1 to T-5 run before any label exists. A set of labels thinner than 5 gold units in a category leaves that category unmeasured: said in the PR, never passed.

## Requirements placed on other stories [DA F-4, F-12]
- **ST-64**: its zone resolver is a pure function `zone_of(path, declarations) -> Zone` (and the list form `zones` for the summary), over `zones.toml` texts passed in; the extractor passes the declarations of base and head. To be written into ST-64's specs at its phase 2.
- **ST-53 / interface**: `risk` is a closed set of four (`high`, `medium`, `low`, `unrated`), `coverage` of three; `decisions` may be absent with `decisions_error`; both rendered, not assumed.
- **ST-27**: ids are opaque strings; accepted state is keyed by `id`; "modified" is a change of `summary` under the same `id`.
- **ST-64's trigger on a dirty tree**: decisions describe the head snapshot the check read (the working tree); keying by HEAD sha stays ST-64's to settle.

## Completion (the sheet's three criteria, made checkable)
1. **Objectives reached on the harness**: on `dev`, per measured category, recall and precision at or above A-3's targets **and** precision above the baseline's with recall not lower [DA F-1]; the `test` split run once (T-7), numbers recorded in `docs/decisions/ST-26-extractor.md` whatever they are.
2. **A cosmetic change gives no decision and a message**: cases 5, 12, 13, 20, 21, 22, 23 and the property of case 38 (INV-ST26-3).
3. **The decisions file gives none**: case 24 (INV-ST26-2).
Plus: the wrong cases below listed in the PR bodies; defaults A-1 to A-6 and the mutation catch-up files in the PR bodies.

## PR split (one owner of each path)
| PR | Content | Label | Constraint |
|---|---|---|---|
| **PR 1** | T-1, T-2, T-3: `crates/diff/{src,tests}`, glossary rows | none | no path under `.github/` or `scripts/`; state file |
| **PR 2** | T-4, T-5: `coverage.rs`, `check.rs` split, `extract/risk.rs`, tests | none | needs ST-23, ST-24 (T-4), ST-64 (T-5) merged |
| **PR 3** | T-6, T-7: fixes found by the rounds, `docs/decisions/ST-26-extractor.md` with the numbers, state | none | needs G-3; the `test` run is the last command before opening it |
| **PR 4** | T-8: `crates/cli/src/wiring/diff.rs`, `docs/diff-check.md` "Decisions", state | none | needs ST-64 and an accepted test result (A-6): decisions reach the pilot only once measured |
Order PR 1, 2, 3, 4, merge commits. This planning PR touches `.ctdd/` only. If G-3 slips, PR 1 and 2 are the library ST-27 can start from; only PR 3 and 4 wait.

## Tasks (state in `state.json` `tasks`, updated at start and end of each)

### T-1: model, paths, baseline, `run` (Std library, Gen binary, 0.8 h, deps: none beyond ST-25)
`extract/mod.rs`: `Category`, `Decision`, ids, ordering, note, `ExtractError`; `extract/paths.rs`: exclusions (RG-ST26-2), migration and config classes, `same_text`, `same_toml`, statuses; `extract/baseline.rs`; `eval/run.rs` (`predict`, mapping); `diff-eval run` and base worktrees; glossary rows.
- Completion: cases 9, 21, 22, 23, 24, 26, 34, 35, 36 with literal expected values; `run` through the binary on temporary local repositories as `eval_tools.rs` does; `run` default split `dev`, `test` prints the held-out line (INV-ST26-8).
- Wrong case tried: let `.arbitre/decisions/` through (case 24 must fail); compare YAML without dropping `#` lines (case 22); make `run` default to `all` (case 35); sort decisions by id only (case 26).

### T-2: structure facts of the Rust reader (Std, 1.0 h, deps: none)
`facts.rs`: `Structure`, defaulted `Reader::structure(snapshot, files)`; `rust/structure.rs`: dependency facts of changed manifests (RG-ST26-3), public items of library crates by bare `pub` (RG-ST26-4), file modules from `cargo::Layout.crates` (RG-ST26-5; `files` limits manifests and items, modules read the whole snapshot [DA F-2]); `ponytail:` comments naming the ceilings (no reachability, trait impls, other ecosystems).
- Completion: unit tests per fact kind on in-memory snapshots: cases 1 to 4, 10 to 17 and 18 to 20 at fact level (the same sources, asserted as facts); a file that does not parse gives no item and no panic.
- Wrong case tried: count `pub(crate)` as public (case 15); keep fn bodies in the signature (case 12 must fail); take the file module from the path instead of the layout (case 20 must fail); treat `tests/*.rs` as modules (case 8 must fail).

### T-3: `extract` over the facts, with its invariants (Std, 0.7 h, deps: T-1, T-2)
Dependency, public API and module diffs, residual `config`, unreadable manifest, own-file exclusion of created or removed modules, the limit, note.
- Completion: cases 1 to 20, 25, 27, 28, 29 end to end; property tests: noise lines inserted at line starts leave decisions equal (case 38, INV-ST26-3); shuffling `changed` and `paths` leaves bytes equal (INV-ST26-1); a line shift moves only `line` (case 27, INV-ST26-4). **Timing** [DA F-10]: `extract` on this repository's last 10 merge commits (base and head worktrees) timed once and the figure written in the PR body; above 10 s per case, restricting the module read to changed files is the next change, written as a follow-up, not done here.
- Wrong case tried: drop the residual rule (case 6 must fail); report a dependency moved between sections as two decisions (case 4); count a crate's own files in `public_api` (cases 8 and 18); `> 1000` written `>= 1000` (case 28 boundary); decide a pure-comment change (case 38).

### T-4: coverage and `run_detailed` (Full, 0.4 h, deps: T-3; **ST-23, ST-24 merged**)
`coverage.rs` (RG-ST26-8), `check::run_detailed` returning the covered files, `run` delegating unchanged (every existing check test stays green).
- Completion: case 30 literal; one end-to-end test on a temporary repository with a declared `never_imports` rule: a decision on a violating file is `violates`, on a covered clean file `respects`, on a file in no rule's scope `uncovered`; INV-ST26-5 asserted by changing the decision's summary and category without changing its coverage.
- Wrong case tried: `respects` and `violates` swapped on a file in both sets (case 30 must fail); treat an unreadable (bypassed) file as covered; count a deleted file as covered.

### T-5: risk (Std, 0.2 h, deps: T-3; **ST-64's resolver merged**)
`extract/risk.rs`: strictest zone over a decision's files, declarations from base and head, `unrated`, invariants file `high`.
- Completion: cases 25, 31, 32, 33 literal.
- Wrong case tried: read zones from head only (case 32 must fail); `unrated` for an uncovered file in a zoned repository (case 33 must fail); `max` taken as the lowest zone (case 31).

### T-6: measure on `dev`, at most three rounds (0.6 h, deps: T-3; **G-3 done**)
1. Run the baseline and the extractor on `dev` (`run --split dev`, `score --split dev`): the two tables go in the story folder's `measures.md`, with `gold` and `predicted` beside each ratio. 2. If a category misses A-3's targets or does not beat the baseline: one named change per round from the **knobs** below, rerun on `dev`, table appended. After three rounds the story stops and reports the tables. 3. The knobs, in the order to try them [DA F-6, F-9]: (a) dependency decisions for the dependencies of an added manifest; (b) workspace `members` as a `module` decision on the root manifest; (c) public API by reachability from the crate root (library follow-up 3); (d) config extensions or paths the labels show; (e) the residual rule of RG-ST26-3. Nothing outside the knobs is tuned, no label is read from `test`.
- Completion: at least one table for baseline and one for the extractor on `dev`; per measured category the targets reached and the baseline beaten, or the gap stated; thin categories named.
- Wrong case tried: none applicable (measurement). Instead: `score --split dev` is the only form quoted; a run on `all` or `test` before T-7 is a protocol violation, stated in the PR.

### T-7: `test` split, once, and the record (doc, 0.3 h, deps: T-6)
Run `diff-eval run --split test` and `score --split test` once, on the final code of PR 3; paste both tables into `docs/decisions/ST-26-extractor.md` (why facts, baseline numbers, extractor numbers, rounds, known limits, the A-1 to A-6 defaults); record `test_run` in `state.json` (time, commit). If a target is missed, A-6: the PR is opened as draft with the numbers, no retuning on `test`.
- Completion: the record exists with both splits' tables; `state.json` holds exactly one `test_run`.

### T-8: the summary carries the decisions (Gen, 0.3 h, deps: T-5; **ST-64 merged**; A-6 satisfied)
`crates/cli/src/wiring/diff.rs`: `diff.summarize` stores `decisions` (extract on the check's head and the base snapshot, coverage from `run_detailed`, risk), `diff.summary` returns it, `ChangeTooLarge` stores `decisions_error`; `docs/diff-check.md` "Decisions".
- Completion: case 37 through the CLI and the MCP surface (same result, as ST-64's conformance rows); an existing summary test unchanged.
- Wrong case tried: store `decisions` when the limit is exceeded (case 37 must fail); let `decisions` alter `verdict` (INV-72).

## Execution order
T-1 → T-2 → T-3 → PR 1; T-4 and T-5 as ST-23, 24, 64 allow → PR 2; T-6 → T-7 once G-3 → PR 3; T-8 → PR 4. T-1 to T-3 may start now.

## Cut line (size L, about 4.3 h) [DA F-6]
If T-1 to T-3 pass 2.8 h, cut in this order, each to a named follow-up: (1) `public_api` module-own-file exclusion (accept the double decision on a new crate); (2) the `config` residual of RG-ST26-3 (a build-settings change on a manifest stays unreported, said in the docs); (3) the timing measure; (4) `diff-eval run --extractor baseline` (a one-off script instead; the comparison number stays required). **Never cut**: facts rather than paths, subject-key ids, the exclusions, the cosmetic note, the coverage rule, the baseline comparison, the single `test` run.

## Mutation (suspended during sprint v4.1)
Not run in CI or locally. Catch-up files: `crates/diff/src/extract/**`, `crates/diff/src/rust/structure.rs`, `crates/diff/src/eval/run.rs` (Std, 70 %); `crates/diff/src/coverage.rs` (Full, 85 %). Kill survivors with exact-value tests (the 1000 boundary, the `Full > Std > Gen` order, the precedence of `violates`, the signature normaliser). `cargo mutants --copy-vcs=true --jobs 1 -f 'crates/diff/src/extract/**' -f 'crates/diff/src/coverage.rs' -f 'crates/diff/src/rust/structure.rs'`. The binary (Gen) is not mutated.

## Follow-ups named (not in this story)
1. Dependencies of other ecosystems and the public API of other languages (a reader each). 2. Line-level coverage (diff hunks). 3. Public API by reachability. 4. Restrict the module read to changed files (if timing says so). 5. ST-25's labeller-consistency check applies to the numbers read here. 6. The panel text and the route to accept (ST-27, ST-53). 7. Cut-line items, if any.

## Risks
| # | Risk | Mitigation |
|---|---|---|
| R-1 | Labels arrive late (G-3) | T-1 to T-5 and PR 1, 2 before any label; only T-6 to T-8 wait; decisions reach the summary last |
| R-2 | Tuning on `dev` overfits the labeller | split, baseline comparison, three rounds, one `test` run |
| R-3 | `pub` over-reports (private modules in library crates) | knob (c), measured |
| R-4 | ST-64's resolver or storage differ from what is assumed | requirements above, T-5 and T-8 last, read its final specs first |
| R-5 | Two full parses per extraction slow a pre-push hook | timing in T-3, follow-up 4 |
| R-6 | `ST-23` and `ST-24` change `check::run` before T-4 | T-4 reads their merged code first; `run_detailed` is the only touch |
