# Architectural framing — ST-33: Gesture deposit

Sources: `02_specs.md`, `01b_ux.md`, `.ctdd/cadre/03_archi.md` "Extension du 2026-12-05", code at `cedf4dc`. Descriptive: the plan decides the how.

## Codebase scope

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/core` (`item`, `module`, `ports`, `sim_ports`) | items, `ModuleStore::apply_items`, `Context.caller`, `Repo` + `SimRepo` | consumed as is | none (frozen) |
| `crates/agents` (**new**, `arbitre-agents`) | pure rules of gestures | forms, categories, objects, keys, report, refusal and settings records | create |
| `crates/sources` (**new**, `arbitre-sources`) | native adapters of core ports | `git.rs`: `Repo` by the git CLI | create |
| `crates/cli` | CLI, `modules.rs`, `wiring/` | `wiring/agents.rs` (the `Module` impl), one line in `modules.rs`, two lines in `Cargo.toml` | extend |
| `scripts/lib/graph.py` | crate edge table (`ALLOWED`) | **a workspace crate missing from the table fails `30-st01-graph.sh`** | `ci-change` PR, see Constraints |

```
crates/agents/src/{lib.rs, key.rs, gesture.rs, report.rs, refusal.rs, settings.rs}
crates/agents/tests/            property + acceptance tests of the pure rules
crates/sources/src/{lib.rs, git.rs}
crates/sources/tests/git.rs     contract on a real temporary repository
crates/cli/src/wiring/agents.rs the Module<S> impl (actions, I/O sequencing)
crates/cli/tests/               acceptance through the CLI (+ `tests/support` conformance run)
```

## Existing patterns to respect

| Pattern | Where | Notes |
|---|---|---|
| Pure crate + thin `Module` impl in `wiring/` | `arbitre-diff` + `wiring/diff.rs` | same split: all rules in `arbitre-agents`, the wiring only reads, sequences and writes |
| One line per module | `modules.rs` `all()` | `Box::new(agents::Agents::new(arbitre_sources::git::Git))`; the module is constructed with its adapter (a module never imports `arbitre-sources`, it receives a `Repo`) |
| Namespaced records through `ModuleStore` | `module.rs` | module id `agents`; only own namespace + items via `apply_items` |
| Canonical encoding for deterministic ids | `edge_id` (`encode([name, from, to])`) | reused for keys |
| Ports as `LocalBoxFuture` with `sim` simulators | `ports.rs`, `sim_ports.rs` | `Repo` and `SimRepo` unchanged |
| Error ids as `snake_case` refusals | `ActionError::refusal` | new ids in the UX table, added to the `CONTRIBUTING.md` list (add-only) |

## Interfaces

New, in `arbitre-agents` (no I/O, no port):

```
parse/validate (pure):  Deposit{form, title, content, scope?, target?, objects, recipient?, category?,
                                unblocks, tool, chantier?, repo, copy, rel_dir, revision?}  +  Facts{copy: CopyFacts, settings: Settings, caller}
                        -> Result<Gesture, Refusal>            // RG-ST33-1.3, 3.x, 4.x, 5.3, 6.x
Refusal { id: &'static str, field: String, reason: String }    // maps to ActionError::refusal + data.field
deposit_key(&Gesture) -> String   // canonical encoding; gesture_id(&key) -> String (16 hex, see Decisions)
report: points -> normalized identity, ids, ops             // RG-ST33-2.x
strip_control(&str) -> String
Settings::read(records) -> Settings{critical_targets, engaging_operations}   // absent = empty
```

In `arbitre-sources`: `Git` implements `arbitre_core::Repo`. In `crates/cli/src/wiring/agents.rs`, `Agents<R: Repo>` implements `Module<S>`: actions `agents.gesture.authorize|by-hand|decide`, `agents.report`, `agents.gesture.list`, `agents.refusal.list`; `revalidate` returns the gestures whose extension no longer decodes (`Problem`).

Deposit sequence (the only flow): read settings and the existing item (reads) → `Repo::head` + `tracked_clean` (external I/O, **outside** any write) → pure validate → on refusal: write `agents/refusal` record, return the refusal; on success: one `apply_items` = `Create` + `AddEdge`* + own records. Nothing external happens between `apply_items`'s read and write.

## Data layout (module namespace `agents`)

| Record | Fields | Written by |
|---|---|---|
| item `arbitre/item/<id>` | foundation shape; creator `agents`; type `gesture` or `pending_decision` | `apply_items` |
| `agents/gesture/<id>` | `form`, `key`, `tool`, `session`, `chantier`, `repo`, `copy`, `revision`, `rel_dir`, `verified` (`0`), `category`, `command`, `scope`, `target`, `objects`, `steps`, `address`, `address_dropped`, `question`, `fingerprint`, `deposited_at` | same transaction |
| `agents/refusal/<id>` | `at`, `depositor`, `title`, `error_id`, `field`, `reason` | the module on refusal; `<id>` = id of (deposit key + error id) |
| `agents/settings/pilot` | `critical_targets`, `engaging_operations` (canonical-JSON lists) | **read-only here**; written by ST-44's `pilot_only` action; tests write it through the store view |

Lists are canonical-JSON `Value`s. `ponytail:` refusal records never expire; a prune action comes with ST-39 cleanup.

## Decisions taken (architect, minor; each reversible)

1. **Deterministic ids without a hash dependency.** `key = encode(canonical tuple)` is stored in the extension; `id = 16 hex of FNV-1a-64(key)` (about 15 lines in `key.rs`, with the `ponytail:` ceiling: not collision-proof). A hit on an existing id whose stored `key` differs is a refusal `gesture_key_collision`, never a silent merge. `sha2` arrives with PR 2 (A-7) and is not a dependency of this story. Alternative rejected: the full encoded key as id (up to 500 characters in every edge id).
2. **No signal in this story.** Specs D-4 and RG-1.6 planned refusal records plus a signal from the CLI wiring. A module only receives `Context`, not the raw store `signals::deposit` needs, and the signal would be consumed by the agent's own retry. So alerts are the `agents/refusal` records, listed by `arbitre agents refusal list` (and later read by ST-06). The "address dropped" warning is the extension field `address_dropped` and the success output line. Amends RG-ST33-1.6, 3.2, UX-3 (recorded in the spec amendments below). Nothing touches `main.rs`.
3. **Module impl in `wiring/agents.rs`, rules in `arbitre-agents`**, as for `diff`; `arbitre-agents` depends on `arbitre-core` only (cadre rule: a module crate never reaches `arbitre-sources` or `arbitre-sqlite`).
4. **Concurrency.** Two deposits of one key pass `apply_items`' read together and both write the same record ids: the changes are field-identical, so one item remains (merge by record). Only the `already deposited` message is best-effort (`ponytail:` in the code). Edges likewise have deterministic ids.
5. **Git adapter surface.** `Git` implements every `Repo` method (the trait forces it): `head`, `tracked_clean`, `is_ancestor`, `default_branch`, `worktree_*`, `fingerprints`, `on_protected_branch`. ST-33 contract-tests only those it uses; the rest return `PortError::Failed("not implemented, ST-38a")` with a `ponytail:` comment and the upgrade story named (ST-38a worktrees, ST-42 fingerprints).
6. **`arbitre-agents` is std** (native crate per the cadre), not in the browser list; no `#![no_std]`, no wasm32 check. `ponytail:` a wasm `arbitre-agents-core` split when the phone shows gestures.

## DDD classification

| Component | Zone | C-TDD rigor |
|---|---|---|
| Form, category, scope, object, title, key rules (`gesture.rs`, `key.rs`) | Core | Full (mutation catch-up later), properties |
| Report identity and ids (`report.rs`) | Core | Full |
| Refusal and settings records | Supporting | Std |
| `wiring/agents.rs` sequencing | Supporting | Std, acceptance tests through the CLI |
| `git.rs` adapter | Generic | contract tests on a real temporary repository |

`zones.toml` of the story: `crates/agents/src/{gesture,key,report}.rs` Full (default); `Std = ["crates/agents/src/refusal.rs", "crates/agents/src/settings.rs", "crates/cli/src/wiring/agents.rs"]`; `Gen = ["crates/sources/**"]`.

## Dependencies

| Dependency | Type | Coupling |
|---|---|---|
| `arbitre-core` | internal | `item`, `module`, `Repo`, `value` (`encode`) |
| git CLI | external | fixed argument vectors via `std::process::Command`, `git -C <copy>`, no shell |
| `arbitre-sources` → `arbitre` (cli) only | internal | injected at `modules.rs`, never from `arbitre-agents` |

No new external crate. `arbitre-agents` and `arbitre-sources` use `arbitre-core` only; test-only dev-dependencies already in the workspace (`proptest`; a temporary directory through `std::env::temp_dir` and a unique name, no `tempfile`).

## Constraints and limits

- **CI edge table (blocking for the code PR).** `scripts/lib/graph.py` `ALLOWED` must list `arbitre-agents: {core}`, `arbitre-sources: {core}` and add both to `arbitre`'s set; without it `30-st01-graph.sh` fails ("workspace crate missing from the allowed table"). Frozen-contract rules forbid editing it from a code PR, so it is a `ci-change` PR (label by Quentin). Either CI-1 already carries these rows when it merges (to check at the start of planning), or a dedicated `CI-33` is added; in both cases it merges **before** the code PR is ready. Tests meanwhile run locally with the table patched in the working tree only.
- **Cargo.toml ordering (F-10).** One line per crate in `crates/cli/Cargo.toml`, alphabetical; the later merge rebases; `Cargo.lock` follows CONTRIBUTING's rule.
- **Conformance.** The module is run by the generic conformance test; `Env` must give the agents module a `SimRepo`-like adapter: the module is built with `Agents::new(repo)`, and the test build injects `SimRepo` (cfg `test-actions`/`sim`), so no real git is needed there. Writing a refusal record and returning `Err` must be accepted by checks 3 to 5 (writes confined to `agents`, same result across surfaces): to verify in the skeleton.
- **No external I/O inside a write**, and no network.
- **Item id vs foundation:** `Create` refuses an existing id, so existence is read first (RG-ST33-1.7); never rely on the foundation error for idempotency.
- **Backward compatibility:** no frozen type changes; new error ids are add-only.

## Anti-patterns and debt that touch this story

| Item | Impact | Recommendation |
|---|---|---|
| `apply_items` is read-validate-write, not one SQLite transaction | racing identical deposits | accepted, decision 4 |
| `records(module, category)` rereads the whole category | `agents/refusal` and `gesture` lists grow without prune | bounded by `ponytail:` prune at ST-39; fine for hundreds |
| `signals::deposit` lives in the cli crate, unusable by modules | no signal from a module | decision 2; a core-level signal port belongs to a foundation amendment, not here |

## Spec amendments carried by this document

- RG-ST33-1.6: remove "a signal"; alerts = `agents/refusal` records + `arbitre agents refusal list`.
- RG-ST33-3.2: the dropped-address alert = field `address_dropped` + success-line warning, no signal.
- UX-3 becomes: every refusal appears in `arbitre agents refusal list` with title and reason.
- RG-ST33-1.7: id = FNV-based hex of the stored key; key collision refused (`gesture_key_collision`).
- CONFLIT-ST33-1 resolution reads: durable records only.
