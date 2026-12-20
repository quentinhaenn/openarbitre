# ST-202 (K0.4) - F-STORE: store snapshot AT-10/11/12 and the fault-injecting launcher

Light cycle, stream A, wave 0. Sheet for the plan review; devil's advocate folded in (see the last section). Documents only at this stage.

Note: Rust code lives under crates/*/tests because the dogfooding check forbids Rust files outside a Cargo package; data stays in fixtures/mvp/store.

## Qualification

Light: size M (one PR, three tasks); every file is new and `Gen` (`zones.toml`: `fixtures/mvp/store/**`, four new test files); no frozen contract, authorization, presence or executor touched; no `Cargo.toml`, `scripts/` or `.github/` change; no `scripts/full-paths.toml` path edited. The simulator only *wraps* the public `Launcher` trait: `launcher.rs` (Full) is read, never changed. If a task needs an edit to a Full file or to `Cargo.toml`: stop, switch to the full cycle.

## Need

S1, S2 and S4 rehearse on a store with AT-10, AT-11, AT-12 in fixed states and on a launcher that fails in ways `SimLauncher` cannot (it only has `Mode`, `set_read_error`, `script_after_reads`, `vanish`). S-A1 (attempt, fence), S-A2 (recovery) and S-A3 (blocking view) need the same data and the same faults, so they get them from one place, with expected outputs fixed before the code.

## Acceptance criteria

1. `snapshot.json` describes three profiles (`s1`, `s2`, `s4`) of the logical content: work items, phase and phase state, attempt, session (id, role, state), PR. No record field name, so it survives S-A1/S-A2/S-A4 changing the model. Scenario names `s-4`/`s-7`/`s-9` are **session ids**; roles and states use the model's words (see the table); scenario prose goes in a `note` key the loader ignores.
2. `plant(store, project, profile)` writes the records the current model has (`agents/chantier` from `Chantier::fields()` plus the wiring's `project` and `repo` fields, `agents/session` with `chantier`, `repo`, `role`, `state`, and `tool_ref` + `copy` for live sessions) under `key::scoped(project, name)`, through `apply_local` as `support::agents::plant_card` does. Returns `Planted { ok, unmapped: [(path, value)], launches }`; `unmapped` lists every snapshot field the model cannot hold (`attempt`, PR link, scenario `note`).
3. `plant_sim(sim, profile)` registers every `active` session of the profile on a `SimLauncher` (`launch` + `script`) with the same name and `tool_ref` as its record. After `plant` + `plant_sim`, `read` lists exactly the live sessions of the profile, none `not_found`.
4. Planted store read back through the real binary (`agents.chantier.show`, with the project): AT-12 in `s1` shows `sheet` `to_validate`; AT-10 in `s2` shows `code` `in_progress`; `s4` shows its three rows. Values match `expected.json` literally, `history` length included.
5. Completeness: every key of every snapshot row is either read back or listed in `expected.json` `unmapped`; and a probe fails when the model gains a key the loader does not map (see T-3).
6. `FaultyLauncher<L: Launcher>` is `Clone` (shared `Arc<Mutex<..>>` state, like `SimLauncher`), implements `Launcher` by delegation and injects the seven faults of the table. Without a fault it behaves exactly like the wrapped launcher.
7. Each fault fires exactly its scripted number of times, then the launcher is clean again. Per call kind, faults are a FIFO queue: one fault is consumed per call of that kind.
8. The files are `#[path]`-includable from an `agents` test and a `cli` test, each with `#![allow(dead_code)]` (a consumer uses part of them): no `CARGO_MANIFEST_DIR`, no `set_var`, no crate-relative asset path (`include_str!` inside `snapshot.rs` only, next to the file).
9. Each task has a wrong case tried, seen red then restored.

## Design

All new, `Gen`. Layout (fixtures top level as ST-201):

| Path | Content |
|---|---|
| `fixtures/mvp/store/snapshot.json` | profiles `s1`, `s2`, `s4` (table below) |
| `fixtures/mvp/store/expected.json` | written first: read-back values per profile, `unmapped` lists, fault outcomes |
| `crates/agents/tests/common/mvp_fault_launcher.rs` | `FaultyLauncher`, `Fault`, std + `anvil_agents::launcher` only; used by `agents` and `cli` tests |
| `crates/cli/tests/support/mvp_store_snapshot.rs` | loader, `plant`, `plant_sim`; `anvil_core`, `serde_json`, `anvil_agents`; `cli` tests only (`anvil-agents` has no sqlite dependency) |
| `crates/agents/tests/mvp_fault_launcher.rs` | `#[path = "common/mvp_fault_launcher.rs"] mod faulty;` + fault tests |
| `crates/cli/tests/mvp_store_snapshot.rs` | `#[path = "support/mvp_store_snapshot.rs"] mod snapshot;` + read-back tests via `support::agents::Ctx` |

Existing entry points reused (public only): `Chantier::create(&builtin_full(), by, now)`, its public transitions `submit_with` / `decide_in` (as the unit `Fx::up_to` does) and `Chantier::fields()`; `RecordId`, `LocalChange`, `Change::field`, `Author::System`, `ready` (as `plant_card`); `anvil_agents::key::scoped`; `SimLauncher` (`launch`, `script`, `set_now`, `launched`, `reads`). The unit helpers `Fx::put`/`Fx::session` (`agents_chantier_tests.rs`) and `writes`/`record` (`agents_chantier.rs`) are `pub(super)` in Full-or-omitted files: not used, not edited. Same record shapes, so a unit test can still call `snapshot::plant(&fx.store, ..)`.

Phases are built only through the public transitions (earlier phases validated, then the target state), never by editing `Phase.state`: no history a real flow cannot produce. `expected.json` pins each profile's `history` length.

Faulty launcher API:
```
enum Fault { LaunchErrStarted{times, listed_after_reads}, LaunchOkListedLate{reads}, LaunchErrNothing{times},
             CrashBeforeLaunch, ReadUnavailable{reads, kind: Timeout|Failed}, ResumeErr{times}, StopErr{times} }
#[derive(Clone)] FaultyLauncher::new(inner).with(Fault) -> Self;  .crashed() -> bool;  .calls() -> Calls{launch,read,resume,stop}
```
Late listing is done by the wrapper hiding the observation by name from `read` until N reads, not by editing the sim. The wrapper holds no lock while it calls the inner launcher or panics. The 5 minutes of S4 step 3 are a read count in a test (time is the test's `set_now`).

### Fault table (seven variants)

| Fault | Wrapper does | Scenario / consumer |
|---|---|---|
| `LaunchErrStarted{times, listed_after_reads}` | calls inner `launch` (session exists), returns `LaunchError::Other("sim: no reference")`; the session is hidden from `read` for `listed_after_reads` reads (0 = listed at once) | S4-V10 (`lost`, then adopted: needs `>0`), S-A2 T-3 ("exits 1, session listed") |
| `LaunchOkListedLate{reads}` | inner `launch`, returns the reference; the session is absent from the first `reads` reads | S-A2 T-3 ("exits 0, lists late"), RA-S2 |
| `LaunchErrNothing{times}` | returns `Refused("sim: exits 1")` without calling inner | S-A2 T-3 refusal path, S-A1 launch error |
| `CrashBeforeLaunch` | does not call inner, sets `crashed()`, then **panics** with a `SimCrash` marker payload; the test runs the code under `catch_unwind`, drops its `Agents`, builds new ones on the same store directory | S-A2 T-2 "crash between apply and launch", INV-A1 |
| `ReadUnavailable{reads, kind}` | `read` returns `Timeout` or `Failed(..)` for that many calls, then clean | S4 step 3 (`Timeout`), S4-V9 contrast and S-A2 T-4 (`Failed` vs `not_found`) |
| `ResumeErr{times}` | `Err(Refused(..))` | S-A2 T-3/T-4 if needed (3 lines) |
| `StopErr{times}` | `Err(String)` | same |

Crash is a panic, not an `Err`: a returned error makes the code under test run its error path (record the launch error, release the lease), which a killed process never does, so T-2 of S-A2 would pass on a handler instead of on recovery. A panic skips that path; the wrapper's state is `Arc<Mutex>` locked only around bookkeeping, never across the panic, so it is not poisoned and `calls()` stays readable after the unwind.

Delivery failing 5 times (S4-V7) is a delivery fault (`agents/delivery` record, S-A6), not a launcher one: out, left to S-A6.

### Snapshot content (logical; `attempt` and PR are not stored today)

Roles and states are the model's: sheet roles `planner`, `story-writer`, `specificateur`, `architecte`; `code` role `codeur` (`chantier.rs` `builtin_full`); session `state` in `active, waiting_permission, inactive, stopped, not_found, unknown` (`session.rs`). Test: every planted role is in its phase's `roles`, every state passes `session::State::parse`.

| Profile | Item | Phase / state | Attempt | Session (id, role, state) | PR | Maps today |
|---|---|---|---|---|---|---|
| `s1` | AT-12 Grace period | sheet `to_validate` | a1 | `s-9` `story-writer` `inactive` (handed over) | none | phases, history, session |
| `s2` | AT-10 Share access | code `in_progress` (earlier phases validated) | a1 | `s-7` `codeur` `active` | #33 at `H1` | same |
| `s4` | AT-10 | code `in_progress` | a2 | `s-7` `codeur` `active` (a1 ended, no record: S-A1 deploys with no live session) | #33 at `H1` | same |
| `s4` | AT-11 Download receipts | code `in_progress` | a1 | `s-4` `codeur` `active` | #34 | same |
| `s4` | AT-12 | sheet `in_progress` | a1 | `s-9` `story-writer` `active` | none | same |

`unmapped` today for every row: `attempt`, `pr`, `note`; S-A1 maps `attempt`, S-A2 `lost`/`reserved` (state words, not used in these profiles), S-A4 documents. The session record shape (`name`, `tool_ref`, `copy`) is wiring-private: that part stays a manual check, listed here, not probed. PR #37 (no work item) is `F-ATLAS` data, not planted; `H1` is a symbolic head name, linked to F-ATLAS SHAs by name only, and S-A1 (or K0.3's `expected.json`) pins the real SHA.

## Tasks

T-2 and T-3 are independent once T-1 is in (two sessions can run them).

- **T-1 expected.json and snapshot.json (structure first).** Criteria 1, 4, 5. Files: the two JSON files. Reuse: S1/S2/S4 tables. Wrong case: change AT-10's attempt in `s4` to a1 in the snapshot, the T-3 comparison goes red.
- **T-2 FaultyLauncher.** Criteria 6, 7, 8. Files: `crates/agents/tests/common/mvp_fault_launcher.rs`, `crates/agents/tests/mvp_fault_launcher.rs`. Reuse: `SimLauncher::{launched, reads, set_now}`. One test per fault with literal expected calls and listings; one "clean wrapper equals inner"; one two-faults-in-a-queue test (launch error plus late listing, S4-V10); a crash test with `catch_unwind` that checks `crashed()`, the marker payload, and that `calls()` still reads; a `Clone` test: box one clone as `Box<dyn Launcher>`, keep the other, read `calls()` from it. Wrong case: make `LaunchErrStarted` skip the inner call (S4-V10 test red); make `LaunchErrNothing{times: 5}` fire six times, the test asserts call index 6 succeeds.
- **T-3 snapshot loader, `plant_sim`, completeness.** Criteria 2, 3, 4, 5, 8. Files: `crates/cli/tests/support/mvp_store_snapshot.rs`, `crates/cli/tests/mvp_store_snapshot.rs`. Reuse: `support::agents::{Ctx, tmp, accept_cards}`, `plant_card`'s write path, `Chantier::create`, `key::scoped`. Tests: read-back per profile (values, `history` length); `plant_sim` lists exactly the live sessions; role/state vocabulary; completeness (every snapshot key planted or `unmapped`; probe `Chantier::fields()` on a fresh record: a key absent from the loader's mapping and from `unmapped` fails with "map it and update expected.json"). Consumer paragraph goes in the PR body. Wrong case: plant AT-10's phase `to_validate`, the `show` assertion goes red; drop `tool_ref` from a planted live session, the `plant_sim` listing test goes red.

Dropped from the first plan: the include-smoke and plant-twice-idempotent tests (hollow: compiling proves the include; no consumer plants twice).

## Consumers

S-A1 T-1: `s4` AT-10 for fence and attempt tests; adds `attempt` to the mapping and `expected.json`; the S1 step 5 `a2` and S2-V12 / S4 step 4 (`s-9`/`s-11` later attempts) tests start from these rows but wait on S-A1's `attempt`. S-A2 T-2/T-3/T-4: all faults, `s4` with `plant_sim`, the reopen-after-crash pattern. S-A3 T-1: `s4` (three items) for the view table rows. S-A6 delivery tests plant `s4` and use `ReadUnavailable`; delivery faults are its own. S-A5 PR 2 `copy_busy`: needs `reserved`/`running`/`lost` sessions, extends the mapping itself.

## Risks

- Unit-level consumers (`Fx` in `crates/cli/src`) are the only way to pass a launcher to `Agents` (`with_launcher` is `cfg(test)`); integration tests cannot. ST-202 does not edit `crates/cli/src`: the real consumer shape (a `#[path]` include from `crates/cli/src/wiring/`, depth `../../../../fixtures/...`, wrapper moved into `Agents` while the test keeps a clone for `calls()`/`crashed()`) is proven by **S-A2's first check**, an explicit hand-off recorded here and in the PR body. T-2's boxed-clone test is the in-crate stand-in.
- JSON fidelity: `Chantier::fields()` is the encoding S-A1 will change; the loader calls it so it follows the model, and the completeness probe (T-3) fails when the model gains a key the loader does not map.

## Pilot decisions (recommendation first)

- D-1 (question: what is the snapshot?) snapshot is logical JSON plus a loader with an `unmapped` list (recommended) vs a frozen dump of real records: rejected, it breaks at the first model change.
- D-2 (question: where do loader and launcher live?) loader is cli-only; the launcher wrapper is shared (recommended) vs one crate for both: needs a new dev-dependency, out.
- D-3 (question: resume and stop faults now or in S-A2?) `ResumeErr`/`StopErr` included (recommended, 3 lines) vs left to S-A2.
- D-4 (question: how to list a session late?) hide-by-name for "listed late" in the wrapper (recommended) vs extending `SimLauncher`: Full file, forbidden.
- D-5 crash as a panic caught by the test (recommended) vs an `Err` return: the latter tests an error handler, not recovery.
- D-6 in-crate consumer check handed to S-A2's first task (recommended) vs an edit under `crates/cli/src` here (would need a zone re-check, possibly the full cycle).

## Out (YAGNI)

No delivery faults, no `F-ATLAS` PR data, no `lost`/`reserved` profile, no generator CLI, no real-time sleeps, no new crate or dependency, no change to `SimLauncher`, no snapshot of documents (S-A4), no include-smoke or idempotence test.

## Devil's advocate: accepted / rejected

Review: `05_da_review.md`, 13 objections, verdict go with amendments. All 13 accepted; each factual point checked against the repo (roles in `builtin_full`, `session::State`, `Chantier::fields()`, `key::scoped`, `SimLauncher::launch` listing at once, `ReadError::{Timeout, Failed}`).

| # | Folded in |
|---|---|
| 1 | model roles/states, session ids, `note` key, vocabulary test, `tool_ref`/`copy` planted |
| 2 | `plant_sim` (criterion 3, T-3 listing test) |
| 3 | crash is a panic, `catch_unwind`, no lock held (D-5) |
| 4 | `listed_after_reads`, FIFO one fault per call, seven variants in enum and table |
| 5 | completeness test probing `Chantier::fields()`; session shape listed as manual |
| 6 | `plant(store, project, profile)`, scoped keys, `project`/`repo` fields |
| 7 | include smoke and idempotence dropped |
| 8 | `Clone` + `Arc<Mutex>`, boxed-clone test, S-A2 first check (D-6) |
| 9 | `#![allow(dead_code)]` on both files |
| 10 | `ReadUnavailable{reads, kind}` covers `Failed` |
| 11 | coverage stated in Consumers; `H1` linked by name |
| 12 | public transitions, `history` length pinned |
| 13 | T-2/T-3 independent, call index named |

Rejected: none.
