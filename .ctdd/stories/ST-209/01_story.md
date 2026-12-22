# ST-209 — Honest guarantees (MVP unit S-A5)

Full cycle. Stream A, size L, **two PRs under one id**. Source: `.ctdd/cadre/mvp/cycle/05-breakdown.md` (S-A5), `03-requirements.md` §10, `contracts.md` (Laws rows), scenario S1. This story sheet covers the whole unit; the plan written now covers **PR 1 only**.

## Need

A guarantee the pilot reads in the Laws screen must be true and dated. Today `law verify` counts activations by free strings, verdicts live in `law-verdicts.json` with no revision, a draft law cannot be checked without writing it, and the pilot has no machine-readable place for a diagnostic. PR 1 makes the engine honest (distinct cases, verdicts bound to an execution revision, diagnostics with a range) and exposes it read-only (`law.status` v2, `law.check`). PR 2 (later, same id) adds the writes and the gates.

## Actors

- Pilot: reads rule, hallmark and diagnostic (screens by C.4); never writes in PR 1.
- C (C.4 reader and editor), B (law facts for decisions): consumers of `law.status` v2 and `law.check`.
- Coder agent: runs the instrumented tests (`rt::case`); no new right.

## PR 1 scope (the plan to write now)

Engine, no cycle file, no gates, no write action. Files: `crates/ctdd/src/{rt.rs, verdict.rs, diag.rs, check.rs}`, `crates/cli/src/wiring/law.rs`, `crates/agents/Cargo.toml` (dev-dependency, `make graph`), tests of the card laws, `laws/agents.spec`, `lang.md` §7 and §9. Plan tasks: T-1 case keys and distinct counting (reuse #482's engine diff, re-reviewed, AR-A8; both branches untouched), T-2 verdict records, `stale`, delete `law-verdicts.json`, T-3 diagnostic contract, T-4 exercise the six `agents` rules, T-10 `.spec` facts in `law.status`, T-11 `law.check`. Zones: engine files `Full` (frozen-contract and law semantics), wiring `Std`; the planner confirms in `zones.toml`.

## Acceptance criteria, PR 1

| # | Criterion (testable) | Ids |
|---|---|---|
| 1 | `rt::case(&input)` returns a key hashed from the input's debug form; `when(id, case, guard)` records activations by key. Ten calls with identical inputs read `1 of 10`; a free string is not accepted. | RA-G1 |
| 2 | Every `\example` of a `.spec` must be read by a test; an unread example is reported, not ignored. | RA-G1 |
| 3 | `law verify` emits `Drift` (not a refusal before running) for a drifted law; the four words map one to one to B's `Guarantee` (test passed, rule exercised, model checked, proof: none). | RA-G9 |
| 4 | A rule below its minimum reads "N distinct cases reported by tests, minimum M" and is never shown as success (`vacuous` class). | RA-G1, RA-G9, S1-V6 |
| 5 | Verdicts are store records keyed by execution revision `(repo, head, clean tree, law hash, spec hash)`; `law.status` computes `stale` (amended, confirmed by the pilot 2026-12-22: the `chantier.show` part moves to PR 2 with `gates`, it shows no guarantee today). Wrong cases: law edit, then verify, edit law -> `stale`; merge of main without touching the change -> `stale`. `law-verdicts.json` is gone. | RA-G3, INV-A10 |
| 6 | Every shown guarantee carries its revision; a different current revision shows it `stale` (no guarantee without a revision). | INV-A10 |
| 7 | `Diagnostic {file, range: {start: {line, col}, end: {line, col}}, code, severity, source: parse\|sort\|model\|resolve\|trace\|verdict\|precheck\|lock, message}`; whole-file findings carry no `range` key (the store's values have no null); a pure test proves every kind carries a file (amended, confirmed by the pilot 2026-12-22: the `precheck` and `lock` producers and their test move to PR 2; PR 1 defines the two source words). | RA-G7 |
| 8 | Per domain `explored: {states}` or `not_explored: reason`. | RA-G8 |
| 9 | `law.status` v2 per domain gives `law_hash`, `spec_hash`, source texts, `locked_by`; per rule `{id, hash, range, resolves: [{term, ids, status: exact\|ambiguous\|missing}], checks, examples: [{mark: in\|out\|probe, subject, value}]}`; `range` null when absent. A domain with one example of each mark gives three rows; an unresolved term gives `missing`; a law edit changes `law_hash`. No new engine logic beyond what `spec::build` already computes. | RA-G10, contracts row |
| 10 | `law.check {domain, text, worktree?}` is read-only, neither `pilot_only` nor behind presence; compiles `text` in memory (parse, sort, resolve against the Rust items of `worktree`, default the main checkout); returns RA-G7 diagnostics and the RA-G10 facts of the draft; refuses `domain_unknown`, `worktree_unknown`; a draft with diagnostics is an answer. Files and store byte-identical after the call (test compares). | RA-G11, contracts row |
| 11 | S1-V1 as a wiring test on the F-ATLAS v2 draft: the `resolve` diagnostic covers exactly `link.grace_ends`, line 12, 1-based inclusive columns 55-69 (15 characters). PR 1 confirms the numbers and the column convention; if the scenario text (55-71) differs, the scenario is corrected, not the fixture. | RA-G11, S1 step 3, S1-V1 |
| 12 | Instrumented S1 verdict (decision D-1, pilot): `laws/sharing.law` REF-01 at `B0` reads `pass`, **14 distinct cases**, minimum 10, 3 tests (S1 step 2; ST-202 transferred the 14 cases here). PR 1 may adapt the F-ATLAS tests to call `rt` in its own copy; F-ATLAS ships only law, spec, tests and the v2 draft. | RA-G1, RA-G3, S1 step 2 |
| 13 | Provenance of criterion 12 is recorded in two places: in the `law.status` verdict record (execution revision, `law_hash`, `spec_hash`) and in the PR body (revision, hashes, exact command, its output). A reviewer can re-run the command and get the same count. | INV-A10, D-1 |
| 14 | The six `agents` rules are exercised by their tests and reach their minimum; `anvil law verify` exits 0 on `main` for `agents` (and for `cycle` once S-A1 has merged). Ten identical inputs read `1 of 10`; a law edit shows `stale`; every diagnostic kind has a file. | RA-G1, 05 exit |
| 15 | Reuse of #482's engine diff (AR-A8), re-reviewed in this story; both existing branches untouched; the PR body states what was kept, changed, dropped. | AR-A8 |
| 16 | `anvil-ctdd/rt` dev-dependency in `crates/agents`; `make graph` passes; `lang.md` §7 and §9 updated (case keys, diagnostics); S1-V9 holds (evaluation absent: nothing else blocks, no invented value). | RA-G1, S1-V9 |

Each PR 1 test names its wrong case (AGENTS.md "tests must be able to fail").

## PR 2 (named here, planned later, out of scope now)

`law.save` (RA-G12, RA-G13), lock per copy and per work item, `copy_busy`, `law_saved` entry moving the next base and growing `rev`, create-only intent and recovery (INV-A11); test lock and `no_red_tests` (RA-G4); law hashes at sheet validation and `law_changed_since_plan` (RA-G5); review revision, `gates` (RA-G6); measurement of tests, `verify` and the test lock (RA-G2, AR-A13); exit S1-V2, S1-V3, S1-V11, S1-V13, S1-V14. Starts after PR 1, S-A3, S-A4 PR 2.

**Obligations carried from PR 1 (pilot, 2026-12-22, binding on PR 2):** `agents.chantier.show` says when a verdict is `stale`, with its reasons (AC5); the `precheck` and `lock` diagnostics have their producers, each with a file, and their test (AC7).

**Carried requirement (pilot, binding on PR 2):** resuming two saves made in copies at different bases is tested. An older copy never loses a change already submitted: the later save is refused or merged by the recovery rule, never silently overwriting; the exact assertion is a test in the PR 2 plan.

## Out of scope for PR 1

Any write action, `law.save`, test lock, gates, `law_changed_since_plan`, measurement, UI (C.4), the F-ATLAS generator itself (ST-201), the DA/B decision flow, model-checking changes, rule evaluation (A-C7).

## Dependencies

- Start: none (wave 1, plan validated). Merge after: none.
- Reads F-ATLAS (ST-201, `origin/story/st-201-f-atlas`) for law, spec, tests, v2 draft and `expected.json` span; if it is not on `main` at start, use the branch as a published fixture.
- Feeds C.4 (reader, editor, check), S-A5 PR 2, B (law facts).

## Risks

- #482 diff drifted from `main`: re-review cost; mitigation criterion 15.
- Verdict records move into the store: a store schema change shared with S-A4; coordinate on the store migration (nothing to migrate before users, no compatibility needed).
- Column convention (inclusive vs exclusive, characters vs bytes): fixed by criterion 11, ASCII line.
- 14 cases is a count from the F-ATLAS inputs; if the real count differs, the story reports the real one and corrects S1, never the test.
- `crates/agents` dev-dependency may trip crate rules: `make graph` early.

## Open questions for the pilot

1. Zones of the engine files (`rt.rs`, `verdict.rs`): `Full` proposed; confirm, since they carry law semantics.
2. Should `law.check` also return the evaluated Bench column, or only diagnostics and facts (proposed: only what RA-G11 lists; evaluation is A-C7, out of scope)?
3. Is the 15-character span (cols 55-69) acceptable to correct S1 step 3 from 55-71 in the PR that proves it?
