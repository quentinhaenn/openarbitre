# Implementation Plan — ST-05: The planning extension of the item

## Traceability
- Inputs: `01_story.md`, `01b_ux.md`, `02_specs.md`, `03_archi.md` (this story); cadre `04_plan.md` v4.1 § ST-05, § Collisions, § "Protocole d'intégration".
- Date: 2026-12-05 · Status: v2 (folds DA F-1 to F-9, `05_da_review.md`; v1 in `history/04_plan_v1.md`).
- Cadre budget: size M, arbitration medium, duration 296 min.

## Technical context
- **Codebase**: `arbitre-core` (frozen contract; item API arrives with ST-A1 PR 1), `arbitre` (CLI derived from the catalogue, `modules.rs` registry, generic conformance test), `arbitre-sqlite`. `arbitre-plan` does not exist; CI already expects it (wasm32 check, crate graph, `#![no_std]`).
- **Stack**: Rust 2024, no_std + alloc for `arbitre-plan`; `jiff` (workspace dependency, already declared) for "today".
- **Patterns**: catalogue as single source of the surfaces; `ModuleStore` namespace view; ready futures in `LocalBoxFuture`; canonical-JSON scalar field values; `ActionError` with snake_case ids; `ARBITRE_TEST_NOW` + `TZ` for pinned time in CLI tests.

## Decisions taken by this plan (within the specs' latitude)
- **P-1**: no `crates/cli/src/wiring/plan.rs`; `Plan` implements `Module<S: Store>` in `arbitre-plan`, registered by one line in `modules.rs` (archi). `CONTRIBUTING.md` "Adding a module" gains one sentence.
- **P-2**: two source files, `lib.rs` (descriptors, dispatch, revalidate, ~10-line store-error map, descriptor helpers) and `item.rs` (all pure rules). No trait, no builder.
- **P-3**: list order = ST-A1's creation order if it exposes one, else by id with a `ponytail:` comment (ST-06 replaces both by rank).
- **P-4**: `plan.reopen` is implemented only if Q1 is answered (b) or (c); otherwise its rows are dropped from the skeleton. No code is written "in case".

## Decisions folding the DA review (v2)
- **P-5 (F-2)**: the first write of an extension record always writes all four fields (defaults for those not given), so a record is never partial. Test row: `--priority high` on an agent gesture without record, then `show` returns default duration `proposed` and `urgent` false; `revalidate` finds no problem.
- **P-6 (F-3)**: the checks "who may" and "finished" are decided by the foundation at apply time (`Update` and `SetStatus` re-validate creator and status against the stored item). Added to A1-R1: `Update` refused on a done or deleted item with a mappable id. The module's own pre-check only produces the messages.
- **P-7 (F-4)**: `delete` on a done item is allowed (creator rule only); `done` on a deleted item is `not_found`; second `delete` is `not_found`. Added to A1-R5: `done → deleted` allowed. Matrix rows added in T-1.
- **P-8 (F-5)**: T-1 red tests include one asserting the `plan.delete` descriptor's `logged_as: delete` and one that no descriptor declares a network destination.
- **P-9 (F-6)**: T-0 decides the order branch; T-1 writes only that one.
- **P-10 (F-7)**: titles longer than 200 characters are refused by the schema (`max_length`), control characters are stripped by none (output escaping belongs to the surfaces, noted in the PR). Reversible default.
- **P-11 (F-8)**: T-1 re-runs `modules.rs`, `codes.rs`, `signals.rs` and the generic conformance with `plan` registered and lists any assertion it had to update in the PR.
- **P-12 (F-9)**: T-0 checks the real id shape; if time-ordered, the prefix minimum becomes the shortest unique suffix-safe length decided with lane F (stop and re-plan).

## Pre-plan analysis

### Over-engineering detected
- **`wiring/plan.rs`** named by the cadre plan: an empty indirection once the module is generic over `Store`. Skipped (P-1).
- **Short-id index**: prefix resolution is a linear scan of `items()`; an index would be premature for a few hundred items.
- **Duration parser (`1h30`)**: skipped (UX § 3); `--minutes` only.

### Under-engineering detected
- **No item update operation in the cadre's `ItemOp` list** (CONFLIT-ST05-1): `plan edit` of title/type/due is impossible without it. Must be in ST-A1 PR 1.
- **Generic conformance test vs items** (archi § Interfaces): check 3/4 would flag `arbitre/item` writes as "outside the namespace"; check 5 (and check 7 later) would see two different random ids for the same call on two store copies. Both files are frozen and owned by lane F: fixed in ST-A1, not here.
- **Minimal-input calls of the conformance test** accept exit 0 or 1 only: `plan.edit` with only `--id` must be a refusal, not a usage error (specs RG-ST05-4.1, already adjusted), and `type` lists `gesture` first.

### Identified risks
| # | Risk | Probability | Impact | Mitigation |
|---|---|---|---|---|
| R-1 | ST-A1 PR 1 ships without an update op | Medium | edit of title/type/due blocked | Request sent at story gate (§ Requests to lane F); fallback in specs CONFLIT-ST05-1 (edit extension fields only, re-plan) |
| R-2 | ST-A1 does not amend conformance checks 3/4 and 5 | Medium | `plan` cannot pass the generic conformance test: completion criterion unreachable | Same request; ST-33 hits the same wall, so lane F has two consumers asking |
| R-3 | ST-A1's simulated store lacks item support | Low | crate tests need SQLite | ST-A1 completion criteria already require simulators "sous `sim`"; else crate tests move to `cli/tests` |
| R-4 | Q1 answered after ST-A1 PR 1 froze transitions | Medium | `reopen` needs a foundation amendment | P-4: skeleton without it; Q1 goes to Quentin now, with the note that lane F needs the answer before PR 1 freezes (DA F-1) |
| R-5 | `jiff` date conversion under no_std | Low | overdue | `signal::line` already converts a timestamp in a zone under no_std |
| R-6 | Rebase collisions on `modules.rs` / `crates/cli/Cargo.toml` with ST-33, ST-22 | High, cheap | merge conflict | one line each, appended (cadre § Collisions); second merged rebases |

## Requests to lane F (ST-A1 PR 1), sent before the skeleton

| # | Request | Why |
|---|---|---|
| A1-R1 | `ItemOp` to change title, type, due date (set or clear) of an existing item, validated by core against RG-6.1, allowed under the same rule as the closure rule (creator module, or any module for `user` items) | RG-ST05-4.2, 4.4 |
| A1-R2 | Conformance check 3/4: writes to `arbitre/item` and `arbitre/edge` made through `ItemOp` by a module count as that module's own | RG-ST05-G.1 (also ST-33) |
| A1-R3 | Item id stable across store copies for the same call: recommended `H(device, hlc of the creating write)`; or checks 5/7 compare modulo item ids | RG-ST05-G.1 |
| A1-R4 | Expose creation order of items (stamp on `Item`, or `items()` in creation order) | AC-7.6; optional (P-3) |
| A1-R5 | Closure rule refusal distinguishable from other rejections (an id `ModuleStore::apply` callers can match) | RG-ST05-5.2 message |
| A1-R6 | If Q1 = (b)/(c): `done → active` (and `deleted → active` for (c)) allowed under the closure rule | RG-ST05-5.4 |

## Tasks

**Convention.** T-1 (phase 6, skeleton) lays down every type, signature and **all red tests**; later tasks make their tests green in their own files. "Green" also means `scripts/ci.sh` (tests, wasm32 check, crate graph, lint, mutation on the diff).

### T-0: Gate — ST-A1 PR 1 merged
- **DDD zone**: —
- **Dependencies**: human approval of this plan; ST-A1 PR 1 merged on `main` with A1-R1, A1-R2, A1-R3, A1-R5 (and A1-R6 per Q1).
- **Description**: rebase `st-05/story` on `main`; check each request against the merged code (names may differ from the cadre); adjust `03_archi.md` § "Consumed from ST-A1" to the real names (no new decision). If A1-R1/R2/R3 are missing: stop and re-plan with the human (R-1, R-2).
- **Deliverable**: rebased branch; archi note updated.
- **Completion criterion**: `cargo check --workspace` green on the rebased branch; each request ticked or escalated.
- **Effort**: S (agent 10 min)

### T-1: Skeleton — crate, signatures, red tests, zones
- **DDD zone**: Core (Full)
- **Spec refs**: all RG-ST05; archi target tree
- **Dependencies**: T-0
- **Description**:
  - `crates/plan/Cargo.toml` (`arbitre-core`; `jiff = { workspace = true }`; dev: `arbitre-core` with `sim`), `src/lib.rs` (`#![no_std]`, `pub struct Plan`, `impl<S: Store> Module<S>`: `id() = "plan"`, full `actions()` per UX § 3, `execute` / `revalidate` `todo!()`), `src/item.rs` (types `Priority`, `Origin`, `Extension`, functions `default_duration`, `Extension::of`, `decode`/`encode` fields, `check_edit`, `may_change_item`, `overdue`, `resolve`, `to_value`; bodies `todo!()`).
  - `crates/cli/src/modules.rs`: `all.push(Box::new(arbitre_plan::Plan))`; `crates/cli/Cargo.toml`: one line.
  - Red tests: `crates/plan/tests/plan.rs` (every case-matrix row of US-1 to US-7 on the simulated store and `SimClock`, transaction failure injection, revalidate problems); `crates/cli/tests/plan.rs` (`required-features = ["test-actions"]`: UX-1 to UX-7 through the binary, overdue with `ARBITRE_TEST_NOW` and `TZ`, `--json` shapes, exit codes).
  - `.ctdd/stories/ST-05/zones.toml`: `Full = ["crates/plan/src/**"]` (explicit; it is also the default).
- **Deliverable**: files above compiling; new tests red; existing tests green **except** the conformance test, which now runs on `plan` (red until T-3).
- **Completion criterion**: `cargo check --workspace --all-features --locked` green; `20-st01-browser.sh` and `30-st01-graph.sh` green (`arbitre-plan` on wasm32, depends on core only, `#![no_std]`).
- **Effort**: M (agent 40 min)

### T-2: Pure rules (`item.rs`)
- **DDD zone**: Core (Full, mutation ≥ 85 %)
- **Spec refs**: RG-ST05-1.1 (title trim, type mapping), 2.1–2.4, 3.1, 3.2, 4.1–4.5, 7.2, 7.4, 7.5, G.2 (decoding); INV-ST05-1, 3–7, 9–11; D-1 to D-6
- **Dependencies**: T-1
- **Description**: decode/encode the four extension fields (canonical JSON scalars); defaults 30/15/60; priority words ↔ 0/1/2; `Extension::of(item, record?)` with defaults when no record; `check_edit(item, ext, Δ)` → new values or refusal id (`nothing_to_change`, `conflicting_options`, `due_required`, `empty_title`, `finished`, `not_creator`), proposed duration following a type change; `overdue(due, status, today)`; `resolve(prefix, items)` → one / `not_found` / `ambiguous_id` with sorted candidates; `to_value(item, ext, with_status)` omitting absent/false keys.
- **Deliverable**: `crates/plan/src/item.rs`.
- **Completion criterion**: pure-rule rows of `crates/plan/tests/plan.rs` green: boundaries `due = today` / `today − 1`, durations 1 / 2400 / 2401 handled by schema, type change with proposed vs fixed duration, mixed Δ on an agent gesture, prefix ambiguity listing both ids; a wrong case tried for each (stated in the PR).
- **Effort**: M (agent 45 min)

### T-3: Actions, transaction, revalidation (`lib.rs`)
- **DDD zone**: Core (Full)
- **Spec refs**: RG-ST05-1.2, 1.3, 1.4, 5.1–5.4, 6.1, 7.1, 7.3, G.1–G.3; INV-ST05-2, 8
- **Dependencies**: T-2
- **Description**: `add` (one `ModuleStore::apply` with `ItemOp::Create` + extension changes), `edit` (update op and/or extension changes in one apply), `done`, `delete` (status op; idempotent done; closure refusal → `not_creator` with the creator in the message), `list` (filter work ∧ pilot ∧ status, order P-3, `note` when empty), `show`, `reopen` per P-4; store errors mapped like `cli/src/store.rs`; `revalidate` problems `bad_priority`, `bad_duration`, `bad_origin`, `bad_urgent`, orphan extension ignored.
- **Deliverable**: `crates/plan/src/lib.rs`.
- **Completion criterion**: all of `crates/plan/tests/plan.rs` green, including the injected store failure leaving neither item nor extension; `crates/cli/tests/conformance.rs` green with `plan` registered (needs A1-R2, A1-R3).
- **Effort**: M (agent 50 min)

### T-4: CLI acceptance, docs, PR
- **DDD zone**: Generic (tests, docs)
- **Spec refs**: UX-1 to UX-7; RG-ST05-G.1; story US-1 to US-7
- **Dependencies**: T-3
- **Description**: make `crates/cli/tests/plan.rs` green; `CONTRIBUTING.md` "Adding a module" one sentence (P-1); README command list gains `arbitre plan` if it lists commands; `scripts/ci.sh` green locally (mutation on the diff ≥ 85 % for `crates/plan/src/**`, survivors killed or listed in `mutants_equivalents.toml` with a reason); PR draft with trade-offs (P-1 to P-4, D-1 to D-6) and the "wrong case tried" list.
- **Deliverable**: green branch, PR body (`.ctdd/stories/ST-05/pr_body.md`).
- **Completion criterion**: `scripts/ci.sh` green; judge green; push from the main session on the human's go (`AGENTS.md`).
- **Effort**: S (agent 30 min)

## Execution order

```
[human go on this plan] ─┐
[ST-A1 PR 1 merged] ─────┴→ T-0 → T-1 (skeleton) → T-2 → T-3 → T-4
```
Phases 1–5 (this document) run now, in parallel with ST-A1. Nothing from T-1 on starts before both gates.

### Estimate
Agent ≈ 175 min (T-0 10, T-1 40, T-2 45, T-3 50, T-4 30), inside the cadre's 296 min (which includes arbitration and review). Arbitration left for the human: Q1 now; at T-0 only if a request to lane F was refused.

## C-TDD invariants to check after implementation

| Invariant | Task(s) | Check |
|---|---|---|
| INV-ST05-1 valid creation/change | T-2, T-3 | matrix US-1 rows 1–5, US-4 rows 2–4 |
| INV-ST05-2 one transaction | T-3 | simulated store failure: neither record exists |
| INV-ST05-3 duration bounds | T-1 (schema), T-2 | 0, −30, 1, 2400, 2401 |
| INV-ST05-4 proposed default, no AI | T-2 | three types; network cut in CLI test |
| INV-ST05-5 fixed survives type change | T-2 | US-4 rows 4–5 |
| INV-ST05-6 priority/urgent mapping | T-2 | words ↔ numbers, defaults |
| INV-ST05-7 who may change | T-2, T-3 | agent-gesture rows (US-4 6–8, US-5 2, 5) |
| INV-ST05-8 done/deleted visibility | T-3 | US-5 rows 1, 4 |
| INV-ST05-9 overdue | T-2, T-4 | due today/yesterday, `TZ` across midnight |
| INV-ST05-10 id resolution | T-2 | rows 7–10 |
| INV-ST05-11 read never writes | T-3 | journal position unchanged after `list`, `show` |
| RG-ST05-G.1 same result everywhere | T-3 | generic conformance test |

## Traceability (AC → rule → task)

| AC | Rule | Task |
|---|---|---|
| US-1 AC-1.1–1.6 | RG-ST05-1.1–1.4 | T-2, T-3 |
| US-2 AC-2.1–2.6 | RG-ST05-2.1–2.4 | T-1, T-2 |
| US-3 AC-3.1–3.3 | RG-ST05-3.1, 3.2 | T-2 |
| US-4 AC-4.1–4.5 | RG-ST05-4.1–4.5, 7.4 | T-2, T-3 |
| US-5 AC-5.1–5.4 | RG-ST05-5.1–5.4 | T-3 |
| US-6 AC-6.1–6.4 | RG-ST05-6.1 | T-3 |
| US-7 AC-7.1–7.6 | RG-ST05-7.1–7.5 | T-2, T-3, T-4 |

## Plan questions
None beyond Q1 of `02_specs.md`.

## Arbitration (Quentin, 2026-12-05)

- **Q1: (b).** A done item can be reopened (`plan reopen`); delete stays final. Passed to lane F for ST-A1 PR 1.
