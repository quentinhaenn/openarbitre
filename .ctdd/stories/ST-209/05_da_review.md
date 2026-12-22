# ST-209 PR 1: devil's advocate on the plan

Read: `01_story.md`, `02_specs.md`, `03_archi.md`, `04_plan.md`, `zones.toml`, `state.json`; `cycle/03-requirements.md` §10, `05-breakdown.md` S-A5, `execution.md` §1-2, `contracts.md` rows 47-49, scenario S1; ST-201 on `origin/story/st-201-f-atlas` (sheet, `atlas.rs`, `expected.json`, v2 draft, base tree); code `crates/ctdd/src/{rt,verdict,trace,lex,resolve,canon,ast}.rs`, `crates/cli/src/wiring/law.rs`, `crates/cli/Cargo.toml`, `crates/agents/{Cargo.toml,src/card.rs,tests/}`, `laws/agents.{law,spec}`, `scripts/lib/graph.py`, `scripts/full-paths.toml`, `CONTRIBUTING.md` (zones, judge), `crates/web/ui/src/{laws.ts,screens/Laws.tsx}`; E-1 diff `origin/main...origin/exp/e1-anvil -- crates/ctdd`. Experiments with `target/debug/anvil` on scratch repositories (cited where used).

Pilot-binding decisions checked: S-A5 PR 1 owns the instrumented S1 verdict (T-7) and its provenance (RG-209-32); real `law.check` diagnostic on `link.grace_ends`, line 12, cols 55-69 (T-8; re-derived: the line has 70 characters, `link.grace_ends` starts at 55 and ends at 69); AR-A8 reuse of #482 by hand-merge with both branches untouched (T-1); the PR 2 carried requirement (two saves from copies at different bases) is in `01_story.md` and the specs' hand-off. All honoured, subject to the objections below.

## Blocking

**1. Drift of a new rule passes `law verify` (a weakening of the law).**
Evidence: `trace.rs:128-140` reports `spec_drift` for a rule present in the law and absent from the committed `.spec`; `verdict.rs:88` iterates over `spec.rules` (the committed spec) only; `law.rs:654-664` today refuses `law_drift` before running. Scratch repo: adding `REF-02` to a compiled law gives `spec_drift rule REF-02 differs from the committed .spec` under `anvil law compile --check`. Under RG-209-6, verify goes on, `verdicts(spec, .., drift)` gives no row for `REF-02` (not in the spec), and if every other rule passes, nothing is blocking: `law verify` exits 0 with a rule that has never been compiled or verified. Today that run is refused. The pilot said never reduce the law's rigour.
Fix: every drifted id with no row in the committed spec gets a blocking `Drift` row (detail "rule not in the .spec; compile again"); a removed rule (in the spec, not in the law) keeps its `Drift` row. Add the red test `new_rule_absent_from_spec_is_a_blocking_drift_row` (wrong case: build rows from `spec.rules` only, as today). With that fix, emitting `Drift` after running is no weaker than refusing before: the action still refuses (`law_verify_failed`) and every row is blocking. I checked that it does not weaken the law in the other cases (changed rule, removed rule, parse, sort or resolve error, no `.spec`).

**2. `scripts/lib/graph.py` cannot be in the same PR as `crates/`.**
Evidence: `CONTRIBUTING.md` (the judge) turns `red` on any PR that touches `scripts/`, and "with the `ci-change` label ... the PR must not touch any path under `crates/`". The label is Quentin's alone, and `execution.md` §2 Merge says "a PR changing CI waits for the pilot's label". T-4 puts the `ALLOWED["anvil-agents"]` line in PR 1, together with the `crates/**` changes.
Fix: move the one-line `ALLOWED` amendment (STOP-1) into its own PR, labelled `ci-change` by the pilot and merged before T-4's `Cargo.toml` change; T-4 then starts after that merge. Ask the pilot for STOP-1 now, with the plan validation, not mid-run.

**3. T-7 and T-8 cannot reach the Atlas generator, and the ST-201 merge dependency is undeclared.**
Evidence: ST-201's sheet (l.118) says "no generator CLI or binary". `generate` lives in `crates/agents/tests/common/atlas.rs`, a test module of `anvil-agents` that `crates/cli` cannot import. T-7's "shell the generator into a temp dir" has nothing to shell. ST-201 is PR #497, still open: `fixtures/mvp/atlas` is not on `origin/main`. Anything in `crates/cli` that includes it does not compile on `main` until #497 merges. `01_story.md` says "Merge after: none".
Fix: name the mechanism in the plan. Example: `#[path = "../../agents/tests/common/atlas.rs"] mod atlas;` in the `crates/cli` test. `atlas.rs` uses std only and its `include_str!` paths are relative to the file itself, so this works with no new dependency. Then add "Merge after: ST-201 (#497)" for PR 1, or split T-7 and T-8 into a follow-up PR under the same id. Report this to the orchestrator as a dependency change (`execution.md` stop 5 if it moves the critical path).

## Major

**4. Every `crates/ctdd` task is a mandatory stop that the plan does not list.**
`execution.md` §2 stop 1 says "A change to a Full zone". The plan (correctly) leaves `crates/ctdd/src/**` and `crates/agents/tests/*.rs` Full by omission: no story's `zones.toml` covers them (checked against every `zones.toml`; ST-130..163 only name `wiring/law*.rs`). Yet T-1, T-2, T-5 and T-6 read "Pilot stop: none".
Fix: declare one batched Full-zone stop (pilot reads the Full diff, the hash-identity result of T-3 and the test list before merge), or have the plan validation acknowledge them explicitly. Also correct `03_archi.md` §4 ("omission = not Full" is wrong: `CONTRIBUTING.md` Zones says "an uncovered file gets `Full`"; `zones.toml` header follows CONTRIBUTING).

**5. The execution revision is read after the tests, and the S1 copy cannot be `clean`.**
(a) The archi §2.1 order (step 1 reads specs, steps 2-3 run cargo, step 4 reads `revision()`) binds results to a revision taken after a test run that may last minutes: an edit or commit during the run produces a record that names a tree the tests did not run on (INV-A10).
Fix: capture `revision()` before step 2 and again after step 3. If they differ, write no record and refuse `revision_moved` (or record with `clean: false`). Red test: change the `.law` from a test (or inject a hook) between the two reads.
(b) The base tree has no `.gitignore` and no `Cargo.lock` (`expected.json` `b0.tree`). With verify's default target `root/target` (`law.rs:703`) and cargo writing `Cargo.lock`, `git status --porcelain` is non-empty after the run, so `clean: false`, `stale: ["dirty"]`, and the `clean: true` assertion of RG-209-31/32 fails.
Fix: the copy commits a `.gitignore` (`target/`) and the lockfile (`cargo generate-lockfile --offline` before the `B0'` commit), or runs with `CARGO_TARGET_DIR` outside the copy. State `--offline` (the copy resolves `sha2` through the `anvil-ctdd` path dependency).

**6. With `clean` defined over untracked files, the pilot's own checkout is stale forever.**
RG-209-10 makes any untracked file `dirty`. This repository's main checkout has `?? brand-inbox/ target-a/ target-b/` (session git status), so every `law verify` record on it reads `stale: dirty` from birth. That is honest but useless as a hallmark, and it invites ignoring "stale".
Fix (pilot choice, small): `clean` = no change to tracked files plus no untracked file under the packages verify ran (`cargo metadata` manifest dirs) and `laws/`. Or keep the strict rule and state the consequence in the PR body. Either way, add a test with an untracked file outside the tested crates.

**7. A rule passes when its listed checks did not run.**
Evidence: `verdict.rs:97-99` looks only for a failed outcome. A `\checks` test that is `#[ignore]`d, renamed or filtered produces no outcome (`law.rs:585-588` skips `ignored`), and the rule still reads `PASS` if hits come from elsewhere. Hits are counted from any test that calls `when` with the id, not only from the rule's checks. The new `tests` field exposes it but blocks nothing. For "honest guarantees" this is the cheapest lie left.
Fix: `tests < rule.checks.len()` gives `Missing` (blocking), detail `check <id> did not run`. Red test `ignored_check_is_missing_not_pass`. Keep the "hits from non-check tests" ceiling in the OPEN-209-9 `ponytail:` comment.

**8. The term span formula is wrong for spaced paths.**
Evidence: `lex.rs:173` (`is_word` excludes `.`), so `link.grace_ends` is three tokens. Scratch repo: `\when request .  at >= 3` compiles, and the canonical form is `request.at`. RG-209-19 and archi §7 compute `end.col = col + chars(t) - 1` ("term length = source length"). That gives 10 characters for an 11-character source span here: the range does not cover the written term.
Fix: `Rule.terms` stores start (first segment token) and end (last segment token's col + its length - 1). Add the red test `spaced_path_range_covers_source_text`. S1's line is unaffected (no spaces).

**9. The 14 cases are authored to match a number: make them honest inputs.**
The count is chosen by the author of the fixture (F-ATLAS has 3 inputs, F-7), so "if the real count differs, correct S1" can never fire: say so plainly. Hits are only written when the guard holds, so all 14 must be on the refusal side.
Required in T-7's brief:
- the guard is the production expression `r.at >= link.ends_at` on the same `Link` and `Request` passed to `open_page`, not the test literal `r.at >= NOON` (RG-209-31);
- each of the 14 asserts the production result `Err(LINK_EXPIRED)`;
- the fixture carries a 14-row table with one reason per row: boundary `NOON`, `NOON+1`, end of day, `opened_at` before, at and after noon, and so on;
- the key on `(at, opened_at)` covers the whole `Request` (two fields), which is fine; say that the `Link` is constant.

Run the wrong cases (duplicate, constant key, four distinct) at the pure level (`records`/`verdicts` over hit text). Keep one end-to-end run plus its re-run: five nested cargo builds in a wiring test are slow and add nothing.

**10. Provenance is not reproducible as planned.**
The `B0'` commit made by the test is not deterministic unless author, committer, dates and hostile-config isolation are pinned (`atlas.rs:140-146` does this for `B0`). Without that, the head in the PR body cannot be re-obtained. The glossary's "stable across toolchains" for case keys overclaims: `Debug` output is not a stable std contract.
Fix: reuse Atlas's `git()` environment for the `B0'` commit and assert its literal sha. Add `rustc -V` and the copy's `Cargo.lock` hash to the PR-body provenance. Drop "toolchains" from the glossary row.

**11. S1 step 2 changes its expected outcome (`B0` becomes `B0'`): that is stop 3, not a wording edit.**
S1 step 2 shows "hallmark `pass 14 of 10 · 3 tests · B0`" and "execution revision `B0`". The verdict is computed at `B0'`, keyed by the copy's repo hash. A Laws screen opened on Atlas `B0` (C.4 demo, rehearsals R0-R6) has no record.
Fix: list it under stop 3 (scenario expected outcome) beside OPEN-209-5. Make the instrumented copy reusable (a helper `instrumented_b0(dest)` next to the test) so C.4 and the rehearsals can produce the same record.

**12. The current Laws screen shows a stale `PASS` as green.**
`laws.ts:39` tones `PASS` `ok`, and `Laws.tsx:27-30` renders `law.status.verdicts` without `stale`. After PR 1, the rows carry `stale` but the UI ignores it until C.4, which breaks INV-A10 ("a different current revision shows it stale") in the interim.
Fix: in PR 1, a one-line change in `verdictBadge` (a stale row reads "PASS · stale", tone `warn`), or a stated, pilot-acknowledged gap until C.4.

**13. T-4 misses a `Cargo.toml` change and points to files that do not exist.**
INV-02 and REF-01..03 list checks in crate `anvil` (`laws/agents.spec:21,39,50-52,63-64`), but `crates/cli/Cargo.toml` has no `anvil-ctdd` with feature `rt` among its dev-dependencies. A second dev-dependency line is needed. It is allowed by `ALLOWED["anvil"]`, but it must be in the brief.
`crates/agents/src/tests/card*.rs` does not exist. The files are `crates/agents/tests/{card.rs,claude_code.rs}`, `crates/cli/tests/{agents_card.rs,agents_session.rs}` and `crates/cli/src/wiring/agents_chantier_tests.rs`. The task brief must point to the real files (AGENTS.md "Task brief").

## Minor

**14.** `Drift` maps to `test_passed: not_run` (RG-209-7), but RG-209-6 now runs the tests. Read `test_passed` from the outcomes and keep `rule_exercised: not_measured`.

**15.** This one predates the story: a `\rigor` change in the `.law` is not drift (scratch repo: `Std` to `Gen` without recompiling gives no `spec_drift`; `trace.rs` compares rule hashes only). It is not in PR 1's scope, but RG-209-6 rests on "drift" being complete. Open a follow-up story, or compare the header rigor in the drift check.

**16.** T-3 (about 11 files: reshape of every `Diagnostic` producer, parser spans, `law_diag.rs`, six test files) is L at best. Split it into T-3a, the mechanical `Diagnostic` reshape (Haiku, closed brief), and T-3b, the term spans (the parser stop). That keeps every task at L or below and isolates the hash risk.

**17.** Task ids collide with PR 2's ids under the same `state.json`: the breakdown uses T-5..T-9 and T-12 for PR 2. Use the breakdown ids for PR 1 (T-1..T-4, T-10, T-11) and new ids for the added tasks, or prefix them.

**18.** `law.check {.., repo?}` adds an input beyond the contract row `{domain, text, worktree?}` (`contracts.md:49`; RA-G11). Drop it, or list it as a contract-row change (stop 3).

**19.** "Callable by an agent session" (RG-209-24) is false: no role card lists `law.check` (`card.rs`), so REF-03 refuses it. Adding it to cards changes card digests, which is an authorization stop and requires re-acceptance. Say "pilot and UI only in PR 1", or plan the card change explicitly.

**20.** The `law_diag.rs` conversions (`precheck`, `lock`) have no caller in PR 1. They are `dead_code` under `clippy -D warnings` unless they are `#[cfg(test)]` or used. Keep the eight-variant enum and the file test (AC7). Make the conversions test-only or move them to PR 2.

**21.** T-6's wrong case (write the draft, then restore it) is not caught by RG-209-28's sha256 snapshot. Add the mtime (or inode) of `laws/*` to the snapshot, as T-6 says, and align RG-209-28.

**22.** `expected.json` has `proposed_law: {line, cols, text}`, not `proposed_law.span` (RG-209-29). Read `cols`.

**23.** T-9 drafts `docs/contract/ST-209.md` last. Write the contract rows first: T-2, T-5 and T-6 build on them, and the ST-199 precedent is contract-first. The signature still comes before merge.

**24.** The `law_hash` in `law.status` (sha256 of the file) and `\law_hash` in the `.spec` (canonical) share a name. RA-G10 requires the name, so state the difference in the contract doc and the glossary, as planned. B and C must not compare the two.

**25.** INV-01 cannot cover "both guard sides": `Mode` has two variants, both allowed (`card.rs:12-17`), and there are 12 cards (`card.rs:264`). For invariants, define the guard as the `\ensure` (always true) and drop "both sides" for INV-01.

**26.** The hash-identity test of T-3 should pin literal hashes: the `\hash` lines of `laws/agents.spec` and Atlas's `sharing.spec` (`8acd23f4...`, which ST-201 risk l.105 says go stale when hashing changes). A before/after comparison computed by the same build can pass even if both sides shift.

**27.** The traceability table claims S1 step 4 (`generated` rows), but Atlas's `sharing.spec` has no `\example` (F-7). PR 1 proves the `examples` rows on a synthetic law only. Say so, and leave step 4 to C.4 with a fixture.

**28.** `leftover_law_verdicts_json_ignored` and `check_has_no_evaluation_field` are weak tests: they assert that something is absent once the code is gone. Keep them cheap. They do not count as the "wrong case tried" evidence for T-2 and T-6.

## Scenario coverage

- S1 step 2: T-7, with objections 5, 9, 10 and 11.
- S1 step 3 and S1-V1: T-8. The span is confirmed, and the formula needs objection 8.
- S1 step 4: synthetic only (objection 27).
- S1-V6: pure tests plus T-7's four-distinct wrong case.
- S1-V9: by absence (objection 28).
- PR 2 carried requirement: recorded, not testable here.

## Verdict

**Go with amendments.**
- Amend the plan for blocking items 1-3 before the pilot validates: they are plan edits, with no re-specification. Item 1 adds one blocking row and one red test. Item 2 moves the graph amendment to a separate `ci-change` PR. Item 3 names the generator mechanism and declares merge-after ST-201.
- Fold majors 4-13 into the task briefs. Items 4, 6, 11 and 12 need a one-line pilot answer each.
- The minors are at the planner's discretion.
- The zone choice (Full by omission for `crates/ctdd`) is right and must stay.
