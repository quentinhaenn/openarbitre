# Implementation plan — ST-A1: Foundation amendment (v3)

v3 folds DA iteration 2 (F-9: field `via`; F-10 to F-12: options/chosen in PR 1 types, check 5 compares item and edge records of the writer, error id `actor_forbidden`). v2 folded DA iteration 1 (`05_da_review.md`, `history/04_plan_v1.md`): F-1 (check 4 amended in PR 1, T-5), F-2 (`ItemStatus`, T-1/T-2), F-3 (RG-STA1-6.2, T-2/T-4), F-4 (restore checks loops, T-3/T-4), F-5 (RG-STA1-1.6, T-2/T-4/T-5), F-6 (T-8), F-7 (fake module item actions replace `arbitre.test.item`, T-5), F-8 (T-12).

## Traceability
- Inputs: `01_story.md`, `02_specs.md` (RG-STA1-*, INV-STA1-*, PROP-STA1-*), `03_archi.md`; frame `.ctdd/cadre/04_plan.md` v4.1 § ST-A1 (three PRs, merge order, completion criteria), § Collisions.
- Defaults pending Quentin: **Q1 (a)** (options on the item). **Q2 closed** (human, 2026-12-05): `done → active` allowed, `deleted` final (D-6). Lane P inputs D-1 to D-6 are in `02_specs.md` § Decided inputs. If Q1 is (b), T-9's `item choose` and the `options`/`chosen` fields are dropped; Q2 no longer varies.

## Technical context
- **Codebase**: `arbitre-core` (no_std + alloc; `module.rs`, `catalog.rs`, `error.rs`), `arbitre` CLI (`main.rs` dispatch, `cli/mod.rs` clap derivation, `wiring/{arbitre,arbitre_test,fake}.rs`), shared test tooling `crates/cli/tests/support/`, CI `scripts/`.
- **Stack**: Rust 2024, `proptest` (already shared), `serde_json` (tests), cargo-mutants, `scripts/ci.sh`.
- **Patterns**: namespace view, one `apply_local` per action, ports as dyn traits with `LocalBoxFuture`, simulators under `sim`, pre-parse checks before clap, test actions behind `test-actions`.

## Decisions taken by this plan (within the specs' latitude)
- **P-1** Edge id `encode([name, from, to])`, no hash crate in PR 1 (archi).
- **P-2** `Context.caller: Option<String>`, no newtype (archi).
- **P-3** Settings: free keys `<owner>.<name>`, one record `arbitre/settings/pilot`, reader-side defaults; no registry (AMB-STA1-1). `ponytail:` comment at the reader helper.
- **P-4** `check_pilot` in core, called by the CLI dispatcher now, by MCP (ST-07) and `serve` (ST-35) later: one place.
- **P-5** Conformance learns pilot-only names from test action `arbitre.test.pilot-actions` (feature `test-actions`), not from `module list` (which hides them, RG-STA1-9.2).
- **P-6** `ItemOp::Choose` (Q1 (a)) and `arbitre.item.done` go through the same `plan_ops` with `Actor::Pilot`.
- **P-8** Item types `ItemStatus` (derived) and `StoredStatus`; `merge::Status` untouched (F-2).
- **P-9** `RestoreEdge` goes through the same loop check as `AddEdge` (F-4); `may_edit` for field ops (F-3); `read_items` returns `(items, bad_records)` and never fails on one bad record (F-5); `not_enabled` before `pilot_only` (F-6).
- **P-7** No real adapter for `Repo`/`Forge`; simulators only (ST-33, ST-34 write adapters in `arbitre-sources`).

## Pre-plan analysis

### Over-engineering detected
- Frame pseudo-notation `SessionToken` newtype and a settings registry: skipped (P-2, P-3); trade-off: no type safety on the token, no generic settings screen. Both addable without breaking callers.
- A hash for edge ids (`sha2` arrives only in PR 2): replaced by canonical encoding (P-1).
- A `Store` method with precondition to make read-validate-write one transaction: skipped; concurrent loop becomes a received loop, already specified (archi "Constraints").

### Under-engineering detected
- `ModuleStore::apply` today can only write its own namespace: item writes need a second entry point, `apply_items`, not a widening of `apply` (keeps RG-5.3 visible in the type).
- clap would answer a pilot-only command path with a usage error (exit 2): a pre-parse check is required (T-8).
- Every `ActionDescriptor` literal breaks when `pilot_only` is added: T-8 updates them all in the same commit.

### Risks
| # | Risk | Prob. | Impact | Mitigation |
|---|---|---|---|---|
| R-1 | S6 (5) verdict late | Medium | PR 2 waits (A-7) | T-11 is last in PR 2; T-7 to T-10 can be reviewed as a draft; A-7 alone may follow as a PR 2b if S6 slips past soirée 3 |
| R-2 | Mutation < 85 % on `item`/`graph` | Medium | gate red | matrix cases as literal tests; proptest on graph; boundary tests on `max_age` |
| R-3 | ST-22 touches `scripts/lib/graph.py` | High | rebase on CI-1 | CI-1 adds a function, no edit to existing ones |
| R-4 | Lanes P and A start on PR 1 before it merges | Medium | contract drift | PR 1 is reviewed first; skeleton (phase 6) publishes signatures early |
| R-5 | Q1 answered differently | Low | rework in T-2/T-9 | local to one task each |
| R-6 | `cargo mutants` contention with other lanes | High | slow gate | `--jobs 1` |

## Tasks

### PR 1 — A-3, A-4, `Repo`, shared layouts (unblocks ST-05, ST-33)

### T-1: Skeleton — types, signatures, red tests, zones
- **Zone**: Core (item, graph), Supporting (rest)
- **Refs**: all PR 1 rules
- **Deps**: none (phase 6, after the gate)
- **Description**: new files `core/src/{item,graph,ports,sim_ports}.rs` with types and `todo!()` bodies; `mod` lines; red tests from the matrices (US-1 to 8, 11 `Repo` part); `zones.toml`.
- **Deliverable**: compiling workspace, red tests listed in `06_skeleton.md`.
- **Done when**: `cargo test` compiles; each new test fails for the right reason.
- **Effort**: M (45 min)

### T-2: Item validation, closing rule, derived status
- **Zone**: Core
- **Refs**: RG-STA1-1.1, 1.2, 1.4, 1.6, 4.1, 6.1, 6.2; INV-STA1-1, 2, 4, 12; PROP-STA1-1
- **Deps**: T-1
- **Description**: `item.rs`: record ↔ `Item`/`Edge` decoding (one field per attribute, canonical JSON; undecodable record → `bad_records`, RG-STA1-1.6), `valid`, `is_work`, `status(item, freshness, now) -> ItemStatus` (never `Status`, F-2), `may_set_status` with the transition table (D-6: `done → active` yes, `deleted` final, `status_final`), `Update` op validation (RG-STA1-1.7), stable ids (1.8), `created` stamp (1.9), `may_edit` (RG-STA1-6.2, with `via`: set when the view creates on behalf of the user). `Item.options/chosen` are decoded here (F-10). `via` is valid only with `creator = user`; a `via` outside the build edits nothing (F-13).
- **Deliverable**: `crates/core/src/item.rs`, `crates/core/tests/item.rs`.
- **Done when**: US-1 (incl. rows 10, 11), US-4, US-6 (incl. rows 8 to 11) matrix rows green as literal tests; boundary `now − last_ok = max_age` and `max_age + 1`; wrong case tried (invert one actor rule).
- **Effort**: M (50 min)

### T-3: Graph functions
- **Zone**: Core
- **Refs**: RG-STA1-2.1 to 2.5, 3.1 (no effect), 3.2, 3.3; INV-STA1-5 to 11
- **Deps**: T-2
- **Description**: `graph.rs`: `playable`, `unblocks`, `unblocks_direct`, `cycles` (Tarjan, deterministic order), `would_loop(from, to)` (used for add and restore, F-4), `parents_to_confirm`. Retired edges and dangling ends ignored; knowledge filtered by `is_work`.
- **Deliverable**: `crates/core/src/graph.rs`, `crates/core/tests/graph.rs` (literal cases + proptest: random DAGs and loops, permutation invariance, `unblocks` = BFS count oracle).
- **Done when**: US-2 (incl. row 12), US-3 rows green; proptest 256 cases; mutation ≥ 85 % on `graph.rs`.
- **Effort**: M (45 min)

### T-4: `plan_ops`, `apply_items`, view reads, `Context.caller`
- **Zone**: Core
- **Refs**: RG-STA1-1.2, 1.5, 1.6, 2.3, 2.4, 3.1, 5.2, 6.2, 7.1, 7.2, 8.1; PROP-STA1-2, 3; INV-STA1-13
- **Deps**: T-3
- **Description**: `plan_ops(items, edges, actor, ops, build_modules)` validates ops in order against a working copy (so op 2 sees op 1; `RestoreEdge` runs `would_loop`; field ops run `may_edit`; `Choose` is `Pilot` only) and returns `(RecordId, Change)`; source reassertion of a retired edge yields nothing. `apply_items(store, clock, author, actor, own, ops)` reads `arbitre/item` and `arbitre/edge`, calls `plan_ops`, then **one** `apply_local` with own changes + item changes. `ModuleStore::{item, items, edges, apply_items}` (reads return `bad_records` too) with `Actor::Module(self.module)`; `Context.caller` field; update every `Context` literal.
- **Deliverable**: `item.rs`, `module.rs`; `crates/core/tests/item_apply.rs` with `SimStore` (`crash_next_write`: both or none; refused second op: nothing written).
- **Done when**: US-5, US-7 rows green on `SimStore`; compile-fail doc test still proves the view cannot reach the whole store; wrong case tried (split into two `apply_local` calls → crash test fails).
- **Effort**: L (60 min)

### T-5: Foundation item actions, caller wiring, reserved words
- **Zone**: Supporting
- **Refs**: RG-STA1-1.3, 1.6, 3.3, 5.1, 7.3, 8.1; A-5 words; AC-3.4
- **Deps**: T-4
- **Description**: `wiring/arbitre.rs`: `arbitre.item.list`, `arbitre.item.show`, `arbitre.item.edge.retire`, `arbitre.item.edge.restore` (actor `Foundation` for retire/restore by the user). `main.rs`: `caller` from `ARBITRE_SESSION` (empty or non-UTF-8 → `None`). `arbitre_test.rs`: `arbitre.test.caller` (returns the caller; feature `test-actions`). `fake.rs`: every fake module gains `item-add`, `item-block`, `item-close` (real `apply_items` through its view, creator = that module; replaces a foundation test action, F-7). `catalog.rs`: reserve `memory`, `item`, `serve`, `mcp`. **Conformance (F-1, RG-STA1-7.3)**: check 5 also compares the item and edge records written by the module across subsets, as `(record, change)` pairs without stamps (F-11, F-14); check 4 admits writes to `arbitre/item` and `arbitre/edge` and still fails on any other foreign namespace (wrong case tried: an action writing `arbitre/settings`); `Env` sets `ARBITRE_SESSION`. `item list`/`show` print `bad_records`.
- **Deliverable**: `crates/cli/tests/items.rs`, `crates/cli/tests/conformance.rs` (check 4 only; the rest of the file is edited in PR 2 by T-10) (list shows creator; retire breaks a loop; disabled creator keeps blocking; caller cases 1 to 3; SQLite kill mid-apply leaves both or none; bad stored record skipped and listed). Conformance green with fake modules creating items in ST-A1 itself.
- **Done when**: US-3 #5, US-5, US-8, US-1 row 10 green on the real binary; check 4 green with item writes; module id `item` refused `catalog_invalid`.
- **Effort**: M (50 min)

### T-6: `Repo` port and `SimRepo`; docs; PR 1
- **Zone**: Supporting
- **Refs**: RG-STA1-11.1; PROP-STA1-4 (Repo)
- **Deps**: T-4 (parallel with T-5 in the same worktree is not allowed: sequential)
- **Description**: `ports.rs` (`Repo`, `PortError`), `sim_ports.rs` (`SimRepo`, failure injection). `CONTRIBUTING.md`: glossary rows, frozen contract (new types, layouts `arbitre/item`, `arbitre/edge`, error ids, reserved words, `Context.caller`, `ModuleStore` additions). `ponytail-review`, mutation gate, `scripts/ci.sh` green; PR 1 body lists the amendments and P-1, P-2.
- **Deliverable**: `crates/core/tests/ports.rs`; PR 1 (draft → ready).
- **Done when**: `SimRepo` self-tests (each method, injected failure); mutation ≥ 85 % on `item.rs`, `graph.rs`; CI green.
- **Effort**: M (40 min)

### PR 2 — A-1, A-2, `Forge`, settings, A-7 (unblocks ST-07, ST-34, ST-35, ST-44)

### T-7: `pilot_only` in the catalogue and `check_pilot`
- **Zone**: Supporting (security, Full rigour)
- **Refs**: RG-STA1-9.1, 9.4; INV-STA1-14
- **Deps**: PR 1 merged
- **Description**: field `pilot_only` on `ActionDescriptor`, rule `pilot_only ⇒ mutating` in `Catalog`; `check_pilot(desc, author)`; error id `pilot_only`. Update every descriptor literal.
- **Done when**: catalogue refuses a non-mutating pilot-only action (`catalog_invalid`); `check_pilot` refuses every author but `UiUser` (table test over the four authors).
- **Effort**: S (25 min)

### T-8: CLI: hide, refuse, author check
- **Zone**: Supporting (security)
- **Refs**: RG-STA1-9.2, 9.3, 9.4
- **Deps**: T-7
- **Description**: `cli/mod.rs` skips pilot-only descriptors; `module list` hides them; `main.rs` pre-parse check, **after** the `not_enabled` pre-check (F-6): the command words before `--` that match a pilot-only command path → refusal `pilot_only` (exit 1), store untouched, help included; dispatcher calls `check_pilot` before `execute`. Fake module gains `fake-a approve` (pilot-only).
- **Deliverable**: `crates/cli/tests/pilot.rs`.
- **Done when**: US-9 rows 2, 3, 3b, 4 green (3b: disabled module gives exit 4); wrong case tried (remove the pre-check → test sees exit 2 and fails).
- **Effort**: M (40 min)

### T-9: Foundation pilot actions: done, choose, settings
- **Zone**: Core (via `plan_ops`) / Supporting (wiring)
- **Refs**: RG-STA1-6.1 (Pilot), 9.5; AC-6.3, 9.5, 9.6
- **Deps**: T-8
- **Description**: `arbitre.item.done`, `arbitre.item.reopen` (D-6), `arbitre.item.choose` (Q1 (a): `options`, `chosen`, op `Choose`, error `option_invalid`), `arbitre.settings.set` (P-3, `setting_invalid`); all pilot-only, actor `Pilot`. Tested through the core functions and `check_pilot`, since no surface offers them yet; one acceptance test checks the CLI refuses each with `pilot_only`.
- **Done when**: US-9 rows 5, 6 and US-6 row 6 green.
- **Effort**: M (35 min)

### T-10: Conformance check 7 amended, `Surface::pilot`, `Forge` + `SimForge`
- **Zone**: Supporting
- **Refs**: RG-STA1-10.1, 11.2; INV-STA1-15; PROP-STA1-4 (Forge)
- **Deps**: T-9
- **Description**: `Surface::pilot()` default `false`; check 7 = `GUI \ pilot_only ⊆ CLI ⊆ MCP`, same result on the intersection; new check "no pilot-only on non-GUI surfaces", names from `arbitre.test.pilot-actions` (P-5). `Forge` trait, `SimForge`. `CONTRIBUTING.md` "Adding a surface" updated.
- **Done when**: conformance green with the fake pilot action; wrong case tried twice (show `approve` in CLI help; drop a non-pilot action from a surface) and recorded in the PR.
- **Effort**: M (45 min)

### T-11: A-7 dependencies; docs; PR 2
- **Zone**: Generic
- **Refs**: RG-STA1-12.1
- **Deps**: T-10, **S6 verdict (5)**
- **Description**: `[workspace.dependencies]`: `tiny_http`, `p256` (`ecdsa`), `sha2` (no_std), `base64ct`, `leptos` (CSR), `web-sys`/`js-sys`/`wasm-bindgen-futures` (versions from `leptos`), `rmcp` + `tokio` (S5); `serde_json` noted as a normal dependency for `arbitre` from ST-35; `libc` noted (already in the lock). Each with its reason in `docs/decisions/ST-01-dependencies.md`. No crate uses them yet (`cargo check` unaffected except the lock). `CONTRIBUTING.md` frozen contract: `pilot_only`, `arbitre/settings`, new error ids.
- **Done when**: list matches S6 (5); CI green; PR 2 body lists the amendments.
- **Effort**: S (25 min)

### CI-1 — A-8 (label `ci-change`, set by Quentin)

### T-12: Crate-edge rule, wasm32 extension, `trunk`
- **Zone**: Generic
- **Refs**: RG-STA1-13.1; INV-STA1-16
- **Deps**: opens after PR 1 merges; merges after PR 2 (independent of code)
- **Description**: `scripts/lib/graph.py`: new function `rule_module_edges(metadata)` (module ↛ module, `arbitre-sqlite`, `arbitre-sources`, `arbitre-memory`; dev-deps excluded), tested in `scripts/lib/test_ci.py`; `scripts/ci.d/61-sta1-crate-edges.sh`; `scripts/ci.d/62-sta1-wasm.sh` (wasm32 build of `arbitre-memory`, `arbitre-web` when present, skip otherwise); `TRUNK_VERSION` in `scripts/tools.env`; install step in `.github/workflows/ci.yml`. No `*-st01-*` file, no path under `crates/`.
- **Done when**: a forbidden edge added on the branch makes `scripts/ci.sh` fail (wrong case tried, then reverted); CI green; label requested from Quentin.
- **Effort**: M (40 min)

Total agent effort ≈ 500 min (frame estimate 469).

## Execution order

```
PR 1:  T-1 → T-2 → T-3 → T-4 → T-5 → T-6   (merge)  → unblocks ST-05, ST-33
PR 2:  T-7 → T-8 → T-9 → T-10 → T-11 [waits S6 (5)]  (merge) → unblocks ST-07, ST-34, ST-35, ST-44
CI-1:  T-12 (may open after PR 1; merges last)  → ST-A1 closed
```

## Zones (`.ctdd/stories/ST-A1/zones.toml`, written by T-1)

```toml
# ST-A1 zones: format in CONTRIBUTING.md. A file not listed gets Full.
# Full (by omission): crates/core/src/item.rs, crates/core/src/graph.rs
Std = [
  "crates/core/src/ports.rs",
  "crates/core/src/sim_ports.rs",
]
```
`module.rs`, `catalog.rs`, `main.rs`, `wiring/arbitre.rs` stay `Std` and `fake.rs`, `arbitre_test.rs` stay `Gen` from ST-04's `zones.toml`. CI-1 touches no zoned file.

## C-TDD invariants to check after implementation

| Invariant / Property | Task(s) | Check |
|---|---|---|
| INV-STA1-1, 2, 4 | T-2, T-4 | literal tests; compile-fail doc test |
| INV-STA1-3 | T-5 | `item list --json` has `creator` |
| INV-STA1-5 to 9 | T-3 | literal + proptest (permutation, BFS oracle) |
| INV-STA1-10, 11 | T-3, T-5 | literal; disabled creator acceptance test |
| INV-STA1-12 (6.1, 6.2) | T-2, T-9 | actor tables (status and edit) |
| INV-STA1-13 | T-5 | `arbitre.test.caller` |
| INV-STA1-14 | T-7, T-8 | catalogue, CLI and dispatcher refusals |
| INV-STA1-15 | T-10 | conformance check 7, wrong cases |
| INV-STA1-16 | T-12 | forbidden edge on branch |
| PROP-STA1-1 | T-2 | `SimClock` + freshness values |
| PROP-STA1-2 | T-4, T-5 | source actor reasserts retired edge |
| PROP-STA1-3 | T-4, T-5 | `SimStore` crash; SQLite kill |
| PROP-STA1-4 | T-6, T-10 | simulator self-tests |

## Frame completion criteria → tasks
- Properties on diamonds, chains, local loop refused, received loop by `cycles()`, arrival order: T-3. Unknown derived, blocks: T-2, T-3.
- CONFLIT-32 rule in `SetStatus`: T-2, T-9.
- Item op + module write together under crash: T-4, T-5.
- Fake pilot action absent from CLI help, refused with `pilot_only`, conformance green: T-8, T-10 (MCP list from ST-07 through the registry).
- Boundary CI wrong case: T-12.
- Mutation ≥ 85 % on `item` and `graph`: T-6.

## Plan questions
None beyond Q1 of `02_specs.md`.

## Arbitrations (Quentin, 2026-12-05)

- **Q1: (a).** A decision's options live on the item (`options`, `chosen`, `choose`).
- **Edit rights:** only the creating module (`via`) and the pilot may edit an item; widen only on a real need.
