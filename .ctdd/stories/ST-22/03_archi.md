# Architectural Framing — ST-22: `arbitre diff check`, import boundaries

## Traceability
- Inputs: `01_story.md` (arbitrations 2026-11-06), `01b_ux.md` (arbitrations 2026-11-10), `02_specs.md` (arbitrations 2026-11-10). Each arbitration section overrides the text above it.
- Spike: `.ctdd/spikes/S4-R.md` (GO with reservations; Q1 port signature and Q5 placement are settled here), throwaway code `spike/s4r:spikes/s4r/`.
- Frame: `.ctdd/cadre/03_archi.md` ("Fonctions du module decision diff", "Port Dépôt", D-2, "Rapports déterministes"); `CONTRIBUTING.md` ("Frozen contract (ST-04)", "Adding a module", "The judge", "Zones").
- Code read on `st-22/story` (2026-11-10): `crates/core` (`module.rs`, `error.rs`, `catalog.rs`), `crates/cli` (`main.rs`, `modules.rs`, `wiring/fake.rs`, `tests/conformance.rs`), `crates/sqlite/Cargo.toml`, `Cargo.toml`, `Cargo.lock`, `scripts/lib/graph.py`, `scripts/lib/judge.py`, `scripts/ci.d/*.sh`, `.github/workflows/{ci,judge}.yml`, `.ctdd/stories/ST-0*/zones.toml`. cargo-mutants 27.1.0, `toml` 1.1.2, `toml_edit` 0.25.17, `tree-sitter` 0.27.1 sources read from the local registry.
- Date: 2026-11-10 · Status: DRAFT.

## Summary

1. **One new crate, `arbitre-diff` (`crates/diff`), with the Rust reader as a module inside it** (S4-R Q5 (a)). No feature flag, no second crate: one language, one grammar.
2. **The port is fed the whole repository, contents read on demand** (S4-R Q1 (a)): `Reader::read(&Snapshot) -> Extraction`, where `Snapshot` = sorted repository paths + a read function. The pure check takes a snapshot, the invariants text and a list of readers, so tests (fake language, file-order permutation, OpenArbitre probes) run without git and without the binary.
3. **The ST-22 fact model is smaller than S4-R's**: modules, references, unreadable files, not-checked files. `Symbol`, `Call`, `TypeRef`, `Visibility` wait for ST-23 (no user before it). `use`, `extern crate` and code paths (spec Q1 (b)) are one fact kind, `Reference`.
4. **Code paths count when their first segment is `crate`/`self`/`super`/`$crate`, a known local module, or a crate of the package's extern prelude** (its `Cargo.toml` dependency keys + `std`, `core`, `alloc`). That is what tells `demo_store::open()` from `Money::new()` without name resolution.
5. **Files are listed by the `git` CLI** (`rev-parse` + `ls-files`), hardened: no system or global git config, no fsmonitor, no `GIT_*` variables. No new crate, deterministic across machines, nothing from the repository runs.
6. **TOML through `toml_edit` 0.25.17** (`parse` feature only): already in `Cargo.lock` (via `proc-macro-crate`), keeps byte spans of keys, values and table headers, which the "every problem with its position" rule needs. No serde.
7. **Wiring follows `CONTRIBUTING.md` literally**: `wiring/diff.rs` implements `Module<SqliteStore>` (descriptor, working directory, one call); every rule-bearing line lives in `arbitre-diff`, including the output schema next to the value it describes.
8. **Blocking finding: cargo-mutants copies the tree without `.git`** (27.1.0, `copy_tree.rs`, `VCS_DIRS`). The ST-22 code PR touches `modules.rs` (zone `Std`, mutated), so the `arbitre` package's tests, conformance included, run in a copy where `diff check` exits 3 and check 6 fails the baseline. Arbitration Q2 (a) holds only with `--copy-vcs=true` in the frozen `50-st01-mutation.sh`: a foundation amendment, landed as a `ci-change` PR **before** the code PR (Q1 below).
9. **`graph.py` does not change**: `arbitre-diff → {arbitre-core}` is already in `ALLOWED`, and `arbitre` may already reach it. The second `ci-change` PR touches `judge.yml` (build `main`'s binary, run it on a data-only worktree of the head), `judge.py` (`.arbitre/` protected) and `test_ci.py`.

---

## Codebase scope

### Impacted modules

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/diff/` (`arbitre-diff`) | — | Direct: invariants file, port, check, report, Rust reader, repository listing | **Create** |
| `crates/cli/src/wiring/diff.rs` | — | The `diff` module: one action `diff.check` | **Create** |
| `crates/cli/src/modules.rs` | Toggleable modules list | One `mod` line, one `all.push`/`extend` line | Extension (2 lines) |
| `crates/cli/Cargo.toml` | CLI dependencies | `arbitre-diff = { version = "0.1.0", path = "../diff" }` (GAP-ST22-1) | Extension (1 line) |
| `Cargo.toml` (root) | Workspace | Nothing: `members = ["crates/*"]` picks `crates/diff` up | None |
| `crates/cli/tests/diff.rs` | — | CLI acceptance, dogfooding, "never exit 3 here" guard | **Create** |
| `crates/cli/tests/conformance.rs` | Generic conformance (frozen) | Picks `diff.check` up with no edit; runs it in the checkout (cwd = `crates/cli`) | None |
| `crates/core` | Contracts | Used as is: `Module`, `ActionDescriptor`, `Schema`, `Value`, `ActionError`, `conforms` | None |
| `.arbitre/invariants.toml` | — | OpenArbitre's two invariants (UX § 4) | **Create** (code PR) |
| `CONTRIBUTING.md` | Contributor rules | "Adding a module": a module in its own crate adds one dependency line; local mutation runs need `--copy-vcs=true` | Extension (code PR) |
| `scripts/ci.d/50-st01-mutation.sh` | Mutation (frozen, `*-st01-*`) | `--copy-vcs=true` on the `cargo mutants` line | **Amendment**, PR 0 (Q1) |
| `.github/workflows/judge.yml` | Judge (protected) | Build `main`'s `arbitre`, run `diff check` on the head's files | Extension, PR 2 |
| `scripts/lib/judge.py`, `scripts/lib/test_ci.py` | Judge (protected) | `.arbitre/` in `PROTECTED` + its test | Extension, PR 2 |
| `scripts/lib/graph.py` | Cargo graph rules | — | **None** |
| `.ctdd/cadre/03_archi.md` | Frame | Amendment of "Fonctions du module decision diff" (below) | Text, code PR |

### Target tree

```
crates/diff/                         arbitre-diff (native only)
├── Cargo.toml                       arbitre-core, toml_edit, tree-sitter, tree-sitter-rust; dev: proptest (workspace)
├── src/
│   ├── lib.rs                       public API: check(cwd), check_snapshot(..), readers(), output_schema(); error ids
│   ├── facts.rs                     the port: Reader, Snapshot, FileProblem, Extraction, Reference, Unreadable, QName, Location
│   ├── invariants.rs                .arbitre/invariants.toml → Invariants, or every problem with its position
│   ├── check.rs                     matching, verdict, suspect, unreadable + bypass, not_checked, sorting → Report
│   ├── report.rs                    Report → Value, and the output Schema that describes it
│   ├── repo.rs                      I/O shell: repository root, file listing (git), disk read function
│   └── rust/                        Rust reader (the only language-aware code)
│       ├── mod.rs                   impl Reader for Rust
│       ├── cargo.rs                 packages, targets, crate names, extern prelude (Cargo.toml via toml_edit)
│       └── parse.rs                 tree-sitter walk: modules, use trees, extern crate, code paths, macro bodies, errors, resolution
└── tests/
    ├── fake.rs                      fake language through the public port (AC-4.5, A-10)
    └── …                            planner's split
crates/cli/src/wiring/diff.rs        impl Module<SqliteStore>
crates/cli/tests/diff.rs             fixtures built in temp git repos; dogfooding on the checkout
.arbitre/invariants.toml
```

File names are indicative; the crate boundary, the port and the "pure check / I/O shell" split are structural.

---

## Existing patterns identified

| Pattern | Location | Respect? | Notes |
|---|---|---|---|
| One crate per module, Cargo graph as guard | `03_archi.md` § Crates cibles; `graph.py` `ALLOWED` | Yes | `arbitre-diff` depends on `arbitre-core` only. Already allowed. |
| Module = one wiring file + one `modules.rs` line | `CONTRIBUTING.md` "Adding a module"; `wiring/fake.rs` | Yes | The dependency line in `crates/cli/Cargo.toml` is the accepted GAP-ST22-1. |
| Functional core, imperative shell | `03_archi.md` § Patterns | Yes | `check_snapshot` is pure on (snapshot, invariants text, readers). `repo.rs` and `wiring/diff.rs` are the shell. |
| Output checked against the declared schema | `main.rs` `settle` → `conforms` | Yes | Success `data` must match `output`: the schema lives in `report.rs` beside the builder, and a unit test runs `conforms` on every report the tests produce. Failure `data` is not schema-checked (same value, through `ActionError::with_data`). |
| Result document, generic renderer (frozen) | `core::error::document`, `core::render` | Yes, unchanged | Failure `data` sits at the **top level** of the JSON document, next to `error`, not inside it (see Conflicts, C-2). |
| Deterministic reports | `03_archi.md` § "Rapports déterministes" | Yes | Readers may produce in any order; `check.rs` sorts every list and deduplicates. `BTreeMap`/`BTreeSet` only in the core of the crate. |
| Shared dependencies in `[workspace.dependencies]` | `graph.py` rule (e) | Yes | `proptest` and `serde_json` (if used in tests) with `workspace = true`. `toml_edit` and `tree-sitter*` are used by one crate: local. |
| Zones per story | `.ctdd/stories/ST-xx/zones.toml` | Yes | Written by the plan (see DDD). `crates/cli/src/**` is already `Gen` (ST-01); `wiring/diff.rs` stays there. |

---

## Interfaces to define

### The port (`arbitre-diff::facts`) — S4-R Q1 (a), amended

```
Trait Reader:                                   // one per language; registered in readers()
    - language() -> &'static str                 // tag: "rust"
    - separator() -> &'static str                // "::"; the core splits rule paths with it
    - segment_ok(segment) -> bool                // Rust: identifier, not crate/self/super/$crate
    - example() -> &'static str                  // "crate::module", for the "must look like" message
    - handles(path) -> bool                      // Rust: *.rs
    - read(&Snapshot) -> Extraction              // whole repository at once

Snapshot:
    - paths: [repository-relative path]          // '/' separators; order is not significant
    - read(path) -> Text | FileProblem           // lazy: a reader reads its files and its layout files (Cargo.toml)

FileProblem: CannotRead | NotUtf8 | Symlink     // fixed neutral texts (RG-ST22-3.3), no OS message

Extraction:
    - modules: [QName]                           // every module found, unreadable files included (suspect, RG-ST22-1.9)
    - references: [Reference]
    - unreadable: [Unreadable]
    - not_checked: [path]                        // handled extension but no identity (D-6, m-A below)

Reference: at: Location, from: QName, target: QName   // `use` leaf, `extern crate`, or code path; resolved
Unreadable: path, at: Location, detail: &'static str, module: QName | AnyOfLanguage   // AnyOfLanguage = D-11
QName: lang: &'static str, segments: [String]   // Ord; covers(a, b) = same lang ∧ a.segments prefix of b.segments
Location: path, line, column                    // from 1; column in Unicode scalars, tab = 1 (D-13)
    + Location::at(path, text, byte_offset)     // the one conversion every reader and the invariants parser use
```

Differences from S4-R, all deliberate:
- `read` instead of `extract(&[SourceFile])`: same "whole snapshot" signature (Q1 (a)), contents fetched on demand so the core never reads `README.md` or `target/`-like files it will not use. ST-24's base/head reading plugs in as another `read` function (`git show rev:path`), with no port change.
- One `Reference` kind instead of `Depends` + `Call` + `TypeRef`: ST-22's single rule family does not distinguish them (spec Q1 (b)). ST-23 adds kinds when `never_calls` needs them.
- `segment_ok` and `example` added: rule validation (RG-ST22-1.5) and its message are language-specific; the core must not know Rust identifiers.
- No `Sync`, no parallelism: OpenArbitre extracts in ~11 ms, tokio in 0.4 s (S4-R § 7).

### Public API of `arbitre-diff`

```
readers() -> [Box<dyn Reader>]                  // vec![Rust]; "adding a language" = one line here
check(cwd: &Path) -> Result<Value, ActionError> // shell: repo root, listing, disk read, check_snapshot, to Value
check_snapshot(snapshot, invariants: Option<&str>, readers: &[&dyn Reader]) -> Outcome   // pure
output_schema() -> Schema                        // the report's schema, used by wiring/diff.rs
```

`Outcome` is the report or the error (`invariants_refused` with its problems, `not_a_repository`, `repository_unreadable`). Error ids added by ST-22: `check_failed`, `invariants_refused`, `not_a_repository`, `repository_unreadable` (RG-ST22-G.5).

### Wiring (`crates/cli/src/wiring/diff.rs`)

`impl Module<SqliteStore>` (or `impl<S: Store> Module<S>`, as `fake.rs` does): `id() = "diff"`; `actions()` = one descriptor `diff.check` (empty input object, `output_schema()`, not mutating, `requires_network = ∅`); `execute` = `arbitre_diff::check(&std::env::current_dir())` (a failing `current_dir` → `repository_unreadable`); `revalidate` = no problem (the module has no records). The working directory is the process's (GAP-ST22-2): no `Context` change.

### Interfaces extended
None. `Module`, `Context`, `ActionError`, `Schema`, `document`, `render`, the conformance tooling: unchanged.

---

## How the Rust reader works (frame for the planner)

### Identity: package, target, crate, module (RG-ST22-4.1)
- Packages: every repository file named `Cargo.toml` whose table has `[package]`. A `.rs` file belongs to the nearest enclosing package directory.
- Targets, from the standard layout only: `src/lib.rs` (+ `src/**` when a lib exists), `src/main.rs` (+ `src/**` when no lib), `src/bin/<x>.rs`, `src/bin/<x>/**`, `tests/`, `benches/`, `examples/`, `build.rs`. Library crate name: `[lib] name`, else package name with `-` → `_`; bins as RG-ST22-4.1.
- Test, bench, example and build targets get a crate segment no rule can name (S4-R's `<crate>#tests`; `#` fails `segment_ok`), so no rule covers them and they need no parse in ST-22. They count in `checked_files` (A-2).
- Module path from the file path (`lib.rs`/`main.rs`/`mod.rs` = parent); inline `mod x { }` adds submodules; `#[path]`, `include!`, cfg-gated `mod` not followed (M-3).
- **Custom target paths** (`[lib] path`, `[[bin]] path`) are not read: a `.rs` file of a package that falls in no standard target is listed `not_checked` (m-A).
- A `Cargo.toml` that does not parse: every `.rs` file under it is `Unreadable { module: AnyOfLanguage }` (D-11).

### References (RG-ST22-4.2, spec Q1 (b))
- **`use` trees**: one reference per leaf (group, nested group, glob → the globbed path, `self` → parent, rename → original), `pub use` included. First segment: `crate`/`self`/`super`/`$crate` resolved; otherwise the local module `<current>::<first>` if that module is known in the crate, else the crate `<first>` (uniform path, HYP).
- **`extern crate x`** → `x`.
- **Code paths**: the outermost `scoped_identifier` / `scoped_type_identifier` (expressions, types, patterns, trait bounds, struct literals, macro invocation paths, attribute paths such as `#[tokio::main]`). Its first segment makes it a reference only if it is `crate`/`self`/`super`/`$crate`/a leading `::`, a known local module, or a name of the target's **extern prelude** (dependency keys of `[dependencies]`, `[dev-dependencies]` and their `[target.*]` variants, `-` → `_`, plus `std`, `core`, `alloc`) not shadowed by a local module. Everything else (`Money::new`, `T::default`, `Self::x`, `Option::Some`, an alias brought in by `use`) is not a reference. An alias path adds nothing the `use` that introduced it did not already report (m-B).
- **Macros**: item-position macro bodies at module level are re-parsed as items in place (`Parser::set_included_ranges`, exact locations, recursive, S4-R reservation 2); a body that does not parse is skipped (D-14). `macro_rules!` bodies are never read. Arguments of macros in expression position: Q2.
- **Errors**: the first `ERROR`/`MISSING` node of the file outside macro bodies (lowest byte) is the `Unreadable.at`; the facts of the rest of the file are kept (RG-ST22-3.3).
- **Resolution is per crate after all its files are parsed** (known-module set), which is why the port sees the whole snapshot.

### Repository listing (`repo.rs`, RG-ST22-2.2, 2.9)
- Root: `git rev-parse --show-toplevel` from the working directory. Failure with "not a git repository" (bare included) → `not_a_repository`; `git` missing or any other failure → `repository_unreadable`.
- Files: `git ls-files -z --cached --others --exclude-standard` run at the root. Entries that are directories (submodules, nested repositories) are skipped; tracked files missing on disk are skipped (not "on disk"); non-UTF-8 names are converted lossily and then fail to read (`CannotRead`), so a `.rs` one in scope is unreadable, never silently passed.
- Hardening, on every `git` call: `-c core.fsmonitor=false -c core.untrackedCache=false`; every inherited `GIT_*` variable removed; `GIT_CONFIG_NOSYSTEM=1` and `GIT_CONFIG_GLOBAL=<null device>`. Effect: no repository-configured program runs, and the listing does not depend on the machine (m-C). `ls-files` neither writes the index nor runs filters or hooks.
- The invariants file is read by path from disk (D-15), `symlink_metadata` first (RG-ST22-1.1). The `read` function also checks `symlink_metadata` (D-8).
- Paths are sorted by the core, never trusted in git's order.

### Rejected options
| Option | Why not |
|---|---|
| `ignore` crate (ripgrep) for the listing | ~8 new crates; re-implements gitignore but not git's view (a force-added ignored file is tracked, `ignore` skips it); still needs a `.git` to scope `.gitignore` files. |
| `gix` | Large dependency tree for two read-only calls. |
| `toml` 1.1 `DeTable` | Works (spanned, no serde with `parse` only) but adds `toml` + `serde_spanned`; `toml_edit` is already locked and exposes header spans directly. |
| `syn` | S4-R: loses the whole file on one error; tree-sitter loses one node. The port keeps a syn fallback local to the reader. |
| Reader in its own crate `arbitre-diff-rust` | No second language yet; a crate per grammar is worth it when a third grammar weighs on the build (S4-R Q5). |
| `impl Module` inside `arbitre-diff` | Would work (generic over `S: Store`), but `CONTRIBUTING.md` puts the `Module` impl in the wiring file; keeping it there leaves `arbitre-diff` free of `async`/`Context`. |
| A `Repository` port trait (frame "Port Dépôt") | One implementation in ST-22. The `Snapshot.read` function is the seam; ST-24 adds a second `read`, not a trait. |

---

## Dependencies

### Internal
| Dependency | Type | Coupling |
|---|---|---|
| `arbitre-core` (`Value`, `Schema`, `Property`, `ActionError`, `conforms`) | Compile, sync | Frozen contract types only. |
| `arbitre` (cli) → `arbitre-diff` | Compile | One dependency line, one wiring file. |
| Store | Runtime, via the foundation | `diff.check` reads and writes nothing; the gate (enabled state) and the foundation's signal display are outside the module (C-3). |

### External
| Dependency | Version | Notes | Risk |
|---|---|---|---|
| `toml_edit` | `0.25.17`, `default-features = false, features = ["parse"]` | Already in `Cargo.lock` (via `proc-macro-crate`), with `toml_parser`, `toml_datetime`, `winnow`: no new package. Pre-1.0: API churn is contained in `invariants.rs` and `rust/cargo.rs`. | Low |
| `tree-sitter` | `0.27.1` (default features) | `regex`, `streaming-iterator`, `tree-sitter-language`; build: `cc` (already locked through `libsqlite3-sys`), `serde_json` (already locked). Needs a C compiler, which `rusqlite` `bundled` already requires: no new toolchain requirement. Fails on `wasm32` (S4-R): irrelevant, `arbitre-diff` is native and not on the browser list. | Low |
| `tree-sitter-rust` | `0.24.2` | Measured by S4-R: 8,717/8,717 `use` facts identical to syn; 3/96 false errors on `syn` 3.0.9 (strict + bypass covers it, story Q6); 0 errors on OpenArbitre's `crates/` (edition 2024). | Medium (grammar lag), mitigated by bypass |
| `git` CLI | any ≥ 2.25 on `PATH` | `rev-parse`, `ls-files`; already required by the repository's own tooling. Absent → exit 3 `repository_unreadable`. | Low |
| cargo-mutants | 27.1.0 (pinned) | Copies the tree without `.git` unless `--copy-vcs=true`: Q1. | **Blocking** until PR 0 |

`graph.py` rules: (a) satisfied, the table already lists `arbitre-diff: {arbitre-core}`; (b), (c) only concern the browser list; (d) no TLS crate; (e) no new shared dependency. **No change to `graph.py`.**

---

## Delivery: three PRs, in this order

| PR | Label | Content | Why this order |
|---|---|---|---|
| **PR 0** | `ci-change` (foundation amendment, Q1) | `50-st01-mutation.sh`: `--copy-vcs=true` on the `cargo mutants` line; `CONTRIBUTING.md`: local command gets the flag, amendment noted | The code PR's mutation baseline runs the `arbitre` package's tests (`modules.rs` is mutated), conformance included, in a copy of the tree: without `.git`, `diff.check` exits 3 and check 6 fails. A `ci-change` PR cannot carry `crates/`, so the flag lands first. |
| **PR 1** | — | `crates/diff`, `wiring/diff.rs`, `modules.rs` lines, `crates/cli/Cargo.toml` line, `crates/cli/tests/diff.rs`, `.arbitre/invariants.toml`, `zones.toml`, user documentation, `CONTRIBUTING.md` "Adding a module", frame amendment | — |
| **PR 2** | `ci-change` | `judge.yml` step, `judge.py` `PROTECTED += ".arbitre/"`, `test_ci.py`; `CONTRIBUTING.md` judge section | Needs `main`'s binary to have `diff` (RG-ST22-5.3). `.arbitre/` cannot be protected before PR 1, or PR 1 (which adds the file and touches `crates/`) could never pass the judge. |

### PR 2: the judge step (RG-ST22-5.3)
1. The existing checkout is `main`'s code (`pull_request_target`). `rustup toolchain install` (base's `rust-toolchain.toml`), then `cargo build --locked --release -p arbitre` in it. Nothing of the head takes part in the build.
2. The head's files on disk as **data**: `git worktree add --detach "$RUNNER_TEMP/head" "$HEAD"` with hooks off (`-c core.hooksPath=/dev/null`) and `GIT_LFS_SKIP_SMUDGE=1`. The runner's git config names no filter; the head's `.cargo/`, `build.rs`, `rust-toolchain.toml` are never used because nothing is built there (Q3).
3. `ARBITRE_STORE="$RUNNER_TEMP/store"`, `arbitre module enable --module diff` (D-2), then `arbitre --json diff check` with cwd `$RUNNER_TEMP/head`. Exit ≠ 0 fails the job. The step ignores labels: a `ci-change` PR touches no `crates/`, so it passes on `main`'s Rust.
4. Cost: one release build per PR event (~1–2 min, `rusqlite` and tree-sitter C included). No cache at first; an `actions/cache` keyed on the base `Cargo.lock` is safe here (no PR code runs in the job) and can be added if the wait hurts (m-D).

---

## DDD classification

| Component | Files | Zone | C-TDD rigour |
|---|---|---|---|
| Invariants file reading, every-problem refusal | `crates/diff/src/invariants.rs` | Core Domain | `Full` — mutation ≥ 85 % |
| Matching, verdict, suspect, unreadable + bypass, sorting | `crates/diff/src/check.rs` | Core Domain | `Full`; determinism by property test over file-order permutations (A-4, library level, no test hook in the binary) |
| Port and fact model | `crates/diff/src/facts.rs` | Core Domain | `Full`; proven open by the fake language (A-10) |
| Report value and its schema | `crates/diff/src/report.rs`, `lib.rs` | Core Domain | `Full` |
| Rust reader | `crates/diff/src/rust/**` | Supporting | `Std` — 70 %; S4-R's measured cases as unit tests (matrix US-4) |
| Repository listing, disk read | `crates/diff/src/repo.rs` | Supporting | `Std`; tested on temp git repos, incl. a repository config naming an fsmonitor program that must not run |
| Wiring | `crates/cli/src/wiring/diff.rs` | Generic | `Gen` (already, ST-01 `crates/cli/src/**`) |
| Judge step | `judge.yml` | Generic | Probe PR (E-ST22-9) |

`zones.toml` is the planner's; the above is the recommended content.

---

## Constraints and limits

- **Frozen contracts unchanged** except the PR 0 amendment (a tooling flag, not a type or a test). Exit codes, `document`, `render`, `Module`, `Context`, conformance: untouched.
- **No test fixture under version control is a Rust package.** The repository checks itself: a committed fixture `Cargo.toml` or `.rs` with a deliberate violation, syntax error or malformed manifest would turn OpenArbitre's own check red (D-11 makes a broken manifest fail every invariant). Fixtures are written by tests into temp directories (`git init`, files left untracked: `--others` lists them, no commit or identity needed), or kept as in-memory snapshots.
- **Conformance runs `diff.check` on OpenArbitre itself** (cwd `crates/cli`, inside the checkout): `main` must stay green on `.arbitre/invariants.toml`, and every run costs one full check (tens of ms). `crates/cli/tests/diff.rs` asserts that this run never exits 3, with a message pointing at `--copy-vcs` (arbitration Q2).
- **OpenArbitre probes (RG-ST22-5.2) are library tests**: the real repository listing with one file's content overridden through `Snapshot.read`. A CLI test may not edit the checkout (RG-ST22-2.9).
- **Determinism**: `Location` columns via the one `Location::at` helper; every list sorted bytewise in `check.rs`; no `HashMap` iteration reaches the report; git's global and system config excluded.
- **Performance**: not a constraint at OpenArbitre's size; tokio-sized repositories ~0.5 s on one thread (S4-R). No parallelism.
- **Platforms**: native only; a C compiler is needed at build time (already true). `git` must be on `PATH` at run time.
- **Lint**: the cognitive-complexity gate applies to `rust/parse.rs`'s tree walk; split by node kind rather than raise the threshold.
- **Edition 2024 syntax**: tree-sitter-rust 0.24.2 read OpenArbitre without error in S4-R; a future syntax it lags on shows up as an unreadable entry on OpenArbitre's own check, liftable by a bypass, never a silent pass.

## Frame amendment (`.ctdd/cadre/03_archi.md` § "Fonctions du module decision diff", S4-R reservation 4, M-6)

To apply in PR 1, in French like the rest of the frame: `extraire_faits(langage, fichier)` becomes `Reader::read(snapshot) -> Extraction` (whole repository, contents on demand; one reader per language registered in `arbitre-diff::readers()`); the readers are modules of `arbitre-diff` (`arbitre-diff::rust`) until a third grammar justifies a crate per language; the "Port Dépôt" is, in ST-22, the `git` listing plus a read function, and becomes a revision-reading function in ST-24 without a trait.

## Anti-patterns and conflicts detected

| # | Item | Location | Impact | Recommendation |
|---|---|---|---|---|
| C-1 | cargo-mutants drops `.git` from its copies | `50-st01-mutation.sh` (frozen), cargo-mutants 27.1.0 `copy_tree.rs` | Arbitration Q2 (a) fails as is: red mutation baseline on PR 1 | Q1 |
| C-2 | Spec A-3 places the report in `error.data`; the frozen `document` puts failure `data` at the document's top level (`crates/cli/tests/output.rs` `failure_details`) | `02_specs.md` A-3 | Wrong expected JSON in a test | The frozen shape holds; A-3 reads `"data":{…report…}` beside `"error"` (no question). |
| C-3 | RG-ST22-2.9 "writes nothing to the store" vs the foundation's signal display, which marks pending signals read before every action (`main.rs` `execute`) | foundation, frozen | Matrix US-2 row 14 can fail if a signal is pending | The rule binds the `diff` module; row 14 runs with no pending signal (no question). |
| C-4 | RG-ST22-G.4 lists "the workspace member" as a change | root `Cargo.toml` | None: `members = ["crates/*"]` | No root change. |

---

## Questions for Quentin

**Q1. Keeping `.git` in mutation runs (arbitration Q2 (a) is not achievable without touching frozen tooling).**
cargo-mutants 27.1.0 copies the tree **without** `.git` unless `--copy-vcs=true`, and the only channels are the command line in `50-st01-mutation.sh` (frozen `*-st01-*`) or a `mutants.toml` (forbidden by that same script). PR 1 mutates `modules.rs`, so the `arbitre` package's tests, conformance check 6 included, run in a `.git`-less copy: `diff.check` exits 3, the baseline is red.
- (a) Foundation amendment: `--copy-vcs=true` on the mutation command, in a `ci-change` PR 0 merged before the code PR (three PRs instead of two). Cost: `.git` copied into each build directory (3 with `--jobs 3`; a few MB here).
- (b) Foundation amendment of the conformance tooling (`Env` gains a working directory, every module runs in a fixture repository): bigger, reopens frozen test tooling, and the dogfooding test still needs `.git` in the copy.
- (c) `--in-place` (no copy at all): mutation loses `--jobs 3`, CI time roughly triples; also an amendment.
- **Recommendation: (a).** One flag, no type or test changes, and it makes the arbitrated route true.

**Q2. Paths inside macro arguments: `assert_eq!(x, demo_store::open())`, `vec![other::f()]`, `println!("{}", std::f64::consts::PI)`.**
tree-sitter keeps a macro invocation's arguments as an opaque token tree. Spec Q1 (b) counts code paths but does not say whether these are code; D-14 only covers module-level item macros.
- (a) Scan the token trees of every macro invocation (not `macro_rules!` definitions) for `ident :: ident …` token runs and apply the code-path rule (first segment a crate of the prelude, a known module, or `crate`/`self`/`super`). Strings stay strings, so `"a::b"` never matches. Cheap: a linear scan of tokens already in the tree.
- (b) As the spec reads: macro arguments are not seen; documented as part of the macro limit.
- **Recommendation: (a).** Test code and assertions are where agents write fully qualified calls most, and `#[cfg(test)]` code counts (M-2); (b) leaves a one-line way around every boundary. The OSS trials measure the false-alarm cost.

**Q3. The judge reads the PR head from a data-only worktree.**
`CONTRIBUTING.md` says `judge.yml` never checks out the PR head into the working tree. RG-ST22-5.3 needs the head's files on disk for `main`'s binary.
- (a) `git worktree add --detach $RUNNER_TEMP/head $HEAD`, hooks off, LFS smudge off; nothing is built or run there. `CONTRIBUTING.md` states the exception: "a data-only worktree outside the working tree, read by `main`'s binary".
- (b) `git archive $HEAD | tar -x` into a fresh `git init` directory: no worktree, but the head's `export-ignore` attributes would let a PR hide files from the check.
- (c) Defer the judge step to ST-24, where `arbitre` reads git revisions itself (no files on disk).
- **Recommendation: (a).** Same trust boundary as today (no PR code runs), and dogfooding starts in ST-22 as arbitrated.

**Minor points (defaults applied unless you object):**
- m-A. Custom target paths (`[lib] path`, `[[bin]] path`) are not read: a `.rs` file of a package outside the standard layout is listed `not_checked` (extends D-6; honest, never a silent pass).
- m-B. A path through a `use` alias (`use std::fmt; fmt::Debug`) is not a second reference: the `use` already reports it. Reported references are `use` leaves, `extern crate`, and paths that start at a crate, a known module or `crate`/`self`/`super`.
- m-C. `git` runs without system or global config: a developer's global `excludesFile` does not change what is checked, so a local run and CI list the same files (D-2, INV-65). An untracked file ignored only by a personal global rule is checked locally.
- m-D. No build cache in the judge job at first; add `actions/cache` keyed on the base `Cargo.lock` if the extra 1–2 min per PR event hurts.
- m-E. `toml_edit` 0.25.17 (already locked) rather than `toml` 1.1; tree-sitter 0.27.1 + tree-sitter-rust 0.24.2 as measured by S4-R.
- m-F. `wiring/diff.rs` implements `Module`, `arbitre-diff` owns everything else (output schema included); the reader is `arbitre-diff::rust`, no feature flag.

## Arbitrations (Quentin, 2026-11-10)
- **Q1: (a).** `--copy-vcs=true` added to the mutation command in a `ci-change` PR 0, merged before the code PR. ST-22 ships in three PRs.
- **Q2: (a).** Paths in macro call arguments are scanned (not `macro_rules!` definitions, never inside strings).
- **Q3: (a).** The judge reads the head from a read-only `git worktree` in `$RUNNER_TEMP`, hooks and LFS off, with an explicit exception in `CONTRIBUTING.md`.
- **Minor points m-A to m-F:** defaults.

## Amendment of 2026-12-05 (plan v4.1, PL-13)
Plan v4.1 decided that PR 0 sets `copy_vcs = true` in `.cargo/mutants.toml` (cargo-mutants 27.1.0 reads that key) instead of editing the frozen `50-st01-mutation.sh`; PR 0 stays a dedicated `ci-change` PR merged before PR 1. Checked while resuming: the frozen script fails on any tracked `mutants.toml` (line 11, A-7), and cargo-mutants has no environment variable for `copy_vcs`, so that route reds CI. PR 0's content goes back to Quentin as plan question Q-P1 (`04_plan.md`); the rest of this architecture is unchanged. Quentin may reverse either choice.
