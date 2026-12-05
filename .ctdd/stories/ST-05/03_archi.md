# Architecture Frame — ST-05: The planning extension of the item

Inputs: `02_specs.md`, `01b_ux.md`; cadre `03_archi.md` "Extension du 2026-12-05" (crate table, `plan/item/<item id>`, A-3, CONFLIT-32) which already fixes the frame; code at `cf1cd60`. This document only adds what the cadre leaves open for ST-05, and the exact seam with ST-A1.

## Codebase scope

### Modules impacted
| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/plan` (`arbitre-plan`) | absent; already expected by CI (`20-st01-browser.sh` checks it on wasm32, `scripts/lib/graph.py` allows `arbitre-plan → arbitre-core` only and requires `#![no_std]`) | the whole module | **Create** |
| `crates/cli/src/modules.rs` | registry, one line per module | register `plan` | One line + `use` |
| `crates/cli/Cargo.toml` | deps of the binary | `arbitre-plan` path dep (alphabetical line, plan § Collisions F-10) | One line |
| `crates/cli/tests/` | acceptance and conformance | new `plan.rs` acceptance test (binary spawned) | Create |
| `arbitre-core` | contract, frozen | consumed only (ST-A1 PR 1 adds the item API) | **None** |
| `CONTRIBUTING.md` "Adding a module" | says "one file `wiring/<id>.rs`" | a module may also be a crate implementing `Module<S>` generically | One sentence |

### Target tree
```
crates/plan/
├── Cargo.toml           arbitre-core; jiff (workspace, already declared: no amendment)
├── src/lib.rs           #![no_std]; `Plan` implements `Module<S: Store>`: descriptors, dispatch, revalidate
├── src/item.rs          pure: extension (decode/encode), defaults, edit rules, overdue, id resolution, output object
└── tests/plan.rs        rules on the core simulators (`sim` feature, ST-A1's simulated store)
crates/cli/src/modules.rs   + all.push(Box::new(arbitre_plan::Plan))
crates/cli/tests/plan.rs    CLI acceptance (pinned time via ARBITRE_TEST_NOW, needs `test-actions`)
```
**No `wiring/plan.rs`**: the cadre plan names it, but with `impl<S: Store> Module<S> for Plan` in the crate there is nothing left to wire (fake.rs needs a wiring file only because it lives in the binary). All logic stays in the library (`AGENTS.md`). ST-06 adds `score.rs` and `current.rs` next to `item.rs`.

## Existing patterns to follow

| Pattern | Where | Follow? | Notes |
|---|---|---|---|
| Catalogue as the single source of every surface | `core::catalog` | Yes | CLI now, MCP (ST-07) and GUI (ST-35) for free (RG-6.4). |
| Module sees only its namespace through `ModuleStore` | `core::module` | Yes | Item reads/ops arrive through the same view (A-3). |
| Store futures ready at once, `LocalBoxFuture` | `core::module` | Yes | `execute` is an `async move` block. |
| Field values are canonical JSON of the value | cadre archi "Modèle de données" | Yes | `priority` `1`, `duration` `30`, `duration_origin` `"proposed"`, `urgent` `false`: scalars, decoded by matching, no JSON parser. |
| Errors: `ActionError::{refusal, usage, tool_error}`, stable snake_case ids | `core::error` | Yes | Store errors mapped like `cli/src/store.rs::map_store`; that helper lives in the binary, so the crate holds its own ~10-line copy (two copies, `AGENTS.md` DRY rule; a third calls for a core helper at the next amendment). |
| Descriptor helpers `prop`, `string`, `action`, `mutating` | `cli/src/wiring/arbitre.rs` | Not reachable | Same situation: small local helpers in `lib.rs`. |
| Time: `Clock::now()` ms + `Clock::timezone()` | `core::clock`, `core::signal::line` | Yes | `today = Timestamp::from_millisecond(now).to_zoned(tz).date()`, as `signal::line` does. |

## Interfaces

### Consumed from ST-A1 PR 1 (lane F) — the seam
Named after the cadre archi; final names are ST-A1's. ST-05 implementation starts **only after PR 1 is merged**.

```
Item { id, title, type: ItemType, status: StoredStatus, creator, recipient, due: Option<date>, parent, (created) }
Item::is_work()
ModuleStore::item(id) -> Option<Item>
ModuleStore::items(filter) -> [Item]            // all creators; plan filters work ∧ pilot ∧ status
ModuleStore::apply(namespace changes, [ItemOp]) // one transaction
ItemOp::Create{type, title, recipient, due?}    // creator forced to the calling module
ItemOp::Update{title?, type?, due? (set|clear)} // ← NOT in the cadre's list: requested (CONFLIT-ST05-1)
ItemOp::SetStatus(done|deleted)                 // CONFLIT-32 closure rule, distinct refusal reason
```
Plus, owned by ST-A1, needed so that `plan` passes the generic conformance test (files ST-05 may not touch, `tests/support/conformance.rs` and `tests/conformance.rs` are frozen and owned by lane F):
- **Check 3/4** ("a module writes only its namespace", `modules_written_after`) must accept writes to `arbitre/item` and `arbitre/edge` made through `ItemOp` by that module; otherwise `plan.add` fails it (so would ST-33's deposit).
- **Check 5** (and check 7 once MCP exists) compares result documents and namespace data between two copies of a store: a **random** item id differs between the copies. Either the item id is deterministic from what both copies share (recommended to lane F: `H(device, hlc of the creating write)`, unique since the HLC strictly grows per device, and stable across copies), or the checks compare modulo item ids.

### Provided by ST-05
- Module `plan`, actions `plan.add`, `plan.edit`, `plan.done`, `plan.delete` (`logged_as: delete`), `plan.list`, `plan.show` (+ `plan.reopen` if Q1 = b/c). Inputs per `01b_ux.md` § 3; enum `type` lists `gesture` first so the conformance minimal input is valid; `id` is `String{min_length: 4}`.
- Record `plan/item/<item id>`: `priority`, `duration`, `duration_origin`, `urgent` (cadre layout; `rank`, `planned_day`, `public_subject` written by later stories).
- Public pure functions for ST-06: the decoded extension with defaults (`Extension::of(item, record)`), `default_duration(type)`.

## DDD classification

| Component | Zone | C-TDD rigour |
|---|---|---|
| `crates/plan/src/item.rs` (rules, defaults, overdue, resolution) | Core | Full — mutation ≥ 85 % |
| `crates/plan/src/lib.rs` (descriptors, dispatch, revalidate) | Core | Full (CONTRIBUTING forbids `Gen` under `crates/plan/`) |
| `crates/cli/src/modules.rs` line | Generic | already `Gen` |

## Dependencies

### Internal
| Dependency | Kind | Coupling |
|---|---|---|
| ST-A1 PR 1 (item types, `ModuleStore` item API, `ItemOp`, closure rule, simulator support) | sync, contract | Strong, through the frozen contract only |
| ST-A1 conformance amendments (checks 3/4 and 5) | test contract | Blocking for "conformance green" |
| ST-04 (`Module`, `revalidate`, enabled state, `Clock::timezone`) | done | — |

### External
None: no network, no new crate (`jiff` is a declared workspace dependency).

## Constraints and limits
- **Frozen contract**: ST-05 changes no file of `arbitre-core` and no conformance file.
- **wasm32 + no_std**: `arbitre-plan` builds for `wasm32-unknown-unknown` (existing CI check); `jiff` with `default-features = false` (its `alloc` feature is already on through core).
- **Migration**: none (no item stored yet anywhere, cadre archi "Contraintes").
- **Performance**: `items()` relists the whole category per call (cadre "Dette"); fine for ST-05; ST-06 measures 1 000 items.
- **Order of lists**: creation order needs a creation stamp on `Item` (or `items()` returning creation order). If ST-A1 gives neither, lists sort by id with a `ponytail:` note; ST-06 replaces both by rank.

## Anti-patterns detected

| Anti-pattern | Where | Impact | Recommendation |
|---|---|---|---|
| Descriptor and error helpers live in the binary | `cli/src/wiring/arbitre.rs`, `cli/src/store.rs` | First module crate duplicates ~25 lines | Accept (two copies); move to core at the next amendment if ST-22 or ST-33 copies them again. |
| "Adding a module" documents only the in-binary way | `CONTRIBUTING.md` | Misleads the next module author | One sentence, in ST-05's PR. |
