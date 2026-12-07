# Architecture: ST-26, structural decisions of a PR, with their coverage

Crate `arbitre-diff` only, plus one wiring file of `arbitre` (the CLI) for the summary. No new crate, **no new dependency** (`toml_edit` and `tree-sitter-rust` are already local to this crate), no change to `arbitre-core`, `.github/`, `scripts/`. Zones: extractor Supporting / Std, coverage Core / Full (the sheet), dev binary Gen (`zones.toml` of this story).

## Reuse (read before write)
- `facts::{Snapshot, Reader, QName, Location}`: the extractor reads the same snapshots as the check, one reader per language (ST-22). The language-aware code goes **in the reader**, as ST-22 decided: a new defaulted trait method `Reader::structure(&self, snapshot, files) -> Structure` (dependencies, public items, file modules); a language without it contributes nothing.
- `rust/cargo.rs` layout (crates, files with module paths) and `rust/mod.rs::read` (`Extraction.checked`, file to module scope) give the file modules and the lib/bin distinction; `rust/parse.rs`'s tree-sitter setup gives the parser. `structure` reuses them; it does not re-derive crate layout.
- `check.rs::in_scope` (which rule covers which module) and `Report.violations` give coverage; `check::run` is split once into `run_detailed -> (Report, covered files)`, `run` delegating, so no second read of the code.
- ST-24: `changed_files`, base snapshot (a revision reader of `repo.rs`, if ST-24 left one; else T-7 adds `repo::snapshot_at`, a local `git ls-tree` + `cat-file` shell like the ones there).
- ST-64: the zone resolver (`zones.toml` texts and a path to a zone, `Full` by omission) and the stored summary. **One resolver, ST-64's**: ST-26 never writes a second one; if it has not merged when T-6 starts, T-6 and T-7 wait and the other tasks go on.
- ST-25: `eval::case::Decision`, `score`, the dev binary's `worktree` helper (generalised to base and head), `Category` strings. The five-value `extract::Category` is deliberately not shared with `eval::case::Category` (which adds `other`, gold only): two copies of a five-arm list, converted in one 6-line function.

## Target changes

| File | Change | Zone |
|---|---|---|
| `crates/diff/src/extract/mod.rs` (new) | `Category`, `Decision`, `Origin`, `Coverage`, `Risk`, `Extracted`, `ExtractError`, `extract`, ordering, ids, note, limit | Std |
| `crates/diff/src/extract/paths.rs` (new) | exclusions, migration and config classes, text and TOML normalisers (`same_text`, `same_toml`) | Std |
| `crates/diff/src/extract/baseline.rs` (new) | the baseline extractor (RG-ST26-11) | Std |
| `crates/diff/src/extract/risk.rs` (new) | `risk(decision files, zones)` over ST-64's resolver | Std |
| `crates/diff/src/rust/structure.rs` (new) | `Rust::structure`: dependency facts, public items, file modules | Std |
| `crates/diff/src/facts.rs` | `Structure` types and the defaulted `Reader::structure` | Full (existing) |
| `crates/diff/src/coverage.rs` (new) | `Covering`, `coverage` (AMB-18) | Full |
| `crates/diff/src/check.rs` | `run_detailed` (returns the covered files), `run` delegates | Full (existing) |
| `crates/diff/src/eval/run.rs` (new) | `predict(extractor, base, head, case) -> Vec<eval::Decision>`, the category mapping | Std |
| `crates/diff/src/bin/diff-eval.rs` | `run` command; `worktree` for base and head | Gen |
| `crates/diff/src/lib.rs` | `pub mod extract; pub mod coverage;` | Full (existing) |
| `crates/cli/src/wiring/diff.rs` | `decisions` in `diff.summarize` / `diff.summary`, `decisions_error` (after ST-64) | Gen |
| `crates/diff/tests/extract_*.rs`, `tests/fixtures/extract/**` | tests | tests |
| `docs/decisions/ST-26-extractor.md`, `docs/diff-check.md`, `CONTRIBUTING.md` | decision record (measures, baseline, why facts), "Decisions" section, glossary rows | doc |

## Boundaries
- **`extract` is pure**: two snapshots, a list of paths, readers; no git, no disk, no clock, no network (INV-ST26-7). Every I/O (base revision, working tree, worktrees of the harness) belongs to the caller: `repo.rs` shell, the CLI wiring, the dev binary. This keeps `diff.check`'s "no network" property true of the crate (RG-15.1, ST-25 INV-ST25-5).
- **One path from changed files to decisions**: `extract` classifies paths (`paths.rs`), asks each reader for `structure` on base and head, compares facts, builds decisions. Coverage and risk are two functions over that list, applied by the caller that has a report and zones (summary, harness does neither: the harness scores categories and files).
- **Seam for ST-27, 28, 29, 31**: `Decision` is the one record they share. ST-27 stores `id` and reads `files`; ST-28 compares `id` then `summary`; ST-29 renders the array; ST-31 adds `Origin::Ai` and its own decisions in the same list. None changes the shape.

## Data model

```
Category   = Dependency | PublicApi | Module | Migration | Config           // order of output
Decision   { id: "<category>:<subject key>", category, summary, origin: Structural,
             files: Vec<String> (derived, sorted), locations: Vec<(file, line)>,
             coverage: Respects | Violates | Uncovered, risk: High | Medium | Low | Unrated }
Extracted  { decisions: Vec<Decision>, note: Option<String> }
ExtractError = ChangeTooLarge { files, limit }
Structure  { dependencies: Vec<(manifest, name, Vec<"section=spec">, line)>,    // Cargo.toml only
             public_items: Vec<(file, kind, path, signature, line)>,           // lib crates only
             modules: Vec<(QName, file)> }                                     // file modules
Covering   { violated: BTreeSet<String>, covered: BTreeSet<String> }
```
Facts are `BTreeMap`s keyed by their identity, so adds, removes, changes are three set operations and the order of output is free.

## Flows

**extract**: drop excluded paths → limit → classify statuses from `paths` → `structure(base, changed)` and `structure(head, changed)` per reader → diff dependencies, public items, modules → path rules for the rest → decisions → sort, note.
**coverage and risk** (summary): `check::run_detailed` on head with the union of invariants → `Covering` → `coverage`; zone declarations of base ∪ head → `risk`.
**run** (harness): per case: worktrees at base and head → snapshots → `predict` → predictions file → `score` (ST-25).

## Key decisions
- **Facts, not paths** (H-1): path triggers cannot tell a reformatted `Cargo.toml` from a new dependency, nor a renamed private function from a public rename. Parsing both sides makes the cosmetic cases (RG-16.6) fall out as "no fact differs" instead of being special-cased. The baseline is kept to *show* the gain, measured, rather than assume it.
- **Subject keys, readable ids**: identity is `<category>:<manifest>:<name>`, `<category>:<file>`, `<category>:<module name>`: stable under line shifts (ST-28), readable in a TOML the pilot greps (D-5), URL-encoding left to ST-27's route. A hash of the subject would need `sha2` in this crate for no reader's benefit.
- **Per dependency, per file**: granularity of AC-16.1's example ("adds a dependency on X"); scoring is by unit so it does not move the harness numbers (A-1).
- **Public items of library crates by `pub` only**: reachability (module chain) is more code and a measured question; the first version stays a ceiling marked `ponytail:` in the code, with the upgrade path, and T-8 decides from the dev numbers.
- **One module decision for a new crate, nothing else for its own files**: one intent, as the labelling guide says; avoids three decisions for one `cargo new`.
- **Zones from base ∪ head**: the same defence as ST-24's union of invariants: a PR cannot lower its own risk. The invariants file is `high` everywhere (CONFLIT-12).
- **Full read of both snapshots for modules**: the reader already reads everything for the check; `structure` reuses `read`. `ponytail:` cost is two full parses per extraction; restrict to changed files if the eval run shows it slow.

## Alternatives rejected
- A language-neutral extractor with its own tree-sitter calls: breaks "language-aware code only in readers" (ST-22) and duplicates `rust/parse.rs`.
- Decisions from the unified diff text: the thing the whole story avoids.
- A hash id: see above. A decision per changed file: that is the 40-file list again.
- Computing coverage by re-running the check inside `coverage`: a second full read; the split of `run` is smaller.
- A second zone resolver here: two readings of `zones.toml` would drift; ST-64's is the source.

## Risks
- **Labels in the guide are one person's reading**: the extractor tuned on `dev` may encode them; the `test` split and the baseline comparison are the check, with the limit that there is one labeller (ST-25 follow-up 4).
- **Public API over-reporting** (`pub` in private modules of library crates): shows as precision loss in `public_api`; the measure decides whether reachability is needed.
- **ST-23/24/64 slip**: tasks that need them are last and named; the library and the baseline run without them.
- **A dirty working tree against a sha-keyed summary** (ST-64): decisions come from the same head snapshot as the check, so they describe what was checked; keying is ST-64's to settle.
