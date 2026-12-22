# Architecture — ST-209: Honest guarantees (MVP S-A5), PR 1

Status: DRAFT v2, amended after the devil's advocate (`05_da_review.md`; see "Amended after DA"). Was DRAFT v1 for phase 4. Derives from `02_specs.md` (RG-209-1..34, OPEN-209-1..9) and `.ctdd/cadre/mvp/cycle/04-architecture.md` §3, §4, §6 (normative, not contradicted). Documents only.

## Amended after DA

Statements that changed (DA number in brackets); the rest stands.
- §0, §4: `crates/ctdd/src/**` and the other uncovered files are **Full** (CONTRIBUTING: "an uncovered file gets `Full`"; the v1 text "omission = not Full" was wrong), so every `crates/ctdd` task is a Full-zone stop under `execution.md` §2 stop 1 [4]. The pilot grants it once per Full-zone family at plan validation, not per task.
- §0 STOP-1: the `scripts/lib/graph.py` line is its own `ci-change` PR, merged before the `Cargo.toml` change [2].
- §2.1: revision read before and after the run [5a]; `Drift` rows for rules absent from the `.spec` [1]; `Missing` when a check did not run [7].
- §5, §6: Atlas generator reached by `#[path]` include; merge after ST-201; deterministic `B0'`; the move from `B0` to `B0'` is a scenario change [3, 10, 11].
- §7: span end from the last token [8]. §1: the `precheck`/`lock` conversions and `law_diag.rs` move to PR 2 [20].

## 0. Mandatory stops found

| # | Stop | Why |
|---|---|---|
| STOP-1 | `crates/agents/Cargo.toml` dev-dependency `anvil-ctdd` is **refused by `make graph`** | `scripts/lib/graph.py` rule (a) walks `cargo metadata` `resolve.nodes[].deps` of every kind, dev included; `ALLOWED["anvil-agents"] = {anvil-core}`. Fix = one line in `ALLOWED` (`anvil-agents: {anvil-core, anvil-ctdd}`) = **foundation amendment**. **Own PR (unit G-1), labelled `ci-change` by the pilot alone, merged before the `Cargo.toml` change** (the judge turns `red` on a `scripts/` change, and a `ci-change` PR must touch nothing under `crates/`; `execution.md` §2 Merge: a PR changing CI waits for the pilot's label). T-4 starts after G-1 merges. Asked now, with the plan validation. Alternative with no amendment (calls in `crates/cli` tests only) rejected as in v1: INV-01 and INV-03 list only `anvil-agents` checks. |
| STOP-2 | Scenario wording `unresolved` -> `missing` (OPEN-209-5) | Edits `.ctdd/cadre/mvp/scenarios/S1-expiry-grace.md`, a frozen-cadrage document: pilot signature |
| STOP-3 | `stale` for `chantier.show` moves to PR 2 (OPEN-209-4) | Scope shift: one-line amendment of `01_story.md` AC5 |
| STOP-4 | Full-zone families (Q1) | Mandatory stop 1 (`execution.md` §2): a change to a Full zone. Granted **per family** at plan validation (see plan, "Stops"); no lowering is proposed anywhere (see §4) |
| STOP-5 | Contract rows (`docs/contract/ST-209.md`): `law.check`, `law.status` v2, store record `law/verdict/..`, `verdict_not_recorded`, **changed** `law.verify` drift refusal, **changed** Rust API (`when`, `Diagnostic`) | Frozen-contract rows are the pilot's (signature before merge, as ST-199) |

Added after the DA: STOP-6 the scenario's expected outcome moves from `B0` to `B0'` (stop 3); STOP-7 PR 1 merges after ST-201 (#497), a dependency change reported to the orchestrator (stop 5); STOP-8 the parser change (T-3b), the hash-identity result is read by the pilot before the facts task builds on it; OPEN pilot decisions: the definition of `dirty` (OPEN-209-10) and the stale guard on the Laws screen (plan, D-2).

## 1. Module and file layout

All logic in `crates/ctdd` (pure, `no_std` + `alloc`; `rt` feature adds std). `crates/cli/src/wiring/law.rs` only wires (I/O, git, store, cargo, clock). No new crate, no new dependency except STOP-1.

| File | Change |
|---|---|
| `ctdd/src/rt.rs` | `Case` (private field), `case<T: Debug + ?Sized>(&T) -> Case`, `when(id, Case, bool)`; `Example::get` unchanged. `compile_fail` doctest. |
| `ctdd/src/verdict.rs` | `Record.case`, distinct counting, `Verdict {cases, minimum, tests}`, `Words`, `guarantee()`, record_malformed with new `Diagnostic`. |
| `ctdd/src/diag.rs` | New `Diagnostic`, `Range`, `Pos`, `Severity`, `Source`. |
| `ctdd/src/revision.rs` (new, pure) | `Revision {head, clean, law_hash, spec_hash}`, `VerdictRecord`, `Stale {stale, reasons}`, `stale(&record, &current)`. Hash helper reuses `sha2` already in the crate. One file: no other file holds record logic. |
| `ctdd/src/facts.rs` (new, pure) | `rule_facts(law, spec_or_build output) -> Vec<RuleFacts>`, `explored(exploration, parsed) -> Explored`. Thin projection over `resolve()`, `examples::of_rule`, `spec::build`; no new engine logic (RG-209-22). |
| `ctdd/src/check.rs` (existing) | Unchanged logic; gains one pure entry `draft(text, domain, symbols, others) -> DraftResult` (see §2.3). Name clash note: module `check` already holds exploration (`check::explore`); the entry point goes in `facts.rs` as `facts::draft` to avoid mixing. Decision: **`facts::draft`**, `check.rs` untouched except `Finding -> Diagnostic` mapping. |
| `ctdd/src/ast.rs`, `parse.rs` | `Rule.terms: Vec<TermPos>` (start of the first segment token, end of the last token) and `Rule.end: (line, col)` (RA-G7 span change, §7). |
| `ctdd/src/resolve.rs` | `report` takes an optional term; range from `Rule.terms`. |
| `ctdd/src/{lex,sort,spec,trace}.rs` | Mechanical: `Diagnostic {code,line,col,message}` -> new shape, `file` filled by the caller. |
| `cli/src/wiring/law.rs` | Store handle + clock in `execute`; `verify` (no pre-run drift refusal), `status` v2, `check` action, descriptor. Delete `verdict_file`, `read_verdicts`, `store_verdicts`. |
| `cli/src/wiring/law_diag.rs` | **Moved to PR 2** (DA 20): the `precheck`/`lock` conversions have no caller in PR 1 (`dead_code` under `clippy -D warnings`). PR 1 keeps the eight-variant `Source` enum and its file test over the six engine producers. |
| `agents/Cargo.toml`, `cli/Cargo.toml` | dev-dep `anvil-ctdd = { path, features = ["rt"] }` in **both** (STOP-1; `ALLOWED["anvil"]` already allows it). Tests in `crates/agents/tests/{card,claude_code}.rs`, `crates/cli/tests/{agents_card,agents_session}.rs` and `crates/cli/src/wiring/agents_chantier_tests.rs` gain `rt::when` calls. |
| `laws/agents.spec` | Regenerated by `law.compile` only. |
| `docs/language` / `.ctdd/cadre/ctdd-lang/lang.md` | §7.2, §9.2, new §9.4. |

### Public types (ctdd)

```rust
// rt (feature rt)
pub struct Case(String);                         // Debug, Clone, PartialEq, Eq; as_str() -> &str (16 hex); no From<&str>
pub fn case<T: Debug + ?Sized>(input: &T) -> Case; // first 16 hex of sha256(format!("{input:?}"))
pub fn when(id: &str, case: Case, guard: bool) -> bool;

// diag
pub struct Pos { pub line: u32, pub col: u32 }             // 1-based, scalar values
pub struct Range { pub start: Pos, pub end: Option<Pos> }   // end inclusive
pub enum Severity { Error, Warning, Note }
pub enum Source { Parse, Sort, Model, Resolve, Trace, Verdict, Precheck, Lock } // exactly 8
pub struct Diagnostic { pub file: String, pub range: Option<Range>, pub code: &'static str,
                        pub severity: Severity, pub source: Source, pub message: String }

// verdict
pub struct Record { pub line: Line, pub id: String, pub example: Option<usize>, pub case: Option<String> }
pub struct Verdict { pub rule, pub kind, pub blocking, pub detail, pub cases: Option<usize>, pub minimum: Option<usize>, pub tests: usize }
pub struct Words { test_passed, rule_exercised: Exercised, model_checked: ModelChecked, proof: &'static str /* "none" */ }
pub fn guarantee(v: &Verdict, explored: &Explored) -> Words;

// revision
pub struct Revision { pub head: String, pub clean: bool, pub law_hash: String, pub spec_hash: String }
pub struct VerdictRecord { pub repo: String, pub domain: String, pub rev: Revision, pub at: u64,
                           pub action: String, pub commands: Vec<String>, pub rows: Vec<Row> }
pub struct Stale { pub stale: bool, pub reasons: Vec<&'static str> } // ordered subset of head,law,spec,dirty
pub fn stale(rec: &VerdictRecord, current: &Revision) -> Stale;      // pure (INV-209-2)

// facts
pub enum Explored { Explored { states: u64, bound: u32 }, Not(&'static str) } // parse_error|no_state_rules|no_initial|state_space_too_large
pub struct RuleFacts { id, hash, range: Option<Range>, resolves: Vec<Resolved>, checks: Vec<String>, examples: Vec<Ex> }
pub struct DraftResult { pub diagnostics: Vec<Diagnostic>, pub law_hash, pub spec_hash, pub explored: Explored, pub rules: Vec<RuleFacts> }
pub fn draft(domain: &str, text: &str, syms: &dyn Symbols, others: &[(String /*domain*/, &str /*law text*/)]) -> DraftResult;
```

JSON serialization of these lives in `wiring/law.rs` (ctdd stays serde-free).

## 2. Data flow

### 2.1 `anvil law verify` (RG-209-6, -8, -13)

1. `law.compile --check` in-process. Failure with only `spec_drift` reports -> collect drifted ids from the trace `Report`s (not from messages: delete `drifted(&str)`), continue. Any other failure -> refusal `law_invalid`/`law_check_failed` before running, no record (unchanged).
2. `revision(root, domain)` **first read** (wiring: `git rev-parse HEAD`, `git status --porcelain`, sha256 of `.law`/`.spec` bytes in the working tree).
3. Read specs, derive crates, `cargo test` per crate with `LAW_HITS_DIR` (`cargo_test` unchanged), collect outcomes.
4. `revision()` **second read**. Unequal to the first -> refusal `revision_moved`, no record (INV-A10: a record never names a tree the tests did not run on).
5. `verdict::records(hits)` -> `(records, diags)`; `verdicts(spec, records, outcomes, drift)` -> one `Verdict` per rule: distinct count, `Missing` when `tests < checks` (RG-209-35), and a blocking `Drift` row for every drifted id that has no row in the committed spec (RG-209-6; the law is not weakened).
6. Build `VerdictRecord` (commands = the exact `cargo` lines run, revision = the two equal reads), `at` from the context clock.
7. Write the store record `law/verdict/<repo hash>/<domain>` **before** returning the blocking refusal. Store write failure -> `verdict_not_recorded` carrying the verdict lines.
8. Output: existing `verdicts`, `diagnostics`; add `rows`, `revisions`. Blocking row -> `law_verify_failed` (message = lines), `Drift` included.

`law::run` today ignores `ctx`; the wiring takes the store and clock from `ActionContext` (same handle other wirings use; confirm the field names at skeleton, no new port).

### 2.2 `anvil law status` (RG-209-9..12, -21..23)

Per domain: `front()` parse/sort/explore/resolve of the working-tree `.law` (as now), `facts::rule_facts` from the **in-memory** build (never the committed `.spec`), `revision` current, store read of `law/verdict/<repo hash>/<domain>`; a record missing any revision field is dropped (RG-209-11); `stale()` computed per read and added to each row with `words`. `law-verdicts.json` code deleted. Legacy `line`/`col`/`kind` kept; `file`, `range`, `severity`, `source` added; `range: null` -> `line:0, col:0`. Read-only (INV-209-6), except the codegraph cache as today.

### 2.3 `anvil law check` (RG-209-24..30)

1. Resolve `worktree` through `git worktree list --porcelain` (canonicalised) else first entry: `worktree_unknown`. Then `domain` is the stem of an existing `laws/*.law` of that tree: `domain_unknown` (also `""`, `../x`).
2. Build `Symbols` from the codegraph of that worktree (same `Index::build` as `front()`).
3. `others` = the other `laws/*.law` of the worktree read from disk (not the draft's own file). No `repo?` input (contract row `{domain, text, worktree?}`).
4. `facts::draft(domain, text, &syms, &others)`: parse -> `domain_mismatch` check -> sorts -> `check::explore` -> `resolve` -> trace on (draft + others) with `spec_drift` suppressed (trace is called with no committed spec for this domain) -> `Explored`, `RuleFacts`, hashes (`law_hash` = sha256(text); `spec_hash` = sha256 of `spec::print(spec::build(..))`, `""` when it did not parse).
5. Descriptor: not `pilot_only`, not `mutating`, no presence; no role card lists it, so an agent session is refused by REF-03 (pilot and UI only in PR 1). Nothing is written; no store handle is touched (a unit test passes a panicking store).

### 2.4 Hit file (`rt` -> `verdict`)

`rt::when` appends `call<TAB>id` and, when the guard holds, `hit<TAB>id<TAB>key`. `verdict::records` is the only reader. Distinct count = `BTreeSet<&str>` of keys per rule id across all hit files of the run (hits dir is one `hits.tsv` appended by every test binary; dedup is by key, so cross-binary duplicates count once).

## 3. Where each rule lives

| Rules | Location |
|---|---|
| RG-209-1, -2 | `ctdd/src/rt.rs` (+ `ctdd/tests/rt.rs`, `rt_off.rs`, doctest) |
| RG-209-3, -4, -5, -7, -35 | `ctdd/src/verdict.rs` |
| RG-209-6 | `wiring/law.rs::verify` (orchestration) + `verdict::verdicts` drift arm (already exists) |
| RG-209-8, -9, -11, -12, -13 | `wiring/law.rs` (store, git, clock, JSON) over `ctdd::revision` types |
| RG-209-10 | `ctdd/src/revision.rs::stale` |
| RG-209-14, -15, -16, -17 (types) | `ctdd/src/diag.rs`; producers in lex/parse/sort/check-mapping/resolve/trace/verdict; `precheck`/`lock` conversions in PR 2 |
| RG-209-18, -19 | `ctdd/src/parse.rs` (positions), `resolve.rs` (range), `wiring/law.rs` (`range: null` -> 0/0) |
| RG-209-20 | `ctdd/src/facts.rs::explored` |
| RG-209-21..23 | `facts.rs::rule_facts` + `wiring/law.rs::status` |
| RG-209-24..28, -30 | `facts.rs::draft` (logic) + `wiring/law.rs::check` (worktree, domain, tree snapshot test) |
| RG-209-29 | wiring test on the generated Atlas checkout |
| RG-209-31, -32 | wiring test (§5, §6) |
| RG-209-33 | `crates/agents/tests/{card,claude_code}.rs`, `crates/cli/tests/{agents_card,agents_session}.rs`, `crates/cli/src/wiring/agents_chantier_tests.rs`, `laws/agents.spec` |
| RG-209-34 | `agents/Cargo.toml`, `lang.md`, `make graph` |

## 4. Zones

Source: `scripts/full-paths.toml` lists none of `crates/ctdd/*`, `wiring/law.rs`, `agents/src/card.rs`. They fall to the story's `zones.toml`, and **an uncovered file gets `Full`** (`CONTRIBUTING.md`, Zones; `zones.toml`'s header agrees). v1 said "omission = not Full": wrong. No story's `zones.toml` covers `crates/ctdd/src/**` (checked against all of them; ST-130..163 name only `wiring/law*.rs`).

| Path | Zone | Note |
|---|---|---|
| `ctdd/src/**` (rt, verdict, diag, revision, facts, parse, lex, resolve, check, sort, spec, trace, ast), `ctdd/tests/**` | **Full** (by omission) | stop 1, family Z1. Listing a parser file Std would lower an existing Full file |
| `agents/tests/*.rs`, `agents/Cargo.toml`, `cli/Cargo.toml` | **Full** (by omission) | stop 1, family Z2 |
| `cli/tests/*.rs` (the new S1 tests; no story covers them: the skeleton re-checks) | **Full** (by omission) | stop 1, family Z3 |
| `web/ui/src/{laws.ts,screens/Laws.tsx}` (stale guard, if chosen) | **Full** (by omission) | stop 1, family Z4 |
| `cli/src/wiring/law.rs` | Std | ST-130..133 declare it Gen: this is a raise, not a lowering |
| `cli/src/wiring/law_tests.rs` | Gen | declared Gen by ST-130..133; unchanged |
| `laws/agents.spec`, `lang.md`, fixtures, docs | Gen | |

No lowering anywhere. The Full-zone stops are granted per family at plan validation (not per task); see the plan.

## 5. S1 instrumented verdict and 14 cases

- F-ATLAS (ST-201 branch, a published fixture until merged) ships `law, spec, tests/expiry.rs` with three inputs and no `rt`. **S-A5 does not edit F-ATLAS.**
- F-ATLAS (ST-201 branch, PR #497, not yet on `main`) ships `law, spec, tests/expiry.rs` with three inputs and no `rt`. **S-A5 does not edit F-ATLAS.** ST-201's sheet says "no generator CLI or binary": `generate` lives in `crates/agents/tests/common/atlas.rs`, a test module of `anvil-agents`.
- **Mechanism:** the `crates/cli` S1 test includes it by `#[path = "../../agents/tests/common/atlas.rs"] mod atlas;` (std only; its `include_str!` paths are relative to the file itself; no new dependency). It does not compile on `main` until #497 merges: **PR 1 merges after ST-201** (stop 5, reported to the orchestrator).
- A helper `instrumented_b0(dest)` next to the test calls `atlas::generate`, copies the `B0` checkout, **replaces** `tests/expiry.rs` with S-A5's fixture `crates/cli/tests/fixtures/s1/expiry_instrumented.rs` (14 requests in a table of reasons, key on `(r.at, r.opened_at)` because `Request` has no `Debug`, guard `r.at >= link.ends_at` on the production `Link`/`Request`, each case asserting `Err(LINK_EXPIRED)`), adds the `anvil-ctdd` path dependency (feature `rt`), a `.gitignore` (`target/`) and `Cargo.lock` (`cargo generate-lockfile --offline`), and commits `B0'` with Atlas's hermetic `git()` environment, so the sha of `B0'` is a literal asserted in the test.
- The count is a literal `14` in the test. The count is chosen by the fixture's author; nothing "corrects S1" if it differs.
- Wrong cases (duplicate, constant key, four distinct) run at the pure level (`records`/`verdicts` over hit text); one end-to-end run plus its re-run only.

## 6. Provenance of the S1 verdict

Recorded in two places, from the same data:
1. **Verdict record** `law/verdict/<repo hash>/sharing` in the store: `repo, head (B0'), clean: true, law_hash, spec_hash, at, action, commands, rows[REF-01].{cases:14, minimum:10, tests:3}`.
2. **PR body**: literal sha of `B0'` and of the `B0` parent, both hashes, `rustc -V`, the hash of the copy's `Cargo.lock`, the exact `anvil law verify` command and the `cargo` line, its output, and the re-run output (identical rows excluding `at`).
The test runs verify twice and compares records with `at` stripped (INV-209-7). No clock or counter in keys; no claim of stability across toolchains. The verdict is keyed by the copy's repo hash: a Laws screen opened on Atlas `B0` has no record, which is why S1 step 2 moves to `B0'` (scenario change, stop 3) and `instrumented_b0` is reusable by C.4 and the rehearsals. No new provenance file.

## 7. Parser span change (RA-G7) and blast radius

Change: `ast::Rule` gains `terms: Vec<(String, u32, u32)>` (first occurrence of each distinct path term: the text, the start of its first segment token, and the end of its **last** token, `last.col + chars(last) - 1`; a path written `request .  at` is three tokens, so the length of the canonical text is not the source length) and `end: (u32, u32)` (last character of the last token). `parse.rs` fills them from the rule's token slice (tokens already carry `line`/`col`). `canon` prints from `kind`, so **no canonical hash changes**; `\law_hash` headers and `.spec` bytes are unchanged (asserted by the existing spec/canon tests staying green and a new test that the `agents.law` rule hashes are byte-identical before/after).

Blast radius (counted from the code): `Rule` is constructed in one place (`parse.rs:638`); `Diagnostic {` is constructed in 6 files (lex 2, parse 7, resolve 1, sort 1, spec 1, trace 1, verdict 1) plus `wiring/law.rs` (1) and consumed in `ctdd/tests/{lex,spec,sort,trace,...}.rs`; the `line`/`col` fields move into `range.start`. Public Rust API is not wire-frozen (`Diagnostic` listed as changed in the contract). `crates/diff` does not use `ctdd::Diagnostic` (grep: no hit). Risk: tests that compare whole `Rule` values (`PartialEq`) need the new fields; mitigated by `terms`/`end` being derived only in `parse`, with `Rule::default`-free construction. Decision: `Rule` equality keeps comparing them (honest), parse tests updated.

## 8. Reuse of #482's engine diff (AR-A8)

Read-only: `git diff origin/main...origin/exp/e1-anvil -- crates/ctdd` (five files). Kept: the `BTreeSet<key>` counting, the `hit<TAB>id<TAB>key` line, the shape of the red tests. Changed: `when` takes `Case` (not a free string); no `assert!`; malformed `hit` lines reported. Dropped: free-string signature. Applied by hand-merge in this branch (no cherry-pick of the branch, both branches untouched). The PR body lists kept/changed/dropped.

## 9. Error handling

Pure layer returns data, never panics on a bad record (RG-209-3, -5 out-of-range example). Wiring: store failure -> `verdict_not_recorded`; cargo ran no test -> `law_test_run_failed`, no record; `law.check` refusals `worktree_unknown`, `domain_unknown`, a bad draft is an answer. `rt` write failures never fail a test (existing). Git commands failing in `revision()` (no repo is already refused by `repo::root`): no commit -> `head: ""`; `git status` failure -> `clean: false` (never reads fresh on doubt).

## 10. Decisions for the OPEN items

| Item | Decision | Why (one line) | Pilot? |
|---|---|---|---|
| Q1 zones | **Corrected:** all of `crates/ctdd/**` is Full by omission; one stop per family at plan validation | CONTRIBUTING: an uncovered file gets Full | **Yes** (grant per family) |
| Q2 Bench in `law.check` | Adopt: No | evaluation is A-C7, S1-V9 | No |
| Q3 15-char span | Adopt: already on `main`; confirmed by test | RG-209-29 | No |
| OPEN-1 per-term spans in parser | Adopt (`Rule.terms`, `Rule.end`) | re-lexing in wiring duplicates the lexer; no hash change | **Yes**: touches the parser (see §7) |
| OPEN-2 hash = sha256 of file bytes | Adopt | works on a non-parsing draft; matches PR 2 `base` | **Yes**: contract row, name clash with `.spec` `\law_hash` |
| OPEN-3 dirty tree = stale `dirty` | Adopt | a revision with no commit is never fresh | No (consequence: tests commit before verify) |
| OPEN-4 `chantier.show` stale to PR 2 | Adopt | nothing in `chantier.show` carries a guarantee yet | **Yes**: scope shift, amends `01_story.md` AC5 |
| OPEN-5 `unresolved` -> `missing` | Adopt (code is `missing`) | engine truth; plus `B0'` note | **Yes**: edits the S1 scenario |
| OPEN-6 precheck/lock in PR 1 as types + conversions only | Adopt | wiring into submit is PR 2 (RA-G4) | No |
| OPEN-7 `law.check` on new domain refused | Adopt | RA-G11 says so | No |
| OPEN-8 verify cost for `agents` | Adopt: measure, report | spec edit later if slow | No |
| OPEN-9 forgeable keys | Adopt, `ponytail:` comment | review ceiling | No |
| (new) dev-dep `anvil-agents -> anvil-ctdd` | Amend `ALLOWED` in its own `ci-change` PR (unit G-1), merged before T-4 | STOP-1 | **Yes**: foundation amendment and the label |
| (new) store record key and shape | Adopt `law/verdict/<repo hash>/<domain>`; coordinate with S-A4's store schema | shared store, no migration needed | No (coordination only) |

## 11. Risks for the DA

1. `rt` key stability: debug forms with `HashMap` or pointers; only review and the S1 rerun catch it.
2. The parser change is the one place where a mistake silently shifts the canonical hash: guarded by byte-identical hash test.
3. `law.verify` for `agents` runs the whole `anvil` test binary (OPEN-8).
4. `rt` feature unification: `anvil-agents` dev-dep with `rt` turns on `std` for ctdd in test builds only; `no_std` of the normal build is unaffected (checked at skeleton with `cargo check -p anvil-ctdd --no-default-features`).
5. Store write ordering vs blocking refusal (INV-209-1): test with a failing store.
