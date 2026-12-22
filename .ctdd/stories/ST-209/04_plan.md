# ST-209 plan, PR 1 (MVP S-A5, engine and `law.check`)

Status: v3 (pilot's wave 1 amendments folded in at the skeleton: T-18, targeted `dirty`, `missing` wording, range end), v2 amended after the devil's advocate (`05_da_review.md`: 28 objections, go with amendments, all accepted). PR 2 (`law.save`, test lock, gates, measurement) is planned later under this id. Branch `story/st-209-honest-guarantees`.
Rule ids RG-209-n are in `02_specs.md`; design in `03_archi.md`. Tests first (the story session writes skeleton and red tests, a fresh coder makes them green, `docs/decisions/tests-first-coder.md`); pure engine before wiring.
Task ids: PR 1 keeps the breakdown ids (T-1..T-4, T-10, T-11); added tasks use new ids (T-3a/T-3b split, T-13..T-17, unit G-1) so nothing collides with PR 2's T-5..T-9 and T-12 in the shared `state.json`.

## Dependencies and start

- **Wave 1 PR 1: starts after the plan validation** (pilot go on this plan and the devil's advocate).
- **Merge after: ST-201 (F-ATLAS, PR #497)**. T-14 and T-15 include ST-201's generator (`crates/agents/tests/common/atlas.rs`) by `#[path]` and its fixture `fixtures/mvp/atlas`, neither on `main` until #497 merges, so the PR does not compile on `main` before. T-13, T-1..T-4, T-10, T-11, T-16 can be built and reviewed before; on the ST-201 branch (`origin/story/st-201-f-atlas`) as a published fixture, never edited. Reported to the orchestrator as a dependency change (`execution.md` §2 stop 5). Alternative if #497 is late: T-14 and T-15 go to a follow-up PR under the same id (pilot's call, recommendation: wait).
- **Unit G-1 (graph amendment) merges before T-4**, as its own PR (below).
- #482 (`origin/exp/e1-anvil`): read-only, hand-merged in T-1; both branches untouched.

## Zones (`zones.toml`)

An uncovered file gets `Full` (`CONTRIBUTING.md`, Zones). `03_archi.md` v1 said the opposite: corrected. No story's `zones.toml` covers `crates/ctdd/src/**`, so it is Full, and so is every file below not listed Std or Gen. No zone is lowered.

| Family | Files | Tasks |
|---|---|---|
| **Z1** engine | `crates/ctdd/src/**`, `crates/ctdd/tests/**` | T-1, T-2, T-3a, T-3b, T-10, T-11 |
| **Z2** agents laws | `crates/agents/tests/*.rs`, `crates/agents/Cargo.toml`, `crates/cli/Cargo.toml` | T-4 |
| **Z3** S1 tests | `crates/cli/tests/*.rs` (new S1 files) | T-14, T-15 |
| **Z4** UI guard (if D-2 chosen) | `crates/web/ui/src/{laws.ts,screens/Laws.tsx}` | T-2 |

Std: `crates/cli/src/wiring/law.rs` (raise from Gen, ST-130..133). Gen: `law_tests.rs` (ST-130..133), docs, fixtures, `laws/agents.spec`. `law_diag.rs` is gone from PR 1 (moved to PR 2).

## Stops: what the pilot must grant at plan validation

**Full-zone stops (`execution.md` §2 stop 1), granted once per family, not per task.** The wave validation grants delegation to run the unit; stop 1 still applies to every Full zone. One answer per family covers every task in it: **Z1** (T-1, T-2, T-3a, T-3b, T-10, T-11), **Z2** (T-4), **Z3** (T-14, T-15), **Z4** (T-2, only with D-2). At that grant the pilot reads nothing more; after the code, the Full diff of each family is in the PR for the review at the merge gate. Task briefs below say "Full, family Zx" and carry no "Pilot stop: none".

**Other mandatory stops, each its own answer:**
1. **G-1** `scripts/lib/graph.py`: foundation amendment (stop 2) and a PR labelled `ci-change` **by the pilot alone**, merged before T-4. MANDATORY STOP: the lead does not start T-4 until it merges. Asked now.
2. **T-3b** parser change: the pilot reads the hash-identity result (literal pins, task brief) before T-10 builds on it.
3. **T-13** `docs/contract/ST-209.md`: signature before merge (stop 1, `docs/contract/`).
4. **T-16** scenario S1: wording `unresolved` to `missing` and, new after the DA, the step 2 expected outcome moves from Atlas `B0` to the instrumented copy `B0'` (stop 3; the helper `instrumented_b0` lets C.4 and rehearsals R0-R6 produce the same record).
5. **Story amendments (stop 3)**: AC5, `chantier.show` stale moves to PR 2; AC7, the `precheck`/`lock` conversions and their file test move to PR 2 (they have no caller in PR 1).
6. **Merge after ST-201** (stop 5, above).

**Open pilot decisions (with a recommendation):**
- **D-1 `dirty`** (OPEN-209-10): **decided by the pilot (wave 1): the third option**, tracked changes plus untracked files under `laws/` and the verified packages' directories; an untracked file elsewhere does not stale a verdict. T-2 builds it; tests `untracked_file_outside_tested_crates_is_not_dirty`, `untracked_file_under_laws_is_dirty`, `untracked_file_in_a_verified_package_is_dirty`.
- **D-2 stale on the Laws screen** (DA 12), **option 1 taken**: `laws.ts:39` tones `PASS` ok and `Laws.tsx:27-30` ignores `stale`, so after PR 1 a stale PASS shows green until C.4, which breaks INV-A10. Option 1: a minimal guard in PR 1 (a stale row reads "PASS · stale", tone `warn`, in `verdictBadge`, ~4 lines, `npm test`), family Z4. Option 2: record the gap in the hand-off to C.4 (`C.4 must render stale`), pilot-acknowledged, no UI change here.

Not stops (report only): the #482 reuse; the store record shape shared with S-A4 (coordination note).

**Pilot's wave 1 amendments, folded in at the skeleton:**
- **T-18 (new): `\rigor` drift in both directions, blocking.** A change of `\rigor` in the `.law` relative to the committed `.spec`, raised or lowered, is drift and blocks like any other drift. This replaces the DA-gap note (DA 15: "the `\rigor`-drift gap is not a stop, follow-up"), which no longer applies.
- Code `missing` stays the engine code; its human wording is "unresolved name" (message and scenario text).
- B0' is the instrumented copy with provenance (T-14, as planned).
- `dirty` is the targeted definition (D-1 third option above).
- The diagnostic `range.end` is inclusive, 1-based, and always served (never absent when `range` is not null; a point finding has `end == start`): RG-209-14, -18, -19 amended; tests `a_point_finding_serves_end_equal_to_start_and_end_is_inclusive` (ctdd) and `status_diagnostic_carries_file_severity_source_and_an_inclusive_end` (wiring).

## Unit G-1 Graph amendment (RG-209-34 dependency), own PR — size S, MANDATORY STOP

Separate unit, not a task of this PR. Files: `scripts/lib/graph.py` only (`ALLOWED["anvil-agents"]` gains `anvil-ctdd`, one line; dev-dependency edges of `anvil-agents` to `anvil-ctdd` are the reason; `make graph` rule (a) walks every dependency kind). PR labelled `ci-change` by the pilot alone, touching nothing under `crates/`; the judge only displays the lists. Merges before T-4 starts (T-4 changes `crates/agents/Cargo.toml`). `state.json`: `G-1` with `pr: 0` (its own PR, number written when opened).

## Tasks

### T-13 Contract rows first (docs for RG-209-34, contract changes) — size S, Gen
- Files: `docs/contract/ST-209.md` (rows of `02_specs.md` "Contract changes"), `docs/glossary.md` terms (case key, distinct case, execution revision, stale, diagnostic range; **`law_hash` (file sha256) is not the `.spec` header `\law_hash` (canonical): say so in both, B and C must not compare them**; case key "stable across processes and binaries", not across toolchains).
- Why first: T-2, T-10 and T-11 build on the rows (the ST-199 precedent is contract-first). The signature still comes before merge.
- Rows exactly as amended: `law.check {domain, text, worktree?}` (no `repo?`; pilot and UI only), `revision_moved`, `verdict_not_recorded`, `Missing` for a check that did not run.
- **Pilot stop: signature before merge.**

### T-1 Case keys and distinct counting (RG-209-1..5) — size M, Full (Z1)
- Files: `crates/ctdd/src/{rt.rs,verdict.rs}`, `crates/ctdd/tests/{rt.rs,rt_off.rs,verdict.rs}`, doctest `compile_fail` (free string refused).
- Reuse: `git diff origin/main...origin/exp/e1-anvil -- crates/ctdd` (kept: `BTreeSet<key>` count and `hit<TAB>id<TAB>key` line; changed: `when` takes `Case`, no `assert!`, malformed `hit` reported; dropped: free-string signature). `Example::get`, `verdict::records`, `sha2` already in the crate.
- Brief: add `Case` (private field), `case<T: Debug + ?Sized>`, `when(id, Case, bool)`; `Record.case`; `Verdict {cases, minimum, tests}`; distinct count per rule across all hit files; unread `\example` reported; below minimum = `Vacuous` "N distinct cases reported by tests, minimum M". Malformed records keep the current `Diagnostic` shape here (reshaped in T-3a).
- Red tests first: `ten_identical_inputs_read_1_of_10`, `distinct_inputs_counted_across_hit_files`, `case_key_is_16_hex_literal` (literals of RG-209-1), `hit_without_key_is_malformed`, `unread_example_is_reported`, `below_minimum_is_vacuous_never_pass`, `rt_off_writes_nothing`.
- Wrong case: count hits instead of distinct keys (ten identical inputs must read 1 of 10); make `case` use a counter or `DefaultHasher`.

### T-2 Verdict records, `stale`, `Drift`, `Missing`, delete `law-verdicts.json` (RG-209-6..13, -35, plus `guarantee()` RG-209-7) — size L, Full (Z1) + Std (law.rs); Z4 with D-2
- Files: new `crates/ctdd/src/revision.rs` (`Revision`, `VerdictRecord`, `Stale`, `stale()`), `crates/ctdd/src/verdict.rs` (`Words`, `guarantee()`, `Missing`, `Drift` rows), `crates/cli/src/wiring/law.rs` (`verify`, `status`, store read/write, `revision()`), tests `crates/ctdd/tests/{revision,verdict}.rs`, `crates/cli/src/wiring/law_tests.rs` (temp repos commit before verify; they also write a `.gitignore` for `target/`); with D-2: `crates/web/ui/src/{laws.ts,screens/Laws.tsx}`.
- Reuse: store handle and clock from `ActionContext` (no new port); `cargo_test` unchanged; trace `Report`s give drifted ids (delete `drifted(&str)`).
- Brief:
  - pure `stale(&record, &current)` with ordered reasons `head, law, spec, dirty`; `dirty` per D-1 (default strict).
  - `revision()` read **before** the cargo run and **again after**; unequal gives refusal `revision_moved` and no record (red test: change the `.law` between the reads).
  - `Drift` is emitted, never refused before running; **every drifted id with no row in the committed spec gets a blocking `Drift` row** ("rule not in the .spec; compile again"), a removed rule keeps its row; `Drift`'s `test_passed` comes from the outcomes, `rule_exercised: not_measured`.
  - `tests < checks.len()` gives `Missing` "check <id> did not run", blocking, precedence `Fail` > `Missing` > `Drift` > counts; ceiling "hits from non-check tests count" stays in the OPEN-209-9 `ponytail:` comment.
  - record `law/verdict/<repo hash>/<domain>` written before the blocking refusal; failing store gives `verdict_not_recorded`; a record lacking a revision field is not shown; remove `verdict_file`, `read_verdicts`, `store_verdicts`; `rows` and `revisions` add-only. `stale` on `chantier.show` is PR 2 (AC5 amendment).
  - D-2 Option 1: a stale row reads "PASS · stale", tone `warn` (and `npm test`).
- Red tests: `new_rule_absent_from_spec_is_a_blocking_drift_row` (wrong case: rows from `spec.rules` only), `ignored_check_is_missing_not_pass`, `drift_row_test_passed_comes_from_outcomes`, `stale_by_head`, `stale_by_law_edit_then_verify_then_edit`, `stale_after_merge_main_without_touching_change`, `dirty_tree_is_stale`, `untracked_file_outside_tested_crates` (reads per D-1), `revision_moved_between_reads_writes_no_record`, `record_missing_revision_field_not_shown`, `verify_writes_record_before_refusal`, `failing_store_gives_verdict_not_recorded`, `drifted_law_emits_drift_verdict`, `guarantee_four_words_one_to_one`; `leftover_law_verdicts_json_ignored` (cheap absence test; not counted as the wrong-case evidence).
- Wrong case: compare only heads (law edit must read `stale`); write the record after the refusal; look only for failed outcomes.

### T-3a Diagnostic reshape (mechanical) (RG-209-14..18) — size M, Full (Z1)
- Mechanical, closed brief, Haiku. Files: `crates/ctdd/src/{diag.rs,lex.rs,parse.rs,resolve.rs,sort.rs,spec.rs,trace.rs,check.rs,verdict.rs}` (every `Diagnostic` producer: lex 2, parse 7, resolve 1, sort 1, spec 1, trace 1, verdict 1), `crates/cli/src/wiring/law.rs` (one producer, legacy `line`/`col`/`kind` kept, `range: null` reads 0/0), tests `crates/ctdd/tests/{lex,spec,sort,trace,diag}.rs`.
- Brief: `Diagnostic {file, range, code, severity, source, message}`, `Range`, `Pos`, eight `Source` values; `range.start` = the former `(line, col)`; no term spans yet; **no `precheck`/`lock` conversions and no `law_diag.rs`** (PR 2).
- Red tests: `every_engine_source_carries_a_file` (six sources through their real producers; the enum has exactly eight variants), `whole_file_finding_has_null_range`, `legacy_kind_values_unchanged`.
- Wrong case: a producer leaving `file` empty; `end` exclusive.

### T-3b Per-term spans (parser) (RG-209-19, -23) — size M, Full (Z1)
- Files: `crates/ctdd/src/{ast.rs,parse.rs,resolve.rs}`, tests `crates/ctdd/tests/{spec,trace,diag}.rs`.
- Brief: `Rule.terms` (first occurrence of each term: start = first segment token, **end = last token's `col + chars(token) - 1`**, never `col + chars(canonical) - 1`, since `lex.rs:173` makes `link.grace_ends` three tokens and `request .  at` is legal), `Rule.end`; `resolve` range covers exactly the term as written; `enum_mismatch`/`sort_mismatch` keep keyword line and no `end`.
- Red tests: `missing_term_range_covers_exactly_the_term`, `spaced_path_range_covers_source_text` (`request .  at`, 11 source characters), `agents_law_rule_hashes_byte_identical_before_after` and `spec_bytes_unchanged` **with literal pinned hashes** (the `\hash` lines of `laws/agents.spec` and of Atlas's `sharing.spec`, `8acd23f4...` per ST-201; a before/after comparison by the same build can pass when both sides shift).
- Wrong case: end column one short or exclusive; `col + chars(canonical) - 1` on the spaced path; `terms` leaking into `canon` (pins fail).
- **Pilot stop (parser): the pilot reads the pinned-hash result before T-10 builds on it.**

### T-18 `\rigor` drift in both directions, blocking (pilot amendment) — size S, Full (Z1) + Std
- Files: `crates/ctdd/src/trace.rs` (the `spec_drift` pass compares `spec.rigor` with the law's `rigor`), `crates/cli/src/wiring/law.rs` (nothing new: `verify` already turns `spec_drift` reports into `Drift` rows), tests `crates/ctdd/tests/trace.rs`, `crates/cli/src/wiring/law_tests.rs`.
- Brief: when `committed.rigor != law.rigor` (either direction) `trace::check` emits one `spec_drift` error per rule of the law (every rule's `min_activations` moves with the rigor), message `rule <ID> differs from the committed .spec: \rigor changed from <old> to <new>; compile again`, so `verify` gives every rule a blocking `Drift` row with no further change. No `\rigor` change must alter a canonical hash (`rule_hash`, `law_hash` untouched).
- Red tests: `lowering_the_rigor_is_drift_on_every_rule`, `raising_the_rigor_is_drift_on_every_rule` (green by design: `an_unchanged_rigor_is_not_drift`); wiring `rigor_lowered_in_the_law_blocks_verify_as_drift`, `rigor_raised_in_the_law_blocks_verify_as_drift`.
- Wrong case: compare only rule hashes (as today): both directions read fresh.

### T-4 Exercise the six `agents` rules (RG-209-33) — size M, Full (Z2); after G-1 merged
- Files: `crates/agents/Cargo.toml` **and `crates/cli/Cargo.toml`** (`anvil-ctdd` with feature `rt` under `[dev-dependencies]` in both; `ALLOWED["anvil"]` already allows it, G-1 covers `anvil-agents`), tests `crates/agents/tests/{card.rs,claude_code.rs}`, `crates/cli/tests/{agents_card.rs,agents_session.rs}`, `crates/cli/src/wiring/agents_chantier_tests.rs` (the files that hold the listed `\checks`: `laws/agents.spec:21,39,50-52,63-64`; the earlier `crates/agents/src/tests/card*.rs` does not exist), `laws/agents.spec` (regenerated by `law.compile` only).
- Reuse: tests already listed as `\checks`; `rt::case` keyed on the production inputs (role card, `CardGate`, card action), guard = the rule's own condition. **INV-01's guard is its `\ensure` (always true)**: the cases are the 12 cards over both `Mode` variants (both allowed), not "both sides".
- Brief: add `rt::when(id, rt::case(&input), guard)` to the listed tests so each of INV-01..03, REF-01..03 reaches 10 distinct cases (guard sides where the rule has them); `law.compile`, then `anvil law verify` exits 0 on `agents`; run `make graph` first thing; `cargo check -p anvil-ctdd --no-default-features`; measure verify duration for the PR body (OPEN-209-8). `ponytail:` comment on forgeable keys (OPEN-209-9). `cycle` joins after S-A1.
- Red tests: the six rules reading `VACUOUS 0 of 10` before the calls exist (run, watch red); `agents_six_rules_pass_with_minimum` (wiring).
- Wrong case: drop one rule's calls (`VACUOUS 0 of 10`, exit non-zero); identical inputs for REF-02 (`1 of 10`).

### T-10 `.spec` facts in `law.status` v2 (RG-209-20..23) — size M, Full (Z1) + Std
- Files: new `crates/ctdd/src/facts.rs` (`explored`, `rule_facts`), `crates/cli/src/wiring/law.rs` (`status`), tests `crates/ctdd/tests/facts.rs`, `law_tests.rs`.
- Reuse: `resolve()`, `examples::of_rule`, `spec::build`, `check::explore`; no new engine logic, from the in-memory build, never the committed `.spec`.
- Brief: per domain `file`, `law_hash` (sha256 of the file bytes; **not** the `.spec` header's `\law_hash`), `spec_hash`, `revision {head, clean}`, `explored {states, bound}` or `not_explored` reason; per rule `{id, hash, range, resolves [{term, ids, status}], checks, examples [{mark, subject, value}]}`.
- Red tests: `one_example_of_each_mark_gives_three_rows`, `unresolved_term_is_missing`, `law_edit_changes_law_hash`, `drifted_committed_spec_does_not_leak`, `explored_or_not_explored_exactly_one`.
- Wrong case: read facts from the committed `.spec`; return `range` of the wrong keyword.

### T-11 `law.check` (RG-209-24..28, -30) — size M, Full (Z1) + Std
- Files: `crates/ctdd/src/facts.rs` (`draft`), `crates/cli/src/wiring/law.rs` (`check` action and descriptor), tests `law_tests.rs`.
- Reuse: `Index::build` as in `front()`; `git worktree list --porcelain`; `facts::draft` runs parse, `domain_mismatch`, sorts, explore, resolve, trace with `spec_drift` suppressed.
- Brief: `law.check {domain, text, worktree?}` (**no `repo?`**: the contract row of `contracts.md:49`), not `pilot_only`, not `mutating`, no presence; **pilot and UI only in PR 1** (no role card lists it; adding it changes card digests, an authorization stop, not planned); refuses `domain_unknown`, `worktree_unknown` (also `""`, `../x`); a draft with diagnostics is an answer; no evaluation field (S1-V9); nothing written.
- Red tests: `check_is_read_only_tree_and_store_byte_identical` (panicking store; **snapshot with sha256 and mtime**), `check_unknown_domain`, `check_unknown_worktree`, `check_domain_mismatch_diagnostic`, `check_uses_worktree_symbols_not_main`; `check_has_no_evaluation_field` (cheap absence test, not wrong-case evidence).
- Wrong case: write the draft to `laws/<domain>.law` and restore it (bytes equal, mtime moves: the snapshot must catch it).

### T-14 Instrumented S1 verdict and provenance (RG-209-31, -32) — size M, Full (Z3), Gen fixture
- Needs ST-201. Files: `crates/cli/tests/s1_verdict.rs` (new; `#[path = "../../agents/tests/common/atlas.rs"] mod atlas;`, std only, `include_str!` paths are relative to that file; checked at skeleton against `origin/story/st-201-f-atlas`), `crates/cli/tests/fixtures/s1/expiry_instrumented.rs` (S-A5's own copy), helper `instrumented_b0(dest)` in the test.
- Brief: `instrumented_b0` generates the Atlas checkout, copies `B0`, replaces `tests/expiry.rs` with the fixture, adds the `anvil-ctdd` path dependency (feature `rt`), writes a `.gitignore` (`target/`) and `Cargo.lock` (`cargo generate-lockfile --offline`), commits `B0'` with Atlas's hermetic `git()` environment (pinned author, committer, dates, config isolation) and **asserts the literal sha**; runs `anvil law verify`; asserts REF-01 `PASS`, `cases: 14`, `minimum: 10`, `tests: 3`, `clean: true`; one re-run, records compared with `at` stripped. The fixture is a **14-row table, one reason per row** (`NOON`, `NOON+1`, end of day, `opened_at` before, at and after noon, ...), each case asserting `Err(LINK_EXPIRED)`; the guard is the production expression `r.at >= link.ends_at` on the same `Link` and `Request` given to `open_page`, key on `(at, opened_at)` (the `Link` is constant). The count 14 is chosen by the author: a literal; no "correct S1" clause. PR body: literal shas of `B0'` and `B0`, `rustc -V`, hash of the copy's `Cargo.lock`, both hashes, exact command and output.
- Red tests: `s1_ref01_passes_with_14_distinct_cases`, `s1_two_runs_identical_records`. **Wrong cases at the pure level** (`records`/`verdicts` over hit text, no cargo): `s1_duplicated_request_gives_13`, `s1_constant_key_is_vacuous_1_of_10`, `s1_four_distinct_reads_4_distinct_cases_minimum_10`.
- Wrong case: a key from a clock or counter (two runs differ).

### T-15 Real `law.check` diagnostic on the v2 draft (RG-209-29, S1-V1) — size S, Full (Z3)
- Needs ST-201, T-3b, T-11. Same test crate as T-14. On the Atlas checkout at `B0` with `proposed/sharing.v2.law`, `domain: "sharing"`: exactly one `resolve` diagnostic, code `missing`, covering exactly `link.grace_ends`, line 12, columns 55-69 (15 characters, 1-based inclusive); `expected.json` `proposed_law` (`line`, `cols`, `text`; the key is `cols`, not `span`) as the cross-check.
- Red test: `s1_v1_check_covers_exactly_link_grace_ends`; wrong case: end at 71 or 54, or a keyword-line range.

### T-16 Docs, lang, scenario wording (RG-209-34 docs) — size S, Gen
- Files: `.ctdd/cadre/ctdd-lang/lang.md` §7.2, §9.2, new §9.4; `.ctdd/cadre/mvp/scenarios/S1-expiry-grace.md` (`unresolved` to `missing`; **step 2 verdict computed at `B0'`**, `B0` its parent; hallmark and "execution revision" lines; note that S1 step 4 (`generated` rows) is proved on a synthetic law only, Atlas's `sharing.spec` has no `\example` (F-7), a fixture for C.4 closes it); `01_story.md` AC5 and AC7 amendments. Contract and glossary are T-13.
- Wrong case: the `lang.md` §7.2 sample is compiled against the new signature.
- **Pilot stops: scenario wording and the step 2 outcome (stops 2-3 above); AC5 and AC7 amendments.**

### T-17 Review and PR (all) — size S
- Phase 8 reviewer plus `ponytail-review`, `07_review.md`, local checks per AGENTS.md (`make graph`, fmt, clippy, nextest for `anvil-ctdd`, `anvil-agents`, `anvil`, `cargo test --doc -p anvil-ctdd`, `npm test` with D-2), `anvil diff summarize` before push, PR body (kept/changed/dropped from #482, pinned hashes, provenance, both `Cargo.toml` changes, verify duration, wrong cases tried, the Laws screen decision). Draft PR, then ready; merge after ST-201.

## Order and stops

G-1 (own PR, parallel, merged before T-4), T-13, T-1, T-2, T-18, T-3a, T-3b (parser stop), T-4 (after G-1), T-10, T-11, T-14, T-15 (ST-201 is on `main`), T-16 (scenario, AC stops), T-17.
13 tasks in this PR (was 10) plus unit G-1.

## Devil's advocate: accepted / rejected

Accepted: all 28, each fact re-checked in the repo while editing. Rejected: none.

| # | Fold-in |
|---|---|
| 1 | blocking `Drift` row for a rule absent from the `.spec`, red test (T-2, RG-209-6) |
| 2 | G-1, own `ci-change` PR, mandatory stop, before T-4 |
| 3 | `#[path]` include of `atlas.rs`; merge after ST-201 (T-14, T-15) |
| 4 | Zones corrected (Full by omission); stops granted per Full-zone family at plan validation |
| 5 | revision read before and after, `revision_moved`; copy has `.gitignore`, lockfile, `--offline` (T-2, T-14) |
| 6 | D-1, open decision with recommendation; untracked-file test |
| 7 | `Missing` when a check did not run (RG-209-35, T-2) |
| 8 | span end from the last token (T-3b) |
| 9 | 14-row table, production guard, `Err(LINK_EXPIRED)`, no "correct S1" clause; pure-level wrong cases (T-14) |
| 10 | deterministic `B0'`, literal sha, `rustc -V` and lockfile hash in the PR body, no toolchain claim |
| 11 | S1 step 2 `B0` to `B0'` is a scenario stop; `instrumented_b0` helper |
| 12 | D-2 (guard in PR 1, or acknowledged gap for C.4) |
| 13 | `crates/cli/Cargo.toml` dev-dependency; real test paths (T-4) |
| 14 | `Drift` `test_passed` from the outcomes (RG-209-7) |
| 15 | `\rigor` drift: first a follow-up, **now T-18** (pilot amendment, wave 1) |
| 16 | T-3 split into T-3a (mechanical) and T-3b (spans) |
| 17 | ids: breakdown ids kept for PR 1, new ids for additions |
| 18 | `law.check` `repo?` dropped |
| 19 | pilot and UI only in PR 1; card change not planned |
| 20 | `law_diag.rs` and the conversions move to PR 2; enum and file test stay |
| 21 | mtime in the read-only snapshot (T-11, RG-209-28) |
| 22 | `cols` key (T-15, RG-209-29) |
| 23 | T-13: contract rows first |
| 24 | `law_hash` vs `\law_hash` stated in contract and glossary (T-13, T-10) |
| 25 | INV-01's guard is its `\ensure` (T-4) |
| 26 | literal hash pins (T-3b) |
| 27 | S1 step 4 synthetic only, noted (T-16, traceability) |
| 28 | absence tests kept cheap, not counted as wrong-case evidence |
