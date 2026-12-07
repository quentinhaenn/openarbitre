# Devil's Advocate Review: ST-26 plan, iteration 1

- Inputs: `04_plan.md` v1, `02_specs.md`, `01_story.md`, `01b_ux.md`, `03_archi.md`, `ST-25/` (specs, plan, DA), `ST-24/02_specs.md`, `ST-64/01_story.md`, `crates/diff/src/{facts,check,lib}.rs`, `src/rust/{mod,cargo,parse}.rs`, `src/eval/{case,score}.rs`, `src/bin/diff-eval.rs`, `docs/eval-labelling.md`, `CONTRIBUTING.md` (zones, judge).
- Date: 2026-12-07.

## Overall verdict
**PASSE AVEC RÉSERVES.** The shape is right: facts instead of paths, a baseline to beat, coverage and risk as pure functions over what ST-24 and ST-64 already compute. The reserves are in the measurement (it can be gamed or overfitted), in two contracts with stories that are not written yet (ST-64's zone resolver, ST-53's reading of `risk`), and in an open-ended tuning task. No reserve touches the architecture or the order of delivery. All are folded into the specs and plan v2.

## Findings

### [MAJEUR] F-1: Unit scoring can be satisfied by an extractor that decides nothing
- **Axis**: Completeness / Metrics · **Source**: ST-25 RG-ST25-2 (units `(category, file)`), A-7; completion "objectives reached" · **Tasks**: T-6.
- **Description**: with units, "every changed file under its most likely category" has recall near 100 %; the precision gate alone then separates good from trivial, and thresholds were set without a reference. An absolute target says nothing about whether parsing both sides bought anything over a path rule.
- **Proof**: the path baseline (any `Cargo.toml` is a dependency, any `.rs` a public API) already reaches high recall on the guide's own examples; with a target chosen at 80/70 it may also pass precision on a set where most PRs really change an API.
- **Resolution**: completion also requires beating the baseline on precision with recall not lower, in every measured category (AC-5.1, RG-ST26-11); the baseline is a kept, tested extractor.

### [MINEUR] F-2: Other cargo targets look like crate-root modules
- **Axis**: Edge cases · **Source**: `rust/mod.rs::read` pushes `layout.other_targets` into `checked` with the crate name as scope · **Tasks**: T-2.
- **Description**: reading `Extraction.checked` for file modules would map `tests/x.rs`, `benches/`, `examples/` to the crate's root name: a wrong location for a created crate, and a test file shaped like a module.
- **Resolution**: RG-ST26-5 reads `Layout.crates` (lib and bin targets only); wrong case "treat `tests/*.rs` as modules" in T-2.

### [MAJEUR] F-3: A build-setting change in a manifest is silently missed
- **Axis**: Completeness · **Source**: RG-ST26-3 (dependency facts only) · **Tasks**: T-2, T-3.
- **Description**: a PR that changes `[features]`, `[package]` metadata, `[workspace] members`, `[profile.*]` has no dependency fact difference; the extractor would return nothing and the cosmetic message ("no structural decision") for a change that alters the build.
- **Resolution**: residual `config` decision when the parsed tree minus dependency tables differs (RG-ST26-3, case 6); an unparsable manifest gives it too (case 7). Cosmetic changes still decide nothing because trees are compared, not text.

### [MAJEUR] F-4: ST-64's zone resolver contract is unspecified and may be list-only
- **Axis**: Dependencies · **Source**: ST-64 AC-4 (`zones` = deduplicated zones of `changed_files`, `[]` without `zones.toml`) · **Tasks**: T-5.
- **Description**: ST-64 is at phase 1. Risk needs the zone **per file** and base ∪ head declarations; a function that returns only the deduplicated list cannot serve a decision. Writing a second resolver here would give two readings of the same convention.
- **Resolution**: requirement placed on ST-64's phase 2 (per-file pure function over passed-in declarations); T-5 and T-8 wait for it and never duplicate it; the other tasks go on.

### [MAJEUR] F-5: The held-out protocol is discipline, and `score` defaults to `all`
- **Axis**: Process / Security of the measure · **Source**: ST-25 RG-ST25-6, `score --split` default `all` · **Tasks**: T-6, T-7.
- **Description**: nothing in the harness stops the extractor's author from running `score` without `--split` and seeing `test` numbers, or from running `test` twice.
- **Resolution**: `run` defaults to `dev` and prints a held-out line otherwise (INV-ST26-8); only `--split dev` forms are quoted during T-6; `state.json` holds exactly one `test_run`; a run outside the protocol is stated in the PR, not hidden. The default of ST-25's merged `score` is left alone (its tests assert it).

### [MAJEUR] F-6: T-6 is open-ended tuning inside a sized story
- **Axis**: Feasibility · **Source**: size L, sheet "À trancher au cycle : objectifs" · **Tasks**: T-6.
- **Description**: "tune until the targets are met" has no end; the first labelled run will almost certainly miss some category.
- **Resolution**: at most three rounds, one named change each from a fixed list of five knobs, tables kept; after round three the story reports; cut line added to the plan.

### [MINEUR] F-7: Ids contain `:` and module names contain `::`
- **Axis**: Consistency · **Source**: id `module:rust:c::new` · **Tasks**: T-1.
- **Resolution**: ids are opaque strings to consumers (RG-ST26-7, plan requirement on ST-27).

### [MINEUR] F-8: Config `.toml` that does not parse
- **Axis**: Error cases · **Source**: RG-ST26-6 compares parsed trees · **Tasks**: T-1.
- **Resolution**: text comparison when neither side parses; parse on one side only counts as changed.

### [MAJEUR] F-9: The labelling guide is silent on a new crate's manifest
- **Axis**: Ambiguity · **Source**: `docs/eval-labelling.md` rule 2 (a manifest adding a dependency and a member is two decisions); RG-ST26-3 gives a new crate one `module` decision and no dependency decision · **Tasks**: T-6.
- **Description**: labellers may mark an added crate's manifest as both. A systematic disagreement here costs recall in two categories and would read as an extractor defect.
- **Resolution**: no change to the guide (Quentin's labelling); the dependencies-of-an-added-manifest and workspace-members questions are the first two knobs of T-6, decided on the numbers.

### [MAJEUR] F-10: Two full parses per extraction on a pre-push path
- **Axis**: Performance · **Source**: ST-64 hook runs `diff summarize` at every push; RG-ST26-5 reuses the full `read` of both snapshots · **Tasks**: T-3.
- **Description**: a slow hook that never blocks is still disabled by the first user it annoys; no figure exists.
- **Resolution**: timing on this repository's last ten merges recorded in the PR (T-3); above 10 s, restrict the module read to changed files (follow-up 4).

### [MINEUR] F-11: Working tree against a HEAD-keyed summary
- **Axis**: Consistency · **Source**: ST-24 head = working tree, files git does not ignore, `changed_files` = tracked only · **Tasks**: T-8.
- **Description**: an untracked new `.rs` file shows in head's module set but not in `changed`; a stored summary keyed by HEAD may describe a dirty tree.
- **Resolution**: decisions use the same head snapshot as the check (RG-ST26-12) and the module diff reads name sets, not `changed`; keying and dirty trees stay ST-64's, flagged in the plan's requirements.

### [MAJEUR] F-12: `unrated` breaks "every decision carries a risk" if a consumer assumes three values
- **Axis**: Consistency · **Source**: wireframe 05a; A-2 default · **Tasks**: T-8.
- **Description**: ST-53 and the interface may type `risk` as high, medium, low; a repository with no zones (every external repository) then breaks the panel or shows a false "high".
- **Resolution**: closed set of four stated as a requirement on ST-53 and the interface; `unrated` rendered as "not rated".

## Axes with no finding
- **Over-engineering**: no trait beyond one defaulted method on an existing trait; no new crate or dependency; ids are strings.
- **Security**: the library reads nothing and runs nothing (INV-ST26-7); zones from base ∪ head and the invariants file `high` close the "lower my own risk" attack; the invariants file is never dropped.
- **Zones and CI**: new files only under `Std`/`Full`/`Gen` declarations (nothing lowers an existing file); no `.github/`, `scripts/` path.

## Recommendation
Fold F-1 to F-12 (done: specs RG-ST26-3, 5, 6, 7, 11, 12; plan v2). No new iteration needed. The plan goes to Quentin with A-1 to A-6.
