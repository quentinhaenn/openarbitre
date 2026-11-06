# Requirements — ST-22: `arbitre diff check`, import boundaries

Sources: `.ctdd/cadre/04_plan.md` § ST-22, § "Arbitrage de Quentin : Rust premier langage de decision diff (2026-11-03)", PL-9, F-9, F-23, F-38, R-3, § Invariants (INV-11, 58 to 69); `.ctdd/cadre/01_story.md` US-14, US-15, hypothesis "Python first"; `.ctdd/cadre/02_specs.md` RG-3.2, RG-14.1 to 14.6, RG-15.1 to 15.6, INV-11, 58 to 69, AMB-14, AMB-15, AMB-16 (frozen), CONFLIT-12, CONFLIT-17, MANQUE-2, arbitration of 2026-11-02; `.ctdd/cadre/03_archi.md` ("Fonctions du module decision diff", "Données du module decision diff", flow "Vérification decision diff", D-2); `.ctdd/spikes/S4-R.md` (verdict GO with reservations, Q1 to Q5, not yet answered); `CONTRIBUTING.md` ("Frozen contract (ST-04)", "Adding a module"); ST-03 exit code table (RG-ST03-3.1); `scripts/lib/graph.py`, `scripts/lib/judge.py`.

Names follow the `CONTRIBUTING.md` glossary. New terms (proposed code names):

| Spec term (French) | Code name |
|---|---|
| invariant de dépôt | invariant |
| fichier d'invariants | invariants file |
| frontière d'import `frontière_import(S, C)` | import boundary (`from`, `to`) |
| portée | scope (the `from` side of a boundary) |
| fait de code | fact |
| extracteur (de faits) | extractor, one per language |
| vérification, verdict | check, verdict |
| violation | violation |
| « non vérifié » (langage non pris en charge) | not checked |
| « non vérifiable » (fichier invalide) | not checkable / partially checked (Q6) |
| « suspect » (invariant sans objet) | suspect |
| juge | judge (`scripts/lib/judge.py`, run from `main`) |

## Context
ST-22 is the first story of lane D. A maintainer writes, in a file versioned with the code, the import boundaries their code must respect ("billing never imports e-mail"), and `arbitre diff check` tells them, without AI and without network, which lines break them. Quentin's arbitration of 2026-11-03 makes Rust the first language and OpenArbitre its first user: the repository's own source rules, today regular expressions in `scripts/lib/graph.py`, become an invariants file that the tool checks on every PR. Spike S4-R showed that a language-neutral way of reading code holds with Rust first and Python plugged in next without touching the check. The plan entry still describes the earlier scope (Python, OSS trials, interview demo); Q1 settles which one ST-22 delivers.

## Target users
- **Repository maintainer**: declares the boundaries of their code and wants a reproducible verdict before merging.
- **Developer who has agents write code**: runs the check locally on what an agent just produced, before reading the diff.
- **Quentin as OpenArbitre maintainer**: the first user; the tool judges its own PRs (dogfooding).
- **Automation author**: runs the check in a job with no device set up (archi D-2). The GitHub Action itself is ST-24.
- **Design partners in interviews** (G-2): see "N violations in your repo" on their own code, if the demo stays in ST-22 (Q1).

## User Stories

### US-1: Declare the import boundaries of my repository
**As a** repository maintainer, **I want** to write in my repository, in a readable file, which parts of my code must never import which others, **so that** these choices are explicit and shared with every human and agent who works on the code (AC-14.1 to 14.4, RG-14.1 to 14.6 for the import boundary family, INV-58 to 62, INV-63 in part, MANQUE-2).

**Acceptance Criteria:**
- [ ] AC-1.1: The invariants file sits at one fixed place in the repository and is versioned with the code. Its place and form: Q3.
- [ ] AC-1.2: Each invariant has a non-empty name, a non-empty plain-language description and one rule. In ST-22 the only accepted rule is the import boundary: "code in scope S never imports anything in C" (RG-14.6, first family).
- [ ] AC-1.3: A rule names code the way the language does (for Rust, crate and module path), tagged with its language. How a rule names code: Q4.
- [ ] AC-1.4: A malformed file is refused as a whole: no invariant of it is applied, and the message names the faulty invariant (or the position, when the file cannot be read at all) and the reason (RG-14.3, INV-60).
- [ ] AC-1.5: Refusal reasons cover at least: unreadable syntax, missing field, empty name or description, unknown rule family, invalid parameter, duplicate name (the duplicate is named), language not supported in a rule.
- [ ] AC-1.6: A rule family of a later story (domain types, forbidden calls: ST-23) is refused as "unknown family" in ST-22, with its name in the message.
- [ ] AC-1.7: An invariant whose scope matches no code of the repository is reported as "suspect", with its name. It does not change the verdict (RG-14.5, INV-62).
- [ ] AC-1.8: AC-14.4 (a non-specialist understands each invariant from its description) is checked by hand on OpenArbitre's own invariants file: Quentin reads each description and confirms.

**Nominal cases:**
- OpenArbitre declares "the core never reaches another arbitre crate" and "the core never uses `std`"; both read, both apply.

**Identified edge cases:**
- Two invariants named the same: the file is refused, naming the duplicate.
- An invariant scoped to a crate that was renamed: "suspect", the check still passes or fails on the other invariants.
- An empty invariants file (present, no invariant): success, with "no invariant declared" `[HYPOTHESIS]`, same as a missing file.

### US-2: Check my repository locally, without AI and without network
**As a** developer who has agents write code, **I want** to run `arbitre diff check` on my repository and get a verdict that names every broken boundary with its exact place, **so that** I know before review whether the code respects the declared boundaries, the same way every time (AC-15.1 local, AC-15.2 to 15.5, RG-3.2, RG-15.1 to 15.3, INV-11, INV-64 to 66, CONFLIT-17, D-2).

**Acceptance Criteria:**
- [ ] AC-2.1: `arbitre diff check` exists when the `diff` module is enabled; `arbitre diff` reaches decision diff (INV-11). Adding the module touches one line of `modules.rs` and one wiring file (`CONTRIBUTING.md` "Adding a module").
- [ ] AC-2.2: The check reads only the repository it is run in and the invariants file in it. It reads no local setting beyond the enabled state, so a job with a throwaway store that ran `arbitre module enable diff` gets the same verdict as a developer's machine (D-2). What "the repository" means for a local run: Q7.
- [ ] AC-2.3: Each violation is reported with: invariant name, its description verbatim, file, line and column, the module that imports and the module it imports.
- [ ] AC-2.4: The verdict covers the whole resulting state of the code: a violation present before the change also fails the check (CONFLIT-17 default, reconfirmation Q5).
- [ ] AC-2.5: Outcomes use the ST-03 table unchanged (AMB-16 frozen, F-38): success → 0; at least one violation → refusal, 1; malformed invariants file → tool error, 3; `diff` not enabled → 4; malformed command → 2.
- [ ] AC-2.6: The check makes no network connection and calls no AI provider. Proven by the generic conformance test, network cut, which picks up `diff.check` with no edit (INV-64, PROP-1).
- [ ] AC-2.7: Same code and same invariants ⇒ the same verdict and a byte-identical report, in human and JSON mode, whatever the order in which files are read. Checked by permuting file order (INV-65, RG-15.2).
- [ ] AC-2.8: Human and JSON output carry the same information (RG-3.4, INV-13): violations, not-checked files, suspect invariants, counts.
- [ ] AC-2.9: Violations are sorted by file, then line, then column, then invariant name `[HYPOTHESIS]`.
- [ ] AC-2.10: A boundary is broken only by a direct import from scope to target. An indirect path (A imports B, B imports C) is not a violation of "A never imports C" (AMB-14 default, direct in v1).
- [ ] AC-2.11: A boundary on a module also covers its submodules: "never import `x`" is broken by an import of `x::y`, not by an import of `xy` (S4-R prefix rule).
- [ ] AC-2.12: The check never writes to the repository and never writes to the store.

**Nominal cases:**
- An agent adds `use arbitre::…` in `arbitre-core`; `arbitre diff check` exits 1 and names "core-stays-alone", its description, `crates/core/src/x.rs:3:5`.
- The same command on `main` exits 0 and says how many invariants were checked.

**Identified edge cases:**
- Several violations on one line (a grouped import): one per imported item, each with its own column.
- One import breaks two invariants: reported once per invariant.
- The invariants file is malformed and the code also breaks a boundary: exit 3 only; no partial verdict is shown, since no invariant applies (AC-1.4).
- Run outside a repository: tool error, 3, naming the directory `[HYPOTHESIS]`.

### US-3: Know what the check did not look at
**As a** repository maintainer, **I want** the report to say which files were not checked and why, and to succeed with a clear note when I declared nothing, **so that** a green verdict never hides code the tool could not read (RG-15.4 to 15.6, INV-67 to 69, AMB-15).

**Acceptance Criteria:**
- [ ] AC-3.1: No invariants file ⇒ success (0) with the note "no invariant declared" (RG-15.6, INV-69).
- [ ] AC-3.2: A source file in a language the tool does not read (Python, TypeScript, … in ST-22) is listed as "not checked" and does not change the verdict (RG-15.4, INV-67). Which files count as source files: minor point M-4.
- [ ] AC-3.3: A Rust file the tool cannot fully read is listed with the place of the problem. Its effect on the verdict: Q6 (AMB-15).
- [ ] AC-3.4: A rule naming a language the tool does not read makes the invariants file malformed (AC-1.5), since that rule could never be checked `[HYPOTHESIS]`.

**Nominal cases:**
- On OpenArbitre, the Python scripts under `scripts/` are listed "not checked"; the verdict is about the Rust crates only.

**Identified edge cases:**
- A repository with no Rust at all and an invariants file with Rust rules: every invariant is "suspect", success, all source files "not checked".
- A file that is valid Rust but that the reader flags as erroneous (S4-R measured 3 of 96 files of `syn`): must not produce a false failure on valid code (Q6).

### US-4: Rust first, and the next language changes nothing in the check
**As** Quentin, maintainer of lane D, **I want** Rust read first, and a second language to come with nothing more than its own reader and one registration line, **so that** the Python story (and later ones) adds a language without touching invariants, verdict or report (arbitration 2026-11-03, its condition "language-neutral from the first one", S4-R).

**Acceptance Criteria:**
- [ ] AC-4.1: Rust code is read without building it and without running anything from the repository (INV-64, trust boundary).
- [ ] AC-4.2: Rust imports are recognised in all their written forms: grouped, nested, glob, `self`, renamed, `extern crate`, and relative paths (`crate::`, `self::`, `super::`) resolved to the full module name (S4-R table).
- [ ] AC-4.3: Imports written inside a module-level macro body (`cfg_x! { use …; }`) are recognised; imports produced by macro expansion are not, and this limit is stated in the user documentation (S4-R reservation 2).
- [ ] AC-4.4: A Rust crate is named as in Rust code (package name with `-` read as `_`, `[lib] name` wins). Integration tests, benches, examples and build scripts are distinct from the library they test, so a rule on `arbitre_core` does not apply to `arbitre_core`'s integration tests (S4-R: 7 false violations otherwise).
- [ ] AC-4.5: A test-only fake language goes through the same invariants file, check and report with no change to them: proof of the arbitration's condition, kept as a test.
- [ ] AC-4.6: The language-neutral way of reading code is the one S4-R proposed, amended where phase 3 decides (S4-R Q1 port signature, Q5 placement are architecture questions, not this story's).

**Nominal cases:**
- The Python story adds its reader and one registration line; OpenArbitre's invariants file and every Rust test still pass unchanged.

**Identified edge cases:**
- `#[path = "…"]` and `cfg`-gated `mod` (OpenArbitre uses `#[path]` in `modules.rs` and in test crates): minor point M-3.
- `use foo::x` where `foo` is both a local module and a crate name: the local module wins when it exists (S4-R heuristic) `[HYPOTHESIS]`.

### US-5: OpenArbitre judges its own PRs with its own invariants
**As** Quentin, **I want** OpenArbitre's source rules to live in its own invariants file and be checked on every PR by the binary from `main`, **so that** the tool is used for real from its first story, and a PR cannot judge itself with modified code (arbitration 2026-11-03).

**Acceptance Criteria:**
- [ ] AC-5.1: OpenArbitre's repository has an invariants file that expresses the source-level rules of `scripts/lib/graph.py` that are import boundaries: `arbitre_core` reaches no other `arbitre*` crate in its source, and `arbitre_core` never imports `std`. Cargo-graph rules (allowed edges, forbidden dependencies in the browser graph, TLS, shared dependencies) stay in `graph.py` (arbitration: "Cargo graph rules stay outside the AST").
- [ ] AC-5.2: `arbitre diff check` passes on `main` with this file.
- [ ] AC-5.3: A deliberate probe (an `use std::…` added to `arbitre-core`'s library code) fails with exit 1 and names the invariant, file, line and column.
- [ ] AC-5.4: In CI, the check runs with the `arbitre` binary built from `main`, never from the PR's code, on the PR's files. Where and when this is wired, given that `scripts/` and `.github/` are protected paths: Q2.
- [ ] AC-5.5: Checked once on the whole repository: the run lists the Python scripts as "not checked" and reports no suspect invariant.

**Identified edge cases:**
- A PR that changes the invariants file itself: in ST-22 the head's file is read as is. The base ∪ head union and the "invariant weakened" alert are ST-24 (CONFLICT-12 arbitration); until then the judge can be fooled by a PR that deletes a rule, which `judge.py`'s own rules do not catch either `[HYPOTHESIS]`.
- The first PR that adds the check: `main`'s binary has no `diff` yet, so the CI step cannot run on that PR (Q2).

## Global business rules
- **No AI, no network, no build of the checked code** in anything ST-22 does (INV-64).
- **Deterministic**: every list in the report is sorted; nothing depends on file system order or the machine (INV-65).
- **The repository is the source of truth** for decision diff data: the invariants file lives in it; the store holds at most the enabled state (archi "Données du module decision diff").
- **Frozen contracts unchanged**: exit code table, `Module`, `Context`, conformance test. If ST-22 needs one changed, that is a foundation amendment and a stop, not a local edit.
- **Lane D ownership**: ST-22 creates `arbitre-diff` and `wiring/diff.rs`; outside them it adds one line to `modules.rs` and nothing else under `crates/`.

## Out of scope
- Domain-type and forbidden-call families (ST-23).
- Reading base and head of a PR, the union of their invariants, the "invariant weakened or removed" alert, the GitHub Action (ST-24).
- Python and every language other than Rust (the Python story, after S4).
- Transitive boundaries (AMB-14: direct only in v1).
- Rules that span two languages (FFI, pyo3): a rule's two sides are in the same language (S4-R).
- Rules on the Cargo dependency graph: they stay in `graph.py`.
- Inheriting invariants from an organisation-wide rules repository (MANQUE-2), unless Q8 says otherwise.
- Decisions, coverage, the decisions file, AI candidates (ST-26 onwards).
- Imports produced by macro expansion, proc macros, `macro_rules!` bodies.
- A report that only lists newly introduced violations (CONFLIT-17 default), unless Q5 says otherwise.
- OSS trials and the interview demo, unless Q1 keeps them here.

## Hypotheses
- [HYPOTHESIS] An empty invariants file behaves like a missing one: success with "no invariant declared".
- [HYPOTHESIS] Violations are sorted by file, line, column, invariant name.
- [HYPOTHESIS] Running outside a repository is a tool error (3).
- [HYPOTHESIS] A rule in an unsupported language makes the file malformed (3), rather than being skipped.
- [HYPOTHESIS] Uniform-path ambiguity in Rust (`use foo::x`) resolves to the local module when one exists.
- [HYPOTHESIS] Until ST-24, a PR that deletes an invariant passes the check; this gap is accepted and named in the user documentation.
- [HYPOTHESIS] Zones: invariants file reading, check and verdict are `Full` (Core); the Rust reader is `Std` (Supporting), per the plan entry. The plan writes `zones.toml`.
- [HYPOTHESIS] `tree-sitter` and its Rust grammar are used by `arbitre-diff` only, so they are not shared dependencies and need no foundation amendment (`CONTRIBUTING.md` "Dependencies"; root `Cargo.toml` uses `crates/*`).

## Questions for Quentin

**Q1. What ST-22 delivers: the plan entry or the 2026-11-03 arbitration?**
The ST-22 entry still says "extracteur Python", "essayé sur 2 ou 3 dépôts OSS" and makes ST-22 the interview demo (PL-9, F-9). The arbitration section of the same plan says ST-22 = Rust reader + OpenArbitre's invariants file, judged with `main`'s binary, and "essais OSS et démo glissent d'une story". S4-R followed the arbitration.
- (a) Arbitration as written: Rust + dogfooding only; OSS trials and demo move to the Python story. PL-9's reason ("demo early") then points at the Python story.
- (b) Arbitration plus 2 or 3 trials on Rust OSS repositories (ripgrep crates, tokio, regex-automata were already parsed by S4-R): catches false alarms before anyone else sees the tool, and gives a demo for Rust-using interviewees. Python demo still with the Python story.
- (c) Plan entry as written: Python first. Contradicts the arbitration and S4-R.
- **Recommendation: (b).** The trials are cheap (corpora already identified, no AI) and are the only check of false alarms outside OpenArbitre before ST-25's harness. Fix the plan entry and PL-9 to match.

**Q2. How OpenArbitre's PRs get checked, given that `scripts/` and `.github/` are protected?**
`judge.py` refuses a PR that touches `scripts/` or `.github/` unless it carries `ci-change`, and a `ci-change` PR may not touch `crates/`. `main`'s binary has no `diff` until ST-22 is merged.
- (a) Two PRs in the ST-22 cycle: the code PR (crate, wiring, invariants file), then once merged a `ci-change` PR that runs `main`'s `arbitre diff check` in `judge.yml`.
- (b) Only the code PR in ST-22; the CI step comes with ST-24 (the CI story), which already touches workflows.
- (c) Run it from `ci.d/` with the PR's own binary: contradicts the arbitration ("never the PR's binary").
- **Recommendation: (a).** The arbitration asks for dogfooding from the first story; the second PR is small and is the only way to respect both the protected paths and "main's binary". Leave `graph.py` untouched in ST-22 (its rule (c) also checks `#![no_std]`, which is not an import); drop the duplicate later once the judge has run green.

**Q3. Where is the invariants file and what form does it take?** (RG-14.1 left it `[À DÉFINIR]`)
- (a) `.arbitre/invariants.toml`: a directory the decisions file (ST-26) joins later.
- (b) `arbitre.toml` at the root, section `[invariants]`.
- (c) A plain line format like S4-R's rules (`rust:arbitre_core !-> rust:std`), no name or description slot.
- **Recommendation: (a)**, TOML (already the repository's config language, and it has room for name and description, which (c) lacks).

**Q4. How does a rule name the code it covers?**
The frame speaks of a "scope" and of files (`legacy/` in RG-14.5's example); S4-R matches on language-tagged module names.
- (a) Module names in the language's own notation, tagged with the language (`rust:arbitre_core`), covering submodules.
- (b) File paths or globs for the scope, module names for the forbidden side.
- (c) Both forms accepted.
- **Recommendation: (a).** One form, proven by S4-R on 6 corpora, and the one that survives a language change (Python's `a.b`). "Suspect" (RG-14.5) then means "no known module matches". Paths can be added later as a second form if users ask.

**Q5. Reconfirm CONFLIT-17: the verdict covers the whole resulting state?**
- (a) Yes: any violation present fails, old or new (default; same code ⇒ same verdict, AC-15.3).
- (b) Only violations the change introduces (needs base and head, so not before ST-24).
- **Recommendation: (a).** OpenArbitre's `main` is green on its rules (S4-R § 4), so dogfooding is unaffected; the cost for repositories that already break their rules is documented in ST-24 (F-23).

**Q6. A Rust file the reader flags as erroneous (AMB-15)**
The frame default fails the check when that file is in an invariant's scope. S4-R measured that the reader flags valid Rust (3 of 96 files of `syn`) and that it still yields the facts around the error.
- (a) Frame default: failure (refusal, 1) when the file is in some invariant's scope; a note otherwise.
- (b) S4-R Q2 (b): the file is listed "partially checked" with the place of the problem; the facts read are checked; the verdict is not affected by the error itself.
- (c) (b), plus a second, stricter reader on flagged files (S4-R Q2 (c)).
- **Recommendation: (b).** (a) produces false failures on valid code, which costs a judge its credibility; (c) waits for evidence from ST-25's harness.

**Q7. On a local run, what is "the repository"?**
- (a) Files on disk that git does not ignore (tracked and new untracked), with their current content.
- (b) The last commit only (`HEAD`).
- (c) Every file under the directory, ignored ones included.
- **Recommendation: (a).** It checks what the agent just wrote, before any commit, and skips `target/` and other ignored files. ST-24 reads git revisions for PRs.

**Q8. MANQUE-2: "extends from the start" for organisation rules?**
- (a) Out of v1 entirely.
- (b) Out of v1, but the file states its format version, so `extends` (or anything else) can be added later without breaking existing files.
- (c) Implement `extends` from a local path now.
- **Recommendation: (b).** One field, no behaviour; `extends` itself waits for a user who asks.

**Minor points (defaults applied unless you object):**
- M-1. AMB-14: direct imports only (AC-2.10).
- M-2. Conditional imports (`#[cfg(test)] use`, `if TYPE_CHECKING:`) count like any other import (S4-R Q4 (a)); revisit if trials show false alarms.
- M-3. `#[path]` and `cfg`-gated `mod` are not followed in ST-22: a file's module comes from its path. OpenArbitre uses `#[path]` in `modules.rs` and in test crates; crate identity stays right, so crate-level rules (all of OpenArbitre's) are unaffected. Following `mod` declarations comes with the Python story's trials (S4-R reservation 3), or in ST-22 if Q1 (b) trials show a need.
- M-4. "Not checked" lists only files with an extension of a known programming language (a short fixed list: `.py`, `.ts`, `.js`, `.go`, `.java`, …); docs, config and data files are silently ignored, so the report is not flooded.
- M-5. The report gives line and column (S4-R measures both exactly); the frame only requires the line.
- M-6. S4-R Q1 (port fed the whole snapshot) and Q5 (readers as modules of `arbitre-diff`) are settled in phase 3 (archi), with the amendment of `03_archi.md` § "Fonctions du module decision diff" that S4-R asks for.

## Arbitrations (Quentin, 2026-11-06)
- **Q1: (b).** Rust first, OpenArbitre as first user, plus 2–3 trials on Rust OSS repositories. The plan entry and PL-9 are corrected to match.
- **Q2: (a).** Two PRs in this cycle: the code, then a `ci-change` PR for the CI step. `graph.py` stays untouched.
- **Q3: (a).** `.arbitre/invariants.toml`.
- **Q4: (a).** Module names tagged with their language (`rust:arbitre_core`).
- **Q5: (a).** CONFLICT-17 reconfirmed: the verdict covers the whole resulting state.
- **Q6: strict, with an explicit bypass.** A file in an invariant's scope that the reader cannot read fully fails the check. No false pass, ever. The maintainer can lift it with an explicit bypass (like `ty: ignore`), scoped to one file and one invariant, and listed apart in every report. Form to settle in specs; recommendation: an exceptions list in the invariants file, not a comment in a file the reader cannot read reliably.
- **Q7: (a).** Files git does not ignore, as they are on disk.
- **Q8: (b).** No organisation rules in v1; the file states its format version.
- **Minor points M-1 to M-6:** defaults as written.
- **Rule language:** closed rule families in v1 (import boundary here, ST-23 next). An open rule language over the extracted facts comes later (backlog BL-3).
