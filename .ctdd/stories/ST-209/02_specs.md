# Functional specifications — ST-209: Honest guarantees (MVP S-A5), PR 1

## Traceability

- Source: `.ctdd/stories/ST-209/01_story.md` (16 ACs, 3 open questions); `.ctdd/cadre/mvp/cycle/03-requirements.md` §10 (RA-G1..G11, INV-A10) and `04-architecture.md` §3, §4, §6 (normative: derived, not contradicted); `.ctdd/cadre/mvp/contracts.md` (Laws rows); scenario `.ctdd/cadre/mvp/scenarios/S1-expiry-grace.md` (steps 2, 3, S1-V1, S1-V6, S1-V9); ST-201's sheet on `origin/story/st-201-f-atlas` (v2 draft, span line 12, cols 55-69).
- Code read (this worktree, base `origin/main` as of the branch point): `crates/ctdd/src/{rt,verdict,diag,check,spec,resolve,lex,parse,examples,lock,trace}.rs`, `crates/cli/src/wiring/{law,law_tests}.rs`, `crates/web/ui/src/laws.ts`, `laws/agents.{law,spec}`, `.ctdd/cadre/ctdd-lang/lang.md` §7, §9; E-1's engine diff (`git diff origin/main...origin/exp/e1-anvil -- crates/ctdd`, read only, five files).
- Scope: PR 1 only (engine, `law.status` v2, `law.check`). PR 2 (`law.save`, gates, test lock, RA-G4..G6, G12, G13, measurement) is out; its carried requirement (two saves from copies at different bases never lose a submitted change) is not testable here and is only noted in "Hand-off to PR 2".
- Status: DRAFT v2, amended after the devil's advocate (`05_da_review.md`, see "Amended after DA" below). Was DRAFT v1, for architecture (phase 3). Rule ids `RG-209-n`. "Pure test" = `crates/ctdd` or `crates/agents` test with no store; "wiring test" = `crates/cli` with `SimStore` and a pinned clock; every test names its wrong case.

## Amended by the pilot (wave 1)

`\rigor` drift in both directions, blocking (RG-209-6, T-18); `missing` human wording "unresolved name" (RG-209-19); `dirty` = tracked changes plus untracked files under `laws/` and the verified packages (OPEN-209-10, third option, decided); `range.end` inclusive, 1-based and always served (RG-209-14, -18, -19); the spaced path example is 13 source characters, columns 7-19 (a count error in v2).

## Amended after DA

Devil's advocate `05_da_review.md` (28 objections, go with amendments): all accepted, each factual point re-checked in the repo while editing. Rules changed here (DA number in brackets):
- RG-209-4/-7/-35: a rule whose listed checks did not all run reads `Missing`, blocking [7]; `Drift` takes `test_passed` from the outcomes [14].
- RG-209-6: a drifted id with no row in the committed `.spec` gets a blocking `Drift` row; the law is not weakened [1].
- RG-209-8/-9: the revision is read before and after the run; unequal means `revision_moved`, no record [5a]; the S1 copy has a `.gitignore` and a lockfile [5b].
- RG-209-10 and OPEN-209-10: the definition of `dirty` stays strict as specified; a narrower one is an OPEN pilot decision [6].
- RG-209-17, OPEN-209-6: the `precheck`/`lock` conversions move to PR 2 (dead code in PR 1); the eight-variant enum and its file test stay [20].
- RG-209-19: the span end comes from the last token of the term [8].
- RG-209-24: `repo?` dropped (back since 2026-12-22, P-2 of ST-205, see the rule); the action is for the pilot and the UI only in PR 1 [18, 19].
- RG-209-28: the snapshot includes mtime [21]. RG-209-29: reads `cols` [22].
- RG-209-31/-32: the 14 cases are a table of reasons asserting the production guard and `Err(LINK_EXPIRED)`; provenance is reproducible [9, 10]; the verdict moves from `B0` to `B0'`, a scenario outcome change [11].
- RG-209-33: INV-01's guard is the `\ensure` [25]. Traceability: S1 step 4 is synthetic only [27].

## What the code says (findings that shape the rules)

| # | Finding | Consequence |
|---|---|---|
| F-1 | `rt::when(id, guard)` counts hits, not cases; E-1's diff makes it `when(id, case: &str, guard)` with a free string and has **no** `rt::case` | `Case` is a new opaque type built only by `rt::case(&input)` (RG-209-1, -2). E-1's `BTreeSet` counting, `hit<TAB>id<TAB>key` line and test shapes are reused; the free-string signature and its `assert!` are dropped (AC1, AC15) |
| F-2 | `ast::Rule` keeps only `line` (the primitive keyword's line) and `Path = Vec<String>` has no position; `Resolver::report` writes `line: rule.line, col: 1` | The S1 range (line 12, cols 55-69) **cannot be produced today**: the diagnostic would read line 9, col 1. A per-term position is needed (OPEN-209-1) |
| F-3 | The engine's code for an unresolved name is `missing` (`resolve.rs:153`), and the S1 text says `unresolved` | Rule uses `code: "missing"`, `source: "resolve"`; S1 wording corrected (OPEN-209-5) |
| F-4 | `law.verify` runs `law.compile --check` first and refuses `law_drift` before any test (`law.rs` `verify`, `drifted`) | Drift-only failures must now reach the verdict function (RG-209-6) |
| F-5 | `law.status` reads verdicts from `law-verdicts.json` next to the cache db; `store_verdicts` keeps `head` and `at` only; `law::run` has no store handle (`execute` ignores `_ctx`) | Records move to the store (RG-209-8); the wiring gains the store and the clock |
| F-6 | `law.status` labels trace reports (`spec_drift`, `no_check`, ...) `kind: "resolve"` and model findings without a rule at `1:1` | New `source` separates them; a finding with no position gets `range: null` (RG-209-16, -18) |
| F-7 | F-ATLAS's `tests/expiry.rs` drives REF-01 with **three** inputs, `Request` has no `Debug`, `sharing.spec` has no `\example` | "14 distinct cases" does not exist yet: S-A5 authors the instrumented copy with 14 distinct inputs and keys them on `(at, opened_at)` (RG-209-31) |
| F-8 | The S1 file on `main` already reads "15 characters, 1-based, inclusive" (corrected with the wave 0 validation); no "55-71" remains | Story Q3 is already settled on `main`; only the wording items of OPEN-209-5 are left |
| F-9 | `crates/agents` does not depend on `anvil-ctdd`; `lock::Violation` carries no file; `precheck::Finding` carries `file` and `line` | `precheck` and `lock` diagnostics are built in `crates/cli` from those types (RG-209-17, OPEN-209-6) |
| F-10 | `laws/agents.law` has six rules (INV-01..03, REF-01..03), no `\example`; today no test calls `rt` for them | RG-209-33 |

## Glossary

| Term | Definition |
|---|---|
| case | One input given to production code by a test, identified by its **case key** |
| case key | `rt::case(&input)`: first 16 lowercase hex characters of `sha256(format!("{input:?}"))`; equal for equal debug forms, across processes and test binaries (not promised across compiler versions: `Debug` output is not a stable std contract) |
| distinct cases of a rule | `\|{case key of every `hit` line of the rule id}\|` over all hit files of the run |
| execution revision | `{repo, head, clean, law_hash, spec_hash}` of the tree a verdict was computed on |
| `repo` (in a revision) | Canonical absolute path of the repository root (`git rev-parse --show-toplevel`) of the checkout or copy; `repo hash` = sha256 hex of that string. Each worktree is its own repo |
| `head` | `git rev-parse HEAD`; `""` when the repository has no commit |
| `clean` | `git status --porcelain` (untracked files included, ignored files excluded) prints nothing (strict; a narrower definition is OPEN-209-10) |
| `law_hash` | sha256 hex of the bytes of `laws/<domain>.law` as they are in the working tree (OPEN-209-2). Not the `\law_hash` header of the `.spec` (canonical rule hashes), which stays internal to drift: the two share a name and must never be compared (stated in the contract and the glossary) |
| `spec_hash` | sha256 hex of the bytes of `laws/<domain>.spec` in the working tree; `""` when absent |
| stale | A recorded verdict whose execution revision differs from the current one (RG-209-10) |
| the four words | `test passed`, `rule exercised`, `model checked`, `proof` (RA-G9) |
| position | `{line, col}`, 1-based, counted in Unicode scalar values from the start of the raw line (what `lex.rs` counts) |
| range | `{start: position, end?: position}`; `end` **inclusive**; no `range` key means the whole file (written `range: null` below: `Value` has no null) |

## Rules

### A. Case keys and distinct counting (RA-G1, AC1, AC2, AC15)

**RG-209-1 Case key.** `rt::case(&input) -> Case` for any `T: Debug + ?Sized`. `Case` has a private field, derives `Debug, Clone, PartialEq, Eq`, exposes `as_str() -> &str` (16 hex characters) and has no constructor from a string.
- Given `case(&42)` and `case(&42u8)` → both `"73475cb40a568e8d"` (debug form `42`). `case(&(1, "a"))` → `"6eb8c3a9c349e69a"`. `case(&1)` → `"6b86b273ff34fce1"`. `case(&1) != case(&2)`.
- Given the same input in a child process → the same key (stable across processes).
- Wrong case: key from `DefaultHasher` or from the pointer → the literal `73475cb40a568e8d` fails.
- Ceiling (not testable): an input whose `Debug` is unstable (`HashMap` order, addresses) gives unstable keys; review checks the key is the production input; S1's re-run (RG-209-32) catches an unstable count. `ponytail:` comment names the ceiling.

**RG-209-2 `when` takes a `Case`.** `rt::when(id: &str, case: Case, guard: bool) -> bool` returns `guard`; appends `call<TAB>id`; when `guard`, also `hit<TAB>id<TAB>key`. A free string is not accepted.
- Given `LAW_HITS_DIR=d`, `when("REF-01", case(&1), true)` then `when("REF-01", case(&2), false)` → `hits.tsv` has `call\tREF-01` twice and `hit\tREF-01\t6b86b273ff34fce1` once, nothing else for that id.
- Given the `rt` feature on but no hit directory → `when` returns `guard`, writes no file (existing `rt_off`/`rt` tests updated).
- Wrong case: `when("REF-01", "c1", true)` does **not compile**: a `compile_fail` doctest on `rt::when` (no new dependency); it fails (the doctest passes unexpectedly) if a `From<&str>` or a `pub` constructor is added.

**RG-209-3 Hit records.** `verdict::records(text)` parses `call<TAB>id`, `hit<TAB>id<TAB>key`, `example<TAB>id<TAB>index`; `Record.case: Option<String>` is `Some(key)` for `Hit`. A `hit` line with no key, an empty key, or more than 3 fields is skipped and reported as a `record_malformed` diagnostic (`source: verdict`, `severity: warning`, range `start = (line number, 1)`, file `target/law-hits/hits.tsv`).
- Given `"hit\tREF-01\n"` → no record, one `record_malformed` at line 1.
- Given `"hit\tREF-01\tk1\thit\tREF-01\tk2\n"` (one line, five fields) → `record_malformed`.
- Wrong case: counting a malformed `hit` as a record → the count `1 of 10` test below goes red.

**RG-209-4 Distinct counting.** For a rule with checks all green, `hits = |distinct case keys among its hit lines|`; `min = spec.min_activations` (`Full` 10, `Std` 3, `Gen` 1). `hits < min` → `Vacuous` with detail `"{hits} of {min}"`; blocking only when the domain's rigor is `Full`. `hits >= min` and every example read → `Pass`, detail `"{hits} distinct cases"`.
- Given ten `hit` lines of rule REF-01, all with key `73475cb40a568e8d`, rigor Full, min 10, examples read → `Vacuous`, blocking, detail `"1 of 10"`.
- Given ten different keys → `Pass`, detail `"10 distinct cases"`. Nine different keys → `Vacuous`, `"9 of 10"`, blocking. Exactly the minimum passes (boundary).
- Given the same key written by two hit files (two test binaries) → counted once.
- Given 10 distinct keys on rule INV-01 and 0 on REF-01 → REF-01 reads `"0 of 10"`: keys of another rule never count.
- Given rigor Std, min 3, two keys → `Vacuous`, `"2 of 3"`, `blocking: false`.
- Wrong case: counting lines instead of keys → the ten-identical case reads `10 distinct cases`, red.

**RG-209-5 Every `\example` is read.** An `example<TAB>id<TAB>i` line is written only by `Example::get`; reading `rt::examples(id)` without `get` is not a read. For each index `0..rule.examples.len()` with no matching line, the detail gains `"example {i} never read"` (0-based), joined by `"; "` after the count part, and the verdict is `Vacuous` (blocking in `Full`).
- Given 14 distinct keys, examples `0` and `1` of REF-01, only `0` read → `Vacuous`, `"example 1 never read"`, blocking in Full, even though the count is met.
- Given 1 key and example 1 unread → detail `"1 of 10; example 1 never read"`.
- Given an `example` line with an index beyond the spec's examples (`example\tREF-01\t7` for 2 examples) → ignored for coverage; no panic.
- Wrong case: dropping the example check (as if `all read` always) → the first case passes, red.

**RG-209-35 A rule whose checks did not run reads `Missing`.** `tests` = the number of the rule's `\checks` for which an outcome was found. `tests < rule.checks.len()` gives `Missing`, `blocking: true`, detail `"check <id> did not run"` (first absent check, sorted), whatever the hits say. Precedence: `Fail` > `Missing` > `Drift` > count rules. Hits written by a test that is not one of the rule's checks still count toward cases (ceiling kept in the OPEN-209-9 `ponytail:` comment).
- Given a rule with checks `a` and `b`, `b` `#[ignore]`d or renamed (no outcome) and ten distinct hits from `a` → `Missing`, `"check b did not run"`, blocking.
- Given both outcomes found and green → the count rules apply.
- Wrong case: looking only for a failed outcome (as `verdicts` does today) → the ignored-check case reads `Pass`, red (`ignored_check_is_missing_not_pass`).

### B. Verdicts, Drift, the four words (RA-G9, AC3, AC4)

**RG-209-6 `Drift` is emitted, not refused.** (Phase 8: a rule also drifts when its checks, examples or minimum in the committed `.spec` are not those of a fresh build; a law whose `\domain` is not its file's stem, and a `.spec` without its law, are refused before running.) A change of `\rigor` in the `.law` relative to the committed `.spec`, raised or lowered, is drift (T-18, pilot amendment): `trace::check` raises `spec_drift` on every rule, so every rule reads a blocking `Drift` row. `law.verify` first runs the check-mode compile. If it fails **only** with `spec_drift` reports (the drifted rule ids come from the trace reports, not from parsing a message), `verify` runs the tests anyway and passes those ids to `verdicts(.., drift)`: each drifted rule with checks and no failed test reads `Drift` (`blocking: true`, detail `"differs from the .spec; compile again"`); other rules get their normal verdict. The action then refuses `law_verify_failed` with every row (blocking verdicts), and the record is stored (RG-209-8). Precedence stays `Fail` > `Missing` > `Drift` > count rules. **A rule present in the law and absent from the committed `.spec`** (a new rule never compiled) has no row in `spec.rules`: every drifted id with no row gets a blocking `Drift` row, detail `"rule not in the .spec; compile again"`; a rule removed from the law (in the spec, not in the law) keeps its `Drift` row. Emitting `Drift` after running is then no weaker than the old refusal before running: every row is blocking and the action still refuses.
- Given `REF-02` added to a compiled law, not compiled, every other rule green → a blocking `Drift` row for `REF-02`, `law verify` exits non-zero (wrong case: rows built from `spec.rules` only, as today, exit 0; red test `new_rule_absent_from_spec_is_a_blocking_drift_row`).
- Given REF-01's `\when` edited without `law.compile` → rows `REF-01 DRIFT differs from the .spec; compile again`, other rules unaffected, tests were run (a hit file exists), refusal id `law_verify_failed`, not `law_drift`.
- Given a parse error, a sort error, a resolve error, or a domain with no `.spec` → still refused **before running** (`law_invalid` / `law_check_failed`), no test run, no record.
- Given drift plus a failing tagged test on the same rule → `Fail`.
- Wrong case: keeping the pre-run refusal → no hit file exists and the id is `law_drift`, red.

**RG-209-7 The four words, never merged.** Pure `guarantee(verdict, explored) -> Words` in `crates/ctdd`, one-to-one with B's `Guarantee`:

| Kind | `test_passed` | `rule_exercised` | 
|---|---|---|
| `Pass` | `passed` | `met` |
| `Vacuous` | `passed` | `below_minimum` |
| `Fail` | `failed` | `not_measured` |
| `Missing` | `not_run` | `not_measured` |
| `Drift` | from the outcomes (`passed`, `failed` or `not_run`; the tests ran, RG-209-6) | `not_measured` |

`rule_exercised` carries `{cases, minimum, examples_unread: [i..], text}` when measured, `text` being exactly `"{n} distinct case(s) reported by tests, minimum {m}"` (`case` for `n = 1`). `model_checked` is `{state: explored, states, bound}` or `{state: not_explored, reason}` from RG-209-20; `proof` is always `"none"`. No field reads `ok` or success by itself.
- Given REF-01 Vacuous with 4 keys, min 10 → `rule_exercised.text == "4 distinct cases reported by tests, minimum 10"`, `state: below_minimum`; given 1 key → `"1 distinct case reported by tests, minimum 10"`; given 14 → `"14 distinct cases reported by tests, minimum 10"`, `met`.
- Given a `Drift` row whose tests passed → `test_passed: passed`, `rule_exercised.state: not_measured` (never `met`).
- Given `Pass` on a domain whose model is `not_explored` → `test_passed: passed`, `model_checked.state: not_explored`, `proof: none` (the words are independent).
- Wrong case: a Vacuous row mapped to `met` → the S1-V6 case below goes red.

### C. Verdict records and the execution revision (RA-G3, INV-A10, AC5, AC6)

**RG-209-8 Verdict records in the store.** After each `law.verify` that reached the tests, one record per domain with a spec, identity `law/verdict/<repo hash>/<domain>`, replaced by the next run of the same repo and domain, with fields: `repo`, `domain`, `head`, `clean`, `law_hash`, `spec_hash`, `at` (unix seconds from the context clock, pinned in tests), `action` (`"law.verify"`), `commands` (the exact `cargo` command lines run, e.g. `["cargo test -p atlas --no-fail-fast --color never"]`), `rows: [{id, verdict, detail, blocking, cases?, minimum?, tests?, examples_unread?}]` (`examples_unread` when an example was not read, so that a stored row still names it). `cases` and `minimum` are present for `Pass` and `Vacuous`; `tests` is the number of the rule's `\checks` whose outcome was found. **Revision protocol:** `revision()` is read before the cargo run and again after it; if the two differ, no record is written and the action refuses `revision_moved` (a result never names a tree the tests did not run on, INV-A10); red test: the `.law` changed between the two reads. The record is written **before** the blocking refusal is returned (as `store_verdicts` does today). If the store write fails, `verify` returns the refusal `verdict_not_recorded` whose message is the verdict lines: a result never shows as fresh without its record. A run that refuses before running tests (RG-209-6, `law_test_run_failed` when cargo ran no test) writes nothing and leaves the previous record.
- Given REF-01 at `pass` with 14 cases, rows `[{id: "REF-01", verdict: "PASS", detail: "14 distinct cases", blocking: false, cases: 14, minimum: 10, tests: 3}]`.
- Given two checkouts of one repo (two worktrees) verified separately → two records with different `repo hash`; reading one does not show the other's rows.
- Given a failed store write → refusal `verdict_not_recorded`, no row presented as a current guarantee.
- Given an edit of the `.law` between the two reads → refusal `revision_moved`, no record.
- Wrong case: omitting `law_hash` from the record → the RG-209-10 `law` stale reason can never fire, red.

**RG-209-9 Current revision.** `revision(repo, domain)` returns `{head, clean, law_hash, spec_hash}` read from the working tree at the call (not from `HEAD`): a law edited but uncommitted changes `law_hash` at once.
- Given a committed, clean repo → `clean: true`; after `touch new.txt` → `clean: false`; after the file is in `.gitignore` → `clean: true` again.
- Given no commit → `head: ""`, `clean` computed the same way.

**RG-209-10 `stale`.** (`dirty` as defined in the glossary; OPEN-209-10 may narrow it.) Pure `stale(record, current) -> {stale: bool, reasons: [..]}`; `reasons` is the ordered subset of `["head", "law", "spec", "dirty"]`: `head` if heads differ, `law` / `spec` if the hashes differ, `dirty` if the record was computed on a tree that was not clean **or** the current tree is not clean. `stale` is `reasons != []`. A domain with no record has `verdicts: []` (nothing is shown, which is not the same as stale).
- Given verify on a clean tree at head `H` and an unchanged tree → `stale: false, reasons: []`.
- Given then an uncommitted edit of the `.law` → `stale: true, reasons: ["law", "dirty"]`; after committing that edit → `["head", "law"]`.
- Given main merged into the branch without touching the change (new head, same law and spec) → `["head"]`.
- Given the spec regenerated by `law.compile` (spec bytes changed) and committed → `["head", "spec"]`.
- Given a record computed on a dirty tree, read on the same dirty tree → `["dirty"]` (a dirty revision names no commit, so it is never fresh).
- Wrong case: comparing only `head` → the uncommitted law edit reads fresh, red.

**RG-209-11 Every shown guarantee carries its revision.** Each row of `law.status.verdicts` has `head`, `clean`, `law_hash`, `spec_hash`, `at`, `stale`, `stale_reasons`. A stored record that lacks any of these fields is not shown (never shown without revision).
- Given a hand-written record with no `head` → `verdicts: []`.

**RG-209-12 `law-verdicts.json` is gone.** No code reads or writes it; a leftover file with `PASS` rows is ignored.
- Given `law-verdicts.json` next to the cache db holding `{"<root>": {"verdicts":[{"id":"REF-01","verdict":"PASS"}]}}` and no store record → `law.status` `verdicts: []`; after `law.verify` the file is neither read nor modified (mtime and bytes equal).

**RG-209-13 `law.verify` output.** Existing `verdicts` (lines `"<id> <WORD> <detail>"`) and `diagnostics` (lines) stay; the lines now carry the new details (`REF-01 PASS 14 distinct cases`, `REF-01 VACUOUS 1 of 10`). Add-only: `rows: [{domain, id, verdict, detail, blocking, cases?, minimum?, tests?, words}]` and `revisions: [{domain, head, clean, law_hash, spec_hash}]`. The refusal `law_verify_failed` keeps the lines as its message.
- Given REF-01 Vacuous in Full → refusal, message contains `REF-01 VACUOUS 1 of 10`.

### D. Diagnostics (RA-G7, AC7)

**RG-209-14 Shape.** `Diagnostic {file: String, range: Option<Range>, code, severity: error|warning|note, source: parse|sort|model|resolve|trace|verdict|precheck|lock, message}`; `Range {start: Pos, end: Pos}`, `Pos {line, col}`, 1-based, `end` inclusive and **always served** (pilot, wave 1): a point finding has `end == start`; on the wire a non-null `range` always has both `start` and `end`. The engine passes (lexer, parser, sorts, resolution, trace, spec parser, hit parser) build it with `range.start` = their former `(line, col)`.
- Wrong case: `end` exclusive → RG-209-19's 15-character span reads 55-70, red.

**RG-209-15 Severity.** Parse, lex, sort, spec-parse: `error`. Model findings: the finding's severity; `Note` findings (`terminal`) are not listed. Resolve reports and trace reports: their own severity. `record_malformed`: `warning`.

**RG-209-16 Source mapping.**

| Source | Produced by | Codes (today) |
|---|---|---|
| `parse` | lexer, parser, `domain_mismatch` (RG-209-26) | `syntax`, `bad_char`, `bad_literal`, `id_prefix`, `unknown_keyword`, ... |
| `sort` | `sort::infer` | its codes |
| `model` | `check::explore` findings except `Note` | `unreachable`, `move_collision`, `contradiction`, `invariant_broken`, `state_space_too_large`, `not_explored` |
| `resolve` | `resolve::resolve` reports | `missing`, `ambiguous`, `enum_mismatch`, `sort_mismatch` |
| `trace` | `trace::check` reports | `duplicate_id`, `no_check`, `unknown_rule_tag`, `rule_not_planned`, `unknown_rule`, `spec_drift` |
| `verdict` | `verdict::records`, spec-parse failures at verify | `record_malformed` |
| `precheck` | `precheck::Finding` converted in `crates/cli` | the finding's rule id |
| `lock` | `lock::Violation` converted in `crates/cli` | `kind.name()` (`sealed_changed`, `law_locked`, ...) |

The legacy field `kind` of `law.status` diagnostics keeps today's values (`syntax`, `sort`, `model_check`, `resolve`; trace reports stay `resolve`), add-only.
- Given a law with `\transition`, no `\initial` → one diagnostic `source: model`, `code: not_explored`.
- Given a rule with no tagged test → `source: trace`, `code: no_check`, while `kind` still reads `resolve`.

**RG-209-17 Every kind carries a file.** `file` is never empty: repo-relative, `/`-separated: `laws/<domain>.law` for law diagnostics, `laws/<domain>.spec` for spec diagnostics, `target/law-hits/hits.tsv` for `verdict`, the finding's own file for `precheck`, for `lock` the path in the violation (`law_locked`, `file_outside`) or the test's source file from codegraph (sealed-test kinds). A pure test builds one diagnostic per engine `Source` variant (`parse`, `sort`, `model`, `resolve`, `trace`, `verdict`) through its real producer and asserts `file != ""`, and asserts that the enum has exactly eight variants. The `precheck` and `lock` producers have no caller in PR 1 (dead code under `clippy -D warnings`): their conversions and their file test move to PR 2.
- Wrong case: a producer that leaves `file` empty (a new source added without a file) → the table test goes red.
- The `precheck` and `lock` conversions, and their tests, are PR 2's (OPEN-209-6); PR 1 defines the eight-variant enum only (AC7 is completed in PR 2: amendment for the pilot, with AC5).

**RG-209-18 Whole-file findings have `range: null`.** A finding with no position (a model finding with no rule; a `precheck` finding with `line == 0`; a `lock` violation of a symbol) has `range: null`; the legacy `line`/`col` of `law.status` then read `0`/`0` (the UI's `lawLines` already puts `line < 1` in `unplaced`).
- Given the `not_explored` finding above → `range: null`, `line: 0, col: 0` (today it reads 1:1).
- Given a rule-level finding (`unreachable` of rule TR-01 at keyword line 9) → `range.start = {line: 9, col: 1}`, `end = {line: 9, col: 1}` (a point; `end` is served, never absent).

**RG-209-19 A term's range covers exactly the term.** The code of an unresolved name is `missing`; its human wording (message and scenario text) is "unresolved name": the message reads `unresolved name `t`: not in the code` (pilot, wave 1). For a `resolve` report of code `missing` or `ambiguous` about term `t` in rule `R`, `range.start` is the position of the first occurrence of `t` in `R`'s text and `range.end` = the position of the **last character of the term's last token** (`last_token.col + chars(last_token) - 1`), so the source text between the two positions, inclusive, is what was written. A term written with spaces (`request .  at`) is several tokens: `start` is the first segment token, `end` the last (not `col + chars(canonical t) - 1`, which is wrong for spaced paths). Reports with no recorded term position (`enum_mismatch`, `sort_mismatch`) use `start = end = (rule keyword line, 1)`. A term that occurs twice reports its first occurrence once (the resolver already de-duplicates on code and message).
- Given the v2 draft line 12 `   request.opened_at < link.ends_at \and request.at < link.grace_ends)` → `range = {start: {line: 12, col: 55}, end: {line: 12, col: 69}}`; `line.chars().skip(54).take(15)` equals `link.grace_ends`.
- Given a term at the end of a line of 20 characters → `end.col` is 20, not 21.
- Given a non-ASCII character earlier on the line (`% é` in a comment does not matter; `"é"` in a title on the same line) → columns count scalar values, not bytes.
- Given `\when request .  at >= 3` (canonical `request.at`, 13 source characters, columns 7-19) → the range covers the 13 source characters (red test `spaced_path_range_covers_source_text`; wrong case: `col + 9` for the 10-character canonical form).
- Wrong case: reporting the rule's keyword line (9) → red; reporting `grace_ends` alone (cols 60-69) → red.

### E. `explored` and `not_explored` (RA-G8, AC8)

**RG-209-20 Per domain, exactly one of `explored` or `not_explored`.** `explored: {states, bound}` when the exploration ran (`reached` non-empty) without `state_space_too_large`: `states = sum(reached)`, `bound = reached.len() - 1`. Otherwise `not_explored: <reason>` with reason one of `parse_error` (the law did not parse), `no_state_rules` (no `\transition` or `\temporal`), `no_initial` (the `not_explored` finding), `state_space_too_large`. The other key is `null`.
- Given `laws/agents.law` (invariants and refusals only) → `not_explored: "no_state_rules"`.
- Given a transition law reaching `[1, 3]` states at lengths 0 and 1 → `explored: {states: 4, bound: 1}`.
- Given a transition law with no `\initial` → `not_explored: "no_initial"`; a syntax error → `"parse_error"`; a 10^6-state law → `"state_space_too_large"`.

### F. `law.status` v2 (RA-G10, AC9)

**RG-209-21 Domain fields.** Existing fields stay (`domain`, `law`, `spec`, `diagnostics`, `skeleton_lock`, `locked_by`, `verdicts`). Add: `file` (`laws/<domain>.law`), `law_hash`, `spec_hash`, `revision: {head, clean}` (current), `explored`, `not_explored`, `rules`. Diagnostics entries add `file`, `range`, `severity`, `source` beside `line`, `col`, `code`, `kind`, `message`. Verdict rows add the RG-209-11 fields and `words`.
- Given a law edit (uncommitted) → `law_hash` differs from before, `spec_hash` unchanged, verdict rows `stale: true`.
- Given a domain with no `.spec` → `spec: ""`, `spec_hash: ""`.

**RG-209-22 Rule facts.** `rules` has one entry per rule of the law as compiled now in memory (`spec::build`; nothing read from the committed `.spec`, so a drifted `.spec` does not leak), in id order: `{id, hash, range, resolves: [{term, ids: [..], status: exact|ambiguous|missing}], checks: [test ids], examples: [{mark: in|out|probe, subject, value}]}`. `hash` is `rule_hash`; `ids` is `[]` for `missing`; `checks` the tagged tests (sorted, de-duplicated); `examples` in `examples::of_rule` order; `range` per RG-209-23. A law that did not parse has `rules: []`. No new engine logic: the data is `resolve()`'s resolutions, `of_rule` and the tagged tests `build` already uses.
- Given a domain whose rules yield one `in`, one `out` and one `probe` example → three `examples` rows with exactly those marks, subjects and values.
- Given a term with no Rust item → `{term: "link.grace_ends", ids: [], status: "missing"}`; two items with the same name → `ambiguous` with both ids.
- Given a rule tagged by two tests → `checks` lists both ids, sorted.
- Wrong case: reading `resolves` from the committed `.spec` → after an uncommitted law edit the facts are those of the old text, red.

**RG-209-23 Rule range.** `range.start` = the primitive keyword `{line, col}`; `range.end` = the last character of the rule's last non-blank, non-comment line, computed from the text (`end.line` = the parser's last token line of the rule). `null` when the rule has no position (never for a parsed rule).
- Given REF-01 of the v2 draft at lines 9-12 → `{start: {9, 1}, end: {12, 70}}` (line 12 has 70 characters, closing parenthesis included).
- Given two rules back to back → the first rule's range does not include the second's keyword line.

### G. `law.check` (RA-G11, AC10, AC11)

**RG-209-24 Action.** `law.check {repo, domain, text, worktree?}` (amended 2026-12-22, pilot, P-2 of ST-205: `repo` names the repository; signed the same day: it is required and is the top level of a repository of a declared project, else `repo_not_declared` or `not_a_repository` (RG-12 of ST-206); the answer stays strictly advisory, no gate reads it); neither `pilot_only` nor `mutating`; no presence. In PR 1 it is reachable by the pilot and the UI only: no role card lists `law.check`, so REF-03 refuses an agent session. Adding it to a card changes card digests (an authorization stop with re-acceptance) and is not planned here. Result: `{domain, file, diagnostics, law_hash, spec_hash, explored, not_explored, rules}`, the same shapes as RG-209-14, -20, -22 for the draft. `law_hash` is the sha256 of `text`'s bytes; `spec_hash` the sha256 of the spec text `law.compile` would write for the draft, `""` when the draft does not parse.
- Given a descriptor check → `pilot_only == false`, `mutating == false` (the catalog refuses `pilot_only` on a non-mutating action).
- Given the same call twice → identical results.

**RG-209-25 What is compiled.** Parse, sorts, exploration and resolution run on `text` as `laws/<domain>.law`; resolution reads the Rust items of `worktree` (the codegraph index of that tree). Trace runs against the draft and the other `laws/*.law` of the worktree, **without** `spec_drift` (a draft always differs from the committed `.spec`). The committed `.spec` of the domain is not read.
- Given the unchanged v1 text of a domain on a clean worktree → no `error` diagnostic and no `spec_drift`.
- Given a draft that duplicates a rule id of another domain → `trace` `duplicate_id` with `file` of the draft.

**RG-209-26 `\domain` mismatch.** A draft whose `\domain` differs from `domain` gets one `error`, code `domain_mismatch`, `source: parse`, range = the `\domain` term; the facts are still returned.
- Given `domain: "sharing"` and a text starting `\domain pricing` → one `domain_mismatch` at line 3, the term `pricing`.

**RG-209-27 Worktree and domain.** `worktree` is a path in `git worktree list --porcelain` of the repository (compared canonicalised); absent, the main checkout (the first entry), even when the call's cwd is in a linked worktree. `domain` is the stem of an existing `laws/*.law` of that tree. Checked in this order: `worktree_unknown`, then `domain_unknown`.
- Given a path outside the repository's worktrees → refusal `worktree_unknown`, nothing read.
- Given `domain: "nope"`, or `"../x"`, or `""` → refusal `domain_unknown`.
- Given a worktree whose branch removed `laws/sharing.law` → `domain_unknown` for it, success on the main checkout.
- A draft with diagnostics, an empty `text` (a `syntax` error at 1:1), or a draft that does not parse is an **answer**, never a refusal.

**RG-209-28 Read-only.** After a call, in the target tree and in the main checkout: every tracked and untracked file byte-identical, `git status --porcelain` and `git for-each-ref` unchanged, the store's records byte-identical (no record, no write entry). The codegraph cache database (derived, outside the repository and the store) may be written, as `law.status` already does.
- Test: snapshot (sha256 **and mtime** of every file under the tree excluding `.git/objects` and `target`, refs, store dump) before and after → equal. A write-then-restore leaves the bytes equal and moves the mtime.
- Wrong case: a verdict or draft written "for convenience", or a draft written then restored → the snapshot test goes red.

**RG-209-29 S1-V1 on the F-ATLAS v2 draft.** Wiring test on the Atlas checkout at `B0` (generated by ST-201's `atlas::generate`) with `text = proposed/sharing.v2.law` and `domain: "sharing"`: the result has exactly one diagnostic of severity `error`: `{file: "laws/sharing.law", source: "resolve", code: "missing", severity: "error", range: {start: {line: 12, col: 55}, end: {line: 12, col: 69}}}` whose message names `link.grace_ends`; `rules[0].resolves` has `{term: "link.grace_ends", ids: [], status: "missing"}`; the expected span is read from `expected.json` `proposed_law` (`line`, `cols`, `text`) **and** re-derived from the text (the 15 characters between the columns equal `link.grace_ends`). The same call on the base text (`tree/base/laws/sharing.law`) has no `error`.
- Wrong case: range `{9, 1}` (keyword line) or end col 71 or 70 → red. This confirms the convention (1-based, inclusive, characters): 15 characters, columns 55-69.

**RG-209-30 `law.check` cannot invent values (S1-V9).** The result has no field that evaluates a rule; `rules[].examples` are the generated rows only (Q2). 
- Given the v2 draft → no key named `evaluated`, `bench`, `outcome` or `value` outside `examples[].value`.

**RG-209-36 Where `law.verify` runs** (signed 2026-12-22, pilot). `law.verify` is `mutating`. Before any test runs, the top level of the checkout holding `repo`, or the current directory when there is no `repo`, is checked per caller, else `repo_not_declared`:
- pilot interface, and an agent with no session or with a name no session started: a repository of a declared project, or a worktree git lists for one (asked from its main checkout; the `.git` file of the checkout alone is not trusted);
- session proven by its token: its own working copy only, and that copy belongs to a repository of the session's project; the role card check still runs;
- an HTTP request without the presence secret follows the pilot interface's rule, never the local command line's;
- local command line: no limit (current trust model). A caller is taken for it when `ANVIL_SESSION` is absent, so an agent that removes it escapes this rule; it could also run `cargo test` directly.
A session, project list or repository that cannot be read refuses; `not_a_repository` and `repository_unreadable` apply when no checkout can be read at `repo`. The action runs on the canonical top level that was checked.
Reading a revision (`law.verify`, `law.status`) runs no program the repository's config names: edits inside a submodule are not seen by `clean`, and a repository that relies on a clean filter (LFS) can read as not clean.
- Given a session and the copy of another session → `repo_not_declared`, no test runs.
- Given a separate clone of a declared repository, or a folder whose `.git` file points at it → `repo_not_declared`.

### H. The S1 verdict and the `agents` laws (AC12-AC16)

**RG-209-31 S1 instrumented verdict (D-1).** Wiring test, built from a helper `instrumented_b0(dest)` (reusable by C.4 and the rehearsals): the Atlas checkout at `B0` is copied into `dest`, its `tests/expiry.rs` replaced **in the copy** by S-A5's fixture, which drives REF-01's guard with 14 distinct requests across its three tests (`rt::when("REF-01", rt::case(&(r.at, r.opened_at)), <guard>)`; `Request` has no `Debug`, so the key is on the tuple; the `Link` is constant). `anvil-ctdd` (feature `rt`) is added as a path dependency, a `.gitignore` (`target/`) and `Cargo.lock` (`cargo generate-lockfile --offline`; `sha2` resolves through the `anvil-ctdd` path dependency) are written, and the copy is committed as `B0'` with Atlas's hermetic `git()` environment (pinned author, committer, dates, config isolation), so `B0'` has a literal, asserted sha. `law.verify` then reads REF-01 `PASS`, `cases: 14`, `minimum: 10`, `tests: 3`, `detail: "14 distinct cases"`, `rule_exercised.text == "14 distinct cases reported by tests, minimum 10"`, `clean: true`. F-ATLAS's own files are untouched.
- **The guard is the production expression**, `r.at >= link.ends_at`, on the same `Link` and `Request` passed to `open_page`, not the test literal `r.at >= NOON`. Each of the 14 asserts the production result `Err(LINK_EXPIRED)`. All 14 must be on the refusal side (a hit is written only when the guard holds).
- The fixture carries a 14-row table, one reason per row (boundary `NOON`, `NOON+1`, end of day, `opened_at` before, at and after noon, ...). The count 14 is chosen by the author of the fixture (F-ATLAS has 3 inputs, F-7): it is a literal, and nothing in this story "corrects S1" if it differs; the test asserts 14.
- The step 2 verdict of S1 moves from `B0` to `B0'` (record keyed by the copy's repo hash): a **scenario outcome change** (stop 3, pilot), listed beside OPEN-209-5.
- Wrong cases, run at the **pure** level (`records`/`verdicts` over hit text, no cargo): a duplicated request → 13, the literal 14 fails; a constant key (`case(&0)`) → `VACUOUS 1 of 10`, blocking; four distinct requests → `"4 distinct cases reported by tests, minimum 10"` (S1-V6 verbatim), blocking. One end-to-end run plus its re-run only (nested cargo builds are slow).

**RG-209-32 Provenance of the S1 verdict (D-1, INV-A10).** The verdict record carries `repo`, `head`, `clean: true`, `law_hash`, `spec_hash`, `commands`, `at`, `rows[REF-01].{cases: 14, minimum: 10, tests: 3}`. The PR body states: the execution revision (literal sha of `B0'` and the `B0` it derives from), both hashes, `rustc -V`, the hash of the copy's `Cargo.lock`, the exact command (`anvil law verify` in the copy, with its `cargo` line) and its output. Running the command twice on the same revision gives identical `rows` (including `cases`); the test runs verify twice and compares the records with `at` excluded. No claim of stability across toolchains.
- Wrong case: a key from a clock or a counter → the two runs differ, red.

**RG-209-33 The six `agents` rules are exercised.** `rt::when(id, rt::case(&input), guard)` calls sit in the tests `laws/agents.spec` already lists as `\checks` (and the new ones the plan adds, then recompiled with `law.compile`), keyed on the production inputs (role card, `CardGate`, card action) and guarded by the rule's own condition. `anvil law verify` on the repository at `main` + this PR exits 0 and reads `PASS` for INV-01, INV-02, INV-03, REF-01, REF-02, REF-03, each with `cases >= 10`, `.spec` in sync (`law.compile --check` clean). The inputs given to the six rules cover each guard side where the rule has one (`REF-0n`: a role with and without a card, ...). INV-01's guard is its `\ensure` (always true): `Mode` has two variants, both allowed, so "both sides" does not apply to it; its cases are the 12 cards and both modes.
- Wrong case per rule: removing the `rt::when` calls of one rule → that rule `VACUOUS 0 of 10`, `law verify` exits non-zero; making all inputs of REF-02 identical → `1 of 10`.
- `cycle` joins the run once S-A1 has merged (its `.spec` is not on `main`: nothing to test here).

**RG-209-34 Dependency and docs.** `crates/agents/Cargo.toml` gains `anvil-ctdd` under `[dev-dependencies]` with feature `rt` only (not under `[dependencies]`); `make graph` exits 0 and the PR body states the `Cargo.toml` change. `lang.md` §7.2 (signature `when(id, case, guard)`, `rt::case`, distinct keys, the doctest) and §9.2 (the table's `PASS`, `VACUOUS` wordings, `Drift` emitted, the four words) and a new §9.4 "Diagnostics" (RG-209-14..19) are updated; the sample in §7.2 compiles against the new signature. (Review-checked, not a runtime test; `make graph` and the doctest are the executable parts.)

## Invariants

| Id | Statement | Rules |
|---|---|---|
| INV-209-1 | A guarantee the engine shows has an execution revision; none is shown without one | RG-209-8, -11 |
| INV-209-2 | `stale` is a pure function of (record, current revision); recomputed at every read, never stored | RG-209-10 |
| INV-209-3 | A rule below its minimum, with an unread example, or with a failed/missing test never reads success | RG-209-4, -5, -7 |
| INV-209-4 | Adding a hit with an already-seen key never changes the count; adding a new key raises it by exactly one | RG-209-4 |
| INV-209-5 | Every diagnostic has a non-empty `file`; `range` is `null` or `start <= end` on the same file | RG-209-14, -17 |
| INV-209-6 | `law.check` and `law.status` write nothing in the repository or the store | RG-209-24, -28 |
| INV-209-7 | The same revision and tests give the same `cases` | RG-209-1, -32 |

## Error cases

| Situation | Result |
|---|---|
| `law.check` worktree not registered / domain without a law file | refusal `worktree_unknown` / `domain_unknown` |
| `law.check` draft with any diagnostic | success, diagnostics listed |
| `law.verify`: parse, sort, resolve error, domain with no `.spec` | refusal `law_invalid` / `law_check_failed` before running, no record |
| `law.verify`: only drift | tests run, `DRIFT` rows, refusal `law_verify_failed` (not `law_drift`) |
| `law.verify`: a blocking verdict | record written, refusal `law_verify_failed` |
| `law.verify`: cargo ran no test | refusal `law_test_run_failed`, no record |
| `law.verify`: store write fails | refusal `verdict_not_recorded`, message = the verdict lines |
| `law.status`: a stored record without revision fields | rows not shown |
| `law.status` outside a git repository | existing refusal of `repo::root` |

## Contract changes (for `docs/contract/ST-209.md`)

Add-only unless marked **changed**.
- Action `law.check {repo, domain, text, worktree?}` -> `{domain, file, diagnostics, law_hash, spec_hash, explored, not_explored, rules}`; read-only, not `pilot_only`, no presence. Error ids `domain_unknown`, `worktree_unknown`. Pilot and UI only in PR 1.
- `law.status` per domain: `file`, `law_hash`, `spec_hash`, `revision {head, clean}`, `explored {states, bound}`, `not_explored`, `rules [{id, hash, range, resolves [{term, ids, status}], checks, examples [{mark, subject, value}]}]`; per diagnostic: `file`, `range`, `severity`, `source`; per verdict row: `clean`, `law_hash`, `spec_hash`, `stale`, `stale_reasons`, `cases`, `minimum`, `tests`, `words`. `law_hash` is the sha256 of the file text, not the `.spec` header's canonical hash (B and C must not compare the two).
- `law.verify` outputs `rows`, `revisions`; error ids `verdict_not_recorded`, `revision_moved`; verdict kind `Missing` for a check that did not run. **Changed:** drift no longer refuses before running (error id `law_drift` is no longer returned by `law.verify`; the `DRIFT` verdict is); verdict details read `N distinct cases` / `N of M`.
- Store record `law/verdict/<repo hash>/<domain>` (fields in RG-209-8). **Removed:** `law-verdicts.json`.
- Rust API (not wire): `anvil_ctdd::rt::{case, Case, when(id, case, guard)}` **changed** (from `when(id, guard)`); `Diagnostic {file, range, code, severity, source, message}` **changed** (from `{code, line, col, message}`); `verdict::Record.case`; `verdict::Verdict {cases, minimum}`.
- Hit-file line `hit<TAB>id<TAB>case-key` **changed** (the two-field `hit` is malformed).

## Open items

| Id | Item | Recommendation |
|---|---|---|
| **Q1** (story) | Zones of `rt.rs`, `verdict.rs` | **Confirm `Full`** for `rt.rs`, `verdict.rs`, `diag.rs` (law semantics, shared diagnostic contract); `check.rs`, `resolve.rs`, `parse.rs`, `lex.rs` touched only for spans and the `Diagnostic` shape: `Std`; `wiring/law.rs`: `Std`. None is in `scripts/full-paths.toml`, so this is the story's `zones.toml`; the cycle is full anyway (size L) |
| **Q2** (story) | Should `law.check` return the Bench column? | **No**: only RA-G11's diagnostics and facts; evaluation is A-C7, out of the MVP (S1-V9; RG-209-30) |
| **Q3** (story) | Accept the 15-character span, columns 55-69? | **Yes, and it is already done on `main`**: S1 reads "15 characters, 1-based, inclusive" and no "55-71" remains (F-8). PR 1 only confirms it by test (RG-209-29). What remains is OPEN-209-5 |
| OPEN-209-1 | The engine has no term spans (F-2): the S1 range is impossible without them | Parser records, per `Rule`, the first occurrence of each term (`Rule.terms: Vec<(String, line, col)>`) and `Rule.end_line`; both outside the canonical form, so no hash changes (`canon` prints from `kind`); `resolve` reads them for `missing` and `ambiguous`. Tokens already hold `line`/`col` and a term's text length is its source length. Alternative (re-lex the line in wiring) rejected: duplicates the lexer |
| OPEN-209-2 | Meaning of `law_hash` / `spec_hash` | **sha256 of the file bytes** (works for a draft that does not parse, matches RA-G5 "hashes of the `.law`/`.spec`" and PR 2's `law.save` `base` = sha256 of the file). Cost: a comment-only edit makes verdicts stale, which is conservative and honest. Name clash with the `.spec` header's canonical `\law_hash` is stated in the contract; the canonical hash stays internal to drift. Alternative: canonical hash (reformatting keeps verdicts fresh) but a draft with a syntax error then has no `law_hash` and PR 2 needs a second hash |
| OPEN-209-3 | Dirty trees | A verdict computed on, or read on, a dirty tree is `stale` with reason `dirty` (RG-209-10): a revision that names no commit is never fresh. Consequence for tests: temp repositories must commit everything before `verify` (the existing `repo()` helper only `git add`s). Alternative: compare hashes only on a dirty tree: rejected (test code can change without touching law or spec). See OPEN-209-10 for the strictness |
| OPEN-209-4 | AC5 says `chantier.show` computes `stale` | `chantier.show` carries no guarantee today; guarantees reach it with `gates` (RA-G6, PR 2). PR 1 delivers the pure `stale()` and the record the show will read, exercised through `law.status`; the `chantier.show` clause of AC5 moves to PR 2's plan. Confirmed by the pilot on 2026-12-22 |
| OPEN-209-5 | Scenario wording | In S1 step 3 replace the code word `unresolved` by "a `resolve` diagnostic, code `missing`" (F-3), and note that the verdict of step 2 is computed on `B0'`, the commit of the instrumented copy (B0 plus `rt` tests: a verdict needs a clean named head, RG-209-31), `B0` being its parent. Documentation only, in this PR. Confirmed by the pilot on 2026-12-22 |
| OPEN-209-6 | `precheck` and `lock` sources in PR 1 | Define and test the type, the eight-source enum and the two conversions (RG-209-17) in PR 1; wire them into code submit in PR 2 with RA-G4. Amended after DA: the conversions have no caller in PR 1 (`dead_code`), so they and their tests move to PR 2 with the wiring; for sealed-test violations (no file in `Violation`) the file is then the test's source file from codegraph |
| OPEN-209-7 | `law.check` on a **new** domain (no law file yet) | Refused `domain_unknown`, as RA-G11 says; C.4's "new law" flow, if wanted, is a later add-only `law.check` option |
| OPEN-209-8 | Cost of `anvil law verify` for `agents`: `laws/agents.spec` lists tests in crates `anvil-agents` and `anvil` (the whole CLI test binary) | Accept for PR 1; measure in the PR body; if too slow, plan moves the `anvil` checks into a smaller test target (a spec edit, not an engine change) |
| OPEN-209-9 | Review ceiling: a test can forge distinct keys (E-1 D-4) | Accepted, `ponytail:` comment; the reviewer checks each `case` is the input given to production and each guard the rule's own; S1's second run (RG-209-32) catches unstable keys only |

| OPEN-209-10 | **Pilot decision.** Definition of `dirty` (DA 6): strict RG-209-10 makes any untracked file `dirty`, so this repository's checkout (`?? brand-inbox/ target-a/ ...`) is stale from birth | Options: **A** strict (as specified, default if unanswered: honest, but a permanent "stale" gets ignored); **B** tracked files only (`git status --porcelain --untracked-files=no`; simple, but a new untracked test file changes a verdict without staling it); **C** tracked changes plus untracked files under `laws/` and the verified packages' manifest directories. **Recommendation: C** (B if the pilot wants the minimum); whichever is chosen, a test with an untracked file outside the tested crates |

## Hand-off to PR 2 (not specified here)

PR 2 plans `law.save`, locks, `law_saved`, gates, test lock. PR 1 shapes it relies on (and PR 2 inherits: the `precheck`/`lock` conversions and the `\rigor`-drift follow-up, DA 15: a `\rigor` change in the `.law` is not drift today and sits outside PR 1's scope): `law_hash` = file hash (the save's `base`), verdict record per worktree root (a saved copy reads its own records, stale by `head`/`law`), `Diagnostic` and `law.check` reused by C.4 before saving. The carried test (resume of two saves made in copies at different bases; an older copy never loses a submitted change; the later save refused or merged by the recovery rule, never overwriting) belongs to PR 2's plan and is not asserted here.

## Traceability

| Rule | Requirement | Invariant | AC | Scenario step |
|---|---|---|---|---|
| RG-209-1 | RA-G1 | INV-209-4, -7 | 1 | — |
| RG-209-2 | RA-G1 | INV-209-4 | 1, 15 | — |
| RG-209-3 | RA-G1, RA-G7 | INV-209-5 | 1 | — |
| RG-209-4, -35 | RA-G1, RA-G9 | INV-209-3, -4 | 1, 4, 14 | S1-V6 |
| RG-209-5 | RA-G1 | INV-209-3 | 2 | — |
| RG-209-6 | RA-G9 | — | 3 | — |
| RG-209-7 | RA-G9, RA-G8 | INV-209-3 | 3, 4 | S1-V6, step 2 |
| RG-209-8 | RA-G3 | INV-A10, INV-209-1 | 5, 13 | step 2 |
| RG-209-9 | RA-G3 | INV-209-2 | 5 | S1-V8 (head part) |
| RG-209-10 | RA-G3 | INV-A10, INV-209-2 | 5, 6, 14 | step 7 ("stale"), S1-V8 |
| RG-209-11 | RA-G3 | INV-A10, INV-209-1 | 6 | step 2 |
| RG-209-12 | RA-G3 | — | 5 | — |
| RG-209-13 | RA-G9 | — | 3, 4, 13 | step 2 |
| RG-209-14 | RA-G7 | INV-209-5 | 7 | step 3 |
| RG-209-15, -16 | RA-G7 | — | 7 | step 3 |
| RG-209-17 | RA-G7 | INV-209-5 | 7, 14 | — |
| RG-209-18 | RA-G7 | INV-209-5 | 7 | — |
| RG-209-19 | RA-G7, RA-G11 | — | 11 | step 3, S1-V1 |
| RG-209-20 | RA-G8 | — | 8 | — |
| RG-209-21, -22, -23 | RA-G10 | INV-209-1, -6 | 9 | step 2; step 4 (`generated` rows) is proved on a synthetic law only: Atlas's `sharing.spec` has no `\example` (F-7), a fixture for C.4 closes it |
| RG-209-24, -25, -26, -27 | RA-G11 | INV-209-6 | 10 | step 3 |
| RG-209-28 | RA-G11 | INV-209-6 | 10 | S1-V1 |
| RG-209-29 | RA-G11, RA-G7 | — | 11 | step 3, S1-V1 |
| RG-209-30 | RA-G11 | — | 10, 16 | S1-V9 |
| RG-209-31 | RA-G1, RA-G3 | INV-209-3, -7 | 12 | step 2, S1-V6 |
| RG-209-32 | RA-G3 | INV-A10, INV-209-7 | 13 | step 2 |
| RG-209-33 | RA-G1 | INV-209-3 | 14 | — (05 exit) |
| RG-209-34 | RA-G1 | — | 15, 16 | — |

AC coverage: 1-16 each appear at least once; AC15 (reuse of #482) is carried by RG-209-2, -3, -4 (E-1's `BTreeSet` count and hit-line format kept; free-string signature dropped; both branches untouched), and the PR body states kept / changed / dropped.
