# Implementation plan: ST-61, Execution outcome in the request

Version 2 (DA findings F-1 to F-5 folded). One PR.

## Technical context
- Codebase: `arbitre-agents` (`pilot.rs`), `agents_reply.rs` (`show`), React page (`card.ts`, `store.tsx`, `Panel.tsx`, `Needs.tsx`, `greyed.ts`).
- Patterns: pure rule in the crate, read-only wiring, additive optional keys, page derives its words from the document.
- Tests: cli integration tests use `crates/cli/tests/support/mod.rs` `write_exec` for fake executables; page tests are `node --test` (`npm test`).

## Pre-plan analysis

### Over-engineering avoided
- No new action for "Check live state": `agents.exec.recover` + `arbitre.source.refresh` exist (A-1).
- No new `State` word in the server: the closed set (INV-ST44-4) stays; the page derives the run state.
- `agents.reply` descriptor left alone.

### Under-engineering flagged
- The server still lets a session re-run after an unknown outcome (A-3). Not fixed here; said in the UI text ("withdraw the go").

### Risks
| # | Risk | Prob. | Impact | Mitigation |
|---|---|---|---|---|
| R-1 | Epic 2 edits `pilot.rs` at the same time | Low | Rebase conflict | Only `Outcome` touched, a few lines |
| R-2 | `is_lost` reads the store path from process args: wrong in `serve` | Low | `run_lost` never true | Already used by `show`; T-2 test through the real binary |
| R-3 | A clock skew makes `outcome.at < authorized_at` for a real new run | Low | Outcome hidden | Both from the same store clock; row 5 boundary test (`==` shows) |

## Tasks

### T-1: `Outcome` reads `cause` and `code`
- Zone: Std. Refs: RG-1.1. Depends: none.
- Do: add `cause: Option<String>`, `code: Option<i64>` to `Outcome` in `crates/agents/src/pilot.rs`; decode leniently (absent or wrong type gives `None`); fix struct literals.
- Done when: unit tests decode a five-key record, a three-key record and a wrong-typed `code`; the frozen-contract list in CONTRIBUTING is checked and amended only if `show` is listed. Size S.

### T-2: `show` emits `outcome` and `run_lost`
- Zone: Std. Refs: RG-1.1, PROP-1, PROP-2. Depends: T-1.
- Do: `crates/cli/src/wiring/agents_reply.rs`: descriptor entries; keep the `is_lost` boolean; push `outcome` (nested) and `run_lost` only when set (`run_lost` only in state executing).
- Done when: integration tests in `crates/cli/tests/agents_reply.rs` (or `agents_exec.rs`) through the real binary: run via fake executable exiting 0, 3, killed by signal; never-run request; process-gone fixture; `show` leaves the store generation unchanged. Size M.

### T-3: run state, words and actions in `card.ts`
- Zone: Gen. Refs: RG-1.2, RG-1.3, RG-2.1, RG-2.2, INV-1 to INV-3. Depends: T-2 (shape).
- Do: `RunState`, `runOf`, `causeWords`; `Card.run`, `Card.outcome`; `status` from the run state; `go` and `done` removed under `unknown`; `rowVerb` gives "Check live state" under `unknown`; `rowLine` text.
- Done when: `card.test.ts` has the 15 matrix rows with literal expected strings, including the boundary `outcome.at == authorized_at` and the stale row. Size M.

### T-4: panel banner, row line, `checkLive`, greyed button
- Zone: Gen. Refs: RG-2.2, RG-3.1, AC-3.4, frames 02b. Depends: T-3.
- Do: `store.tsx` `checkLive` (recover, then source refresh when offered, then `finish` with the one-line text); `Panel.tsx` unknown banner with "Check live state" primary and the greyed "Ask the session to check" (`askCheck` in `greyed.ts`), failed banner; `Needs.tsx` row line and verb, wider action cell; `greyed.test.ts` updated.
- Done when: `npm test` and `tsc --noEmit` pass; a test of `checkLive`'s call order if the store is testable without DOM, else the order is covered by a pure helper. Size M.

### T-5: build, review gate
- Rebuild `crates/web/dist`; fmt, clippy, tests of `arbitre-agents` and `arbitre-cli`; `07_review.md` (reviewer and ponytail-review). Size S.

## Order
T-1 -> T-2 -> T-3 -> T-4 -> T-5.

## Invariants and properties to tasks

| Id | Task | Check |
|---|---|---|
| INV-1 | T-3 | table test, literal strings |
| INV-2 | T-3 | assertion that `go` is absent under `unknown`, for states waiting and authorized |
| INV-3 | T-3 | each cause, code present and absent |
| PROP-1 | T-2 | real binary, `write_exec` |
| PROP-2 | T-2 | generation unchanged |

## Wrong cases to try in phase 7
Invert `>=` in the go comparison; return `failed` for `unknown`; drop the `go` removal; report `run_lost` in non-executing states; swap the cause words; skip the `source.refresh` call; keep `Authorized` text under `failed`.
