# Implementation plan: ST-15a, Block reconciliation (v2, after the devil's advocate pass)

Traceability: `01_story.md` (AC-1.1 to 4.2), `02_specs.md` (RG-ST15-1 to 7, cases 1 to 35, P-1 to P-6), `03_architecture.md`. Mutation testing is suspended (sprint v4.1): catch-up on `reconcile.rs`, `blocksync.rs`, `agenda.rs`. Each behaviour has one test tried against one broken variant, listed in the PR ("wrong case tried").

Size **M** (plan row: about 2.5 h with agents). Cycle **full**. The code can start before ST-14 merges: the input type is the port's `Block` (A-1). The only join with ST-14 is the content of its output, checked when both are on `main` (T-3 case 19 uses hand-written wanted lists, not ST-14).

## PR split
- **PR 1, `st-15a/port`: port and simulator** (T-1). `Block.key`, `OwnBlock`, `own_blocks`, `update`, simulator rules (marker, `written`, refuse foreign id, refuse an existing key), Google wiring stub. Useful alone: no (no reader of the new methods); it merges alone because it edits a port shared with ST-10 and every implementor, and the diff is review-sized.
- **PR 2, `st-15a/rule`: the rule and the loop** (T-2, T-3). `reconcile.rs`, `blocksync.rs`, `tests/reconcile.rs`. After PR 1.

## Tasks

| Task | PR | Content | Files | Cases |
|---|---|---|---|---|
| T-1 | 1 | Port: `Block.key`; `OwnBlock { id, key, title, start, end, written }`; `Agenda::own_blocks(from, to)` and `Agenda::update(id, Patch)`; `Rc` forwarding. `SimAgenda`: events carry an optional marker (`key`, `written`); `create` stores `key` and `written = span` and refuses an existing key among own blocks; `update` refuses a foreign id, rewrites `written` only when it patches the span; `delete` refuses a foreign id (**changes ST-09's sim**: grep tests that delete foreign events and adapt, boy-scout); `own_blocks` returns events with a marker key only. `GoogleAgenda`: `own_blocks` and `update` answer `Refused`. Adapt `Block` literals (`tests/agenda.rs` x3, `wiring/calendar.rs` test), `Counting` in `tests/recompute.rs`. Tests on literals | `agenda.rs`, `wiring/calendar.rs`, `tests/agenda.rs`, `tests/recompute.rs` | 18 (own flag, no key), 20, 32-34 |
| T-2 | 2 | `reconcile.rs`: input checks (`BadSpan`, `DuplicateKey`, `OutsideWindow`, in the specified order), grouping by key in a `BTreeMap`, survivor choice, touched rule, operation order; unit tests on literals, one per case; case 26 by running every permutation of a 3+3 input | `reconcile.rs`, `lib.rs` | 1-26 |
| T-3 | 2 | `blocksync.rs`: `apply` (stop on `Unreachable` and `CredentialsUnavailable`, skip `Refused`), `sync`. `tests/reconcile.rs` on `SimAgenda`: cases 27-35 (outage with `set_failure`, two devices as two sequential applies from one stale read, extra copies, hand moves by `SimAgenda` helpers `touch(id, start, end)` and `remove`), properties P-1 to P-6 with a seeded generator (small LCG in the test file, no dependency), wrong cases, `07_review.md` (reviewer and ponytail-review), PR | `blocksync.rs`, `tests/reconcile.rs`, `Cargo.toml` (`[[test]] reconcile`, `required-features`) | 27-35, P-1 to P-6 |

Order: T-1, then T-2 and T-3. T-2 (pure) can start before PR 1 merges, in parallel with T-1 in a second subagent, since it only needs the `OwnBlock` and `Op` types; T-3 needs both. Task status goes in `state.json` `tasks` as each starts and ends.

## Wrong cases to try (T-1, T-2, T-3)
Treat a touched block as untouched (case 8); let `Update` target a foreign id; drop the `Delete` of extra copies (case 15); keep the largest id instead of the smallest, and prefer an untouched survivor (case 16); skip the title patch on a touched block (case 12); re-arm `written` on a title-only update (case 12, second run); compare spans without the `written` stamp; treat `written: None` as untouched (case 17); emit `Create` for a key that has an own copy outside the window without the port refusing (case 35); order operations by insertion (case 26); stop on `Refused` instead of skipping (case 29); continue after `Unreachable` (case 27); let the sim `delete` a meeting (case 32); let the sim `create` an existing key (cases 30, 33); accept a non-minute span (case 23).

## Risks
- **Edit of a shared port**: implementors are `SimAgenda`, the `Rc` blanket impl, `GoogleAgenda` (wiring), `Counting` (tests). A fifth in a parallel branch (ST-14, ST-16) fails to compile after the merge: PR 1 is small and merges first on purpose; say so in its body.
- **Sim `delete` now refuses foreign events**: ST-09 tests may rely on the old behaviour; T-1 greps `\.delete(` in `crates/plan/tests` and adapts them.
- **ST-14 mismatch**: if ST-14 produces non-minute spans, keys that are not unique, or spans outside the window, `reconcile` returns `Err` and nothing is written (safe, visible). If its type is not `Block`, a one-line conversion in the caller.
- **ST-15b adapter reality**: the `written` stamp and a client-chosen event id are Google features assumed here (private extended property; id from key). If Google refuses either, the port contract changes in ST-15b (A-2, A-8).
- **A touched block is touched for ever**: the plan can no longer resize or move it (ceiling, `ponytail:` comment in `reconcile.rs`; upgrade is an operation that re-arms `written`, owned by ST-16).
