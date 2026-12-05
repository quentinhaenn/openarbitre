# Implementation Plan — ST-22: `arbitre diff check`, import boundaries

## Traceability
- Story `01_story.md` (arbitrations 2026-11-06), UX `01b_ux.md` (2026-11-10), specs `02_specs.md` (2026-11-10), architecture `03_archi.md` (2026-11-10, plus the "Amendment of 2026-12-05" at its end). Each arbitration section overrides the text above it.
- Frame: `.ctdd/cadre/04_plan.md` v4.1, § ST-22 and lane D ("Écarts v4.1", PL-13), § Collisions, § Gestes réservés à Quentin; `AGENTS.md`; `CONTRIBUTING.md`.
- Date: 2026-12-05 · Status: v1.1 (DA iteration 1: PASSE AVEC RÉSERVES; F-1 to F-7 folded, marked `[DA F-n]`). Resumed after a pause at phase 4 since 2026-11-10.

## What changed since 2026-11-10 (checked 2026-12-05)

| Change on `main` | Effect on phases 1–3 | Action |
|---|---|---|
| Foundation debt PRs #11–#14 (merged 2026-11-06) | None: already in the base the architecture read (`de6a767` contains `162da8a`) | — |
| Recalibration, cadre v4 / v4.1 (#15–#17, #20) | No change under `crates/`, `scripts/`, `.github/`, `CONTRIBUTING.md`, `Cargo.toml`, `Cargo.lock` since `de6a767` (`git diff --stat`): the code the architecture read is the code today | — |
| Plan v4.1 "Écarts v4.1" / PL-13: PR 0 sets `copy_vcs = true` in `.cargo/mutants.toml` instead of editing the frozen `50-st01-mutation.sh` | **Does not work.** `50-st01-mutation.sh` line 11 fails CI on any tracked `mutants.toml` (`git ls-files \| grep -E '(^\|/)mutants\.toml$'`), and `CONTRIBUTING.md` (Mutation, "only exclusion channel") forbids "any `mutants.toml` file in the repository". cargo-mutants 27.1.0 has no environment variable for `copy_vcs` (only `--copy-vcs`, `--config <path>`, `.cargo/mutants.toml`) | Architecture amended with a short note (end of `03_archi.md`). PR 0 stays a dedicated `ci-change` PR merged before PR 1; **its content is Q-P1** |
| `AGENTS.md` (#19) | Process only: tests must be able to fail ("wrong case tried" in the PR), local mutation `--jobs 1`, draft PRs, no AI trailer, boy-scout rule | Folded into T-12 and every task's completion |
| Plan v4.1 § Collisions, row `scripts/lib/graph.py`: "D (ST-22: source rules migrated to the invariants file)" | Contradicts story arbitration Q2 (a) and RG-ST22-5.1: `graph.py` stays untouched in ST-22 | Story arbitration holds; ST-22 does not touch `graph.py`, so no collision with CI-1 there. Frame row to fix at the next frame edit (noted, not edited here) |
| `ST-A1` PR 2 (lane F, in parallel) adds `ActionDescriptor.pilot_only` (frozen type amendment) and amends conformance check 7 | `wiring/diff.rs` builds an `ActionDescriptor`: the struct gains a field | Rebase rule R-4: whichever merges second adds `pilot_only: false` (or the constructor ST-A1 provides). `diff.check` is not pilot-only |
| Cadre v4 lane D owns `.cargo/mutants.toml` | Moot under Q-P1 (a) | — |

## Technical context
- **Codebase** (`main` at `cf1cd60`): `arbitre-core` (frozen contract: `Module`, `ActionDescriptor`, `Schema`, `Value`, `ActionError`, `conforms`), `arbitre-sqlite`, `arbitre` (CLI; `modules.rs` lists toggleable modules with `#[path]` wiring files; `wiring/fake.rs` is the pattern; `tests/conformance.rs` spawns the binary with the test process's cwd, check 6 asserts exit ∈ {0, 1} for every no-network action). No `arbitre-diff` yet; `graph.py` `ALLOWED` already lists `arbitre-diff: {arbitre-core}`.
- **Stack**: Rust 1.99, edition 2024. New, local to `arbitre-diff` (not shared, no foundation amendment): `toml_edit` 0.25.17 (`default-features = false, features = ["parse"]`, already in `Cargo.lock`), `tree-sitter` 0.27.1, `tree-sitter-rust` 0.24.2 (both in the local registry). Dev: `proptest` (workspace). `git` CLI at run time.
- **Zones** (`CONTRIBUTING.md`): `crates/cli/src/**` is `Gen` (ST-01) except `main.rs`, `modules.rs`, `store.rs`, … `Std` (ST-03, ST-04). Therefore PR 1 mutates `modules.rs` and its mutation baseline runs the `arbitre` package's tests, conformance included, inside cargo-mutants' copy of the tree.
- **Patterns**: functional core (`check_snapshot` pure) / imperative shell (`repo.rs`, `wiring/diff.rs`); output schema beside the value it describes; deterministic reports (`BTreeMap`/`BTreeSet`, explicit sort); test fixtures created in temp directories (`std::env::temp_dir()` + unique name, as `crates/cli/tests/support/mod.rs::tmp`), never committed as Rust packages.

## Decisions taken by this plan (within the specs' latitude)

| # | Decision | Why |
|---|---|---|
| P-1 | PR 0 lands before PR 1 is merged; PR 1 is developed in parallel and its local mutation runs use `cargo mutants --jobs 1 --copy-vcs=true` | PR 0 waits on Quentin's label (hors place, rule 5); development need not wait |
| P-2 | `zones.toml` for ST-22: `Std = ["crates/diff/src/rust/**", "crates/diff/src/repo.rs"]`; everything else in `crates/diff/src/` defaults to `Full`; `wiring/diff.rs` stays `Gen` via ST-01 | Archi § DDD; Full is the default, so only Std needs listing |
| P-3 | Library tests in `crates/diff/tests/` use in-memory `Snapshot`s (a `BTreeMap<path, text>` read function) for everything except listing; listing tests build temp git repositories (`git init`, files left untracked) | Pure core, fast mutation; no committed fixture package (archi constraint) |
| P-4 | The fake language (A-10) lives in `crates/diff/tests/fake.rs` and reaches the core only through the public port; no `cfg(test)` hook in `arbitre-diff` | AC-4.5 must prove the public port is enough |
| P-5 | Determinism property test (A-4) at library level: `proptest` shuffles the snapshot's path list and the order each reader returns facts; the report `Value` and its rendering compare byte-equal | Archi: no test hook in the binary |
| P-9 | `check(cwd)` runs in the order of RG-ST22-2.6: root (`not_a_repository`) → read the invariants file (absent / empty / refused end here) → list files (`repository_unreadable`) → readers → verdict `[DA F-1]` | Precedence holds by construction, tested in T-8 |
| P-10 | Macro bodies are re-parsed to a depth of 32 nested levels; a deeper body is skipped like an unparsable one (D-14). `toml_edit` keeps its default recursion limit (feature `unbounded` off) `[DA F-6]` | Every outcome stays in the exit-code table |
| P-11 | The dogfooding CLI test asserts what does not depend on other lanes: exit 0, `counts.invariants: 2`, `counts.suspect: 0`, `counts.unreadable: 0`, and that `not_checked` contains the 4 `scripts/lib/*.py` and only `KNOWN` extensions. The exact A-9 output is checked once by hand and pasted in the PR body `[DA F-3]` | A new `.py` helper from another lane must not turn ST-22's test red |
| P-6 | The "conformance never gets exit 3" guard (spec Q2 (a)) is one test in `crates/cli/tests/diff.rs`: run `arbitre diff check` with the test's inherited cwd and assert exit ∈ {0, 1}, failure message naming PR 0 / `--copy-vcs` | Makes a `.git`-less copy show up as such |
| P-7 | OSS trials: shallow clones at a pinned tag into the scratch directory (`git clone --depth 1 --branch <tag>`); if the session refuses the clone, Quentin clones (geste G-22c) | Spec dependency "Quentin may have to clone" |
| P-8 | Delivery order inside the lane: PR 0 → PR 1 → PR 2, merge commits only (cadre protocol), one merge at a time | Cadre v4.1 § Protocole d'intégration |

## Pre-plan analysis

### Over-engineering detected
- **A `Repository` trait for listing** (frame "Port Dépôt"): one implementation in ST-22; the `Snapshot.read` function is the seam (archi, rejected options). `ST-A1`'s new `Repo` port is not reused: `arbitre-diff` may depend on `arbitre-core` only, and `Repo` is not merged yet; ST-24 decides whether its revision reading goes through `Repo` (cadre v4.1 § lane D).
- **Parallel extraction**: no; OpenArbitre ~11 ms, tokio ~0.4 s (S4-R).
- **A syn fallback in the reader**: not built; strict + bypass covers tree-sitter's false errors (story Q6). Trials count them.
- **Not added**: `serde`, `toml` 1.x, `ignore`, `gix`, a feature flag per language, a cache in the judge job (archi m-D).

### Under-engineering detected
- **Plan v4.1's PR 0 route** (above): a tracked `.cargo/mutants.toml` reds every PR through the frozen A-7 guard. Q-P1.
- **The `.git` need is permanent and cross-lane**: once PR 1 is merged, any later PR that mutates a `Std` file of `crates/cli/src` (`modules.rs`, `main.rs`: ST-05, ST-33, ST-35, ST-07 each add a line) runs conformance, hence `diff.check`, in a mutation copy. Without PR 0 those baselines go red too. PR 0 must therefore be merged **before** PR 1, and the local mutation command in `CONTRIBUTING.md` and `AGENTS.md` must carry the flag, so agents of other lanes inherit it.
- **Linked worktrees**: agents work in `git worktree`s, where `.git` is a file pointing to `<main>/.git/worktrees/<name>`. A cargo-mutants copy of that file still resolves to the shared git directory, so `rev-parse --show-toplevel` should return the copy's root and `ls-files` read the worktree's index. Plausible but **not verified** (the session refused git outside its worktree). T-0 verifies it; if it fails, local runs use `--in-place` for the `arbitre` package (R-2).
- **Conformance cost**: check 5 (subsets) and 7 (surfaces) now run a full `diff.check` on the checkout several times. Tens of ms each in debug; watched in T-9 (`cargo test -p arbitre` time before/after in the PR body).

### Risks identified

| # | Risk | Probability | Impact | Mitigation |
|---|---|---|---|---|
| R-1 | PR 0 not labelled / Q-P1 not answered in time | Medium | PR 1 cannot merge (red mutation baseline) | P-1: develop PR 1 anyway; geste G-22a listed; Q-P1 asked now |
| R-2 | `--copy-vcs` copy of a linked worktree does not resolve | Low | Local mutation of `arbitre` red in agent worktrees (CI unaffected: `actions/checkout` gives a real `.git` directory) | T-0 checks it; fallback documented in `CONTRIBUTING.md`: `--in-place` for that package locally |
| R-3 | tree-sitter-rust lags edition-2024 syntax used later | Low | Unreadable entry on OpenArbitre's own check | Strict + bypass (story Q6); A-9 green today (S4-R: 0 errors on `crates/`) |
| R-4 | `ST-A1` PR 2 changes `ActionDescriptor` while ST-22 is open | High | Compile error on rebase of the second merged PR | One field to add; whichever merges second rebases (cadre protocol) |
| R-5 | `crates/cli/Cargo.toml`, `modules.rs`, `Cargo.lock` conflicts with ST-05, ST-33 | High | Rebase noise | Cadre rules: one line each, alphabetical; `Cargo.lock` taken from `main` then `cargo check --workspace` |
| R-6 | Macro-argument scanning (archi Q2 (a)) raises false violations in OSS code | Medium | Trials fail RG-ST22-T.1 | Trials (T-11) before merge; a false violation is fixed or documented as a stated limit |
| R-7 | OSS clones refused by the session | Medium | Trials blocked | P-7: Quentin clones |
| R-8 | `test_ci.py` touched by both CI-1 (lane F) and PR 2 | Medium | Rebase on the second | Second merged rebases; both are `ci-change`, Quentin labels both |

## Tasks

PR 0 (`ci-change`): T-0. PR 1 (code): T-1 to T-12. PR 2 (`ci-change`): T-13.

### T-0: Mutation copies keep `.git` (PR 0, `ci-change`)
- **Zone DDD**: Generic (CI).
- **Réf specs**: spec Q2 (a) arbitration, CONFLICT-ST22-1, archi C-1 / Q1 (a), plan v4.1 PL-13, Q-P1.
- **Dependencies**: Q-P1 answered.
- **Description**: under Q-P1 (a): `--copy-vcs=true` on the `cargo mutants` line of `scripts/ci.d/50-st01-mutation.sh` (foundation amendment, one flag); `CONTRIBUTING.md` Mutation: local command gains `--copy-vcs=true`, amendment noted with date and story; `AGENTS.md` line "`cargo mutants --jobs 1`" gains the flag. No path under `crates/`. Verify in an agent worktree (R-2): copy the worktree with its `.git` file to a temp directory, as cargo-mutants does, then check that `git rev-parse --show-toplevel` from the copy's `crates/cli` returns the copy root and `git ls-files --others --exclude-standard` sees a file created in the copy; record the result in the PR body.
- **Deliverable**: one `ci-change` PR, draft then ready; Quentin labels it (G-22a).
- **Completion**: CI green on the PR; the worktree check recorded; merged before PR 1.
- **Effort**: S.

### T-1: Crate `arbitre-diff`, the port and the fact model
- **Zone DDD**: Core (`facts.rs`).
- **Réf specs**: RG-ST22-4.3, 4.4, 2.4 (covers), INV-ST22-14 (locations), INV-ST22-17; archi § The port.
- **Dependencies**: none.
- **Description**: `crates/diff/Cargo.toml` (arbitre-core, toml_edit, tree-sitter, tree-sitter-rust; dev proptest workspace); `lib.rs` module list and the public API signatures; `facts.rs`: `Reader` trait (`language`, `separator`, `segment_ok`, `example`, `handles`, `read`), `Snapshot { paths, read }`, `FileProblem`, `Extraction`, `Reference`, `Unreadable` (+ `AnyOfLanguage`), `QName` (`Ord`, `covers`), `Location` + `Location::at(path, text, byte_offset)` (columns in Unicode scalars, tab = 1, D-13). `zones.toml` (P-2).
- **Deliverable**: `crates/diff/{Cargo.toml, src/lib.rs, src/facts.rs}`, `.ctdd/stories/ST-22/zones.toml`.
- **Completion**: unit tests: `covers` by segment (`rust:std` covers `rust:std::fmt`, not `rust:stdx`, not `fake:std`); `Location::at` on multi-byte characters and tabs gives literal expected columns; `cargo check --workspace` green; `graph.py` green unchanged.
- **Effort**: S.

### T-2: Invariants file reading, every problem with its position
- **Zone DDD**: Core.
- **Réf specs**: RG-ST22-1.1 to 1.8; INV-ST22-1, 2, 3; matrix US-1 rows 1–13, 16, 17; UX § 6.4 texts; D-1, D-2, D-3, D-15.
- **Dependencies**: T-1.
- **Description**: `invariants.rs`: `parse(text, readers) -> Result<Invariants, Vec<Problem>>` with `toml_edit` spans (value position for value problems, table header for a missing key, `1:1` for `format`); one `invalid TOML` problem on syntax error; otherwise every semantic problem; problems sorted (line, column, text); module-name validation through the readers' `language`/`separator`/`segment_ok`/`example`; bypass structure and uniqueness. Reading the file from disk (symlink_metadata, UTF-8) belongs to T-8; T-2 takes text.
- **Deliverable**: `crates/diff/src/invariants.rs` + unit tests.
- **Completion**: one test per refusal reason asserting the exact problem string with its position (E-ST22-1); A-5's two problems in order; empty / comments-only text ≡ absent; `format = 1` alone ≡ no invariant. Wrong case tried once (e.g. sort by text first) and seen failing.
- **Effort**: M.

### T-3: The pure check: matching, verdict, suspect, unreadable, bypass, not checked
- **Zone DDD**: Core.
- **Réf specs**: RG-ST22-1.9, 2.3, 2.4, 2.5, 2.8, 3.1, 3.2, 3.3, 3.4; INV-ST22-4 to 7, 9 to 12, 17; matrix US-2 rows 2–7, US-3 rows 1–16, US-4 row 13; A-4, A-6, A-7, A-10; D-4, D-5, D-6, D-10.
- **Dependencies**: T-1, T-2.
- **Description**: `check.rs`: `check_snapshot(snapshot, invariants_text, readers) -> Outcome`. Order: absent/empty/zero invariants → note, no file read (RG-ST22-3.1); refused → `invariants_refused`, no file read; else each reader's `read`, then matching per (reference, invariant) deduplicated per (location, invariant, imports); `from` = deepest known module; unreadable entries by the two-disjunct scope rule, `AnyOfLanguage` covering every invariant of the language; bypass lifting and stale-bypass texts; `not_checked` = `KNOWN` extensions with no reader ∪ readers' `not_checked`; every list sorted per RG-ST22-2.8. `tests/fake.rs` (P-4) and the determinism property test (P-5).
- **Deliverable**: `crates/diff/src/check.rs`, `crates/diff/tests/fake.rs`, `crates/diff/tests/determinism.rs`.
- **Completion**: matrix rows above pass with a hand-written fake or in-memory Rust snapshot; matrix US-1 rows 14 and 15 (renamed crate suspect; planned crate in `never_imports` accepted, not suspect) `[DA F-4]`; A-10 both halves (violation `fake:b/c`; unregistered → refused text); property test green over ≥ 256 permutations; suspect never changes the verdict (asserted); a bypass never removes a violation (row 10).
- **Effort**: M.

### T-4: Report value, schema, error ids, headline
- **Zone DDD**: Core.
- **Réf specs**: RG-ST22-2.6, 2.7, G.5; INV-ST22-6, 8; UX § 5; archi C-2 (failure `data` at the document's top level).
- **Dependencies**: T-3.
- **Description**: `report.rs`: `Report → Value` (keys `bypassed, counts, note, not_checked, suspect, unreadable, verdict, violations`), `output_schema()`, headline `diff check failed: N violation[s], M unreadable file[s]` (distinct files), error ids `check_failed`, `invariants_refused`, `not_a_repository`, `repository_unreadable` mapped to the frozen categories.
- **Deliverable**: `crates/diff/src/report.rs`, `lib.rs` exports.
- **Completion**: unit test runs `conforms(output_schema(), value)` on every report T-3's tests produce; headline literal cases (1 violation; 2 violations, 1 unreadable file; 0 violations, 2 unreadable files from 3 entries); no absolute path in any value (asserted on a temp-dir run in T-9).
- **Effort**: S.

### T-5: Rust reader, crate and module identity
- **Zone DDD**: Supporting.
- **Réf specs**: RG-ST22-4.1; INV-ST22-13; matrix US-4 rows 11, 12; D-6, D-7, D-11; archi m-A.
- **Dependencies**: T-1.
- **Description**: `rust/cargo.rs`: packages from `Cargo.toml` with `[package]` (nearest enclosing), standard targets only, `[lib] name`, bins, unnameable test/bench/example/build crate segment (`#`), extern prelude (dependency keys incl. `[target.*]` variants, `-` → `_`, plus `std`, `core`, `alloc`); unparsable `Cargo.toml` → `AnyOfLanguage` unreadable for its files; files outside any standard target → `not_checked`.
- **Deliverable**: `crates/diff/src/rust/{mod.rs, cargo.rs}` + unit tests.
- **Completion**: rows 11, 12; a malformed manifest case; a custom `[lib] path` file listed `not_checked`; lib and bin with the same name share a rule.
- **Effort**: M.

### T-6: Rust reader, `use` trees, `extern crate`, resolution, macro bodies, errors
- **Zone DDD**: Supporting.
- **Réf specs**: RG-ST22-4.2 (first two bullets, resolution, macros), 4.3, 3.3 (error location); INV-ST22-14; matrix US-4 rows 1–9; US-2 row 2 (columns 18 and 22); D-12, D-14.
- **Dependencies**: T-5.
- **Description**: `rust/parse.rs`: tree-sitter walk split by node kind (cognitive-complexity lint); `use` leaves (group, nested, glob, `self`, rename, `pub use`); `extern crate`; relative and uniform path resolution after all files of a crate are parsed (known-module set); inline `mod`; module-level item macro bodies re-parsed in place with `set_included_ranges`, recursive, skipped if unparsable; `macro_rules!` bodies ignored; first `ERROR`/`MISSING` node outside macro bodies = `Unreadable.at`, facts of the rest kept.
- **Deliverable**: `crates/diff/src/rust/parse.rs` + unit tests.
- **Completion**: rows 1–9 with literal `imports` and locations; a 40-level nested macro body skipped without crash (P-10); A-6's odd file gives its first error location; reader runs on OpenArbitre's `crates/` with zero unreadable (part of A-9).
- **Effort**: L.

### T-7: Rust reader, code paths and macro arguments
- **Zone DDD**: Supporting.
- **Réf specs**: RG-ST22-4.2 third bullet (spec Q1 (b)), archi Q2 (a), m-B; matrix US-4 row 10.
- **Dependencies**: T-6.
- **Description**: outermost `scoped_identifier` / `scoped_type_identifier` in expressions, types, patterns, bounds, struct literals, macro and attribute paths, counted only when the first segment is `crate`/`self`/`super`/`$crate`/leading `::`, a known local module, or an extern-prelude name not shadowed by a local module; token-tree scan of macro invocation arguments (not `macro_rules!`, never inside string literals) for `ident :: ident …` runs, same rule.
- **Deliverable**: `rust/parse.rs` extension + unit tests.
- **Completion**: row 10; `assert_eq!(x, demo_store::open())` → `rust:demo_store::open`; `"a::b"` in a string → nothing; `Money::new()`, `Self::x`, `Option::Some`, alias path after `use std::fmt` → nothing.
- **Effort**: M.

### T-8: Repository listing and disk reading (shell), `check(cwd)`
- **Zone DDD**: Supporting.
- **Réf specs**: RG-ST22-1.1 (disk read), 2.2, 2.9; INV-ST22-1, 16; matrix US-2 rows 10, 11, 13, 14; D-8, D-9, D-15; archi m-C.
- **Dependencies**: T-3, T-4.
- **Description**: `repo.rs`: root by `git rev-parse --show-toplevel` (not a repository → `not_a_repository` with the absolute directory; other failure or no `git` → `repository_unreadable`); `git ls-files -z --cached --others --exclude-standard` at the root; hardening on every call (`-c core.fsmonitor=false -c core.untrackedCache=false`, `GIT_*` removed, `GIT_CONFIG_NOSYSTEM=1`, `GIT_CONFIG_GLOBAL=<null device>`); directories and missing tracked files skipped; read function with `symlink_metadata` (symlink → `Symlink`), UTF-8 check, fixed neutral texts; invariants file read by path even if ignored. `check(cwd)` wires it to `check_snapshot`.
- **Deliverable**: `crates/diff/src/repo.rs`, `check` in `lib.rs`, tests in `crates/diff/tests/repo.rs`.
- **Completion**: precedence (P-9): outside a repository with no invariants file → 3 `not_a_repository`; a corrupt `.git/index` (rev-parse works, ls-files fails) with a malformed invariants file → `invariants_refused`, with a valid one → `repository_unreadable` `[DA F-1]`; the invariants file as a directory, a symbolic link, unreadable (mode 000), invalid UTF-8 → the four fixed `cannot read the file (<reason>)` problems `[DA F-2]`; the `repository_unreadable` message carries git's first stderr line, so "dubious ownership" is named `[DA F-7]`; temp-repo tests: ignored file absent, untracked file present, symlinked `.rs` unreadable, a repository config naming an fsmonitor program that writes a marker file → marker absent after the check; `git status --porcelain` identical before and after; `HOME`/`TZ`/`LANG` changed → identical report.
- **Effort**: M.

### T-9: Wiring and CLI acceptance
- **Zone DDD**: Generic (wiring), acceptance tests for Core rules.
- **Réf specs**: RG-ST22-2.1, 2.6, 2.10; INV-ST22-15; PROP-ST22-1, 2; A-1 to A-3, A-5, A-7, A-8; matrix US-2 rows 1, 8–14; E-ST22-2, 7; spec Q2 (a) guard.
- **Dependencies**: T-8, T-0 merged for CI (local runs use the flag).
- **Description**: `crates/cli/src/wiring/diff.rs` (`impl<S: Store> Module<S>` like `fake.rs`: id `diff`, one descriptor `diff.check`, empty input, `output_schema()`, not mutating, no network; `execute` = `arbitre_diff::check(current_dir)`, `revalidate` = no problem); `modules.rs` (`mod` line + registration line); `crates/cli/Cargo.toml` dependency line (alphabetical); `crates/cli/tests/diff.rs` building R1 in a temp git repo, asserting outputs byte for byte, exit codes, streams; PROP-ST22-2 with a fresh store and a store holding other modules' data; matrix US-2 row 14: store writes identical before and after, with no pending signal (archi C-3) `[DA F-5]`; guard P-6.
- **Deliverable**: wiring, two `modules.rs` lines, one `Cargo.toml` line, `crates/cli/tests/diff.rs`.
- **Completion**: A-1 to A-3, A-5, A-7, A-8 byte-identical; conformance (unchanged file) green with `diff.check` picked up by checks 1–7; guard P-6 green and seen red once by running it from a `.git`-less copy; `cargo test -p arbitre --all-features` time before/after in the PR body.
- **Effort**: M.

### T-10: Dogfooding, user documentation, frame amendment
- **Zone DDD**: Core (acceptance), Generic (docs).
- **Réf specs**: RG-ST22-5.1, 5.2, 1.10, G.6; A-9; matrix US-5 rows 1–4; E-ST22-8, 11; archi § Frame amendment, GAP-ST22-1.
- **Dependencies**: T-9.
- **Description**: `.arbitre/invariants.toml` = UX § 4; library probes on the real listing with one file's content overridden through `Snapshot.read` (`use std::collections::BTreeMap;` in `crates/core/src/lib.rs` → exactly one `core-no-std` entry at the right line, column 5; `use arbitre_sqlite::SqliteStore;` → `core-stays-alone`); CLI test on the checkout per P-11 `[DA F-3]`; user documentation (`docs/diff-check.md`: format with example, exit codes, direct-only, macro limit, `#[path]`/cfg `mod`, integration tests not covered, edition-2018 resolution, "until ST-24 a PR that weakens an invariant passes", `.arbitre/` protected after PR 2); `CONTRIBUTING.md` "Adding a module" (a module in its own crate adds one dependency line); `.ctdd/cadre/03_archi.md` amendment (French).
- **Deliverable**: `.arbitre/invariants.toml`, probe tests, `docs/diff-check.md`, two doc edits.
- **Completion**: P-11 test and both probes green; exact A-9 output pasted in the PR body; Quentin confirms each description (G-22b, RG-ST22-1.10), recorded in `07_review.md`.
- **Effort**: S.

### T-11: Trials on 2–3 Rust OSS repositories
- **Zone DDD**: — (manual acceptance).
- **Réf specs**: RG-ST22-T.1; E-ST22-10; R-6.
- **Dependencies**: T-9.
- **Description**: ripgrep, regex, tokio at pinned tags (P-7); per repository an invariants file in `.ctdd/stories/ST-22/trials/<repo>.toml` with one invariant expected to hold and one probe; `.ctdd/stories/ST-22/trials.md` with command, exit, counts, run time, every violation and unreadable entry classified (true / false / limit).
- **Deliverable**: `trials/*.toml`, `trials.md`.
- **Completion**: zero unexplained false violation; each false one fixed (back to T-6/T-7) or recorded as a stated limit in `docs/diff-check.md`; false unreadable entries counted.
- **Effort**: S (machine), plus fixes if any.

### T-12: Gate for PR 1
- **Zone DDD**: —.
- **Dependencies**: T-1 to T-11.
- **Description**: `scripts/ci.sh` green locally; `cargo mutants --in-diff <PR diff> --all-features --jobs 1 --copy-vcs=true`: Full files ≥ 85 %, Std ≥ 70 %, non-equivalent survivors killed with exact-value tests; ponytail-review (cadre: every phase 8); PR opened as draft, body states trade-offs (fact model reduced, macro-argument scan, strict + bypass, listing by `git`) with file pointers and the "wrong case tried" per test group; ready when green.
- **Completion**: CI green on the PR after PR 0 is merged.
- **Effort**: S.

### T-13: The judge runs `main`'s binary (PR 2, `ci-change`)
- **Zone DDD**: Generic.
- **Réf specs**: RG-ST22-5.3, 5.4; PROP-ST22-3; matrix US-5 rows 5, 6; E-ST22-9; archi § PR 2, Q3 (a).
- **Dependencies**: PR 1 merged.
- **Description**: `judge.yml`: build `arbitre` from the base checkout (`cargo build --locked --release -p arbitre`, base toolchain), data-only worktree of the head in `$RUNNER_TEMP/head` (hooks off, LFS smudge off), throwaway store, `module enable --module diff`, `arbitre --json diff check` in the head worktree, exit ≠ 0 fails; `judge.py` `PROTECTED += ".arbitre/"` + its test in `test_ci.py`; `CONTRIBUTING.md` judge section states the data-only worktree exception and `.arbitre/` protection.
- **Deliverable**: one `ci-change` PR; Quentin labels it (G-22a); one probe PR (draft, never merged) adding a violation, then closed.
- **Completion**: probe PR red on the judge with the base binary; PR 2 itself green; a PR touching `.arbitre/` without the label is refused (`test_ci.py`).
- **Effort**: S.

## Execution order

```
Q-P1 → T-0 (PR 0, label G-22a) ─────────────────────────────┐ must be merged before PR 1
T-1 → T-2 → T-3 → T-4 ─┐                                     ↓
T-1 → T-5 → T-6 → T-7 ─┼→ T-8 → T-9 → T-10 → T-11 → T-12 (PR 1 merged)
                        │                                     ↓
                        └ (T-5..T-7 parallel to T-2..T-4)     T-13 (PR 2, label G-22a)
```

Duration (cadre v4.1 units): remaining 374 min machine-time budget for the lane-D slot; arbitration of this plan and of PR 0's question ≈ 2 points.

## Gestures reserved to Quentin

| # | Gesture | When |
|---|---|---|
| G-22a | `ci-change` label on **PR 0** (T-0) and on **PR 2** (T-13) | PR 0 as soon as opened (soirée 1); PR 2 after PR 1 merges |
| G-22b | Read and confirm the two descriptions of `.arbitre/invariants.toml` (RG-ST22-1.10) | T-10 |
| G-22c | Clone the trial repositories if the session refuses (P-7) | T-11 |

## C-TDD invariants to verify post-implementation

| Invariant / Property | Task(s) | Verification |
|---|---|---|
| INV-ST22-1 | T-2, T-8 | Disk read by path; ignored invariants file still read |
| INV-ST22-2, 3 | T-2 | One test per refusal reason, exact text and position; all-or-nothing (row 17) |
| INV-ST22-4 | T-3 | Suspect cases (A-7), verdict unchanged |
| INV-ST22-5 | T-3 | Direct only (row 4), prefix by segment (row 5) |
| INV-ST22-6 | T-3, T-4, T-9 | Exit codes and precedence, byte-exact CLI outputs |
| INV-ST22-7 | T-3, T-9 | Permutation property test (P-5); env change (row 13) |
| INV-ST22-8 | T-4, T-9 | Generic renderer, schema `conforms` on every report |
| INV-ST22-9 | T-3, T-10 | `KNOWN` list; OpenArbitre's 4 `.py` |
| INV-ST22-10, 11 | T-3 | Matrix US-3 rows 6–16, A-6 |
| INV-ST22-12 | T-3, T-9 | A-1 |
| INV-ST22-13 | T-5 | Row 11, US-5 row 4 |
| INV-ST22-14 | T-6, T-7 | Matrix US-4 literal names and locations |
| INV-ST22-15 | T-9 | `arbitre diff check` reaches `diff.check` |
| INV-ST22-16 | T-8, T-9 | fsmonitor marker absent; `git status` and store unchanged |
| INV-ST22-17 | T-3 | Fake language through the public port |
| PROP-ST22-1 | T-9 | Conformance check 6 (unchanged), guard P-6 |
| PROP-ST22-2 | T-9 | Fresh vs used store, identical report |
| PROP-ST22-3 | T-13 | Probe PR |
| Mutation thresholds | T-12 | Full ≥ 85 %, Std ≥ 70 %, `--jobs 1 --copy-vcs=true` locally |

## Questions for Quentin

**Q-P1. How do mutation copies keep `.git`, now that `.cargo/mutants.toml` turns out to be forbidden?**
Plan v4.1 chose `copy_vcs = true` in `.cargo/mutants.toml` so as not to touch the frozen `50-st01-mutation.sh`. But that same frozen script fails CI on any tracked `mutants.toml` (line 11, rule A-7 in `CONTRIBUTING.md`), and cargo-mutants has no environment variable for this setting. Every route goes through the frozen script.
- (a) Go back to your 2026-11-10 arbitration: add `--copy-vcs=true` to the `cargo mutants` line of `50-st01-mutation.sh`, in a dedicated `ci-change` PR 0 (foundation amendment, one flag; also the local command in `CONTRIBUTING.md` and `AGENTS.md`).
- (b) Keep plan v4.1's shape: relax the script's guard to accept `.cargo/mutants.toml` when it contains exactly `copy_vcs = true`, and add that file. Edits the same frozen script, adds parsing logic, and opens a config channel that A-7 closed on purpose.
- **Recommendation: (a).** Smallest change, already arbitrated once, and the flag protects every lane: once `diff` ships, any PR that mutates `modules.rs` or `main.rs` runs the conformance test, and with it `diff check`, inside a mutation copy.

**Minor points decided by this plan** (reversible): P-1 to P-11 above; ST-22 leaves `graph.py` untouched despite the frame's collision row (story Q2 (a) holds); the frame row is fixed at the next frame edit.
