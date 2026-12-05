# Implementation plan — ST-34: sources and reconciliation (v3)

v2 folds DA iteration 1 (F-1 to F-8, `05_da_review.md`); v1 in `history/04_plan_v1.md`.

Inputs: `02_specs.md`, `03_archi.md` (D-1 to D-8), `CONTRIBUTING.md`, `AGENTS.md`. Mutation suspended this sprint; every test is still written to fail on a wrong case ("wrong case tried" in each PR body).

## Technical context
- **Codebase**: `arbitre-core` (new file `source.rs`), `arbitre-sources` (new `forge.rs`, `refresh.rs`), `arbitre` cli (new `wiring/sources.rs`; edits in `wiring/arbitre.rs`, `serve/refresh.rs`, `serve/routes.rs`). `arbitre-agents` and the frozen core files are untouched.
- **Stack**: Rust 2024, `no_std + alloc` for core, std for adapters, `serde_json` already declared. No new dependency.
- **Patterns**: pure function over data read before; `done()` ready futures; one `apply_items` per operation; disposition `arbitre/source`; settings keys validated by the reader.

## Pre-plan analysis

### Over-engineering
- A resident reconciliation loop or per-source scheduler: rejected (idle guard). Triggers only.
- A `Source` trait with several implementations: rejected (one forge; the `Forge` port exists). `ponytail:` add when a second source lands.
- Scanning command text for citations: rejected (signed, brittle). Parsed `objects` only.

### Under-engineering
- `ports.rs.bak` committed in core (boy-scout, T-1).
- (v1 had a read route spawning a run; removed, F-2.) Reads stay pure; the page calls the action.

### Risks

| # | Risk | Prob. | Impact | Mitigation |
|---|---|---|---|---|
| R-1 | `gh` output shape or auth differ from the fixtures | Medium | forge shows unknown forever | fixtures from a real call in T-3; unparsable → `Failed`, visible age; manual `source refresh` reports the reason |
| R-2 | (closed, F-2) no read starts a run | — | — | test: a read leaves the store byte-identical |
| R-3 | (closed, F-3) no change trigger exists | — | — | page-driven calls only; ST-36 calls when `due`, at most every `A_source / 2` |
| R-4 | Double close races between serve and CLI | Low | duplicate alert | idempotent ops, `SetStatus` same status = no write (RG-STA1-6.1) |
| R-5 | Quota exhaustion | Medium | unknown for old gestures | budget, oldest first, rate-limit aborts the run; reading age shown |
| R-6 | ST-36 expects `arbitre_sources::refresh` as the whole operation | Low | rework | D-1 deviation recorded in the PR and in ST-36's handoff note (`wiring::sources::run`) |
| R-7 | `Actor::Module("agents")` closing hides who closed | Low | traceability | source fact + alert carry "closed by github"; test asserts both |

## Tasks

### T-1: Reconciliation types and `reconcile_source`
- **Zone**: Core (Full). **Refs**: RG-ST34-1.1 to 1.4, 1.6, 2.1, 6.1; INV-ST34-1 to 3; PROP-ST34-1 to 3. **Deps**: none.
- **Do**: `crates/core/src/source.rs`: `Citation`, `Reading`, `Facts`, `Plan`, settings readers with defaults, `reconcile_source`; `mod source` line at the end of `lib.rs`; `crates/core/tests/source.rs` with `SimForge` and `SimClock`. Delete `crates/core/src/ports.rs.bak` after checking nothing references it.
- **Deliverable**: functions above; ops are `ItemOp::SetStatus`, flags and fact changes as data.
- **Done when**: matrix rows 1, 2, 3, 4, 7, 8, 9, 10, 11, 14, 22 pass; `reconcile_source` never emits a pilot-authored close (F-1); wrong cases tried: close on `Open`, close a pilot-addressed gesture from an agent-written source, flag the main object. **Effort**: L.

### T-2: Unknown, flags, candidates, question, due
- **Zone**: Core (Full). **Refs**: RG-ST34-2.2, 3.1, 4.1, 4.2, 5.1 (`due`); INV-ST34-4 to 7. **Deps**: T-1.
- **Do**: `gesture_status`, `flagged`, `candidates` (age threshold), `question_ops` (one deterministic item, options), `answer_ops(option, facts)` (pure: ops for the pilot's answer), reading age, `due`; candidates are `by_hand` only.
- **Done when**: matrix rows 5, 6, 16, 17, 19, 21, 23, 24; one question for 8 candidates; second call yields no op; unknown keeps blocking (via `graph` test on stored status). Wrong cases tried: one question per gesture; unknown stored. **Effort**: M.

**PR 1 = T-1 + T-2** (pure core, no I/O; reviewable alone; unblocks nothing else but is the root of the others).

### T-3: `Gh` forge adapter
- **Zone**: Generic (Gen). **Refs**: RG-ST34-5.4, D-8; PROP-ST34-7. **Deps**: none (parallel to T-1).
- **Do**: `crates/sources/src/forge.rs`: argv builders from validated locators, response parsing (pulls, runs) into `ForgeObject`, error mapping (spawn → `Unreachable`, 404 → `NotFound`, other → `Failed`), child killed after the timeout by a `try_wait` loop alive only during the call (F-7); fixtures in `crates/sources/tests/`, a hanging fake `gh` for the timeout.
- **Done when**: fixture tests for merged, closed, open, completed run, queued run, 404, 403, garbage; a locator with `..` or a space is refused before any spawn; fake `gh` on `PATH` is the only process started. **Effort**: M.

### T-4: Bounded reads
- **Zone**: Core logic / Full for the pure selection. **Refs**: RG-ST34-5.2, 1.3; PROP-ST34-5. **Deps**: T-1 types.
- **Do**: `crates/sources/src/refresh.rs`: `select(citations, readings, now, settings)` pure (dedupe, skip younger than `A_source`, never-read first then oldest, cap at budget), `refresh(forge, ...)` reads serially, stops at a rate-limit error.
- **Done when**: 50 citations, 8 distinct objects: ≤ 8 calls; budget 20 with 60 distinct: 20 calls, oldest first; second call within `A_source`: 0 calls; rate-limit on the 3rd: stops, remaining unread. **Effort**: M.

**PR 2 = T-3 + T-4** (`arbitre-sources`; can merge before or after PR 1; T-4 imports T-1 types so PR 2 is stacked on PR 1 or lands after it).

### T-5: Glue and action
- **Zone**: Supporting (Std). **Refs**: RG-ST34-1.5, 3.2, 6.1, D-2, D-3, D-6; INV-ST34-1; PROP-ST34-1 to 4. **Deps**: T-1, T-2, T-4.
- **Do**: `wiring/sources.rs`: load items, edges, agents `objects`, facts; call `refresh` then `reconcile_source`; one `apply_items` (author `System`, actor `Module("agents")`); write facts only when they move by more than `A_source / 2` or a flag, failure or closure changes (F-8); foundation actions `source refresh` (mutating), `source answer` (`pilot_only`, `Actor::Pilot`, one atomic apply, F-1) and read `source status` (`due`, ages, unknown count) registered in `wiring/arbitre.rs`; `taken_at` read from the agents record, absent until ST-37 (F-6); fake `gh` helper for tests.
- **Done when**: CLI end to end with fake `gh`: merged main ⇒ gesture done and absent from `item list`, alert and source fact present; forge down ⇒ unknown with last reading time; secondary merged ⇒ flag; CLI `choose` refused (`pilot_only`), UI author applies `all_done`; GUI/CLI/MCP parity and "no `pilot_only` action visible in CLI or MCP" checks stay green with `source answer` listed (F-9); CLI `source answer` refused. **Effort**: L.

### T-6: Serve guard
- **Zone**: Generic (Gen). **Refs**: RG-ST34-5.1, 5.3; PROP-ST34-6. **Deps**: T-5, ST-35 merged.
- **Do**: `serve/refresh.rs`: one in-flight guard (mutex) around `wiring::sources::run`; a second call during a run waits for and returns the first result. No thread, no route edit.
- **Done when**: two `source refresh` calls through the server during a run make one set of forge calls; a read (`item list`, `source status`) leaves the store byte-identical; idle bench green with ST-34 merged. **Effort**: S.

### T-7: Docs and state
- **Zone**: Generic. **Deps**: T-6. README paragraph (trigger rules, defaults, limits: CI outcome, branches), decision record entry for D-3, D-5, D-6 in `docs/decisions/`, `pr_body.md` with the ST-36 handoff (call `source refresh` when `due`, at most every `A_source / 2`; verify "flagged never current" and "within one minute"), `state.json`, `zones.toml`. **Effort**: S.

**PR 3 = T-5 + T-6 + T-7** (could split T-6 into PR 4 if the diff passes the reviewable size; decided at the PR).

## Order

```
T-1 → T-2 ───────────┐
T-3 (parallel)        ├→ T-5 → T-6 → T-7
T-1 → T-4 ───────────┘
```
PRs: 1 (T-1, T-2), 2 (T-3, T-4), 3 (T-5, T-6, T-7). Total effort about 419 min (plan v4.1), 7 points.

## Invariants to verify

| Item | Task | Check |
|---|---|---|
| INV-ST34-1 | T-1, T-5 | pure test + CLI with agent-written source |
| INV-ST34-2, 3 | T-1, T-4 | idempotence property, batch of 10 with 1 bad |
| INV-ST34-4 | T-2 (predicate), ST-36 (ordering) | predicate on data here; ordering verified in ST-36 (F-5) |
| INV-ST34-5 | T-2, T-5 | one question for N, concurrent runs |
| INV-ST34-6, 7 | T-2, T-5 | unknown derivation, empty + stale |
| PROP-ST34-1 to 4 | T-1, T-2, T-5 | `SimForge` |
| PROP-ST34-5 | T-4 | call counter |
| PROP-ST34-6 | T-6 | idle bench + thread test |
| PROP-ST34-7 | T-3 | only `gh` spawned |

## Zones (`zones.toml`)
Full by omission: `crates/core/src/source.rs`, `crates/sources/src/refresh.rs` (pure part). Std: `crates/cli/src/wiring/sources.rs`. Gen: `crates/sources/src/forge.rs`, `crates/cli/src/serve/refresh.rs`, tests and fixtures.

## Ceilings (`ponytail:`)
Serial reads (parallel if the budget ever grows); one source; CI outcome unknown; question effect applied by the next run (immediate when the change trigger fires).

## Arbitrations (Quentin, 2026-12-05)

- **Q1: (b)** a gesture citing a merged review only as a secondary object is never current or first and joins the grouped question.
- **Q2: (b)** only a **passed** CI run counts as done (a finished-but-failed run leaves the gesture open): add a `conclusion` field to the forge port (small foundation amendment, recorded in `CONTRIBUTING.md`).
- **Q3: (c)** only the hand-made gestures the pilot flags go into the grouped "already done?" question; the tool never adds them by itself.

## Plan v3 notes (after the arbitrations)

- **Q2 (b)**: T-0 (new, first commit): `ForgeObject.passed` added to the frozen `Forge` port, `SimForge` unchanged otherwise, amendment recorded in `CONTRIBUTING.md`; `ports.rs.bak` deleted. T-3 maps a completed run to `Closed` with `passed = (conclusion == success)`; T-1 treats a CI run as closed only when passed.
- **Q3 (c)**: no age threshold, no `candidate_after`. T-2: `candidates` = active pilot-addressed gestures whose fact says `suspected`; new `pilot_only` action `source suspect` (T-5) checks the form is `by_hand` and writes the fact and the question in one apply. `source answer` has two options, `all_done` and `none`.
- Facts layout (T-1): `arbitre/source/o:<kind:locator>` one reading per object (`at`, `state`, `passed`, `version`, `error`), `arbitre/source/g:<item id>` per gesture (`flags`, `closed_by`, `noted`, `suspected`). Unknown derives from the reading of the main object (missing, failed or older than `A_source`).
- Alerts are signals (`signals::deposit`); two applies per run (gestures as `Module("agents")`, question retirement as `Foundation`), both idempotent.
- Mutation suspended: files to mutate at catch-up are listed in `pr_body.md`.
