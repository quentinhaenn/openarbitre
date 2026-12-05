# Functional Specifications — ST-05: The planning extension of the item

## Traceability
- Source: `.ctdd/stories/ST-05/01_story.md`, `01b_ux.md`; cadre `02_specs.md` RG-6.1 to 6.4, RG-7.1, 7.2, 7.4, RG-9.6 (priority), RG-13.3 (marked urgent), RG-19.1, 19.2, CONFLIT-32, AMB-10, MANQUE-5, RENVOI-1, INV-11, 25, 26, 27, 29, 30, 32; cadre `03_archi.md` "Extension du 2026-12-05" (`plan/item/<item id>`, A-3 `ModuleStore` and `ItemOp`, CONFLIT-32 resolution); `CONTRIBUTING.md` (frozen contract, "Adding a module", schema subset).
- Date: 2026-12-05
- Status: DRAFT (questions at the end)

### Conventions
- `RG-ST05-x.y` are this story's rules; cadre rules keep their ids (RG-6.1…). "Refusal" = `ActionError` of category `Refusal` (exit 1); "usage" = category `Usage` (exit 2), ST-03 table. A refused or usage-failed action writes nothing.
- `ST-A1` = the foundation amendment of lane F (plan v4.1). Every rule below that reads or writes the item itself goes through what **ST-A1 PR 1** freezes; § Dependencies lists exactly what.

### Completeness analysis
The story is complete for V1. Gaps settled here (§ Defaults): MANQUE-5, RENVOI-1 input side, the shape of an item that never had an extension, a type change on a proposed duration. One product question remains: AMB-10 (Q1).

## Domain glossary

| Term | Definition |
|---|---|
| item | The foundation's `Item` (ST-A1): title, type, stored status, creator, recipient, due date, parent. |
| work item | `Item::is_work()`: type ∈ {gesture, pending decision, dated commitment} (knowledge excluded). |
| plan item | A work item whose creator is `plan` (written by this module). |
| pilot work item | A work item, stored status `active` or `done`, recipient `pilot`, any creator. |
| extension | Record `plan/item/<item id>`: `priority`, `duration`, `duration_origin`, `urgent`. (`rank`, ST-06; `planned_day`, `public_subject`: after V1. Not written here.) |
| proposed duration | `default(type)` (MANQUE-5), origin `proposed`. |
| set duration | A duration given by the user, origin `fixed` (shown `you`). |
| today | The calendar date of `Clock::now()` in `Clock::timezone()`. |
| id reference | What the user types after `--id`: a full id or a unique prefix of ≥ 4 characters. |

## Specifications per User Story

### SPEC-US-1: Put my own work in the pile
**Ref:** US-1

**RG-ST05-1.1: Valid creation** `@Invariant` (RG-6.1, RG-19.1, INV-25)
- **Ref AC:** [US-1/AC-1.1], [AC-1.2], [AC-1.4]
- **Pre:** module `plan` enabled.
- **Post:** one new item, creator `plan`, recipient `pilot`, stored status `active`, with the given title, type, due date; one extension record under the same id.
- **Formal:** `add(t, ty, due?) ok ⇔ trim(t) ≠ "" ∧ ty ∈ {gesture, decision, commitment} ∧ (ty = commitment → due defined)`. Input names map to the foundation's `ItemType`: `decision ↦ pending_decision`, `commitment ↦ dated_commitment`.
- **Errors:**
  - title empty or only whitespace → refusal `empty_title`.
  - unknown type → usage (catalogue enum), message lists the three.
  - commitment without due date → refusal `due_required`, message "a dated commitment needs a due date: add --due YYYY-MM-DD".
  - due date not a real day → usage (catalogue `Date`).

**RG-ST05-1.2: One transaction** `@Invariant` (archi A-3)
- **Ref AC:** [US-1/AC-1.6]
- **Formal:** the item creation and the extension write are applied in one `ModuleStore` apply; after any failure (store error, refusal by the foundation), neither exists.

**RG-ST05-1.3: Creator visible** `@Invariant` (RG-19.2)
- **Ref AC:** [US-1/AC-1.3]
- **Formal:** every item in every result of this module carries `creator` (stored creator id: `plan`, `agents`, `user`, `arbitre`, `source:<id>`).

**RG-ST05-1.4: Past due date accepted** `@Invariant` (RG-6.3)
- **Ref AC:** [US-1/AC-1.5]
- **Formal:** `due < today` does not refuse; the result has `overdue: true` (RG-ST05-7.2).

#### Case matrix — US-1

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 1 | Commitment with due | Nominal | "send the quote", commitment, 2026-12-11 | today 2026-12-05 | created, creator plan, no `overdue` key | 1.1 |
| 2 | Gesture, no due | Nominal | gesture | — | created | 1.1 |
| 3 | Commitment, no due | Error | commitment | — | refusal `due_required`, nothing written | 1.1 |
| 4 | Empty title | Error | "" | — | usage (min length 1) | 1.1 |
| 5 | Spaces title | Error | "   " | — | refusal `empty_title` | 1.1 |
| 6 | Due yesterday | Edge | commitment, 2026-12-04 | today 2026-12-05 | created, `overdue: true` | 1.4 |
| 7 | Due today | Edge | 2026-12-05 | today 2026-12-05 | created, no `overdue` | 7.2 |
| 8 | Store fails mid-apply | Error | gesture | simulated failure | neither item nor extension | 1.2 |
| 9 | Module disabled | Error | any | `plan` off | exit 4, nothing written (ST-04) | — |

### SPEC-US-2: Get a duration without estimating by hand
**Ref:** US-2

**RG-ST05-2.1: Valid duration** `@Invariant` (RG-7.1, INV-29)
- **Ref AC:** [US-2/AC-2.4]
- **Formal:** `duration ∈ [1, 2400]` minutes (RENVOI-1, § Defaults D-2). Enforced by the input schema (`Integer{minimum: 1, maximum: 2400}`).
- **Errors:** outside the range → usage, message from the catalogue naming `--minutes` and the bound.

**RG-ST05-2.2: Proposed at creation** `@Invariant` (RG-7.2, RG-7.4, INV-30, INV-32)
- **Ref AC:** [US-2/AC-2.1], [AC-2.2], [AC-2.5]
- **Formal:** `add` without `minutes` ⇒ `duration = default(type) ∧ duration_origin = proposed`; `default(gesture) = 30`, `default(decision) = 15`, `default(commitment) = 60` (MANQUE-5, D-1). Pure function of the type: no AI, no network, no history (ST-08 adds learning).

**RG-ST05-2.3: Set at creation** `@Invariant` (RG-7.3 write side)
- **Ref AC:** [US-2/AC-2.3]
- **Formal:** `add` with `minutes = d` ⇒ `duration = d ∧ duration_origin = fixed`.

**RG-ST05-2.4: Origin shown everywhere** `@Invariant` (AC-7.4)
- **Ref AC:** [US-2/AC-2.6]
- **Formal:** every item result carries `duration` and `duration_origin ∈ {proposed, you}` (`you` is the output name of `fixed`).

#### Case matrix — US-2

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 1 | No duration, gesture | Nominal | gesture | — | 30, proposed | 2.2 |
| 2 | No duration, decision | Nominal | decision | — | 15, proposed | 2.2 |
| 3 | No duration, commitment | Nominal | commitment + due | — | 60, proposed | 2.2 |
| 4 | Given 90 | Nominal | `--minutes 90` | — | 90, you | 2.3 |
| 5 | 0 | Error | `--minutes 0` | — | usage | 2.1 |
| 6 | −30 | Error | `--minutes -30` | — | usage | 2.1 |
| 7 | 600 | Edge | `--minutes 600` | — | accepted (RENVOI-1, no calendar in V1) | 2.1 |
| 8 | 2400 / 2401 | Edge | bounds | — | accepted / usage | 2.1 |
| 9 | No AI provider, network cut | Edge | gesture | observer cut | proposed duration given, no attempt | 2.2 |

### SPEC-US-3: Priority and urgency
**Ref:** US-3

**RG-ST05-3.1: Priority** `@Invariant` (RG-9.6)
- **Ref AC:** [US-3/AC-3.1], [AC-3.3]
- **Formal:** stored `priority ∈ {0, 1, 2}`; input and output words `high ↦ 0`, `normal ↦ 1`, `low ↦ 2`; default `normal`.

**RG-ST05-3.2: Marked urgent** `@Invariant` (RG-13.3, `marqué_urgent` part)
- **Ref AC:** [US-3/AC-3.2], [AC-3.3]
- **Formal:** stored `urgent ∈ {true, false}`, input `yes|no`, default `no`. Output: key `urgent: true` present iff true. In ST-05, `urgent(e) = marked_urgent(e)`; the due-date half of RG-13.3 waits for placement (after V1).

### SPEC-US-4: Change an item
**Ref:** US-4

**RG-ST05-4.1: Partial change** `@Invariant`
- **Ref AC:** [US-4/AC-4.1]
- **Formal:** `edit(id, Δ)` with `Δ ⊆ {title, type, due, remove_due, priority, urgent, minutes}`, `Δ ≠ ∅`; fields outside `Δ` unchanged.
- **Errors:** `Δ = ∅` → refusal `nothing_to_change`; `due` and `remove_due` together → refusal `conflicting_options`. (Refusals, not usage: the generic conformance test calls `plan.edit` with its minimal input, `--id` only, and accepts exit 0 or 1 for an offline action.)

**RG-ST05-4.2: Change re-validated** `@Invariant` (RG-6.1, INV-25)
- **Ref AC:** [US-4/AC-4.2]
- **Formal:** the item after `Δ` satisfies RG-ST05-1.1; otherwise refusal `due_required` / `empty_title` and nothing written (type → commitment without due; `remove_due` on a commitment).

**RG-ST05-4.3: Duration set by edit** `@Invariant` (RG-7.3 write side)
- **Ref AC:** [US-4/AC-4.3]
- **Formal:** `minutes = d ∈ Δ ⇒ duration = d ∧ duration_origin = fixed`. A type change with `duration_origin = proposed` and no `minutes` recomputes `duration = default(new type)` (D-4); with `fixed`, the duration stays.

**RG-ST05-4.4: Who may change what** `@Invariant` (CONFLIT-32 by analogy, RG-5.3)
- **Ref AC:** [US-4/AC-4.4]
- **Formal:** `{title, type, due, remove_due} ∩ Δ ≠ ∅ ⇒ creator(e) ∈ {plan, user}`; extension fields (`priority`, `urgent`, `minutes`) allowed on any pilot work item. Mixed `Δ` on an item of another creator → refusal of the whole edit.
- **Errors:** refusal `not_creator`, message names the creator ("this item was created by agents: change it from …").

**RG-ST05-4.5: Finished items are history** `@Invariant`
- **Formal:** `stored_status(e) = done ⇒ edit refused` (refusal `finished`).

#### Case matrix — US-4

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 1 | Priority only | Nominal | `--priority high` | plan item | priority high, rest unchanged | 4.1 |
| 2 | Type → commitment, no due | Error | `--type commitment` | gesture, no due | refusal `due_required`, unchanged | 4.2 |
| 3 | Remove due of commitment | Error | `--remove-due yes` | commitment | refusal `due_required` | 4.2 |
| 4 | Type → commitment with due | Nominal | `--type commitment --due …` | gesture | ok, proposed duration 30 → 60 | 4.2, 4.3 |
| 5 | Type change, duration set | Edge | `--type decision` | gesture, 90 you | 90 you kept | 4.3 |
| 6 | Minutes on agent gesture | Nominal | `--minutes 45` | creator agents | ok, 45 you | 4.4 |
| 7 | Title on agent gesture | Error | `--title x` | creator agents | refusal `not_creator` | 4.4 |
| 8 | Title + priority on agent gesture | Error | both | creator agents | refusal, nothing written | 4.4 |
| 9 | Edit done item | Error | any | done | refusal `finished` | 4.5 |
| 10 | No field | Error | `--id x` only | — | refusal `nothing_to_change` | 4.1 |
| 11 | Unknown id | Error | `--id zzzz` | — | refusal `not_found` | 7.4 |

### SPEC-US-5: Finish an item
**Ref:** US-5

**RG-ST05-5.1: Done leaves the pile** `@Invariant` (RG-6.2, INV-26)
- **Ref AC:** [US-5/AC-5.1]
- **Formal:** `done(e)` sets `stored_status = done` through the foundation's status operation; then `e ∉ list(active) ∧ e ∈ list(done)`. The extension is kept.

**RG-ST05-5.2: Closure rule** `@Invariant` (CONFLIT-32, held by ST-A1)
- **Ref AC:** [US-5/AC-5.2]
- **Formal:** `done(e)` succeeds iff the foundation accepts the status change from module `plan`, i.e. `creator(e) ∈ {plan, user}`. The module does not re-implement the rule; it maps the foundation's refusal to refusal `not_creator` with the message of `01b_ux.md` § 4.

**RG-ST05-5.3: Idempotent** `@Invariant`
- **Ref AC:** [US-5/AC-5.3]
- **Formal:** `done(e)` with `e` already done → success, no write.

**RG-ST05-5.4: Reopen** — depends on Q1 (AMB-10). Under the recommended answer: action `plan reopen --id`, `done → active` for items the closure rule lets `plan` close; refusal `not_done` on an active item.

### SPEC-US-6: Delete an item
**Ref:** US-6

**RG-ST05-6.1: Delete** `@Invariant` (RG-6.2)
- **Ref AC:** [US-6/AC-6.1], [AC-6.2], [AC-6.3]
- **Formal:** `delete(e)` sets `stored_status = deleted` (closure rule as RG-ST05-5.2); the descriptor has `logged_as: delete`; afterwards `e` is in no list and every `plan` command answers `not_found` for it. Writes stay in the journal.
- **Errors:** `not_creator`, `not_found`.

### SPEC-US-7: See my items
**Ref:** US-7

**RG-ST05-7.1: Lists** `@Invariant`
- **Ref AC:** [US-7/AC-7.1], [AC-7.2], [AC-7.5], [AC-7.6]
- **Formal:** `list(active)` = pilot work items with stored status `active`; `list(done)` = same with `done`; each in creation order (foundation creation time, ties by id). Each entry: `creator, due?, duration, duration_origin, id, overdue?, priority, title, type, urgent?` (absent keys = no value / false, `01b_ux.md` UX-3). Empty → `items: []` plus `note` naming the next command.
- Items of a disabled module stay listed (archi AMB-24: only surfaces filter, and this is the planning's own pile view).

**RG-ST05-7.2: Overdue** `@Invariant` (RG-6.3, INV-27)
- **Ref AC:** [US-7/AC-7.4]
- **Formal:** `overdue(e, today) ⇔ stored_status(e) = active ∧ due(e) defined ∧ due(e) < today`. (`planned_day` half: after V1.)

**RG-ST05-7.3: Show** `@Invariant`
- **Ref AC:** [US-7/AC-7.3]
- **Formal:** `show(e)` = the list entry plus `status`.

**RG-ST05-7.4: Id reference** `@Invariant` (`01b_ux.md` UX-2)
- **Formal:** `resolve(r)`: `|r| < 4` → usage (input schema `min_length: 4`); matches among pilot work items with stored status ≠ deleted: exactly one → it; none → refusal `not_found`; several → refusal `ambiguous_id`, data `candidates: [{id, title}]` sorted by id. A full id is a prefix of itself.

**RG-ST05-7.5: Item without extension** `@Invariant` (D-3)
- **Formal:** a pilot work item with no `plan/item` record (an agent's gesture never touched by `plan`) reads as `priority normal, urgent false, duration default(type), duration_origin proposed`. Nothing is written by a read.

#### Case matrix — US-5 to US-7

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 1 | Done | Nominal | `done` | active plan item | in done list, not active | 5.1 |
| 2 | Done agent gesture | Error | `done` | creator agents | refusal `not_creator`, unchanged | 5.2 |
| 3 | Done twice | Edge | `done` | done | success, no write | 5.3 |
| 4 | Delete | Nominal | `delete` | active plan item | in no list; `show` → `not_found` | 6.1 |
| 5 | Delete agent gesture | Error | `delete` | creator agents | `not_creator` | 6.1 |
| 6 | Empty list | Edge | `list` | no item | `items: []`, `note` | 7.1 |
| 7 | Prefix unique | Nominal | `--id 3fa9` | one match | resolved | 7.4 |
| 8 | Prefix ambiguous | Error | `--id 3fa9` | two matches | `ambiguous_id`, both listed | 7.4 |
| 9 | Prefix of 3 | Error | `--id 3fa` | — | usage (schema) | 7.4 |
| 10 | Knowledge id | Error | knowledge item id | — | `not_found` | 7.4 |
| 11 | Agent gesture listed | Nominal | `list` | gesture by agents, no extension | listed with defaults, creator agents | 7.5 |
| 12 | Done item overdue? | Edge | `list --status done` | done, due past | no `overdue` | 7.2 |

## Cross-cutting rules

**RG-ST05-G.1: Same result on every surface** `@Invariant` (RG-6.4, INV-10)
- The actions are catalogue actions of module `plan` (INV-11: first command word `plan`); the generic conformance test replays them on every registered surface, network cut included.

**RG-ST05-G.2: Revalidation** `@Invariant` (CONFLICT-1, ST-04 `revalidate`)
- `revalidate` on `plan/item` records returns a `Problem` for: `priority ∉ {0,1,2}` (`bad_priority`), `duration ∉ [1, 2400]` (`bad_duration`), `duration_origin ∉ {proposed, fixed}` (`bad_origin`), `urgent` not a boolean (`bad_urgent`). An extension whose item is not (yet) known is not a problem (it may arrive later by sync).

**RG-ST05-G.3: Offline** `@Invariant` (RG-1.1): no action declares a network destination.

## Dependencies identified

| Dependency | Type | Needed for | Impact |
|---|---|---|---|
| **ST-A1 PR 1**: types `Item`, `ItemType`, `StoredStatus`, `Recipient`, `Origin`, `Item::is_work()` | Internal (lane F) | everything | Blocking |
| ST-A1 PR 1: `ModuleStore` reads `item(id)`, `items(filter)` (all creators), with creation time | Internal | lists, resolve, RG-7.5 | Blocking |
| ST-A1 PR 1: `ItemOp::Create` (creator forced to `plan`), validated by core for RG-6.1 / RG-19.1 | Internal | add | Blocking |
| ST-A1 PR 1: **an operation that changes title, type and due date** of an existing item, validated by core (RG-6.1), with the same "who may" rule as the closure rule | Internal | edit (RG-ST05-4.2, 4.4) | **Blocking; absent from the archi's `ItemOp` list (Create, SetStatus, SetRecipient, SetParent, AddEdge, RetireEdge, RestoreEdge)** — to be added by lane F before PR 1 is frozen |
| ST-A1 PR 1: `ItemOp::SetStatus` with the CONFLIT-32 closure rule, refusing with a distinct, mappable error | Internal | done, delete | Blocking |
| ST-A1 PR 1: `done → active` allowed for the creator (only if Q1 = b or c); `deleted → active` (only if Q1 = c) | Internal | reopen / restore | Blocking for that action only |
| ST-A1 PR 1: item ops and namespace changes in **one** apply | Internal | RG-ST05-1.2 | Blocking |
| ST-04: `Clock::timezone`, `revalidate`, conformance, enabled state | Internal (done) | overdue, G.2 | — |
| ST-06 | Internal (after) | reads the extension | none for ST-05 |

## Conflicts and ambiguities

| # | Rules | Description | Resolution |
|---|---|---|---|
| CONFLIT-ST05-1 | RG-6.1 "modify" vs archi `ItemOp` list | No operation changes title/type/due of an item. | Ask lane F for one in ST-A1 PR 1 (§ Dependencies). Fallback if refused: ST-05 ships edit for extension fields only and title/type/due edits wait for an amendment (not recommended: AC-6.3). |
| AMB-ST05-1 | AMB-10 | Reopen / recover. | Q1. |
| AMB-ST05-2 | RG-6.2 history vs disabled creator | Should `list(done)` show items whose creator module is disabled? | Yes (RG-19.6, AMB-24: surfaces filter, data stays). |

## Candidate invariants (C-TDD synthesis)

### @Invariant
- `INV-ST05-1`: valid creation and change (title, type, commitment → due) — RG-ST05-1.1, 4.2 (INV-25)
- `INV-ST05-2`: item + extension in one apply — RG-ST05-1.2
- `INV-ST05-3`: `duration ∈ [1, 2400]` — RG-ST05-2.1 (INV-29)
- `INV-ST05-4`: no `minutes` ⇒ `default(type)`, proposed, no AI — RG-ST05-2.2 (INV-30, 32)
- `INV-ST05-5`: `minutes` given ⇒ fixed; fixed survives a type change — RG-ST05-2.3, 4.3
- `INV-ST05-6`: priority words ↔ {0,1,2}, default 1; urgent default false — RG-ST05-3.x
- `INV-ST05-7`: foundation fields change / status change only when creator ∈ {plan, user} — RG-ST05-4.4, 5.2, 6.1
- `INV-ST05-8`: done ⇒ in done list, not active; deleted ⇒ in no list — RG-ST05-5.1, 6.1 (INV-26)
- `INV-ST05-9`: `overdue` definition, today in the user's time zone — RG-ST05-7.2 (INV-27)
- `INV-ST05-10`: id resolution (≥ 4, unique, deleted excluded) — RG-ST05-7.4
- `INV-ST05-11`: a read never writes — RG-ST05-7.5

### @Property
- None of its own. The transaction (INV-ST05-2) is tested with the existing store simulator's failure injection; cross-surface parity by the existing conformance test.

## Defaults settled here (no question; reversible)
- **D-1 (MANQUE-5)**: gesture 30 min, decision 15 min, commitment 60 min. *Why*: a gesture is a short act, a decision a short think, a commitment a deliverable; ST-08 learns from corrections anyway.
- **D-2 (RENVOI-1, input side)**: any duration from 1 to 2400 minutes (a 40-hour week) is accepted without warning; above is a usage error. *Why*: no calendar in V1 to compare with a day's capacity; the bound only catches typos (`6000` for `600`). Splitting over several days stays with placement (after V1).
- **D-3**: an item without extension reads with defaults, nothing written on read.
- **D-4**: a proposed duration follows a type change; a duration set by the user does not.
- **D-5**: id prefix ≥ 4 characters (`01b_ux.md` UX-2).
- **D-6**: `revalidate` ignores an extension whose item is unknown.

## Open questions

**Q1 — Can the user undo "done" or "delete"? (AMB-10)**
- (a) No undo: done and delete are final for the user; re-create the item if needed (the journal keeps everything).
- (b) "Reopen" a done item (`plan reopen`), but a delete stays final.
- (c) Both: reopen a done item and restore a deleted one.
- *Recommendation: (b).* Marking done by mistake is the common slip once the pile is used all day; delete is already a deliberate act, declared as a deletion on every surface. It must be decided **now** because it changes the status transitions frozen by ST-A1 PR 1 (lane F); adding it later is a foundation amendment.
