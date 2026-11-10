# Functional Specifications — ST-22: `arbitre diff check`, import boundaries

## Traceability
- Source: `.ctdd/stories/ST-22/01_story.md` (arbitrations of 2026-11-06), `.ctdd/stories/ST-22/01b_ux.md` (arbitrations of 2026-11-10). Both arbitration sections override the text above them.
- Frame: `.ctdd/cadre/02_specs.md` RG-3.2, RG-3.4, RG-14.1 to 14.6, RG-15.1 to 15.6, INV-11, 13, 58 to 69, AMB-14, AMB-15, AMB-16 (frozen), CONFLIT-12, CONFLIT-17, MANQUE-2; `.ctdd/cadre/03_archi.md` ("Fonctions du module decision diff", "Données du module decision diff", flow "Vérification decision diff", D-2); `.ctdd/spikes/S4-R.md` (port, fact model, tree-sitter-rust, measured pitfalls).
- Frozen socle: `CONTRIBUTING.md` ("Frozen contract (ST-04)", "Adding a module", "Network clients"); ST-03 RG-ST03-2.1 to 2.3 (result document, streams, generic renderer), RG-ST03-3.1 (exit-code table), RG-ST03-G.2; ST-04 RG-ST04-2.2, 2.3 (module not enabled, store reading), RG-ST04-4.2 / conformance check 6, Q6 (a).
- Date: 2026-11-10 · Status: DRAFT.
- Codebase context (branch `st-22/story`, read 2026-11-10): crates `arbitre-core` (`#![no_std]`, `edition.workspace = true`), `arbitre-sqlite`, `arbitre` (bin, `src/main.rs`); `modules.rs` uses `#[path]` for its wiring files; tracked sources: 58 `.rs`, 4 `.py`, 7 `.sh`; no TOML parser and no `serde` declared in the workspace; `judge.yml` runs `main`'s `judge.py` under `pull_request_target`, the PR head fetched into the object database only; the conformance test spawns the binary with the test process's working directory and asserts exit ∈ {0, 1} for every no-network action, network cut (`check_6_network_cut`).

### Conventions
- `US-n`, `AC-n.m`: stories and criteria **of ST-22** (`01_story.md`). `UX-n`, `m-n`: criteria and minor points of `01b_ux.md`. Frame references are prefixed (`frame RG-15.3`).
- Identifiers created here: `RG-ST22-x.y`, `INV-ST22-n`, `PROP-ST22-n`, `E-ST22-n`, `CONFLICT-ST22-n`, `GAP-ST22-n`.
- `[ARB]` derives from an arbitration; `[HYP]` from a hypothesis of the requirements; `[DERIVED]` is needed for an AC to hold; `[Qn]` depends on open question Qn below, written with its recommended answer.

### Completeness analysis
The requirements and the UX are complete enough to specify. Three points were not settled by them and shape the rules: what counts as an "import" in Rust beyond `use` (Q1), how the conformance test gets a repository to run `diff check` in (Q2, a collision with the frozen tooling), and whether OpenArbitre protects its invariants file until ST-24 (Q3). Smaller gaps are settled as defaults (§ Defaults settled here) and grouped in Q4.

## Domain glossary

Terms of `CONTRIBUTING.md` and of `01_story.md`'s table keep their meaning. New or sharpened terms:

| Term | Definition |
|---|---|
| Repository | The git work tree that contains the working directory. Its root is the top of that work tree. |
| Repository files | The files of the repository that git does not ignore (tracked, plus untracked and not ignored), with their current content on disk [ARB story Q7]. Submodules and nested repositories are not entered. |
| Invariants file | `.arbitre/invariants.toml` at the repository root [ARB story Q3]. |
| Invariant | One `[[invariant]]` table: `name`, `description`, `from`, and one rule key. |
| Rule family | The kind of rule, named by its key. ST-22 knows one: `never_imports`. The set is closed in v1 [ARB "Rule language"]. |
| Module name | A language tag and a path in the language's notation: `rust:arbitre_core::store`. Written `lang:seg1::seg2…` for Rust. |
| Covers | Module name `A` covers `B` when both have the same language and `A`'s segments are a prefix of `B`'s (`rust:std` covers `rust:std::fmt`, not `rust:stdx`) [AC-2.11]. |
| Scope (of an invariant) | Every module covered by its `from`. |
| Reader | The language-specific part that turns repository files into facts (S4-R "adapter"). ST-22 ships one: Rust. |
| Reference | A fact "module `m` names module or item `x`, at location `l`" produced by a reader. The Rust forms that count are RG-ST22-4.2 [Q1]. |
| Violation | A reference from a module in an invariant's scope to an item covered by one of its `never_imports` entries. |
| Not checked | A repository file in a known programming language that no reader handles [AC-3.2]. |
| Unreadable entry | A (file, invariant) pair where the file is in the invariant's scope and the reader could not read the whole file [ARB story Q6]. |
| Bypass | One `[[bypass]]` table (`file`, `invariant`, `reason`): lifts the unreadable entry of that pair, and nothing else [ARB story Q6, UX Q2 (a)]. |
| Suspect | An invariant whose `from` covers no module the reader found [AC-1.7]. |
| Report | The `data` value of `diff check`: `bypassed`, `counts`, `note`, `not_checked`, `suspect`, `unreadable`, `verdict`, `violations` (UX § 5). |
| Location | `path:line:column`, repository-relative, `/` separators, line and column from 1 [ARB UX Q1 (a)]. |

## Specifications per User Story

### SPEC-US-1: Declare the import boundaries of my repository
**Ref:** US-1; frame RG-14.1 to 14.6, INV-58 to 63, MANQUE-2; UX § 4, § 6.4.

**RG-ST22-1.1: Fixed place, read as is** `@Invariant` [ARB story Q3, frame RG-14.1, INV-58]
- **Post-conditions:** the check reads `<repository root>/.arbitre/invariants.toml` from disk, whether or not git ignores it, and no other invariants source. In ST-22 the file is read as it is on disk; base ∪ head is ST-24 (frame CONFLIT-12).
- **Error cases:**
  - absent → RG-ST22-3.1 (no invariant declared);
  - present but not a regular readable UTF-8 file (directory, symbolic link, unreadable, invalid UTF-8) → refused (RG-ST22-1.6), problem `.arbitre/invariants.toml: cannot read the file (<reason>)` with a fixed reason text (`not a regular file`, `symbolic link`, `permission denied`, `not valid UTF-8`).

**RG-ST22-1.2: Empty file** `@Invariant` [HYP story, UX § 6.2]
- **Formal expression:** a file that holds no key and no table (only whitespace and comments) ≡ absent. As soon as it holds anything, `format` is required (RG-ST22-1.3).

**RG-ST22-1.3: Format version** `@Invariant` [ARB story Q8 (b), UX m-5]
- **Formal expression:** top-level key `format` is required, an integer, equal to `1`. No other top-level key than `format`, `invariant`, `bypass` is accepted (an `extends` key is an unknown field: MANQUE-2 stays out of v1).
- **Error cases:** missing → `missing field "format"` at `1:1`; other integer `n` → `format n is not supported by this arbitre (supported: 1)`; other type → `"format" must be an integer`; unknown top-level key `k` → `unknown field "k"`.

**RG-ST22-1.4: Invariant structure** `@Invariant` [AC-1.2, AC-1.3, frame RG-14.2, INV-59]
- **Formal expression:** each `[[invariant]]` has exactly the keys `name`, `description`, `from` and one rule key, with:
  - `name`: a string with at least one non-whitespace character and no control character (it is shown on one report line and named by bypasses);
  - `description`: a string with at least one non-whitespace character; shown byte for byte in every violation (UX-4);
  - `from`: one module name (RG-ST22-1.5);
  - `never_imports`: a non-empty list of module names, same language as `from`.
- **Error cases** (texts of UX § 6.4; `<name>` is the invariant's name, or `#k` its 1-based rank when the name is missing or invalid):
  - missing key → `invariant "<name>": missing field "<field>"` (`invariant #3: missing field "name"`);
  - empty `name` or `description` → `invariant "<name>": "<field>" is empty`;
  - wrong type → `invariant "<name>": "<field>" must be a <string|list of strings>`;
  - unknown key `k` (this includes ST-23's families and typos) → `invariant "<name>": unknown field "k" (rules known to this arbitre: never_imports)` [AC-1.6, ARB UX Q3 (a)];
  - no rule key → `invariant "<name>": no rule (expected one of: never_imports)`; two rule keys → `more than one rule` (unreachable while one family exists; kept for ST-23);
  - empty `never_imports` → `invariant "<name>": "never_imports" is empty`.

**RG-ST22-1.5: Module names in rules** `@Invariant` [ARB story Q4 (a), AC-1.3, AC-3.4]
- **Formal expression:** a module name is `<lang>:<path>`. `<lang>` must be the language of a registered reader (`rust` in shipped builds). For Rust, `<path>` is one or more identifier segments joined by `::`, with no leading `::` and no `crate`, `self`, `super`, `$crate` or glob segment (names are already resolved). Test, bench, example and build-script targets cannot be named in v1 (they are not covered by any rule) [default D-7].
- **Error cases:**
  - no tag or bad path → `invariant "<name>": "<field>" must look like "rust:crate::module", got "<value>"`;
  - tag of no registered reader → `invariant "<name>": language "<lang>" is not read by this arbitre (supported: rust)` [HYP story → AC-3.4];
  - `from` and a `never_imports` entry in two languages → `invariant "<name>": "<entry>" is not in the language of "from"` (S4-R: no cross-language edge);
  - a `never_imports` entry that covers `from` (the rule would forbid its own scope) → `invariant "<name>": "<entry>" contains the rule's own scope`.
- **Accepted:** entries that match no code (planned crates, UX m-6); overlapping or repeated entries (each violation is still reported once per invariant, RG-ST22-2.5).

**RG-ST22-1.6: All or nothing, every problem at once** `@Invariant` [AC-1.4, frame RG-14.3, INV-60, UX-5, m-7]
- **Formal expression:** `refused(F) ⇔ problems(F) ≠ ∅`; `refused(F) → no invariant applied ∧ no repository file read for facts ∧ exit 3, id invariants_refused`.
- **Post-conditions:** message `invariants file refused, no invariant applied (N problem[s])`; `data = {problems: [string]}`, each `.arbitre/invariants.toml:<line>:<column>: <text>`, sorted by (line, column, text). A TOML syntax error yields exactly one problem, `invalid TOML: <parser message>`, at the parser's position. Otherwise every semantic problem of the file is reported in the same run.
- **Positions:** a problem about a key's value is located at that value; a missing key at its table header (`[[invariant]]`); `format` missing at `1:1`.

**RG-ST22-1.7: Unique names** `@Invariant` [AC-1.5, frame RG-14.4, INV-61]
- **Formal expression:** `∀ i ≠ j: name(i) ≠ name(j)` (exact byte comparison). Otherwise one problem per repeat: `invariant "<name>" is declared twice (first at line <n>)`, located at the repeat's header.

**RG-ST22-1.8: Bypass structure** `@Invariant` [ARB story Q6, UX § 4, UX Q2 (a)]
- **Formal expression:** each `[[bypass]]` has exactly `file`, `invariant`, `reason`; `file` is a repository-relative path with `/` separators, no leading `/` or `./`, no `.` or `..` segment, no trailing `/`; `invariant` is a declared name; `reason` has a non-whitespace character. No two bypasses name the same (file, invariant). No glob.
- **Error cases:** `bypass of "<file>": invariant "<name>" is not declared`; `bypass of "<file>": "reason" is empty`; `bypass of "<file>": missing field "<field>"`; `bypass of "<file>": unknown field "<k>"`; `bypass of "<file>": "file" must be a repository-relative path like "src/x.rs"`; `bypass of "<file>" for "<name>" is declared twice (first at line <n>)`.

**RG-ST22-1.9: Suspect invariant** `@Invariant` [AC-1.7, frame RG-14.5, INV-62]
- **Formal expression:** `suspect(i) ⇔ ¬∃ m ∈ known_modules : covers(from(i), m)`, where `known_modules` are the modules the readers found in the repository files (file modules and inline modules, unreadable files included). `suspect` never changes the verdict.
- **Post-conditions:** entry `{invariant: name, no_code_matches: from}`, sorted by invariant name.

**RG-ST22-1.10: Descriptions read by a non-specialist** (manual) [AC-1.8, frame AC-14.4]
- Quentin reads each description of OpenArbitre's shipped file and confirms it. Not mechanised; recorded in the review.

#### Case matrix — US-1

| # | Case | Type | Input (`.arbitre/invariants.toml`) | Expected | Rule |
|---|---|---|---|---|---|
| 1 | OpenArbitre's file | Nominal | UX § 4 | accepted, 2 invariants | 1.3–1.5 |
| 2 | Missing description | Error | invariant `core-no-std` without `description` | exit 3, `…:<hdr line>:1: invariant "core-no-std": missing field "description"` | 1.4, 1.6 |
| 3 | ST-23 family | Error | `never_calls = [...]` instead of `never_imports` | exit 3, `unknown field "never_calls" (rules known to this arbitre: never_imports)` | 1.4 |
| 4 | Duplicate | Error | two `core-no-std` | exit 3, `is declared twice (first at line n)` | 1.7 |
| 5 | Two problems | Error | rows 2 and 4 together | exit 3, `(2 problems)`, both lines, sorted | 1.6 |
| 6 | Python rule | Error | `from = "python:billing"` | exit 3, `language "python" is not read by this arbitre (supported: rust)` | 1.5 |
| 7 | Untagged | Error | `from = "arbitre_core"` | exit 3, `"from" must look like "rust:crate::module", got "arbitre_core"` | 1.5 |
| 8 | Relative name | Error | `from = "rust:crate::store"` | exit 3, same text | 1.5 |
| 9 | Broken TOML | Error | `name = "x` | exit 3, one problem `invalid TOML: …` at the parser's position | 1.6 |
| 10 | Format 2 | Error | `format = 2` | exit 3, `format 2 is not supported by this arbitre (supported: 1)` | 1.3 |
| 11 | `extends` | Error | `extends = "../org"` | exit 3, `unknown field "extends"` | 1.3 |
| 12 | Own scope | Error | `from = "rust:a::b"`, `never_imports = ["rust:a"]` | exit 3, `"rust:a" contains the rule's own scope` | 1.5 |
| 13 | Bypass on unknown invariant | Error | `[[bypass]] invariant = "nope"` | exit 3, `bypass of "<file>": invariant "nope" is not declared` | 1.8 |
| 14 | Renamed crate | Edge | `from = "rust:arbitre_billing"`, no such crate | exit per the other invariants; `suspect` entry | 1.9 |
| 15 | Planned crate | Edge | `never_imports` lists `rust:arbitre_web` (absent) | accepted, not suspect | 1.5, 1.9 |
| 16 | Empty file | Edge | 0 bytes, or comments only | ≡ absent (RG-ST22-3.1) | 1.2 |
| 17 | Malformed file and violating code | Error | row 2 + a `use std` in core | exit 3 only, no verdict | 1.6 |

### SPEC-US-2: Check my repository locally, without AI and without network
**Ref:** US-2; frame RG-3.2, 3.4, RG-15.1 to 15.3, INV-11, 13, 64 to 66, CONFLIT-17 (arbitrated), D-2; ST-03 RG-ST03-2.1 to 3.1; UX § 5, § 6.

**RG-ST22-2.1: Entry point** `@Invariant` [AC-2.1, frame RG-3.2, INV-11]
- **Formal expression:** the module `diff` declares one action `diff.check`, not mutating, no input property, `requires_network = ∅`; its command is `arbitre diff check`. Wiring = one file `crates/cli/src/wiring/diff.rs` and one line (plus its `mod` line) in `modules.rs` (`CONTRIBUTING.md` "Adding a module"; GAP-ST22-1).
- **Error cases:** `diff` not enabled → exit 4 `module_not_enabled`, unchanged ST-04 text (UX § 6.9); unknown option → exit 2 (ST-03).

**RG-ST22-2.2: What the check reads** `@Invariant` [ARB story Q7 (a), AC-2.2, D-2]
- **Pre-conditions:** the working directory is inside a git work tree.
- **Formal expression:** `report = f(repository files, invariants file)`. No environment variable, locale, time zone, home directory, store content (beyond the enabled state that gates the action) or machine property changes the report.
- **Post-conditions:** from a subdirectory, the whole repository is checked and paths stay relative to its root (UX § 6.10).
- **Error cases:**
  - not inside a git work tree (bare repository included) → exit 3, id `not_a_repository`, message `not inside a git repository: <absolute directory>; run arbitre diff check from your repository`;
  - the repository files cannot be listed → exit 3, id `repository_unreadable`, message naming the cause [default D-9].

**RG-ST22-2.3: Verdict on the whole resulting state** `@Invariant` [ARB story Q5 (a), frame CONFLIT-17, RG-15.3, INV-66]
- **Formal expression:** `verdict = fail ⇔ violations ≠ ∅ ∨ unreadable ≠ ∅`; `pass` otherwise. A violation present before the change fails like a new one. `suspect`, `not_checked` and `bypassed` never change the verdict.

**RG-ST22-2.4: Violation semantics, direct only** `@Invariant` [AC-2.10, AC-2.11, frame RG-14.6 first family, AMB-14 default, INV-63 part]
- **Formal expression:** `violation(i, r) ⇔ covers(from(i), module(r)) ∧ ∃ e ∈ never_imports(i): covers(e, target(r))`, for each reference `r` (RG-ST22-4.2). No transitive closure: `A → B → C` does not break "A never imports C".
- **Consequences:** a rule on a module covers its submodules on both sides; `rust:std` is broken by `std::fmt`, not by `stdx`.

**RG-ST22-2.5: Violation entry** `@Invariant` [AC-2.3, frame RG-15.3, UX-2, UX-4, m-3]
- **Post-conditions:** one entry per (location, invariant, imported item): `{at, description, from, imports, invariant}`; `at` = location of the first character of the reference (RG-ST22-4.3); `from` = the importing module (deepest known module that contains the reference, inline modules included); `imports` = the resolved imported item; both tagged. One import that breaks two invariants → two entries; one import covered by two entries of the same invariant → one entry.

**RG-ST22-2.6: Exit codes, ST-03 table unchanged** `@Invariant` [AC-2.5, frame AMB-16 frozen, ST-03 RG-ST03-3.1]

| Outcome | Exit | Category | Error id | Stream (human) |
|---|---|---|---|---|
| pass (violations and unreadable empty), or no invariant declared | 0 | success | — | stdout |
| fail | 1 | refusal | `check_failed` | stderr |
| usage | 2 | usage | ST-03 ids | stderr |
| not a repository / files cannot be listed / invariants file refused / store unreadable | 3 | tool error | `not_a_repository`, `repository_unreadable`, `invariants_refused`, ST-04 store ids | stderr |
| `diff` not enabled | 4 | module not enabled | `module_not_enabled` | stderr |

- **Precedence** (first that applies): 4 (ST-04, before parsing) → 2 → store unreadable 3 (ST-04) → `not_a_repository` → invariants file absent or empty (0, note) → `invariants_refused` → `repository_unreadable` → verdict 0/1.

**RG-ST22-2.7: Report shape, human and JSON** `@Invariant` [ARB UX Q1 (a), AC-2.8, frame RG-3.4, INV-13, UX § 5, UX-1, UX-3, UX-11]
- **Formal expression:** `data` (success) or `error.data` (fail) is the report of UX § 5: `bypassed`, `counts` (`bypassed, checked_files, invariants, not_checked, suspect, unreadable, violations`), `note` (only when no invariant is declared), `not_checked`, `suspect`, `unreadable`, `verdict`, `violations`. The human text is the generic rendering of that value (ST-03 RG-ST03-2.3), with no ST-22 change to the renderer.
- **Counts:** `checked_files` = repository files a reader handled (fully read or not); `invariants` = declared invariants; `bypassed` = `[[bypass]]` tables (UX-8); `unreadable` = unreadable entries; others = list lengths.
- **Headline (fail):** `diff check failed: ` + the non-zero parts of `N violation[s]`, `M unreadable file[s]` (M = distinct files among the unreadable entries, default D-10), joined by `, `.
- **No absolute path, time or machine-dependent value** in the report.

**RG-ST22-2.8: Deterministic order** `@Invariant` [AC-2.7, AC-2.9, frame RG-15.2, INV-65]
- **Formal expression:** `violations` sorted by (path, line, column, invariant name, imports); `unreadable` by (path, invariant name); `bypassed` by (file, invariant); `suspect` by invariant name; `not_checked` by path. Strings compare byte-wise. Same repository files and invariants file ⇒ byte-identical report, human and JSON, whatever the order in which files are listed or read.

**RG-ST22-2.9: Side-effect free** `@Invariant` [AC-2.12, AC-4.1, frame RG-15.1, INV-64]
- **Formal expression:** the check writes nothing to the repository and nothing to the store; builds nothing; runs nothing from the repository, including programs a repository's git configuration can name (hooks, `core.fsmonitor`, filters).

**RG-ST22-2.10: No network, no AI** `@Property` [AC-2.6, frame RG-15.1, INV-64, PROP-1]
- **External state:** the network.
- **Simulator:** the frozen `Observer` in cut mode; the generic conformance check 6 picks up `diff.check` with no edit (but see Q2 / CONFLICT-ST22-1).
- **Formal expression:** `diff.check` makes zero connection attempts and calls no `Ai` port; its outcome is the same with the network cut.

#### Case matrix — US-2

| # | Case | Type | Input / state | Expected | Rule |
|---|---|---|---|---|---|
| 1 | Agent adds `use std::fmt` in core | Error | fixture R1 (§ Acceptance examples, A-3) | exit 1, entry `at` `core/src/money.rs:1:5` | 2.3–2.5 |
| 2 | Grouped import, two items | Edge | `use demo_store::{Db, open};` | two entries, columns 18 and 22 | 2.5, 4.3 |
| 3 | One import, two invariants | Edge | `use demo_store::Db` with two rules naming `demo_store` | two entries | 2.5 |
| 4 | Indirect path | Edge | core → helper → store, rule core ↛ store | pass | 2.4 |
| 5 | Prefix | Edge | `use stdx::y` under rule `↛ rust:std` | pass | 2.4 |
| 6 | Pre-existing violation | Edge | unrelated change, violation already in code | exit 1 | 2.3 |
| 7 | Same repo twice, files permuted | Nominal | two runs | byte-identical stdout / JSON | 2.8 |
| 8 | Network cut | Nominal | conformance check 6 | exit ∈ {0, 1}, zero attempts | 2.10 |
| 9 | Module off | Error | `diff` disabled | exit 4, ST-04 text | 2.1 |
| 10 | Outside a repository | Error | cwd `/tmp/x` | exit 3 `not_a_repository` | 2.2 |
| 11 | Subdirectory | Edge | cwd `core/src` | same report as from the root | 2.2 |
| 12 | Throwaway store (D-2) | Nominal | `ARBITRE_STORE=<tmp>`, `module enable --module diff`, `diff check` | same report as a developer's store | 2.2 |
| 13 | Different env | Edge | `TZ`, `LANG`, `HOME` changed | byte-identical report | 2.2 |
| 14 | Repo and store unchanged | Nominal | any run | `git status --porcelain` and store writes identical before/after | 2.9 |

### SPEC-US-3: Know what the check did not look at
**Ref:** US-3; frame RG-15.4 to 15.6, INV-67 to 69, AMB-15 (arbitrated); story Q6 arbitration; UX § 6.2, 6.6 to 6.8.

**RG-ST22-3.1: No invariant declared** `@Invariant` [AC-3.1, frame RG-15.6, INV-69, UX-9]
- **Formal expression:** invariants file absent, empty (RG-ST22-1.2), or valid with zero `[[invariant]]` → exit 0, `note: no invariant declared; write them in .arbitre/invariants.toml`, every count 0, every list empty, `verdict: pass`. No repository file is read.

**RG-ST22-3.2: Not checked** `@Invariant` [AC-3.2, frame RG-15.4, INV-67, M-4, UX m-4, ARB UX Q4 (a)]
- **Formal expression:** `not_checked = {f ∈ repository files : ext(f) ∈ KNOWN ∧ ¬∃ reader handles f}` ∪ Rust files outside any Cargo package (D-6). The full list, in both modes. Never changes the verdict.
- `KNOWN` (fixed, default D-5): `.py .pyi .ts .tsx .mts .cts .js .jsx .mjs .cjs .go .java .kt .kts .scala .rb .php .cs .fs .swift .c .h .cc .cpp .cxx .hh .hpp .m .mm .dart .ex .exs .erl .hs .ml .lua .r .jl .zig .clj .cljs`. Shell, docs, config and data files are silently ignored.

**RG-ST22-3.3: Unreadable file in scope fails** `@Invariant` [ARB story Q6 strict, frame RG-15.5, AMB-15, INV-68, UX § 6.7, UX-7]
- **Formal expression:** for each Rust repository file `f` the reader could not read entirely, and each invariant `i` such that `f` may hold code of `i`'s scope — `covers(from(i), module(f)) ∨ covers(module(f), from(i))` (the second disjunct: `from` may be an inline module of `f`) — there is an unreadable entry `(f, i)` unless a bypass names `(f, i)` (RG-ST22-3.4).
- **"Could not read entirely"** means any of: a syntax error node anywhere in the file outside a macro body; the file cannot be opened; not valid UTF-8; a symbolic link (not followed, D-8).
- **Not "unreadable":** a module-level macro body that does not parse as items (it is skipped, its imports unseen, AC-4.3); an out-of-scope file with errors (it costs nothing).
- **Entry:** `{at, invariant, problem}`; `at` = location of the first error in the file (lowest byte offset; `path:1:1` for a whole-file problem); `problem` = `<reader detail>; check the file by hand, then add a [[bypass]] for this file and invariant in .arbitre/invariants.toml`. The reader detail is short, fixed per kind (`the reader could not parse this part (missing ";")`, `the reader could not parse this part (unexpected syntax)`, `the file cannot be read`, `the file is not valid UTF-8`, `symbolic link, not followed`); no OS message text (determinism).
- **Facts read from the rest of the file are checked**: violations found there are reported and fail the check (UX § 4 comment).

**RG-ST22-3.4: Bypass** `@Invariant` [ARB story Q6, ARB UX Q2 (a), UX-8]
- **Formal expression:** a bypass `(f, i, reason)` removes exactly the unreadable entry `(f, i)` if there is one. It never removes a violation, never affects another invariant or file, and never changes the verdict otherwise.
- **Post-conditions:** every bypass appears under `bypassed` in every run, `{file, invariant, problem, reason}`:
  - needed → `problem` = `<at>: <reader detail>`;
  - not needed → `problem` = first that applies: `none: file not found` (absent from the repository files), `none: file is not in this invariant's scope`, `none: the file now reads fully; this bypass can be removed`. A stale bypass never fails the check.

#### Case matrix — US-3

| # | Case | Type | State | Expected | Rule |
|---|---|---|---|---|---|
| 1 | No file | Nominal | no `.arbitre/invariants.toml` | exit 0, note, counts 0 | 3.1 |
| 2 | `format = 1` only | Edge | no invariant | same as row 1 | 3.1 |
| 3 | Python scripts | Nominal | OpenArbitre | 4 `not_checked` paths, verdict unaffected | 3.2 |
| 4 | Shell scripts, README | Edge | `.sh`, `.md` | not listed | 3.2 |
| 5 | No Rust, Rust rules | Edge | Python-only repo | every invariant suspect, every `.py` not checked, exit 0 | 1.9, 3.2 |
| 6 | Unreadable file in scope | Error | `core/src/odd.rs` with a syntax error, two invariants on `demo_core` | exit 1, two unreadable entries, headline `1 unreadable file` | 3.3 |
| 7 | Unreadable file out of scope | Edge | error in `app/src/main.rs`, rules on `demo_core` only | no entry; counted in `checked_files` | 3.3 |
| 8 | Unreadable + violation in same file | Error | odd.rs also has `use std::fmt` before the error | both reported | 3.3 |
| 9 | Bypassed | Nominal | row 6 + bypasses for both pairs | exit 0, two `bypassed` items with `problem` `<at>: …` | 3.4 |
| 10 | Bypass, violation still there | Error | row 8 + bypasses | exit 1: violation remains, unreadable lifted | 3.4 |
| 11 | Half bypassed | Error | row 6 + bypass for one pair | exit 1, one unreadable entry | 3.4 |
| 12 | Stale bypass, file fixed | Edge | odd.rs now valid | exit 0, `none: the file now reads fully; …` | 3.4 |
| 13 | Stale bypass, file deleted | Edge | odd.rs removed | exit 0, `none: file not found` | 3.4 |
| 14 | Inline module scope | Edge | `from = "rust:demo_core::money::inner"`, `inner` inline in unreadable `money.rs` | unreadable entry (second disjunct) | 3.3 |
| 15 | `cfg_if!`-style body | Edge | `cfg_if! { if #[cfg(x)] { use std::fmt; } }` in core | not unreadable; the import is not seen (documented limit) | 3.3, 4.4 |
| 16 | Invalid UTF-8 `.rs` in scope | Error | — | unreadable, `the file is not valid UTF-8`, `at` `…:1:1` | 3.3 |

### SPEC-US-4: Rust first; the next language changes nothing in the check
**Ref:** US-4; S4-R (port, facts, measured pitfalls), M-2, M-3; ARB story "Rule language".

**RG-ST22-4.1: Rust crate and module identity** `@Invariant` [AC-4.4, M-3, S4-R table]
- **Formal expression:**
  - a Rust file belongs to the nearest enclosing directory with a `Cargo.toml` that has a `[package]`; a `.rs` file under no package is not checked (D-6);
  - library crate name = `[lib] name` if set, else package name with `-` read as `_`; `src/main.rs` → bin crate named like the package; `src/bin/<x>.rs` and `src/bin/<x>/main.rs` → bin crate `<x>` (`-` → `_`); a lib and a bin with the same name are covered by the same rule (D-7);
  - `tests/`, `benches/`, `examples/` and `build.rs` belong to distinct targets that no rule can name in v1 (`rust:arbitre_core` does not cover `arbitre_core`'s integration tests; S4-R measured 7 false violations otherwise);
  - a file's module comes from its path (`lib.rs`/`main.rs`/`mod.rs` = the parent); inline `mod x { }` blocks add submodules; `#[path]`, `include!` and `cfg`-gated `mod` are not followed [ARB M-3];
  - two packages with the same crate name are both covered by a rule naming it.
- **Error cases:** a `Cargo.toml` that is not valid TOML → each `.rs` file of that directory tree is unreadable for every invariant whose scope it may hold, i.e. for every invariant of the reader's language (its crate cannot be named), bypassable (D-11).

**RG-ST22-4.2: What counts as a reference** `@Invariant` [AC-4.2, AC-4.3, M-2, Q1]
- **Formal expression:** a reference is produced for each:
  - leaf of a `use` tree (simple, grouped, nested, glob → the globbed path, `self` → its parent path, rename → the original path), `pub use` included;
  - `extern crate x` (→ `x`);
  - **[Q1 (b)]** path written in code outside `use` (expression, type, pattern, trait bound, macro path) whose first segment resolves to a crate or a module, e.g. `arbitre_sqlite::open()` or `std::fmt::Debug` (→ the written path, resolved).
- **Resolution:** `crate::`, `self::`, `super::`, `$crate::` resolved to full names; an edition-2018 uniform path `foo::x` is the local module `<current>::foo` if that module is known, else the crate `foo` [HYP story]; edition-2018 rules apply whatever the crate's edition (D-12).
- **Conditional** imports (`#[cfg(test)] use …`) count like any other [ARB M-2].
- **Macros:** item-position macro invocations at module level (any delimiter) are re-parsed as items in place, recursively, keeping exact locations; a body that does not parse as items is skipped. Imports inside `macro_rules!` bodies and those produced by expansion are not seen; this limit is in the user documentation [AC-4.3].
- **Not references:** comments, strings, doc attributes; method calls (`x.f()`), single-segment names that resolve to nothing known.

**RG-ST22-4.3: Locations** `@Invariant` [UX-2, M-5, S4-R § 1]
- **Formal expression:** line from 1; column from 1, counted in Unicode scalar values from the start of the line, a tab counting one (D-13); the location of a reference is the first character of its leaf as written (`use std::fmt` → `std`; group member → that member; `extern crate std` → `std`; a code path → its first segment).

**RG-ST22-4.4: Language-neutral core** `@Invariant` [ARB 2026-11-03 condition, AC-4.5, AC-4.6]
- **Formal expression:** the invariants file reading, the matching (RG-ST22-2.4), the verdict and the report know no language. A language contributes: its tag, its path separator, which files it handles, and references and modules with locations. Adding one = its reader + one registration line; no change to invariants reading, check or report.
- **Proof kept as a test** [AC-4.5]: a test-only fake language (tag `fake`, separator `/`, extension `.fake`) goes through the same invariants file, check and report; `fake:` rules are refused as unsupported when it is not registered.
- S4-R Q1 (whole snapshot) and Q5 (placement) are phase-3 decisions, with the `03_archi.md` amendment S4-R asks for [ARB M-6].

#### Case matrix — US-4

| # | Case | Type | Code in `demo_core` | Expected `imports` | Rule |
|---|---|---|---|---|---|
| 1 | Nested group | Nominal | `use std::{fmt, collections::{HashMap, self as c}};` | `rust:std::fmt`, `rust:std::collections::HashMap`, `rust:std::collections` | 4.2 |
| 2 | Glob | Nominal | `use std::io::*;` | `rust:std::io` | 4.2 |
| 3 | Rename | Nominal | `use std::fmt as f;` | `rust:std::fmt` | 4.2 |
| 4 | `extern crate` | Nominal | `extern crate std;` | `rust:std` | 4.2 |
| 5 | Relative | Nominal | `use super::money::Money;` in `demo_core::a::b` | `rust:demo_core::a::money::Money` | 4.2 |
| 6 | Uniform path, local wins | Edge | `use store::Db;` with module `demo_core::store` | `rust:demo_core::store::Db` (no violation of `↛ rust:store`) | 4.2 |
| 7 | Module-level macro body | Edge | `cfg_std! { use std::fmt; }` | `rust:std::fmt`, exact location | 4.2 |
| 8 | `macro_rules!` body | Edge | `macro_rules! m { () => { use std::fmt; } }` | none (documented) | 4.2 |
| 9 | `#[cfg(test)]` | Edge | `#[cfg(test)] mod t { use std::fmt; }` | `rust:std::fmt`, `from` `rust:demo_core::t` | 4.2 |
| 10 | Qualified path, no `use` [Q1 (b)] | Edge | `let d = demo_store::open();` | `rust:demo_store::open` | 4.2 |
| 11 | Integration test | Edge | `core/tests/it.rs` has `use std::fmt;` | no violation of a `rust:demo_core` rule | 4.1 |
| 12 | `[lib] name` | Edge | package `demo-core`, `[lib] name = "core_lib"` | crate `rust:core_lib`; `rust:demo_core` suspect | 4.1 |
| 13 | Fake language | Nominal | `x.fake` importing `fake:b/c`, rule `fake:a ↛ fake:b` | violation through the same report | 4.4 |

### SPEC-US-5: OpenArbitre judges its own PRs with its own invariants
**Ref:** US-5; arbitration 2026-11-03; story Q2 (a) (two PRs, `graph.py` untouched); UX § 4, § 6.1, UX-10.

**RG-ST22-5.1: OpenArbitre's invariants file** `@Invariant` [AC-5.1, UX-10]
- **Post-conditions:** the code PR adds `.arbitre/invariants.toml` = UX § 4 (`core-stays-alone`, `core-no-std`), descriptions confirmed by Quentin (RG-ST22-1.10). `scripts/lib/graph.py` is unchanged.

**RG-ST22-5.2: Green on `main`, red on a probe** `@Invariant` [AC-5.2, AC-5.3, AC-5.5]
- **Formal expression:** on the code PR's tree, `arbitre diff check` exits 0 with `counts.invariants: 2`, `counts.suspect: 0`, `counts.unreadable: 0`, and `not_checked` = the 4 `scripts/lib/*.py` files; a line `use std::collections::BTreeMap;` added after the crate attributes of `crates/core/src/lib.rs` makes it exit 1 with exactly one entry, `core-no-std`, at `crates/core/src/lib.rs:<that line>:5`.

**RG-ST22-5.3: CI uses `main`'s binary on the PR's files** `@Invariant` [AC-5.4, ARB story Q2 (a)]
- **Post-conditions** (the `ci-change` PR, after the code PR is merged): the judge job builds `arbitre` from the **base** commit only, enables `diff` in a throwaway store (D-2), then runs `arbitre --json diff check` with the PR head's files on disk as the repository. No file of the PR head is built, executed, or takes part in the build (its `.cargo/`, `build.rs`, toolchain files included). Exit ≠ 0 fails the judge. That PR touches only protected paths (`.github/`, `scripts/`) and carries `ci-change`.
- **Error cases:** the base has no `diff` module (only possible before the code PR is merged) → the step is not run; the `ci-change` PR is opened only after the merge.

**RG-ST22-5.4: Invariants file changes until ST-24** [Q3]
- **[Q3 (a)]** `judge.py` adds `.arbitre/` to its protected paths in the `ci-change` PR: a PR that touches the invariants file needs `ci-change` (human-applied) until ST-24's base ∪ head and "invariant weakened" alert exist.

#### Case matrix — US-5

| # | Case | Type | State | Expected | Rule |
|---|---|---|---|---|---|
| 1 | `main` | Nominal | code PR tree | exit 0, output of UX § 6.1 (counts may differ) | 5.2 |
| 2 | Probe `std` | Error | `use std::…` in core lib | exit 1, `core-no-std`, file:line:col | 5.2 |
| 3 | Probe crate | Error | `use arbitre_sqlite::SqliteStore;` in core | exit 1, `core-stays-alone` | 5.2 |
| 4 | Core integration tests | Edge | `crates/core/tests/*.rs` use `std` | no violation | 4.1, 5.2 |
| 5 | PR with a violation | Error | judge on a PR head | judge red, base binary | 5.3 |
| 6 | PR deletes an invariant | Edge | head file without `core-no-std` | [Q3 (a)] judge red without `ci-change` | 5.4 |

### SPEC-T: Trials on Rust OSS repositories
**Ref:** ARB story Q1 (b); PL-9 (demo early); S4-R corpora.

**RG-ST22-T.1: Two or three trials, false alarms counted** (manual acceptance)
- **Inputs:** git clones, at a pinned tag, of 2–3 Rust repositories among ripgrep, tokio, regex (the check needs a git work tree; registry sources are not one). For each, an invariants file kept under `.ctdd/stories/ST-22/trials/<repo>.toml` (never committed to the trial repository), with at least one invariant expected to hold and one probe.
- **Output:** `.ctdd/stories/ST-22/trials.md`: per repository, the command, exit code, counts, run time, and every violation and unreadable entry classified by hand: true, false (wrong module, wrong resolution) or limit (macro, `#[path]`).
- **Pass:** zero unexplained false violation. A false violation is fixed before merge, or, if it comes from a stated limit (M-3, macros), recorded as such in the user documentation. False unreadable entries are counted (they measure the tree-sitter lag S4-R found) and do not block.

## Acceptance examples

Fixture **R1** (a git repository created by the test; `git init`, files added):

```
.gitignore                 target/
Cargo.toml                 [workspace] members = ["core", "store", "app"]
core/Cargo.toml            [package] name = "demo-core"
core/src/lib.rs            1: mod money;
                           2: pub use money::Money;
core/src/money.rs          1: use std::fmt;
                           2: use demo_store::{Db, open};
                           3: pub struct Money(i64);
core/tests/it.rs           1: use std::collections::HashMap;
store/Cargo.toml           [package] name = "demo-store"
store/src/lib.rs           1: pub struct Db;
                           2: pub fn open() {}
app/Cargo.toml             [package] name = "demo-app"
app/src/main.rs            1: use demo_core::Money;
                           2: fn main() {}
tools/gen.py               1: import json
tools/run.sh               echo
README.md                  # demo
target/debug/junk.rs       use std::fs;          (ignored by git)
```

Invariants file **I1**:

```toml
format = 1

[[invariant]]
name = "core-alone"
description = "The core depends on nothing else in this workspace."
from = "rust:demo_core"
never_imports = ["rust:demo_store", "rust:demo_app"]

[[invariant]]
name = "core-no-std"
description = "The core uses only core and alloc."
from = "rust:demo_core"
never_imports = ["rust:std"]
```

All runs below: `ARBITRE_STORE=<tmp>`, `arbitre module enable --module diff` done, cwd = R1 root unless stated.

**A-1 (no file).** Given R1 without `.arbitre/`, when `arbitre diff check`, then exit 0, stdout:
```
counts.bypassed: 0
counts.checked_files: 0
counts.invariants: 0
counts.not_checked: 0
counts.suspect: 0
counts.unreadable: 0
counts.violations: 0
note: no invariant declared; write them in .arbitre/invariants.toml
verdict: pass
```

**A-2 (green).** Given R1 with I1 and `money.rs` lines 1–2 removed, when `arbitre diff check`, then exit 0, stdout:
```
counts.bypassed: 0
counts.checked_files: 5
counts.invariants: 2
counts.not_checked: 1
counts.suspect: 0
counts.unreadable: 0
counts.violations: 0
not_checked: tools/gen.py
verdict: pass
```
(`checked_files` = `core/src/lib.rs`, `core/src/money.rs`, `core/tests/it.rs`, `store/src/lib.rs`, `app/src/main.rs`; `target/` ignored; `.sh` and `.md` not listed; `it.rs` breaks nothing.)

**A-3 (violations).** Given R1 with I1, when `arbitre diff check`, then exit 1, stdout empty, stderr:
```
error: diff check failed: 3 violations
counts.bypassed: 0
counts.checked_files: 5
counts.invariants: 2
counts.not_checked: 1
counts.suspect: 0
counts.unreadable: 0
counts.violations: 3
not_checked: tools/gen.py
verdict: fail
violations.at: core/src/money.rs:1:5
violations.description: The core uses only core and alloc.
violations.from: rust:demo_core::money
violations.imports: rust:std::fmt
violations.invariant: core-no-std
violations.at: core/src/money.rs:2:18
violations.description: The core depends on nothing else in this workspace.
violations.from: rust:demo_core::money
violations.imports: rust:demo_store::Db
violations.invariant: core-alone
violations.at: core/src/money.rs:2:22
violations.description: The core depends on nothing else in this workspace.
violations.from: rust:demo_core::money
violations.imports: rust:demo_store::open
violations.invariant: core-alone
```
and with `--json`, stdout is one document: `"ok":false`, `"error":{"category":"refusal","code":1,"data":{…same report…},"id":"check_failed","message":"diff check failed: 3 violations"}`, `"format":1`.

**A-4 (determinism).** Given A-3, when run twice with the repository files listed in reverse order (test hook or library-level property test) and with `TZ`/`LANG` changed, then both outputs are byte-identical to A-3.

**A-5 (refused).** Given R1 with I1 where the second invariant lacks `description` (header at line 9) and the first is repeated at line 15, when `arbitre diff check`, then exit 3, stderr:
```
error: invariants file refused, no invariant applied (2 problems)
problems: .arbitre/invariants.toml:9:1: invariant "core-no-std": missing field "description"
problems: .arbitre/invariants.toml:15:1: invariant "core-alone" is declared twice (first at line 3)
```
and no `verdict`, no `violations` (R1 still violates).

**A-6 (unreadable, then bypassed).** Given R1 with I1, `money.rs` lines 1–2 removed, and `core/src/odd.rs` (declared by `mod odd;`) = `1: pub fn f(` `2: ` `3: use std::fmt;`, when `arbitre diff check`, then exit 1, headline `error: diff check failed: 1 violation, 1 unreadable file`, two `unreadable` entries (`core-alone`, `core-no-std`), each `at` = `core/src/odd.rs:<first error>`, `problem` ending `; check the file by hand, then add a [[bypass]] for this file and invariant in .arbitre/invariants.toml`; plus the `core-no-std` violation at `core/src/odd.rs:3:5` if the reader recovers line 3 (asserted only if the reader yields it). When both pairs are bypassed with reasons, then `counts.unreadable: 0`, `counts.bypassed: 2`, two `bypassed` items with `problem` = `core/src/odd.rs:<first error>: <detail>`, and the exit is 1 iff the violation is reported, else 0. When `odd.rs` is then fixed, both `bypassed.problem` read `none: the file now reads fully; this bypass can be removed`.

**A-7 (suspect).** Given I1 plus `name = "billing-no-mail"`, `from = "rust:demo_billing"`, `never_imports = ["rust:demo_mail"]`, on A-2's tree, then exit 0 with `counts.suspect: 1`, `suspect.invariant: billing-no-mail`, `suspect.no_code_matches: rust:demo_billing`.

**A-8 (module off / outside / subdirectory).** `diff` disabled → exit 4, `error: module diff is not enabled; run: arbitre module enable --module diff`. cwd outside any git work tree → exit 3, `error: not inside a git repository: <dir>; run arbitre diff check from your repository`. cwd `core/src` → output identical to A-3.

**A-9 (OpenArbitre).** Given the code PR's tree, when `arbitre diff check`, then exit 0, `counts.invariants: 2`, `counts.suspect: 0`, `counts.unreadable: 0`, `not_checked` = `scripts/lib/graph.py`, `scripts/lib/judge.py`, `scripts/lib/mutation.py`, `scripts/lib/test_ci.py`, last line `verdict: pass` (counts of files as on that tree).

**A-10 (fake language).** Given a build with the test-only fake reader registered, a repository with `a/x.fake` that imports `b/c` and a rule `from = "fake:a"`, `never_imports = ["fake:b"]`, then exit 1 with one violation `imports: fake:b/c`, through the unchanged invariants reading, check and report. Without the fake reader, the same file is refused: `language "fake" is not read by this arbitre (supported: rust)`.

## Acceptance tests

| # | Test | Checks | Where |
|---|---|---|---|
| E-ST22-1 | **Invariants file**: matrix US-1 rows 1–17, one test per refusal reason with its exact text (UX-6) | exit 3, problem texts, ordering, no verdict | library unit tests + one CLI test |
| E-ST22-2 | **Check**: A-1 to A-3, A-5, A-7, A-8; matrix US-2 rows 1–6, 9–14 | outputs byte for byte, exit codes, streams | `crates/cli/tests/diff.rs` (fixtures built in a temp git repo) |
| E-ST22-3 | **Determinism**: A-4, permutation of file order (property test over permutations) | byte-identical report | library + CLI |
| E-ST22-4 | **Not checked, unreadable, bypass**: matrix US-3 rows 1–16, A-6 | entries, `problem` texts, stale bypasses | library + CLI |
| E-ST22-5 | **Rust reader**: matrix US-4 rows 1–12 | references, resolved names, locations | reader unit tests |
| E-ST22-6 | **Fake language**: A-10, matrix US-4 row 13 | no change to the core | library test |
| E-ST22-7 | **Generic conformance**: `diff.check` picked up by checks 1–7 with no edit to `conformance.rs` (Q2) | exit ∈ {0, 1} network cut, zero attempts | existing test |
| E-ST22-8 | **Dogfooding**: A-9 and RG-ST22-5.2's probes | exit 0 / 1, locations | CLI test on the repository itself |
| E-ST22-9 | **Judge step** (the `ci-change` PR): a probe PR fails the judge with `main`'s binary; a green PR passes | RG-ST22-5.3 | `test_ci.py` + one probe PR |
| E-ST22-10 | **Trials** (manual): RG-ST22-T.1 | `trials.md` | — |
| E-ST22-11 | **Descriptions** (manual): RG-ST22-1.10 | Quentin's confirmation | review |

## Global rules

- **RG-ST22-G.1 No AI, no network, no build, no execution** (INV-64): RG-ST22-2.9, 2.10.
- **RG-ST22-G.2 Deterministic** (INV-65): RG-ST22-2.8.
- **RG-ST22-G.3 Frozen contracts unchanged**: exit-code table, result document, renderer, `Module`, `Context`, conformance test and tooling. A needed change is a foundation amendment and a stop (see CONFLICT-ST22-1).
- **RG-ST22-G.4 Lane D ownership**: ST-22 creates `arbitre-diff` and `wiring/diff.rs`; outside them it adds the `modules.rs` lines and the CLI's dependency line (GAP-ST22-1), the workspace member, and `.arbitre/invariants.toml`. The CI step is a separate `ci-change` PR.
- **RG-ST22-G.5 Error ids added**: `check_failed`, `invariants_refused`, `not_a_repository`, `repository_unreadable` (never removed afterwards).
- **RG-ST22-G.6 User documentation** states: the file format with an example, the exit codes used, direct-only boundaries, the macro limit (AC-4.3), `#[path]`/`cfg mod` not followed, integration tests not covered, edition-2018 resolution, and that until ST-24 a PR that weakens or deletes an invariant passes the check (HYP story).

## Identified dependencies

| Dependency | Type | Description | Impact |
|---|---|---|---|
| ST-03, ST-04 (merged) | Internal | Catalogue, renderer, codes, `Module`, conformance, enabled state | Blocking, available |
| tree-sitter + tree-sitter-rust | External | Rust reader (S4-R: 0.27.1 / 0.24.2); needs a C compiler at build time (fine on CI's Ubuntu image) | Blocking; used by `arbitre-diff` only, so not a shared dependency |
| A TOML parser with positions | External | Invariants file and `Cargo.toml` reading, line:column of problems | Blocking; new, `arbitre-diff` only |
| Listing non-ignored files | External | git's view of the work tree (RG-ST22-2.2) without running repository-configured programs (RG-ST22-2.9) | Blocking; mechanism is the planner's |
| Working directory | Internal | The check needs the process working directory, which `Context` does not carry (GAP-ST22-2) | Non-blocking: read from the process, no contract change |
| `main` binary in the judge | Internal | The judge job builds `arbitre` from the base commit (Rust toolchain in `judge.yml`, build time per PR) | Blocking for RG-ST22-5.3 only (second PR) |
| git clones of OSS repositories | External | Trials need git work trees; S4-R's session hook refused clones | Blocking for RG-ST22-T.1; Quentin may have to clone |
| `zones.toml` | Internal | Invariants reading, check, verdict `Full`; Rust reader `Std` [HYP story] | Written by the plan |

## Conflicts and ambiguities

| # | Rules | Description | Resolution |
|---|---|---|---|
| [CONFLICT-ST22-1] | RG-ST22-2.2 (outside a repository → 3) vs conformance check 6 (no-network action ⇒ exit ∈ {0, 1}), frozen | The conformance test spawns the binary with the test process's working directory and has no way to set one (`Env { store, vars }`). Under `cargo test` that directory is inside OpenArbitre's checkout, so `diff.check` returns 0 or 1. If a run copies the tree without `.git` (cargo-mutants' scratch copy, a source tarball), it returns 3 and check 6 fails. | Q2. |
| [CONFLICT-ST22-2] | Frame RG-15.5 (« non vérifiable », effect per AMB-15) vs story Q6 arbitration | The frame only lists the file; the arbitration makes it fail when in scope, bypassable. | Arbitration applies (RG-ST22-3.3, 3.4). |
| [CONFLICT-ST22-3] | UX § 6.3 example columns vs RG-ST22-4.3 | UX shows `store.rs:12:23` for `use arbitre_sqlite::{SqliteStore, open};`, where the first character of `SqliteStore` is column 22. | The rule (first character of the leaf) holds; UX columns are illustrative. A-3 is computed from the rule. |
| [CONFLICT-ST22-4] | UX "N unreadable file(s)" vs one entry per (file, invariant) | One file in two scopes gives two entries; "2 unreadable files" would be false. | Headline counts distinct files, `counts.unreadable` counts entries (D-10). |
| [AMB-ST22-1] | Frame RG-14.6 "∀ import x de f" vs Rust, where a crate is usable without `use` | Counting only `use`/`extern crate` lets `demo_store::open()` through. | Q1. |
| [AMB-ST22-2] | Story HYP "until ST-24 a PR that deletes an invariant passes" vs dogfooding | OpenArbitre's own judge can be fooled by a PR editing `.arbitre/invariants.toml`. | Q3. |
| [GAP-ST22-1] | `CONTRIBUTING.md` "Adding a module" (one file + one line) vs Cargo | The CLI needs a dependency line on `arbitre-diff` in `crates/cli/Cargo.toml`, and the workspace a member line. | Accepted as part of adding a module that lives in its own crate; noted in `CONTRIBUTING.md` by the code PR. |
| [GAP-ST22-2] | `Context` (frozen) vs RG-ST22-2.2 | `Context` carries no working directory. | The action reads the process's; MCP (ST-07) inherits the same rule. No amendment. |

## Defaults settled here (no question unless you object; grouped as Q4)

- D-1. Empty invariants file ≡ absent; any content requires `format` (RG-ST22-1.2).
- D-2. Names: no control characters; descriptions may span several lines (rendered as written).
- D-3. A `never_imports` entry that covers `from` is refused; one that `from` covers is accepted literally (RG-ST22-1.5).
- D-4. Glob of an ancestor (`use crate::*`) is a reference to that ancestor only; it does not break a rule on a descendant (literal semantics, documented).
- D-5. `KNOWN` extension list of RG-ST22-3.2.
- D-6. A `.rs` file under no Cargo package is listed under `not_checked`.
- D-7. Test, bench, example, build targets cannot be named in rules in v1; a lib and a bin with the same name share the rule.
- D-8. Symbolic links are never followed; a linked `.rs` file in scope is unreadable (bypassable).
- D-9. New error id `repository_unreadable` (3) when the repository files cannot be listed.
- D-10. Headline counts distinct unreadable files; `counts.unreadable` counts entries.
- D-11. A malformed `Cargo.toml` makes its `.rs` files unreadable for every invariant of the language (strict, bypassable).
- D-12. Edition-2018 path rules whatever the declared edition (OpenArbitre uses `edition.workspace`); 2015 crates may be misresolved, documented.
- D-13. Columns in Unicode scalar values, tab = 1 (what rustc and editors use), not bytes.
- D-14. A macro body that does not parse as items is skipped, never unreadable (otherwise every `cfg_if!` user fails).
- D-15. The invariants file is read even if git ignores it (an ignored file must not turn a red check into "nothing declared").

## Candidate invariants (C-TDD synthesis)

### @Invariant (stateless, blocking)
- `INV-ST22-1` (frame INV-58): invariants read only from `.arbitre/invariants.toml` at the repository root — RG-ST22-1.1
- `INV-ST22-2` (frame INV-59, 61): accepted ⇒ format 1, each invariant has non-empty name and description, one known rule with valid same-language module names, unique names, valid bypasses — RG-ST22-1.3 to 1.8
- `INV-ST22-3` (frame INV-60): any problem ⇒ exit 3 `invariants_refused`, no invariant applied, every semantic problem listed with position — RG-ST22-1.6
- `INV-ST22-4` (frame INV-62): suspect ⇔ `from` covers no known module; never changes the verdict — RG-ST22-1.9
- `INV-ST22-5` (frame INV-63 part, AMB-14): violation ⇔ direct reference from scope to a covered target; prefix by segment — RG-ST22-2.4
- `INV-ST22-6` (frame INV-66, CONFLIT-17): fail ⇔ violations ∪ unreadable ≠ ∅, on the whole state; exit codes per RG-ST22-2.6 — RG-ST22-2.3, 2.6
- `INV-ST22-7` (frame INV-65): same files and invariants ⇒ byte-identical report, human and JSON, any read order — RG-ST22-2.8
- `INV-ST22-8` (frame INV-13): human output = generic rendering of the report value — RG-ST22-2.7
- `INV-ST22-9` (frame INV-67): unsupported-language files listed, verdict unaffected — RG-ST22-3.2
- `INV-ST22-10` (frame INV-68, AMB-15 arbitrated): in-scope file not fully read ⇒ unreadable entry per (file, invariant), unless bypassed — RG-ST22-3.3
- `INV-ST22-11`: a bypass lifts only its own unreadable entry; always listed; stale never fails — RG-ST22-3.4
- `INV-ST22-12` (frame INV-69): no invariant declared ⇒ exit 0 with the note — RG-ST22-3.1
- `INV-ST22-13`: integration tests, benches, examples, build scripts are not covered by a library rule — RG-ST22-4.1
- `INV-ST22-14`: references resolved to full names; location = first character of the leaf — RG-ST22-4.2, 4.3
- `INV-ST22-15` (frame INV-11): `arbitre diff check` reaches `diff.check` — RG-ST22-2.1
- `INV-ST22-16`: the check writes neither the repository nor the store, builds and runs nothing from it — RG-ST22-2.9
- `INV-ST22-17`: the core (reading, check, report) is unchanged when a language is added; proven by the fake language — RG-ST22-4.4

### @Property (stateful, simulator needed)
- `PROP-ST22-1` (frame INV-64 / PROP-1): zero network attempts, same outcome network cut — simulator: `Observer` in cut mode, via conformance check 6 — RG-ST22-2.10
- `PROP-ST22-2` (D-2): throwaway store with `diff` enabled ⇒ same report as a used store — simulator: two stores (fresh, with other modules' data) — RG-ST22-2.2
- `PROP-ST22-3`: judge verdict computed by the base binary on the head's files — simulator: probe PR in CI — RG-ST22-5.3

## Open questions

**Q1. What counts as an import in Rust?** (AMB-ST22-1)
In Rust, any crate in `Cargo.toml` can be used without `use`: `demo_store::open()` compiles. S4-R measured only `use` and `extern crate` (8,717 facts, exact); it already extracts call and type paths for ST-23.
- (a) `use` and `extern crate` only (S4-R's `Depends`). Proven, simplest. An agent that writes `arbitre_sqlite::open()` inline passes the check.
- (b) (a) plus every path written in code whose first segment resolves to a crate or a module (calls, types, patterns, trait bounds, macro paths). The report's `imports` then names the written path.
- (c) (a) now, (b) in ST-23 with the forbidden-call family.
- **Recommendation: (b).** A boundary that a one-line rewrite slips past is not a boundary, and agents write inline paths often; this is the same spirit as "no false pass" in your Q6 arbitration. Cost: the reader visits path nodes, not only `use` items; prefix matching and the report do not change. OpenArbitre's own rules are unaffected (`graph.py` already forbids the dependencies). The trials will show the false-alarm cost.

**Q2. How does the frozen conformance test get a repository to run `diff check` in?** (CONFLICT-ST22-1)
- (a) Rely on the inherited working directory (inside the checkout under `cargo test`), and verify in the plan that `scripts/ci.sh` and the mutation runs keep a `.git` (cargo-mutants `--in-place`, or a copy that includes `.git`). No contract change.
- (b) Foundation amendment: `Env` gains a working directory, the conformance test runs every module in a fixture git repository. Clean, but it reopens frozen tooling for one module.
- (c) Outside a repository, `diff check` returns 0 with a note instead of 3. No conformance risk, but it changes UX § 6.10 and lets a misconfigured CI job pass silently.
- **Recommendation: (a)**, with a CLI test that fails if the conformance run of `diff.check` returns 3, so a broken environment shows up as such. Fall back to (b) only if mutation testing cannot keep `.git`.

**Q3. Protect OpenArbitre's invariants file until ST-24?** (AMB-ST22-2)
Until ST-24 (base ∪ head, "invariant weakened" alert), a PR can delete `core-no-std` and pass the judge.
- (a) Add `.arbitre/` to `judge.py`'s protected paths in the `ci-change` PR: changing the invariants file needs the human `ci-change` label. One line; ST-24 can remove it.
- (b) Accept the gap as written in the story hypothesis and the user documentation.
- **Recommendation: (a).** The point of dogfooding is that a PR cannot judge itself; one line closes that for OpenArbitre now. Cost: invariants changes go through a `ci-change` PR, which may not touch `crates/`, so a new crate and its rule land in two PRs.

**Q4. Defaults D-1 to D-15** (§ Defaults settled here). The ones that change behaviour you will see: D-4 (a glob of an ancestor does not break a descendant rule), D-10 (headline counts files, `counts.unreadable` counts pairs), D-11 (malformed `Cargo.toml` is strict), D-13 (columns in characters, not bytes), D-14 (unparsable macro bodies are skipped, not unreadable). Applied unless you object.

## Arbitrations (Quentin, 2026-11-10)
- **Q1: (b).** An import is any `use`, `extern crate`, and any path in code that starts with a crate or a module.
- **Q2: (a).** The conformance test keeps its working directory inside the checkout; the plan checks that `ci.sh` and mutation runs keep `.git`, and a test fails if the conformance run ever gets exit 3.
- **Q3: (a).** `.arbitre/` joins `judge.py`'s protected paths in the `ci-change` PR.
- **Q4:** defaults D-1 to D-15 kept. D-14 (an unparseable macro body is skipped) is accepted as a known limit, to watch in the OSS trials.
