# Functional specifications — ST-A1: Foundation amendment — item, edges, pilot, caller identity, shared ports

## Traceability
- Source: `.ctdd/stories/ST-A1/01_story.md` (US-1 to US-13); frame rules `.ctdd/cadre/02_specs.md` SPEC-US-19 (RG-19.1 to 19.10), RG-6.1, 6.2, 20.7, 21.1, 21.10, 25.12; frame archi `.ctdd/cadre/03_archi.md` "Extension du 2026-12-05"; plan `.ctdd/cadre/04_plan.md` v4.1 § ST-A1.
- Codebase read at `cf1cd60`: `crates/core/src/{module,catalog,error,store}.rs`, `crates/cli/src/wiring/arbitre.rs`, `crates/cli/tests/{conformance.rs,support/}`, `scripts/lib/graph.py`.
- Date: 2026-12-05.
- Status: DRAFT v2 (Q1 open, Q2 closed; DA iteration 1 folded: F-1 to F-8).
- Rule ids: `RG-STA1-n.m` (n = US). Frame rule in brackets.

## Domain glossary

| Term | Definition |
|---|---|
| item | Record `arbitre/item/<id>`: the common shape of RG-19.1. The derived-status type is named `ItemStatus` in code (`Status` is taken by the merge projection) [DA F-2]. |
| stored status | `active`, `done`, `deleted`; the only status ever written. |
| status | stored status, or `unknown` derived for an active item read from a source not read in time. |
| creator | `<module id>`, `user`, `arbitre`, or `source:<id>`; set at creation, never changed. |
| actor | who asks for an item operation: `Module(id)`, `Source(id)`, `Pilot`, `Foundation`. Not stored; given by the caller of the operation. |
| edge | Record `arbitre/edge/<H(name, from, to)>`: `name`, `from`, `to`, `retired`, `retired_by`. V1 foundation name: `blocks`. |
| active blocker of e | `b` with a non-retired edge `b blocks e` and stored status `active` (unknown included). |
| loop | strongly connected component of non-retired `blocks` edges of size ≥ 2, or a self-edge. |
| work item | item whose type is not `knowledge`. |
| source freshness | `{last_ok, last_attempt_failed, max_age, removed}` for one source, given as an input (layout in ST-34). |
| caller | `Context.caller`: the non-empty value of `ARBITRE_SESSION`, or none. Opaque. |
| pilot-only action | descriptor flag `pilot_only`; offered by the GUI surface only. |
| interface user | author `UiUser`; produced only by the GUI surface. |
| setting | field `<owner>.<name>` of `arbitre/settings`, value a canonical-JSON `Value`. |

## Decided inputs from lane P (ST-05) and the human (2026-12-05)

| # | Input | Decision | Rule |
|---|---|---|---|
| D-1 | Update title, type, due (A1-R1) | `ItemOp::Update { id, title?, type?, due? (set / clear) }` replaces `SetTitle`, `SetDue` and adds the type change; validated by `valid(e)` on the resulting item (dated without due refused); allowed under `may_edit` (RG-STA1-6.2). ST-05 asked "any module for `user` items": narrowed to `via` (the creating module) on purpose, the pilot may always. | 1.7 |
| D-2 | Conformance 3/4 accept item writes (A1-R2) | Already decided (DA F-1). | 7.3 |
| D-3 | Item ids stable across store copies (A1-R3) | A `Create` with no explicit id gets `encode([device, hlc of the call])`, the clock read taken once by `apply_items`; no hash (the `sha2` arrives in PR 2). Same call on two copies with the same clock gives the same id. Recommendation; the skeleton checks the clock is readable before the write. | 1.8 |
| D-4 | Creation order (A1-R4) | `Item.created`: HLC stamp of the first write of the record (read from the projection); `items()` returns creation order, ties by id. | 1.9 |
| D-5 | Closure refusal distinguishable (A1-R5) | Refusal id `actor_forbidden`, message names the creator; callers match the id. | 6.1, 6.2 |
| D-6 | done → active (A1-R6; human decision) | Allowed under the closing rule plus `Pilot`; `deleted` is final (refusal `status_final`). Foundation pilot action `arbitre.item.reopen` added to PR 2 (T-9). | 6.1, 9.5 |
| D-7 | done → deleted (ST-05 finding) | Allowed (same closing rule); `deleted` stays final. | 6.1 |
| D-8 | Generated item ids (ST-05 finding) | `<8 hex of FNV-1a(seed, n)>-<seed>-<n>`: distinct from the first characters, still a function of device, clock and op index (D-3). Replaces `<seed>-<n>`. | 1.8 |
| D-9 | Update of a done item (ST-05 finding) | The **module** owns the policy: core `Update` checks who (`may_edit`) and validity, never the status; a done item stays editable by its creator and the pilot (reopen exists). | 1.7, 6.2 |

## Specifications per user story

### SPEC-US-1: One item shape, origin visible
**Ref:** US-1.

**RG-STA1-1.1: Item validity** `@Invariant` [RG-19.1, RG-6.1, K-12]
- **Ref AC:** [US-1/AC-1.1], [US-1/AC-1.2], [US-1/AC-1.4]
- **Pre:** an `ItemOp::Create` or an op that changes title, type or due date.
- **Post:** the stored item satisfies `valid(e)`.
- **Formal:** `valid(e) ⇔ title ≠ "" (after trim) ∧ type ∈ {gesture, pending_decision, dated_commitment, knowledge} ∧ status ∈ {active, done, deleted} ∧ recipient ∈ {pilot, agent} ∧ (type = dated_commitment → due set) ∧ creator ∈ build_modules ∪ {user, arbitre} ∪ {source:<id> : id non-empty name segment}`. Default recipient: `pilot`. New items are `active`.
- **Errors:** empty title → refusal `item_invalid`; unknown type, recipient or status → refusal `item_invalid`; dated commitment without due date (create, type change, due removal) → refusal `item_invalid`; creator missing or unknown → refusal `creator_invalid`.

**RG-STA1-1.2: A module creates in its own name** `@Invariant`
- **Ref AC:** [US-1/AC-1.3]
- **Formal:** through a module's store view, `Create.creator ∈ {Self, User}`; `Self` resolves to the view's module id. No op can name another module as creator. The foundation creates with `arbitre`; `source:<id>` is reachable only through the source path (ST-34).
- **Errors:** not expressible (type level); compile-fail doc test.

**RG-STA1-1.3: Creator exposed** `@Invariant` [RG-19.2]
- **Ref AC:** [US-1/AC-1.5]
- **Formal:** every item output of the foundation's `item` actions (human and JSON) contains `creator`.

**RG-STA1-1.4: One work predicate** `@Invariant` [CONFLIT-28, K-13]
- **Ref AC:** [US-1/AC-1.6]
- **Formal:** `is_work(e) ⇔ type(e) ≠ knowledge`; `playable`, `unblocks`, `unblocks_direct` and the item list of the pile filter through it.

**RG-STA1-1.5: Extension under the same id** `@Invariant` [RG-5.3]
- **Ref AC:** [US-1/AC-1.7]
- **Formal:** a module writes only `<module>/<category>/<id>` through its view; reading `arbitre/item` and `arbitre/edge` is allowed to every module, writing them only by `ItemOp`.
- **Errors:** an op on an unknown item id → refusal `item_not_found`.

**RG-STA1-1.6: Ill-formed stored records are skipped, not fatal** `@Invariant` [DA F-5]
- **Formal:** `read_items` / `read_edges` decode every record of `arbitre/item` / `arbitre/edge`; a record that cannot be decoded (missing or blank title, unknown type, status or recipient, non-JSON field, edge without `from` or `to`) is left out of the returned sets and listed in a `bad_records` list (record id, reason). Validity of the creator against the build is checked at write only: an item whose creator module left the build still decodes and still blocks (RG-STA1-3.3). `arbitre.item.list` and `show` print `bad_records`; no call fails because of one bad record.

**RG-STA1-1.7: Update op** `@Invariant` [D-1]
- **Formal:** `Update{id, title?, type?, due?}` applies the given fields to a working copy and validates `valid(copy)`; `may_edit` applies; same values: success, no write. Errors: `item_invalid`, `actor_forbidden`, `item_not_found`.

**RG-STA1-1.8: Stable ids** `@Invariant` [D-3]
- **Formal:** `Create` without explicit id: id = `encode([device, hlc])` of the creating call; two store copies running the same call at the same clock produce the same id (conformance checks 5 and 7).

**RG-STA1-1.9: Creation order** `@Invariant` [D-4]
- **Formal:** `Item.created` = stamp of the record's first write; `items()` is sorted by `(created, id)`.

#### Case matrix — US-1

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 1 | Gesture by agents | Nominal | Create gesture, creator Self, view `agents` | — | creator `agents`, active, recipient pilot | 1.1, 1.2 |
| 2 | Empty title | Error | title `"  "` | — | `item_invalid`, nothing written | 1.1 |
| 3 | Dated without due | Error | type dated_commitment | — | `item_invalid` | 1.1 |
| 4 | Remove due of dated | Error | Update(due: clear) | dated item | `item_invalid` | 1.1 |
| 5 | Creator unknown | Error | creator `ghost` (foundation path) | build without `ghost` | `creator_invalid` | 1.1 |
| 6 | On behalf of user | Nominal | creator User, view `plan` | — | creator `user` | 1.2 |
| 7 | List shows creator | Nominal | `item list --json` | 1 item | `creator` present | 1.3 |
| 8 | Knowledge not work | Edge | knowledge item active | — | absent from playable; `is_work` false | 1.4 |
| 9 | Unknown id | Error | SetStatus on `x` | no `x` | `item_not_found` | 1.5 |
| 10 | Bad stored record | Error | record with title `""` and a good one | store | good one listed, bad one in `bad_records`, call succeeds | 1.6 |
| 11 | Creator left the build | Edge | item of removed module blocks B | build without it | item decoded, B not playable | 1.6, 3.3 |

### SPEC-US-2: Playable, unblocks, loops
**Ref:** US-2.

**RG-STA1-2.1: Playable** `@Invariant` [RG-19.3; INV-87]
- **Ref AC:** [US-2/AC-2.1], [US-2/AC-2.2]
- **Formal:** `playable(e) ⇔ is_work(e) ∧ stored(e) = active ∧ active_blockers(e) = ∅ ∧ e ∉ ⋃ loops`. Edges to or from an id absent from the item set are ignored.

**RG-STA1-2.2: Unblocks** `@Invariant` [RG-19.4; INV-88]
- **Ref AC:** [US-2/AC-2.3]
- **Formal:** `unblocks(e) = |{x ≠ e : stored(x) = active ∧ e →⁺ x}|` over non-retired `blocks` edges restricted to active work items; `unblocks_direct(e) = |{x active work : e blocks x, not retired}|`. Parent never counts.

**RG-STA1-2.3: Loops** `@Invariant` [RG-19.5, AMB-23; INV-89]
- **Ref AC:** [US-2/AC-2.4]
- **Formal:** `cycles(edges)` returns every loop (sorted, deterministic). A local `AddEdge(from, to)` is refused if `to = from` or `from` is reachable from `to`. Accepted loops (merge, source path) make their members not playable; nothing deleted.
- **Also:** `RestoreEdge` of a retired edge by a non-source actor is a local `AddEdge` for this rule: refused with `edge_loop` if it would close a loop [DA F-4].
- **Errors:** local edge closing a loop (add or restore) → refusal `edge_loop`, nothing written.

**RG-STA1-2.4: Edge endpoints** `@Invariant` [RG-19.3, RG-35.1]
- **Ref AC:** [US-2/AC-2.5], [US-2/AC-2.7]
- **Formal:** local `AddEdge` requires both ends to exist and neither to be `knowledge`; the edge id is `H(name, from, to)` (same edge asserted twice = one record).
- **Errors:** unknown end → `item_not_found`; knowledge end → `edge_invalid`; name other than `blocks` through an `ItemOp` → `edge_invalid`.

**RG-STA1-2.5: Order independence** `@Invariant`
- **Ref AC:** [US-2/AC-2.6]
- **Formal:** `playable`, `unblocks`, `unblocks_direct`, `cycles` are functions of the sets of items and edges; any permutation of the input gives the same result (property test).

#### Case matrix — US-2

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 1 | Chain | Nominal | A→B→C active | — | unblocks(A)=2, direct 1 | 2.2 |
| 2 | Diamond | Edge | A→B, A→C, B→D, C→D | active | unblocks(A)=3 | 2.2 |
| 3 | Blocker done | Edge | A done, A→B | — | B playable | 2.1 |
| 4 | Two blockers, one done | Edge | A done, D active, A→B, D→B | — | B not playable | 2.1 |
| 5 | Local loop | Error | AddEdge B→A | A→B | `edge_loop` | 2.3 |
| 6 | Self edge | Error | AddEdge A→A | — | `edge_loop` | 2.3 |
| 12 | Restore closes a loop | Error | restore B→A | A→B active, B→A retired | `edge_loop`, edge stays retired | 2.3 |
| 7 | Received loop | Edge | A→B, B→A in the set | — | both not playable, `cycles` = [[A,B]] | 2.3 |
| 8 | Dangling edge | Edge | A→Z, Z absent | — | A playable logic unaffected; Z ignored | 2.1 |
| 9 | Knowledge end | Error | AddEdge K→A | K knowledge | `edge_invalid` | 2.4 |
| 10 | Retired edge | Edge | A→B retired, A active | — | B playable | 2.1 |
| 11 | Permutation | Edge | shuffled input | any | same results | 2.5 |

### SPEC-US-3: Parents and disabled modules
**Ref:** US-3.

**RG-STA1-3.1: Parent depth 1** `@Invariant` [RG-19.7; INV-154]
- **Ref AC:** [US-3/AC-3.1], [US-3/AC-3.2]
- **Formal:** `SetParent(e, p)` requires `p` exists, `p ≠ e`, `parent(p) = none` and `e` has no children. `parent` is never read by `playable` nor `unblocks`.
- **Errors:** any violated condition → refusal `parent_invalid`.

**RG-STA1-3.2: Parent may be done** `@Invariant` [RG-19.7]
- **Ref AC:** [US-3/AC-3.3]
- **Formal:** `parents_to_confirm(items) = {p : stored(p) = active ∧ ∃ child ∧ ∀ child c not deleted : stored(c) = done}`. No op changes `p` on its own. The question item is created by its owner (planning, RG-13.7).

**RG-STA1-3.3: Graph ignores enabled state** `@Invariant` [RG-19.6, AMB-24; INV-90]
- **Ref AC:** [US-3/AC-3.4]
- **Formal:** the graph functions take every item and edge regardless of module state; disabling a module writes nothing to `arbitre/item` or `arbitre/edge`.

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 1 | Grandparent | Error | SetParent(L, P) | P has a parent | `parent_invalid` | 3.1 |
| 2 | Parent of a parent | Error | SetParent(P, Q) | P has children | `parent_invalid` | 3.1 |
| 3 | Last child done | Nominal | C done | only active child of P | P in `parents_to_confirm`, P active | 3.2 |
| 4 | Deleted child ignored | Edge | C1 done, C2 deleted | — | P listed | 3.2 |
| 5 | Disable creator | Edge | `module disable fake-a` | fake-a item blocks B | B not playable; item kept | 3.3 |

### SPEC-US-4: Unknown, derived
**Ref:** US-4.

**RG-STA1-4.1: Derived status** `@Property` [RG-19.10, AMB-25; PROP-49]
- **Ref AC:** [US-4/AC-4.1] to [US-4/AC-4.4]
- **External state:** freshness of the item's source, current time.
- **Simulator:** a freshness value built by the test and a `SimClock` (no store needed: the function is pure).
- **Formal:** `status(e, fresh?, now) = unknown ⇔ stored(e) = active ∧ creator(e) = source:s ∧ fresh(s) given ∧ (removed ∨ last_attempt_failed ∨ now − last_ok > max_age ∨ last_ok absent)`; else `stored(e)`. A source item with no freshness given is `unknown`. `unknown` items stay active for `playable` (they block). Never written.
- **Errors:** none (total function).

| # | Case | Type | Input | Expected |
|---|---|---|---|---|
| 1 | Fresh | Nominal | last_ok = now − 1 min, max 10 min | stored status |
| 2 | Too old | Edge | now − last_ok = max + 1 ms | unknown |
| 3 | Exactly max | Edge | now − last_ok = max | stored status |
| 4 | Last attempt failed | Error | failed | unknown |
| 5 | Removed | Edge | removed | unknown |
| 6 | Done source item, stale | Edge | stored done | done |
| 7 | Not a source item | Edge | creator `plan` | stored status |
| 8 | Unknown blocker | Edge | X unknown blocks Y | Y not playable |

### SPEC-US-5: Item actions, retired edge
**Ref:** US-5.

**RG-STA1-5.1: Foundation item actions** `@Invariant`
- **Ref AC:** [US-5/AC-5.1]
- **Formal:** foundation actions `arbitre.item.list` (filters: type, status, recipient; output per item: id, title, type, stored status, status, creator, origin object, recipient, parent, due, playable, unblocks, unblocks_direct), `arbitre.item.show` (one item, its edges in and out), `arbitre.item.edge.retire`, `arbitre.item.edge.restore`. Not mutating: list, show. Mutating, not pilot-only: retire, restore. Status in list and show: derived with no freshness for non-source items; source items show `unknown` until ST-34 supplies freshness `[HYPOTHESIS]`.
- **Errors:** unknown id → `item_not_found`; unknown edge → `edge_not_found`.

**RG-STA1-5.2: Retired edge is sticky** `@Property` [RG-19.9; PROP-48]
- **Ref AC:** [US-5/AC-5.2] to [US-5/AC-5.4]
- **External state:** edges reasserted by a source at each read.
- **Simulator:** a test source path that reasserts edges through `ItemOp::AddEdge` with actor `Source`.
- **Formal:** `retire(x)` sets `retired = true, retired_by = actor`; `AddEdge` by a `Source` actor on a retired edge changes nothing; `restore(x)` or `AddEdge` by a non-source actor sets `retired = false`. Retire or restore of an edge in that state already: success, no write.

| # | Case | Type | Expected | Rule |
|---|---|---|---|---|
| 1 | Retire breaks a loop | Nominal | A, B playable after retiring B→A | 5.2, 2.1 |
| 2 | Source reasserts | Edge | still retired | 5.2 |
| 3 | User restores | Nominal | not retired, blocks again | 5.2 |
| 4 | Same edge twice | Edge | one record | 2.4 |
| 5 | Unknown edge | Error | `edge_not_found` | 5.1 |

### SPEC-US-6: Closing rule
**Ref:** US-6.

**RG-STA1-6.1: Who changes a stored status** `@Invariant` [CONFLIT-32, RG-20.7]
- **Ref AC:** [US-6/AC-6.1] to [US-6/AC-6.3]
- **Formal:** `may_set_status(e, actor) ⇔ actor = Module(creator(e)) ∨ (creator(e) = user ∧ actor = Module(_)) ∨ (creator(e) = source:s ∧ actor = Source(s)) ∨ actor = Pilot ∨ (creator(e) = arbitre ∧ actor = Foundation)`. Transitions allowed: `active → done`, `active → deleted`, `done → active` (reopen, D-6), `done → deleted` (D-7). `deleted` is final: any transition out of it → refusal `status_final` (nothing written). Same status again: success, no write.
- **Errors:** other actor → refusal `actor_forbidden`, nothing written.

| # | Case | Type | Expected |
|---|---|---|---|
| 1 | Creator closes | Nominal | done |
| 2 | `plan` closes agents' gesture | Error | `actor_forbidden` |
| 3 | `agents` closes user item | Nominal | done |
| 4 | Source closes its item | Nominal | done |
| 5 | Other source | Error | `actor_forbidden` |
| 6 | Pilot closes unknown item | Nominal | done |
| 7 | done → active by creator, by its source, by the pilot | Nominal | active (D-6) |
| 7b | deleted → active by anyone, pilot included | Error | `status_final`, nothing written (D-6) |
| 8 | `plan` retitles agents' gesture | Error | `actor_forbidden` (6.2) |
| 9 | Creator retitles own item | Nominal | title changed |
| 10 | Other module retitles a user item | Error | `actor_forbidden` (6.2) |
| 10b | `plan` reschedules the user item it created | Nominal | due changed (6.2, `via`) |
| 11 | Module calls `Choose` | Error | `actor_forbidden` (6.2) |

**RG-STA1-6.2: Who edits the other fields** `@Invariant` [DA F-3; story US-6 "no agent closes my decision"]
- **Ref AC:** [US-6/AC-6.1]
- **Formal:** for `Update`, `SetRecipient`, `SetParent` on item `e` (for `SetParent`, `e` is the child): `may_edit(e, actor) ⇔ actor = Module(creator(e)) ∨ (creator(e) = source:s ∧ actor = Source(s)) ∨ actor = Pilot ∨ (creator(e) = arbitre ∧ actor = Foundation)`. A module that creates on behalf of the user is recorded in field `via` (its module id, set at creation, never changed, absent for other creators); `Module(via(e))` may edit such an item, and `may_edit` has the extra disjunct `actor = Module(via(e))` [DA F-9]. No other module edits an item created by `user`: only the pilot does. Unlike `may_set_status`, which any module may use on a `user` item. `Choose` is `Pilot` only. Same-value edit: success, no write.
- **Errors:** other actor → refusal `actor_forbidden` (one id for status and field edits), nothing written.
- **Decision recorded:** minor, recommendation kept: a module can change what it created and the pilot anything; nobody else rewrites what the pilot sees on the go screen.

### SPEC-US-7: One transaction
**Ref:** US-7.

**RG-STA1-7.1: Atomic mixed apply** `@Property`
- **Ref AC:** [US-7/AC-7.1] to [US-7/AC-7.3]
- **External state:** the store and its failure points.
- **Simulator:** `SimStore` with a failure injected after k writes; SQLite with the process killed mid-apply (existing crash test pattern).
- **Formal:** `view.apply(namespace_changes, item_ops)` validates every op against the state read in the same call, then issues one `Store::apply_local` with all resulting writes; either every write is in the log or none. `Store` is unchanged.
- **Errors:** any op refused → its error, nothing written; store errors → unchanged `StoreError` path.

**RG-STA1-7.2: Reads** `@Invariant`
- **Formal:** `view.item(id)`, `view.items(filter)`, `view.edges(filter)` read the projection of `arbitre/item` and `arbitre/edge`; same result in every module view.

| # | Case | Type | Expected |
|---|---|---|---|
| 1 | Create + extension | Nominal | both written |
| 2 | Second op refused | Error | nothing written |
| 3 | Crash mid-apply | Error | both or none |

**RG-STA1-7.3: Conformance check 4 admits item writes** `@Invariant` [DA F-1]
- **Formal:** check 4 ("a module writes only its namespace") is amended in PR 1: after an action, every write belongs to the module's namespace **or** to `arbitre/item` / `arbitre/edge`; anything else (`arbitre/settings`, another module) fails. The fake modules gain item actions (`item-add`, `item-block`, `item-close`) so the check exercises the path in ST-A1 and ST-05 / ST-33 need no edit to the frozen test.

### SPEC-US-8: Caller
**Ref:** US-8.

**RG-STA1-8.1: Caller from the environment** `@Invariant` [A-4, RG-21.10]
- **Ref AC:** [US-8/AC-8.1] to [US-8/AC-8.4]
- **Formal:** CLI (and MCP from ST-07): `caller = Some(v)` iff `ARBITRE_SESSION = v`, `v ≠ ""`; else `None`. GUI: always `None`. `author` is computed as today, independent of `caller`. No check against sessions in ST-A1.
- **Errors:** none; a non-UTF-8 value → `None` `[HYPOTHESIS]`.

| # | Case | Expected |
|---|---|---|
| 1 | `ARBITRE_SESSION=s1` | caller `s1` (seen by the test action `arbitre.test.caller`) |
| 2 | unset | none |
| 3 | empty | none |

### SPEC-US-9: Pilot-only actions
**Ref:** US-9.

**RG-STA1-9.1: Flag validity** `@Invariant` [A-1]
- **Formal:** `pilot_only ⇒ mutating`; checked when the catalogue is built.
- **Errors:** violation → `catalog_invalid` (exit 3), as other descriptor errors.

**RG-STA1-9.2: Hidden from CLI and MCP** `@Invariant` [RG-25.12; INV-159]
- **Formal:** `pilot_only` actions are absent from CLI help at every level, from `module list` (CLI), and from MCP `tools/list`.

**RG-STA1-9.3: Refused on explicit call** `@Invariant`
- **Formal:** a CLI command path naming a pilot-only action → refusal `pilot_only` (exit 1), before input parsing, store untouched. Help on that path: same refusal `[HYPOTHESIS]`. Precedence [DA F-6]: `not_enabled` (exit 4, ST-04 pre-check) is evaluated first, then `pilot_only`.

**RG-STA1-9.4: Author check before execute** `@Invariant`
- **Formal:** the dispatcher refuses a `pilot_only` action whose `ctx.author ≠ UiUser` with `pilot_only`; the module's `execute` is not called.

**RG-STA1-9.5: Foundation pilot actions** `@Invariant` [RG-25.12, CONFLIT-32]
- **Formal:** `arbitre.item.done(id)`: `SetStatus done` with actor `Pilot`; already done → success, no write; deleted → `actor_forbidden`. `arbitre.item.choose(id, option)`: per Q1. `arbitre.settings.set(key, value)`: `key` matches `<owner>.<name>`, owner ∈ build module ids ∪ {`arbitre`}, name a name segment; writes field `key` of `arbitre/settings` with `encode(value)`. Readers parse their own keys and fall back to their declared default on a missing or ill-typed value.
- **Errors:** bad key → `setting_invalid`; unknown item → `item_not_found`.

| # | Case | Type | Expected | Rule |
|---|---|---|---|---|
| 1 | Pilot-only not mutating | Error | `catalog_invalid` | 9.1 |
| 2 | Fake pilot action in CLI help | Edge | absent | 9.2 |
| 3 | `arbitre fake-a approve` | Error | exit 1, `pilot_only`, no write | 9.3 |
| 3b | `fake-a approve`, `fake-a` disabled | Error | exit 4 `not_enabled` | 9.3 |
| 4 | Author `CliUser` reaches dispatcher | Error | `pilot_only`, execute not called | 9.4 |
| 5 | Done twice | Edge | success, one write | 9.5 |
| 6 | Bad setting key `x` | Error | `setting_invalid` | 9.5 |

### SPEC-US-10: Parity
**Ref:** US-10.

**RG-STA1-10.1: Amended check 7** `@Invariant` [A-2, INV-10 amended]
- **Formal:** for surfaces flagged GUI: `actions(GUI) \ pilot_only ⊆ actions(CLI) ⊆ actions(MCP)`; on every action of the intersection, same `(code, doc)` across surfaces. New check: `∀ non-GUI surface s : actions(s) ∩ pilot_only = ∅`. The list of pilot-only names comes from the catalogue, not from a surface.
- **Errors:** test failure on any breach; the wrong case is tried once.

### SPEC-US-11: Ports
**Ref:** US-11.

**RG-STA1-11.1: `Repo` port** `@Property` [A-6]
- **External state:** git repositories. **Simulator:** `SimRepo` (feature `sim`): repos, copies, heads, tracked-clean flag, ancestry pairs, protected branches, path fingerprints per place, worktrees; failure injectable per method.
- **Formal:** operations `head`, `tracked_clean`, `is_ancestor`, `on_protected_branch`, `fingerprints(repo, Copy(path) | Default, paths) → path ↦ fingerprint | absent`, `worktree_add`, `worktree_remove`, `worktree_list`, `default_branch`; each returns a result or a port error (`unreachable`, `not_found`, `failed(message)`).

**RG-STA1-11.2: `Forge` port** `@Property` [A-6]
- **Simulator:** `SimForge`: objects by `(kind, locator)` with state, version, optional head; failure injectable.
- **Formal:** `read(kind ∈ {review, ci_run}, locator) → {state ∈ open|closed|merged, version, head?}` or a port error.

### SPEC-US-12: Dependencies (A-7)
**RG-STA1-12.1** `@Invariant`: every dependency of the plan's A-7 table is in `[workspace.dependencies]` and in `docs/decisions/ST-01-dependencies.md` with its reason, at the version S6 (5) confirmed; no crate declares a shared dependency with its own version. PR 2 waits for the S6 verdict.

### SPEC-US-13: Boundary CI (CI-1)
**RG-STA1-13.1** `@Invariant` [A-8]: in `cargo metadata`, no module crate (`arbitre-plan`, `arbitre-diff`, `arbitre-agents`) depends, in any dependency kind except dev, on another module, `arbitre-sqlite`, `arbitre-sources` or `arbitre-memory`. The wasm32 check covers `arbitre-core`, `arbitre-memory`, `arbitre-plan`, `arbitre-web` when present, and skips absent crates without failing.

## Dependencies

| Dependency | Type | Description | Impact |
|---|---|---|---|
| ST-04 contract | Internal | `Module`, `Context`, `ModuleStore`, catalogue, conformance | Blocking (done) |
| S6 verdict (5) | Internal spike | Confirms A-7 list and versions | Blocking for PR 2 only |
| `ci-change` label | External (Quentin) | CI-1 | Blocking for CI-1 only |
| Merged ST-22 changes to `graph.py` | Internal | collision on `scripts/lib/graph.py` | Rebase, non-blocking |

## Conflicts and ambiguities

| # | Rules | Description | Resolution |
|---|---|---|---|
| [CONFLICT-STA1-1] | archi pseudo-notation "creator := module id, forced" vs RG-19.1 creator `user` and CONFLIT-32 (b) | With forced creator nothing ever has creator `user`. | `Create.creator ∈ {Self, User}` (RG-STA1-1.2). Decided; recommendation recorded. |
| [CONFLICT-STA1-2] | CONFLIT-32 list (creator, user, source, executor) vs RG-25.12 "declare done" by pilot through a foundation action | The foundation is not the creator. | Actor `Pilot` admitted (RG-STA1-6.1); executor = agents module (creator of gestures), no separate case. Decided. |
| [CONFLICT-STA1-3] | RG-19.10 needs source freshness vs F-4 moves `arbitre/source` to ST-34 | Core cannot read a layout not yet frozen. | `status` takes freshness as an input; ST-34 supplies it. Decided. |
| [CONFLICT-STA1-4] | "Choose an option" is a foundation action, but options live in the agents extension (`agents/gesture.options`) the foundation cannot read | Contract gap. | Q1. |
| [CONFLICT-STA1-5] | AMB-10 (reopen, recover) left to US-6's cycle, but `ItemOp::SetStatus` is frozen here | Deferring it means an amendment later; RG-20.2 and 20.7 already say "recoverable". | Q2. |
| [AMB-STA1-1] | Settings keys owned by several crates (agents, plan, `serve`) | A registry would need edits to `wiring/arbitre.rs` by other lanes (collision rule). | Free namespaced keys, validated by readers (RG-STA1-9.5). `ponytail:` no settings registry; add one if the GUI needs to list settings generically. Decided. |

## Candidate invariants (C-TDD synthesis)

### @Invariant
- `INV-STA1-1`: item validity and creator domain — RG-STA1-1.1 (frame INV-85)
- `INV-STA1-2`: a module cannot create in another module's name — RG-STA1-1.2
- `INV-STA1-3`: creator in every item output — RG-STA1-1.3 (INV-86)
- `INV-STA1-4`: `is_work` single predicate — RG-STA1-1.4
- `INV-STA1-5`: playable — RG-STA1-2.1 (INV-87)
- `INV-STA1-6`: unblocks, unblocks_direct — RG-STA1-2.2 (INV-88)
- `INV-STA1-7`: loops refused locally, reported otherwise, nothing deleted — RG-STA1-2.3 (INV-89)
- `INV-STA1-8`: edge endpoints, deterministic edge id — RG-STA1-2.4
- `INV-STA1-9`: order independence — RG-STA1-2.5
- `INV-STA1-10`: parent depth 1, no effect on playability; parents to confirm — RG-STA1-3.1, 3.2 (INV-154)
- `INV-STA1-11`: graph ignores enabled state — RG-STA1-3.3 (INV-90)
- `INV-STA1-12`: closing rule — RG-STA1-6.1
- `INV-STA1-13`: caller from `ARBITRE_SESSION` — RG-STA1-8.1
- `INV-STA1-14`: `pilot_only ⇒ mutating`; hidden; refused on call; author check — RG-STA1-9.1 to 9.4 (INV-159)
- `INV-STA1-15`: amended check 7 — RG-STA1-10.1 (INV-10)
- `INV-STA1-16`: boundary edges — RG-STA1-13.1

### @Property
- `PROP-STA1-1`: derived unknown — simulator: freshness value + `SimClock` — RG-STA1-4.1 (PROP-49)
- `PROP-STA1-2`: retired edge sticky — simulator: reasserting source path — RG-STA1-5.2 (PROP-48)
- `PROP-STA1-3`: atomic mixed apply — simulator: `SimStore` with injected failure, killed process — RG-STA1-7.1
- `PROP-STA1-4`: `Repo`, `Forge` contracts — simulators `SimRepo`, `SimForge` — RG-STA1-11.1, 11.2

## Questions for Quentin

**Q1 — Where do the options of a decision live, so that the pilot can choose one?** "Choose an option" is a foundation action (plan), but the options of an agent's decision are stored by the agents module, which the foundation cannot read.
- (a) The item carries its options: an optional list of options set by its creator at creation; "choose" checks the option is in the list, records the choice on the item and marks it done. Planning questions and memory questions use the same place.
- (b) Move "choose an option" to the agents module (ST-44), next to "authorise" and "send back"; the foundation keeps only "declare done". Planning and memory then each write their own "choose".
- *Recommendation: (a).* One place for every question in the pile, one pilot action, and ST-44 reads the choice from the item.

**Q2 — CLOSED by Quentin (2026-12-05, via the coordinator):** a done item can be reopened (`done → active`) by the parties allowed to close it and by the pilot; a deleted item stays deleted (final, no recovery). Recorded as decided input D-6 below.
