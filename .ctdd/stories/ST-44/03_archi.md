# Architectural framing — ST-44: Pilot actions on gestures and return to the session

Sources: `02_specs.md` (RG-ST44-*, D-1 to D-10), `01b_ux.md`, `.ctdd/cadre/03_archi.md` "Extension du 2026-12-05", code at `0bc8d33`. Descriptive: the plan decides the how.

## Codebase scope

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/core` (`module`, `item`, `graph`, `ports`, `catalog`) | frozen: `Context.caller`, `ModuleStore::apply_items`, `check_pilot`, `playable`, `Repo`, `ActionDescriptor.pilot_only` | consumed as is | none (no amendment) |
| `crates/agents` | pure gesture rules (`gesture`, `key`, `report`, `refusal`, `settings`) | pilot-action rules, reading, field codecs | create `pilot.rs`, `reply.rs`; add error ids to `refusal.rs`; `settings.rs` gains the list validator |
| `crates/cli/src/wiring/agents.rs` | the `Module` impl, deposit, report, lists | actions registered, redeposit branch, list columns | extend (two child files so it does not pass 1100 lines) |
| `crates/cli/tests` | acceptance on a real temporary git repository (`agents_deposit.rs`) | acceptance of the new actions | add `agents_pilot.rs`, `agents_reply.rs` |
| `crates/sources` | `Git` adapter of `Repo` | consumed as is (`head`, `tracked_clean`) | none |

```
crates/agents/src/pilot.rs        grant/revoke/send-back/done decisions, stale reasons, field codecs, settings list
crates/agents/src/reply.rs        identity rule, reading (state table), `next` lines, outcome decode
crates/agents/tests/{pilot,reply}.rs   pure rules, proptests, literal vectors
crates/cli/src/wiring/agents.rs   registers the new descriptors; deposit replay branch (redeposit)
crates/cli/src/wiring/agents_pilot.rs   the five pilot actions + `resolve` (I/O sequencing)
crates/cli/src/wiring/agents_reply.rs   the `agents.reply` action
crates/cli/tests/agents_pilot.rs, agents_reply.rs
```
No new crate, no new dependency, no CI graph change (`scripts/lib/graph.py` unchanged: both crates exist).

## Existing patterns to respect

| Pattern | Where | Notes |
|---|---|---|
| Pure rules in `arbitre-agents`, thin I/O sequencing in `wiring/` | ST-33 | same split; the wiring reads, calls a pure function, writes |
| Child wiring files through `#[path]` | `wiring/arbitre.rs` (`arbitre_item.rs`, `arbitre_pilot.rs`) | `#[path = "agents_pilot.rs"] mod pilot;` inside `agents.rs`; `Agents<R>`'s private field is visible to the child modules |
| `pilot_only` actions built by a helper | `arbitre_pilot.rs` `pilot(a)` | same one-line constructor; the dispatcher gate is `check_pilot` (not re-implemented) |
| One atomic `apply_items` for item ops and own records | `deposit`, `report` | send-back = `SetRecipient` + two own-field writes in one apply |
| Refusal that writes before returning `Err` | `Agents::refuse` (ST-33) | accepted by conformance checks 3 to 5; used only for the stale notice of the go (RG-ST44-1.1 step 7) |
| Field text empty = absent; canonical JSON for structured fields | extension record | add-only fields `authorized`, `stale`, `sent_back` |
| Error ids as stable `snake_case`, add-only, listed in `CONTRIBUTING.md` | ST-33 | new: `gesture_unknown`, `gesture_not_authorizable`, `gesture_not_playable`, `gesture_changed`, `gesture_revision_stale`, `gesture_executing`, `gesture_not_sent_back`, `gesture_note_invalid` (`settings_invalid` reused) |
| Ports as `LocalBoxFuture`, `SimRepo` for unit tests, real git for acceptance | ST-33 P-2 | same |

## Interfaces

New, in `arbitre-agents` (no I/O, no port):

```
pilot.rs
  Facts{ item: &Item, ext: &Extension, playable: bool, blockers: Vec<String> }      // read by the wiring
  Extension{ form, fingerprint, revision, authorized?, stale?, sent_back?, executing?, last_outcome? }  // decode of the text fields
  grant(&Facts, input_fingerprint, copy: CopyState, now) -> Result<GrantOutcome{Changed|Unchanged}, Refusal | StaleNotice>
  revoke(&Facts) / send_back(&Facts, note) / done(&Facts) -> Result<Decision, Refusal>
  CopyState = Conforming | HeadMoved{seen} | TrackedModified | Missing         // from (head, tracked_clean, revision)
  conform(revision, head: Result<String, PortError>, clean: bool) -> Result<CopyState, Unreadable>   // shared with ST-37
  encode/decode of authorized, stale, sent_back
  validate_targets(&[String]) -> Result<Vec<String>, Refusal>                        // settings set
reply.rs
  allowed(&Carrier{session, tool, copy}, &Reader{caller, tool, copy}) -> bool        // strip_control equality
  reading(&Facts, copy: Option<CopyState>) -> Reading{state, facts…, next, warnings}  // the first-match table
  decode_outcome(&str) -> Result<Outcome, ()>
```
In `wiring/agents_pilot.rs` and `agents_reply.rs`: actions `agents.gesture.grant|revoke|send-back|done` and `agents.settings.set` (all `pilot_only`), `agents.gesture.resolve`, `agents.reply`. `Agents<R: Repo>` is unchanged (still takes the git adapter).

Sequences:
- **grant**: read item, extension, items, edges (reads) → pure checks 1 to 6 → `Repo::head` and `tracked_clean` (external I/O, **outside** any write; only for an authorize gesture that reached step 7) → pure `grant` → one `apply` of the own fields. On `HeadMoved`/`TrackedModified`/`Missing`: one `apply` of the `stale` field (clear `authorized`) then return the refusal. No item op.
- **send-back**: reads → pure check → one `apply_items` (`SetRecipient agent` + `sent_back` + cleared `authorized`).
- **done / resolve**: reads → pure check → `apply_items(SetStatus done)`.
- **reply**: reads only (`items`, `edges`, `records("gesture")`) → `allowed` → pure `reading`; the copy is read via `Repo` only when the table reaches row 7 or 8. No write.
- **redeposit** (in `deposit`'s replay branch for form `authorize`): `Repo::head` → equal to the stored revision: ST-33 replay unchanged; otherwise `facts`, `seal`, then one `apply_items` (missing edges) with the rewritten fields and cleared `authorized`/`stale`.

## Data layout (module namespace `agents`; extension `agents/gesture/<id>`)

| Field | Content | Written by | Read by |
|---|---|---|---|
| `authorized` | `{"fingerprint","at"}`; empty = none | ST-44 grant; cleared by revoke, send-back, redeposit | reply, ST-37 (take), ST-36 (display) |
| `stale` | `{"reason","seen_head","at"}`; empty = none | ST-44 grant refusal (and ST-37 at the take, same writer function) | reply |
| `sent_back` | `{"note","at"}` | ST-44 send-back | reply |
| `executing` | `{"started"}` | ST-37 | reply, ST-44 guards |
| `last_outcome` | `{"result","at","copy_changed"}` | ST-37 | reply |
| `agents/settings/pilot.critical_targets` | canonical JSON list | ST-44 `settings set` | ST-33 deposit |

The answer to a decision is the foundation's `Item.chosen`, not an extension field. All new fields are add-only (R-7 of ST-33 plan). Records written to `refusal` by the deposit are untouched.

## Decisions taken (architect, minor; each reversible)

1. **Pure decision, impure sequencing, as ST-33.** `grant` takes the copy state as a value so the order of checks is tested without git; the wiring is the only place that calls `Repo`.
2. **`conform` and the stale writer live in `pilot.rs` and are `pub`** so ST-37 reuses them at the take (RG-25.2). ST-37 may call them; it must not copy them.
3. **List columns** `authorization` (`yes`/`no`), `stale` (reason or absent) and `to` are added to `agents.gesture.list` from stored fields only (no git on the pilot-side list). The stack and the go screen (ST-36) read these.
4. **Two child wiring files** rather than a bigger `agents.rs` (839 lines now). `#[path]` as the foundation does.
5. **`agents.reply` reads the copy only when it must** (row 7 or 8, form `authorize`). One `head` and one `status` call; a failure keeps the stored state and adds a warning.
6. **No lock on grant.** `apply` is field-level last-writer-wins; two identical concurrent grants write identical fields. A concurrent grant and send-back may leave `authorized` on an agent-addressed gesture: the reading's row 4 precedes row 8 and ST-37's take checks `recipient = pilot`. `ponytail:` single machine; a store-level compare-and-set when the interface and a CLI action can race harder.
7. **Reading rows are data, not code paths scattered in the wiring**: one `match`-free first-match function in `reply.rs`, so INV-ST44-4 is checked by a table test.
8. **Redeposit trigger is the head only** (D-10). The stored key already contains scope, target, objects, so any other content change is another gesture.

## DDD classification

| Component | Zone | C-TDD rigor |
|---|---|---|
| `pilot.rs` (grant order of checks, stale reasons, authorization lifecycle) | Core (security of the go) | Full; mutation catch-up later; properties |
| `reply.rs` (identity rule, reading table) | Core (PROP-33) | Full; properties |
| Field codecs, settings list validator | Supporting | Std (in `pilot.rs`, covered by Full rigor as the file's zone is the strictest) |
| `wiring/agents_pilot.rs`, `agents_reply.rs`, `agents.rs` changes | Supporting | Std, acceptance through the CLI on a real git repository |
| `crates/sources` | Generic | untouched |

## Constraints

- **Frozen contract** (`CONTRIBUTING.md`): no change to `ActionDescriptor`, `Context`, `ModuleStore`, `Item*`. The five pilot actions use the existing `pilot_only` flag; the conformance's pilot-only list (`arbitre.test.pilot-actions`) picks them up from the catalogue. Check 7 (`GUI \ pilot_only ⊆ CLI ⊆ MCP`) is satisfied by construction; the GUI surface of the conformance is ST-35's.
- **Conformance checks 3 to 5**: `agents.reply` writes nothing; the stale-notice refusal writes only the module's own namespace and is deterministic under `ARBITRE_TEST_NOW`.
- **Threat model**: the reader identity is declared, not proven; this story states the residual risk (AC-4.4) and adds no cryptographic claim.
- **Minimal conformance inputs**: every new action must be a deterministic refusal or success with its minimal input (relative `--copy` is refused before git, as in ST-33 R-2).
- **Collisions**: `crates/cli/src/wiring/agents.rs` (lane A only, sequential), `CONTRIBUTING.md` (error ids, glossary rows: add-only), ST-36 reads the action names and the list columns; ST-37 reads `conform`, the stale writer and the field contract.
- **No network**; `Git` shells out with an argument vector (ST-33 P-5).

## Anti-patterns detected

| Anti-pattern | Localisation | Impact | Recommendation |
|---|---|---|---|
| `agents.rs` is already 839 lines | `wiring/agents.rs` | adding six actions there would pass 1100 | child files (decision 4) |
| Replay path reads no copy facts | `Agents::deposit` | the stale revision cannot refreeze | the head check of RG-ST44-3.6 |
| Fingerprint is a long canonical string, not a hash | ST-33 D-3 | the interface passes it back verbatim | accepted; ST-36 may hash for display |
| Foundation `item.done` unaware of gesture guards | `arbitre_pilot.rs` | RG-25.8 for "fait" | D-7, Q2 |
