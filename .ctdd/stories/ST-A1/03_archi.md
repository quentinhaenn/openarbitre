# Architecture frame — ST-A1: Foundation amendment

Binding frame: `.ctdd/cadre/03_archi.md` "Extension du 2026-12-05" (data model, ports, A-1 to A-8). This document narrows it to ST-A1 after F-4 (freeze only what is shared) and records where the story deviates from the frame's pseudo-notation, and why. Codebase read at `cf1cd60`.

## Codebase scope

### Impacted modules
| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/core/src/item.rs` | — | item types, validation, `ItemOp`, closing rule, `status` | **new** (PR 1) |
| `crates/core/src/graph.rs` | — | `playable`, `unblocks`, `unblocks_direct`, `cycles`, `would_loop`, `parents_to_confirm` | **new** (PR 1) |
| `crates/core/src/ports.rs` | — | `Repo` (PR 1), `Forge` (PR 2) traits and their error type | **new** |
| `crates/core/src/sim_ports.rs` | — | `SimRepo` (PR 1), `SimForge` (PR 2), feature `sim` | **new** |
| `crates/core/src/module.rs` | `Context`, `ModuleStore` | `Context.caller`; view reads items, edges; `apply_items` | extension (PR 1) |
| `crates/core/src/catalog.rs` | `ActionDescriptor`, `Catalog` | `pilot_only` field and rule; reserved words; `check_pilot` | extension (PR 1 words, PR 2 flag) |
| `crates/core/src/error.rs` | categories, ids | new refusal ids | extension |
| `crates/core/src/lib.rs` | exports | `mod` lines | one line per new file |
| `crates/cli/src/main.rs` | dispatch | caller from env; pilot-only pre-check; author check | extension |
| `crates/cli/src/cli/mod.rs` | clap derivation | skip `pilot_only` descriptors | extension (PR 2) |
| `crates/cli/src/wiring/arbitre.rs` | foundation actions | `item list/show/edge retire/edge restore` (PR 1); `item done/choose`, `settings set` (PR 2); `module list` hides pilot-only | extension |
| `crates/cli/src/wiring/arbitre_test.rs` | test actions | `arbitre.test.caller` (PR 1), `arbitre.test.pilot-actions` (PR 2) | extension |
| `crates/cli/src/wiring/fake.rs` | fake module | one pilot-only action (`approve`) | extension (PR 2) |
| `crates/cli/tests/support/surfaces/mod.rs` | `Surface` | `fn pilot(&self) -> bool { false }` default | extension (PR 2) |
| `crates/cli/tests/conformance.rs` | check 7 | amended check 7 + "no pilot action on CLI/MCP" | modification (PR 2) |
| `Cargo.toml`, `docs/decisions/ST-01-dependencies.md` | shared deps | A-7 list | extension (PR 2) |
| `CONTRIBUTING.md` | frozen contract, glossary | new types, layouts, error ids, reserved words, surface contract | extension (PR 1, PR 2) |
| `scripts/ci.d/61-sta1-crate-edges.sh`, `62-sta1-wasm.sh`, `scripts/lib/graph.py`, `scripts/tools.env`, `.github/workflows/ci.yml` | CI | A-8 | new / extension (CI-1) |
| `crates/sqlite` | adapter | none (`Store` unchanged) | no change |

### Targeted tree
```
crates/core/src/
├── item.rs        ← new: Item, ItemType, StoredStatus, Status, Recipient, Origin, Creator, Actor, Edge, ItemOp, ItemError, status(), may_set_status(), plan_ops()
├── graph.rs       ← new: pure functions over (&[Item], &[Edge])
├── ports.rs       ← new: Repo, Forge, PortError
├── sim_ports.rs   ← new (feature sim): SimRepo, SimForge
├── module.rs      ← Context.caller; ModuleStore::{item, items, edges, apply_items}
├── catalog.rs     ← pilot_only, check_pilot, reserved words
└── error.rs       ← ids
crates/core/tests/  item.rs, graph.rs (proptest), ports.rs
crates/cli/tests/   items.rs (new), pilot.rs (new), conformance.rs (check 7)
```

## Existing patterns identified

| Pattern | Location | Respect? | Notes |
|---|---|---|---|
| Namespace per module, `ModuleStore` view with private fields | `core/module.rs` | Yes | The view gains item reads and `apply_items`; it still cannot name another module's namespace nor the whole store (compile-fail doc test kept). |
| One atomic `Store::apply_local` per action | `core/store.rs`, sqlite | Yes | Item ops become `(RecordId, Change)` under `arbitre/item`, `arbitre/edge`, appended to the module's own changes in the **same** `apply_local` call. `Store` unchanged (frame A-6). |
| Pure core, `no_std` + `alloc` | `core` | Yes | Graph and closing rule are pure; I/O only through `Store` and ports. |
| Ports as dyn traits returning `LocalBoxFuture`, no `Send` | `core/ai.rs` | Yes | `Repo`, `Forge` follow `Ai`. |
| Simulators under feature `sim` | `sim_store.rs`, `SimClock` | Yes | `SimRepo`, `SimForge`, fault injection like `SimStore`. |
| Catalogue as single source of surfaces | `catalog.rs`, `cli/mod.rs` | Yes | `pilot_only` filtered at derivation, not by a second list. |
| Pre-parse checks before clap (`not_enabled`) | `main.rs` | Yes | Pilot-only refusal is a sibling pre-check, so the exit code is `pilot_only` (1), not clap's usage (2). |
| Deterministic ids by content hash | frame | Yes | Edge id `H(name, from, to)`. No new hash crate in PR 1: the id is `encode([name, from, to])` (canonical JSON of a list, injective); see "Constraints". |
| Canonical JSON for structured field values | `value.rs` `encode` | Yes | `origin`, `options`, setting values. |
| Test actions behind `test-actions` | `wiring/arbitre_test.rs` | Yes | `test.caller`, `test.pilot-actions`. |

## Interfaces

### New (core, frozen at merge)
```
enum ItemType { Gesture, PendingDecision, DatedCommitment, Knowledge }
enum StoredStatus { Active, Done, Deleted }
enum Status { Stored(StoredStatus), Unknown }            // Unknown never stored
enum Recipient { Pilot, Agent }
enum Creator { Module(String), User, Foundation, Source(String) }   // stored "plan" | "user" | "arbitre" | "source:<id>"
enum Actor { Module(&str), Source(&str), Pilot, Foundation }        // not stored
struct Item { id, created: stamp, via: Option<String>, title, kind: ItemType, stored: StoredStatus, creator: Creator, origin_object: Option<String>,
              recipient, parent: Option<String>, due: Option<String>, options: Vec<(key,label)>, chosen: Option<String> }  // options/chosen: Q1 (a)
struct Edge { id, name, from, to, retired: bool, retired_by: Option<Actor as stored text> }
enum ItemOp { Create{id?, kind, title, recipient, origin_object?, parent?, due?, on_behalf_of_user: bool, options}
            | SetStatus{id, to} | Update{id, title?, type?, due?} | SetRecipient | SetParent{id, parent?}
            | AddEdge{from, to} | RetireEdge{id} | RestoreEdge{id} | Choose{id, option} }
struct SourceFreshness { last_ok: Option<u64>, last_attempt_failed: bool, max_age: u64, removed: bool }

fn status(item, freshness: Option<&SourceFreshness>, now_ms) -> Status
fn may_set_status(item, actor, to) -> bool
fn plan_ops(items: &[Item], edges: &[Edge], actor, ops: &[ItemOp], build_modules) -> Result<Vec<(RecordId, Change)>, ActionError>
async fn apply_items<S: Store>(store, clock, author, actor, own_changes, ops, build_modules) -> Result<Vec<Write>, ActionError>
fn read_items<S: Store>(store) / read_edges<S: Store>(store)   // projection of arbitre/item, arbitre/edge

graph: playable(items, edges) -> BTreeSet<id>; unblocks(items, edges, id) -> usize;
       unblocks_direct(..) -> usize; cycles(edges) -> Vec<Vec<id>>; parents_to_confirm(items) -> Vec<id>

trait Repo   { head, tracked_clean, is_ancestor, on_protected_branch, fingerprints, worktree_add, worktree_remove, worktree_list, default_branch }
trait Forge  { read(kind, locator) -> Result<ForgeObject, PortError> }
enum PortError { Unreachable, NotFound, Failed(String) }

fn check_pilot(desc: &ActionDescriptor, author: Author) -> Result<(), ActionError>   // single place for A-1 defence in depth
```
`Actor` is chosen by who holds the store: `ModuleStore` always passes `Actor::Module(self.module)` and resolves `on_behalf_of_user` to `Creator::User`, never another module (RG-STA1-1.2). The foundation (`wiring/arbitre.rs`, full store) passes `Pilot` for pilot actions and `Foundation` otherwise; the source path of ST-34 passes `Source(id)`. A module never holds the whole store, so it cannot forge `Source` or `Pilot`.

### Extended (frozen contract amendments)
```
ActionDescriptor + pilot_only: bool                       (A-1, PR 2)
Context          + caller: Option<String>                 (A-4, PR 1)  — newtype skipped: an opaque string, ST-38a hashes it
ModuleStore      + item(id), items(filter), edges(filter), apply_items(own_changes, ops)   (A-3, PR 1)
Surface          + fn pilot(&self) -> bool { false }      (A-2, PR 2; gui.rs in ST-35 returns true)
Reserved ids     + memory, item, serve, mcp               (A-5, PR 1; `item` and `settings` are also reserved by the foundation actions themselves)
Layouts frozen   arbitre/item/<id>, arbitre/edge/<id> (PR 1); arbitre/settings (PR 2)
Error ids        item_invalid, item_not_found, creator_invalid, edge_invalid, edge_loop, edge_not_found,
                 parent_invalid, actor_forbidden (PR 1); pilot_only, option_invalid, setting_invalid (PR 2) — all Refusal
```

### Record layout (one field per attribute, canonical JSON values)
- `arbitre/item/<id>`: `title`, `type`, `status`, `creator`, `via`, `origin_object`, `recipient`, `parent`, `due`, `options`, `chosen` (Q1 (a); decoded and written from PR 1, the `choose` action arrives in PR 2). Ids: random (`getrandom`, as devices) unless the creator passes a deterministic id (`H(source, object)` etc., ST-34, ST-33). Absent optional = absent field.
- `arbitre/edge/<encode([name, from, to])>`: `name`, `from`, `to`, `retired` (`0`/`1`), `retired_by`.
- `arbitre/settings/pilot`: one record, one field per key (`<owner>.<name>`), synchronised like any record (settings are the pilot's, not the device's).

## DDD classification

| Component | Zone | C-TDD rigour |
|---|---|---|
| `item.rs` (validation, closing rule, `status`, `plan_ops`) | Core | Full — mutation ≥ 85 %, matrix cases as literal tests |
| `graph.rs` | Core | Full — proptest: diamonds, chains, loops, permutation invariance |
| `ModuleStore::apply_items` atomicity | Core | Full — `SimStore` crash injection + SQLite kill test |
| `pilot_only` flag, `check_pilot`, CLI refusal | Supporting (security) | Full despite the zone: wrong case tried on every refusal path |
| Conformance check 7 | Supporting | standard; wrong case tried |
| Ports + simulators | Supporting | standard; simulator self-tests |
| Foundation item and settings actions | Supporting | standard, via CLI acceptance tests |
| CI-1 scripts | Generic | wrong case tried on the branch |

## Dependencies

### Internal
| Dependency | Type | Coupling |
|---|---|---|
| `Store` port | sync via `block_on` | unchanged; `apply_local` atomicity reused |
| `Catalog` build | at start | `pilot_only` validated with the other rules |
| ST-22 on `scripts/lib/graph.py` | file collision | second to merge rebases |
| S6 (5) | spike verdict | gates A-7 in PR 2 only |

### External
None in PR 1 and PR 2 (no adapter). A-7 declares crates; none is used by ST-A1 code.

## Constraints and limits

- **Frozen contract**: every change above is a foundation amendment (`CONTRIBUTING.md`); PR bodies list them. After ST-A1, `arbitre-core` grows only by new declared files.
- **Backward compatibility**: no stored item exists yet (ST-05 not delivered): no migration. Adding `pilot_only` breaks every `ActionDescriptor` literal in the workspace (fake, test, foundation): fixed in PR 2 itself.
- **Edge id without hash**: `encode([name, from, to])` is deterministic and injective (record ids are free non-empty strings, so a plain `-` join could collide: `a-b`+`c` vs `a`+`b-c`). `ponytail:` readable id, no hash; switch to `H(...)` with `sha2` (A-7) if id length becomes a problem.
- **Read-validate-write is not one SQLite transaction**: `apply_items` reads items and edges, validates, then calls `apply_local`. Two processes adding the two halves of a loop at the same moment both pass; the loop is then a "received loop" (reported, not playable, RG-19.5), never lost data. `ponytail:` documented race; a `Store` method with a precondition would close it, at the cost of an amendment to `Store`.
- **Performance**: `read_items` relies on `records("arbitre", "item")`, which rebuilds the category at each call (existing debt, frame "Dette"). Acceptable for hundreds of items; ST-A1 adds no index.
- **Bounded context**: `source` layout, `TextIndex`, `presence`, memory layouts are not created here (F-4). ST-34 provides `SourceFreshness` from its own layout.
- **CI files**: never under `crates/` in CI-1; no `*-st01-*` file modified.

## Detected anti-patterns (impacting debt)

| Anti-pattern | Location | Impact | Recommendation |
|---|---|---|---|
| Full category rebuild per `records()` | `arbitre-sqlite` | every pile view reads all items | Work around (frame decision); measure later |
| Check 7 "same actions everywhere" | `tests/conformance.rs` | contradicts RG-25.12 | Fixed by A-2 in PR 2 |
| `ActionDescriptor` built by struct literal everywhere | foundation, fake, test | each new field touches every literal | Accept; no builder (YAGNI) |
