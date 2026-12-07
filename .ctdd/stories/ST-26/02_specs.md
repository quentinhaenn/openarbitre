# Specifications: ST-26, structural decisions of a PR, with their coverage

## Traceability
- Story `01_story.md`, UX `01b_ux.md`; cadre `02_specs.md` RG-16.1, 16.2, 16.5, 16.6, INV-70, 71, 74, 75, CONFLIT-12, 14, 15, AMB-18, RENVOI-9; `.ctdd/stories/ST-22/02_specs.md` (facts, readers, determinism), `ST-23/` (rule families), `ST-24/02_specs.md` (`--base`, union, `violations`, `weakened`, `changed_files`), `ST-25/02_specs.md` (units, split), `ST-64/01_story.md` (stored summary, add-only keys); `docs/eval-labelling.md` (what a decision is).
- Code read: `crates/diff/src/{lib,check,facts,repo,report}.rs`, `src/rust/{mod,cargo,parse}.rs`, `src/eval/{case,score,prelabel}.rs`, `src/bin/diff-eval.rs`, `tests/{eval_*,rust_reader}.rs`.
- Ids: `RG-ST26-n` rules, `INV-ST26-n` invariants, `D-n` decisions within the specs' latitude. ST-23 and ST-24 are not merged at writing: their signatures are read from their specs and re-read when they land (T-5).

## Rules

### RG-ST26-1: the function
`extract(base: &Snapshot, head: &Snapshot, changed: &[String], readers: &[&dyn Reader]) -> Result<Extracted, ExtractError>`; `Extracted { decisions: Vec<Decision>, note: Option<String> }`; a pure function of its arguments (INV-ST26-1). A path of `changed` is **added** when only `head.paths` holds it, **deleted** when only `base.paths` holds it, **modified** when both do, and **ignored** when neither does. The snapshots come from the caller (the working tree for head, a revision for base, a materialised worktree in the eval harness).

### RG-ST26-2: exclusions
Before any other rule, drop from `changed`: every path under `.arbitre/decisions/` (RG-16.5, CONFLIT-14: the tool's own file) and `Cargo.lock` (the guide's rule 4: a lockfile follows its manifest and is never a decision). `N` of the note is the number left. `.arbitre/invariants.toml` is not dropped (CONFLIT-12), see RG-ST26-6.

### RG-ST26-3: dependencies (category `dependency`) and build settings
For each `Cargo.toml` of `changed`, modified: read both sides with `toml_edit`; a **dependency fact** is `name -> set of "section=spec"` over the tables `dependencies`, `dev-dependencies`, `build-dependencies`, `workspace.dependencies` and their `target.<cfg>.` forms, `spec` being the version string or the inline table with sorted keys and no decoration. For each name present on one side only: **adds** (head only) or **removes** (base only); present on both with a different set: **changes**. One decision per `(manifest, name)`, subject key `<manifest>:<name>`, location = the key's line in head (base for a removal). Residual: when no dependency fact differs but the manifest's parsed tree minus its dependency tables does (version, features, metadata, members), one `config` decision on that file, `changes build settings of <manifest>`. A manifest that fails to parse on either side gives that same `config` decision, never silence. A manifest **added or deleted** gives a `module` decision (RG-ST26-5) and no dependency decision: its dependencies are part of the crate.

### RG-ST26-4: public API (category `public_api`)
Per **library crate** (a crate with a `lib` target; binary-only crates export nothing), for each `.rs` file of `changed` that is added, deleted or modified, the Rust reader lists its **public items**: `pub fn`, `struct`, `enum`, `union`, `trait`, `type`, `const`, `static`, `mod`, `use`, `macro_rules` declared with a bare `pub` (not `pub(crate)`, `pub(super)`, `pub(in …)`), at file level, inside inline modules, and in inherent `impl` blocks and traits (as members). Key `(kind, path within the file)`, signature = the item's text with comments removed, whitespace collapsed, and the **body removed** for `fn`, `impl`, `trait` and `mod` (struct and enum fields stay: they are API). Items of `#[cfg(test)]` modules are skipped. Per file: **adds** (key in head only), **removes** (base only), **changes** (both, signature differs). One decision per file with at least one, subject key `<file>`, summary counts from the UX, location = the first affected item's line (head, base for a removal). Not public API in this version, and listed as a ceiling in the code: trait implementations, `pub` items in a private module (no reachability, follow-up 3). The own file of a created or removed module (RG-ST26-5) gives no `public_api` decision: the module decision is the one intent.

### RG-ST26-5: modules (category `module`)
A **file module** is a `.rs` file of a crate's lib or bin target with its module name (`rust:crate::a::b`), as the Rust reader derives it for the check (`cargo::Layout.crates`; tests, benches, examples and build scripts are other targets, not modules) [DA F-2]. Head names missing from base: `creates module <name>`; base names missing from head: `removes module <name>`; location = that module's file, line 1. A crate's root is a one-segment module, so adding or removing a crate is a module decision. Subject key `<module name>`. Switching `foo.rs` to `foo/mod.rs` keeps the name and decides nothing. Inline `mod x { }` are not file modules (they are public API when `pub`).

### RG-ST26-6: migrations and configuration by path
Evaluated for the paths not taken by RG-ST26-3 to 5, first match wins:
1. **migration**: a path with a `migrations` segment, or ending in `.sql`. Added, deleted: always a decision; modified: a decision only when the text differs after removing blank lines, `--` comment lines and trailing spaces. `adds|changes|removes migration <file>`.
2. **config**: under `.github/`, or ending in `.yml`, `.yaml`, `.toml` (other than `Cargo.toml`, RG-ST26-3). Added, deleted: always; modified: only when the parsed tree differs (`.toml`, comments and layout ignored) or, for YAML, the text differs after removing blank lines, `#` comment lines and trailing spaces. `adds|changes|removes configuration <file>`. `.arbitre/invariants.toml` and every `zones.toml` fall here, by the guide.
A `.toml` that parses on neither side is compared as text like YAML; one that parses on one side only has changed [DA F-8]. Subject key `<file>`; location line 1.

### RG-ST26-7: the decision, ids, order, note
`Decision { id, category, summary, origin, files, locations, coverage, risk }`. `id = "<category>:<subject key>"`, readable on purpose (a decisions file is read by hand, D-5), with **no line number and no summary text** (INV-ST26-4); consumers treat it as an opaque string, never parse it (module names contain `:`) [DA F-7]; ST-28 compares summaries to see a "modified" decision. `files` = the distinct files of `locations`, sorted. Order: category (`dependency`, `public_api`, `module`, `migration`, `config`), then first file, then id; ids are unique in a result. `origin = "structural"`. `note` is `no structural decision in N changed files` exactly when `decisions` is empty, else `None` (RG-16.6, INV-75). `coverage` and `risk` are filled by RG-ST26-8 and 9; `extract` alone leaves `uncovered` and `unrated`.

### RG-ST26-8: coverage (AMB-18, RG-16.2)
`coverage(decisions, &Covering) -> decisions'`, `Covering { violated: set of files, covered: set of files }`, both built by the check (T-5): `violated` = files of the report's violations; `covered` = files of head read without error whose module scope is in the scope of at least one declared rule (base ∪ head, ST-24). For a decision: `violates` if `files ∩ violated ≠ ∅`; else `respects` if `files ∩ covered ≠ ∅`; else `uncovered`. Deleted files are in neither set. Only these two sets feed it (INV-ST26-5). Validation of AMB-18 and the file-level choice: A-5.

### RG-ST26-9: risk
Zones come from every `.ctdd/stories/*/zones.toml` of **base and head** (ST-64's resolver, one source of truth; the strictest zone covering a file wins, `Full` for an uncovered file as the judge does). `risk` = strictest zone over the decision's files: `Full` high, `Std` medium, `Gen` low. A repository declaring no zone file on either side: `unrated`. A decision whose files include `.arbitre/invariants.toml` is `high` in every repository (CONFLIT-12). Choices: A-2.

### RG-ST26-10: size limit (RENVOI-9)
More than `MAX_CHANGED_FILES = 1000` paths after RG-ST26-2: `Err(ChangeTooLarge { files, limit })`, nothing else computed. Exactly 1000 is accepted. Choice: A-4.

### RG-ST26-11: measuring (dev binary and `eval/run.rs`)
- `diff-eval run [--extractor structural|baseline] [--split dev|test|all] --out <file>`: for each case of the split, materialise **base and head** worktrees (as `prelabel` does for head), build snapshots with `repo::list` and `repo::snapshot`, call the chosen extractor, convert to predictions (category kept, `files` sorted, `summary` kept), write the file `score` reads (RG-ST25-3). Default split `dev`; `test` and `all` print the held-out line first. Exit codes as ST-25.
- **baseline** = RG-ST26-2, then by path alone, no content read: any `Cargo.toml` -> `dependency`; any `.rs` -> `public_api`; an added or deleted `mod.rs`, `lib.rs`, `main.rs` or `Cargo.toml` -> `module`; migration and config by RG-ST26-6 with "any change" (no comparison of content). One decision per file.
- Measurement protocol: baseline and extractor are scored on `dev` while working (as many runs as needed); `test` is run **once**, by the last commit of the work, and recorded as it is (A-6). Targets are A-3's.

### RG-ST26-12: contract with the summary (ST-64)
Add-only: `diff.summarize` stores `decisions` (the array of RG-ST26-7, with `coverage` and `risk`) beside the rest of the summary; `diff.summary` returns it; `ChangeTooLarge` stores no `decisions` and sets `decisions_error: "change_too_large"`. Verdict, `rules`, `zones` are unchanged (INV-72). The head snapshot is the one the check used (same source, so the decisions describe the code that was checked).

## Invariants
- INV-ST26-1: `extract`, `coverage`, `risk` are pure: byte-identical output on repeat, whatever the order of `changed`, of the snapshots' paths and of the readers' facts (INV-70).
- INV-ST26-2: no decision has a file under `.arbitre/decisions/` (INV-74).
- INV-ST26-3: a change that only adds or removes blank lines, comments or spaces outside strings in a file of any category decides nothing (INV-75).
- INV-ST26-4: a shift of lines changes only `locations[].line`: `id`, `summary`, `files`, `category` are unchanged.
- INV-ST26-5: `coverage` is a function of `files`, `violated`, `covered` only (INV-71).
- INV-ST26-6: every decision has at least one location and one file, a risk, a coverage; ids are unique.
- INV-ST26-7: the library part (`extract`, `coverage`, `rust/structure.rs`) starts no process and reads no file (the property of `diff.check`, RG-15.1).
- INV-ST26-8: `run` without `--split` never reads a `test` case.

## Case matrix (literal; in-memory snapshots `Snapshot::from_files`)

Base `Cargo.toml` of cases 1 to 9: `[package]\nname = "c"\nversion = "0.1.0"\n\n[dependencies]\nregex = "1"\n`.

| # | Case | Input | Expected |
|---|---|---|---|
| 1 | Dependency added | head adds `serde = "1"` under `[dependencies]` (line 7) | one decision `dependency:Cargo.toml:serde`, `adds dependency "serde" to Cargo.toml`, files `["Cargo.toml"]`, line 7 |
| 2 | Removed | head drops `regex` | `removes dependency "regex" from Cargo.toml`, line = base line 6 |
| 3 | Bumped | `regex = "2"` | `changes dependency "regex" in Cargo.toml` |
| 4 | Moved section | `regex` from `[dependencies]` to `[dev-dependencies]` | one `changes` decision, not two |
| 5 | Reformatted | spaces around `=`, comment lines, blank lines | no decision, note `no structural decision in 1 changed files` |
| 6 | Residual | only `version = "0.2.0"` | one `config` decision `changes build settings of Cargo.toml` |
| 7 | Unparsable head manifest | `[dependencies` | that `config` decision, not silence |
| 8 | New crate | adds `x/Cargo.toml` with two dependencies and `x/src/lib.rs` with `pub fn f() {}` | one `module` decision `creates module rust:x`; no dependency decision, no `public_api` decision |
| 9 | Lockfile only | `Cargo.lock` changed | no decision; note counts 0 files |
| 10 | Pub fn added | lib crate `src/lib.rs` gains `pub fn f() {}` | `public_api:src/lib.rs`, `changes the public API of src/lib.rs: adds 1, removes 0, changes 0` |
| 11 | Signature changed | `pub fn f(a: u8)` to `pub fn f(a: u16)` | `adds 0, removes 0, changes 1` |
| 12 | Body only | `{ 1 }` to `{ 2 }` | no decision |
| 13 | Comment in a pub struct | a `// note` line inside the field list | no decision |
| 14 | Private rename | `fn g` to `fn h` | no decision; `pub fn g` to `pub fn h`: `adds 1, removes 1, changes 0` (CONFLIT-15) |
| 15 | Restricted visibility | adds `pub(crate) fn k` | no decision |
| 16 | Binary-only crate | `pub fn` added in a crate with `src/main.rs` only | no decision |
| 17 | Trait | default method body edited / method signature edited | none / `changes 1` |
| 18 | Module created | adds `src/new.rs` and `mod new;` in `lib.rs` | `module:rust:c::new`, `creates module rust:c::new`, location `src/new.rs:1`; its pub items give no `public_api` decision |
| 19 | Module moved | `src/a.rs` to `src/b.rs`, `mod a;` to `mod b;` | two decisions, `removes module rust:c::a`, `creates module rust:c::b` |
| 20 | Layout switch | `src/foo.rs` to `src/foo/mod.rs`, same content | no decision |
| 21 | Migration | adds `migrations/001.sql` / only a `-- note` line added to an existing one | `adds migration migrations/001.sql` / no decision |
| 22 | YAML config | `.github/workflows/ci.yml`: a `# x` line added / a key value changed | no decision / `changes configuration .github/workflows/ci.yml` |
| 23 | TOML config | `clippy.toml` `a=1` to `a = 1` / `a = 2` | no decision / `changes configuration clippy.toml` |
| 24 | Tool's own file | adds `.arbitre/decisions/b.toml` | no decision (INV-ST26-2) |
| 25 | Invariants file | modifies `.arbitre/invariants.toml` in a repository with no zones | one `config` decision, risk `high` |
| 26 | Order | decisions on `b/Cargo.toml` (dependency), `a.rs` (public_api), `a/Cargo.toml` (dependency) | dependency `a/Cargo.toml`, dependency `b/Cargo.toml`, public_api `a.rs` |
| 27 | Line shift | three blank lines inserted above the added `pub fn` | same `id`, `summary`, `files`; `line` +3 (INV-ST26-4) |
| 28 | Limit | 1000 changed `.md` paths / 1001 | `Ok`, note `no structural decision in 1000 changed files` / `Err(ChangeTooLarge { files: 1001, limit: 1000 })` |
| 29 | Order independence | `changed` and `paths` reversed | identical bytes (INV-ST26-1) |
| 30 | Coverage | files of three decisions: one in `violated`, one only in `covered`, one in neither; a fourth deleted; a fifth in both sets | `violates`, `respects`, `uncovered`, `uncovered`, `violates` |
| 31 | Risk, strictest | decision on files in `Gen` and `Full` | `high`; a `Std` file alone `medium`; a `Gen` file alone `low` |
| 32 | Risk, no self-lowering | base declares a file `Std`, head declares it `Gen` | `medium` |
| 33 | Risk, uncovered | zones declared somewhere, file matched by none | `high`; no zone file on either side: `unrated` |
| 34 | Baseline | `Cargo.toml` reformatted, `src/lib.rs` body edited, `migrations/1.sql` added | baseline: `dependency Cargo.toml`, `public_api src/lib.rs`, `migration migrations/1.sql`; structural: `migration` only |
| 35 | `run` split | set with a `dev` and a `test` case, no `--split` | predictions hold the `dev` case only; with `--split test` the first stdout line is the held-out line |
| 36 | Prediction mapping | structural result with two decisions on one file | predictions carry both, `files` sorted, category names as ST-25 reads them |
| 37 | Summary | `diff.summarize` on a repository with one added dependency | stored summary has `decisions` with that decision; over the limit: no `decisions`, `decisions_error` = `change_too_large`, `verdict` unchanged |
| 38 | Property: cosmetic noise | random insertion of blank lines and `//` or `#` comment lines at line starts of the case-10, 3 and 22 inputs | decisions equal to the un-noised result (INV-ST26-3) |
