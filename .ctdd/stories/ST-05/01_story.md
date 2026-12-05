# Requirements — ST-05: The planning extension of the item (create, change, finish, delete)

Sources: `.ctdd/cadre/04_plan.md` v4.1 § ST-05, § "Règles partagées entre stories", § Collisions (`modules.rs`, `crates/cli/Cargo.toml`), § Amendements (A-3, A-5); `.ctdd/cadre/history/04_plan_v3.md` § ST-05 (completion criteria kept: conformance, dated commitment without due date refused, overdue, logged delete; "to settle in the cycle": AMB-10, MANQUE-5, RENVOI-1 input side); `.ctdd/cadre/01_story.md` US-6, US-7 and every "Arbitrages de Quentin" section; `.ctdd/cadre/02_specs.md` RG-6.1 to 6.4, RG-7.1, 7.2, 7.4, RG-9.6 (priority values), RG-13.3 (`marqué_urgent`), RG-19.1, 19.2, CONFLIT-32, AMB-10, MANQUE-5, RENVOI-1, INV-11, 25, 26, 27, 29, 30, 32; `.ctdd/cadre/03_archi.md` "Extension du 2026-12-05" (items at the foundation, `plan/item/<item id>`, `ModuleStore` A-3, `ItemOp`, CONFLIT-32 resolution, K-12).

Names follow the `CONTRIBUTING.md` glossary. New terms:

| Spec term (French) | Code name |
|---|---|
| élément (du socle) | item (`Item`, foundation, ST-A1) |
| geste / décision en attente / engagement daté | `gesture` / `pending_decision` / `dated_commitment` (foundation `ItemType`) |
| échéance | due date (`due`) |
| extension planning de l'élément | planning extension (`plan/item/<item id>`) |
| priorité | priority (0 highest, 1 default, 2 lowest) |
| durée, origine (proposée / fixée) | duration (minutes), duration origin (`proposed` / `fixed`) |
| marqué urgent | marked urgent (`urgent`) |
| en retard | overdue |
| fait / supprimé | done / deleted (foundation `StoredStatus`) |
| historique | history (items that are done) |

## Context
ST-05 was the story that created the item. Since the 2026-12-05 frame (CONFLIT-18), the item and its edges live in the foundation (ST-A1, lane F): ST-05 now only creates the **planning extension** and the `plan` module that lets the user write their own items. It is the first real module of OpenArbitre, the head of lane P and on the path to the first usable milestone (J1): ST-06 (ordered pile, one gesture at a time) builds on it. Without it, the user has no way to put their own work in the pile next to the gestures their agents file.

## Target users
- **Solo user / pilot** (Quentin): notes what they have to do, from the command line now, from the assistant (MCP, ST-07) and the local interface (ST-35/36) later without new code.
- **AI assistant** acting for the user through the catalogue (ST-07): gets the same actions, same results.
- **Lane P agents** (ST-06 next): read priority, duration and urgency from the extension to compute the score.

## User Stories

### US-1: Put my own work in the pile
**As a** solo user, **I want** to create an item with a title, a type and, when it applies, a due date, **so that** nothing I have to do lives outside the pile (AC-6.1, AC-6.2, RG-6.1, RG-19.1).

**Acceptance Criteria:**
- [ ] AC-1.1: A new item has a non-empty title and one type among gesture, pending decision, dated commitment. "Knowledge" is not offered here (it belongs to the shared memory, ST-41).
- [ ] AC-1.2: A dated commitment without a due date is refused with an explicit message; a gesture and a pending decision may carry a due date.
- [ ] AC-1.3: An item created here shows its creator (the planning module) wherever it is shown or listed, structured output included (RG-19.2).
- [ ] AC-1.4: An item created here is addressed to the pilot (never to an agent).
- [ ] AC-1.5: A due date already past is accepted and the item is shown as overdue.
- [ ] AC-1.6: The planning extension (priority, duration, its origin, urgency) is stored under the item's own identifier, in the planning module's data; the item and its extension are written together or not at all.

**Nominal cases:**
- Leaving a meeting, the user types "send the quote to X", dated commitment, due Friday: the item enters the pile with a proposed duration and normal priority.

**Identified edge cases:**
- Empty title, or only spaces: refused `[HYPOTHESIS]` (spaces only counts as empty).
- Unknown type: refused, the message lists the three types.
- Due date that is not a real day (2026-02-30): refused.

### US-2: Get a duration without estimating by hand
**As a** solo user, **I want** each new item to receive a duration that I can see and override, and to know whether the tool proposed it or I set it, **so that** I do not estimate everything by hand and I know which numbers to trust (AC-7.1, AC-7.4, AC-7.5, RG-7.1, 7.2, 7.4).

**Acceptance Criteria:**
- [ ] AC-2.1: An item created without a duration receives a proposed duration, marked "proposed".
- [ ] AC-2.2: The proposed duration depends on the type only, with one default per type (values: MANQUE-5, settled in the specs).
- [ ] AC-2.3: An item created with a duration keeps it, marked "set by you".
- [ ] AC-2.4: A duration of zero or less is refused.
- [ ] AC-2.5: A proposed duration needs no AI provider and no network.
- [ ] AC-2.6: Whether a duration is proposed or set is visible on every surface, structured output included.

**Nominal cases:**
- The user creates "review the contract" without a duration: it gets the gesture default, marked proposed.

**Identified edge cases:**
- A duration longer than a working day (600 min): RENVOI-1, input side, settled in the specs (no calendar exists in V1 to compare with).
- No correction history at all (first use): the type default applies.

### US-3: Say what matters and what is urgent
**As a** solo user, **I want** to give an item a priority and to mark it urgent, **so that** the proposed order of the pile (ST-06) reflects what matters to me (RG-9.6 priority values, RG-13.3 "marked urgent").

**Acceptance Criteria:**
- [ ] AC-3.1: Priority has three levels, highest, normal, lowest; a new item is normal unless told otherwise.
- [ ] AC-3.2: An item can be marked urgent, and the mark removed; a new item is not urgent unless told otherwise.
- [ ] AC-3.3: Priority and urgency are shown on every surface.

**Identified edge cases:**
- Urgency derived from a due date that falls before the first day the item could be placed (the other half of RG-13.3) needs placement on a calendar: after V1, not here.

### US-4: Change an item
**As a** solo user, **I want** to change the title, type, due date, priority, urgency or duration of an item, **so that** the pile stays true when plans change (AC-6.3, RG-6.1).

**Acceptance Criteria:**
- [ ] AC-4.1: Each of title, type, due date, priority, urgency and duration can be changed alone; the others stay as they were.
- [ ] AC-4.2: Every change is checked like a creation: changing the type to dated commitment without a due date, or removing the due date of a dated commitment, is refused with an explicit message, and nothing changes.
- [ ] AC-4.3: Setting a duration marks it "set by you" (RG-7.3, write side; learning from corrections is ST-08).
- [ ] AC-4.4: Title, type and due date can only be changed on items the planning module created; priority, urgency and duration can be set on any work item addressed to the pilot, an agent's gesture included `[HYPOTHESIS]` (see Hypotheses).
- [ ] AC-4.5: Changing an item that does not exist is refused with an explicit message.

**Identified edge cases:**
- Changing an item that is done or deleted: refused `[HYPOTHESIS]` (a finished item is history).
- Changing nothing (no field given): a usage error `[HYPOTHESIS]`.

### US-5: Finish an item and find it again
**As a** solo user, **I want** to mark an item done, **so that** it leaves the active pile and stays visible in a history (AC-6.3, AC-6.4, RG-6.2, CONFLIT-32).

**Acceptance Criteria:**
- [ ] AC-5.1: An item marked done leaves the list of active items and appears in the history.
- [ ] AC-5.2: Marking done is refused on an item created by another module (an agent's gesture), with an explicit message: closing those is the pilot's action in the local interface (foundation, ST-A1 PR 2), not the planning command (CONFLIT-32).
- [ ] AC-5.3: Marking done an item already done changes nothing and succeeds `[HYPOTHESIS]`.
- [ ] AC-5.4: Whether a done item can be reopened by the user: AMB-10, question for Quentin.

### US-6: Delete an item
**As a** solo user, **I want** to delete an item I no longer need, **so that** the pile only holds real work (AC-6.3, RG-6.2).

**Acceptance Criteria:**
- [ ] AC-6.1: A deleted item leaves every list, history included; its writes stay in the journal.
- [ ] AC-6.2: Delete is declared as a deletion in the catalogue, so every surface treats it as one (`logged_as: delete`).
- [ ] AC-6.3: Deleting is refused on an item created by another module, like marking done.
- [ ] AC-6.4: Whether a deleted item can be recovered by the user: AMB-10, question for Quentin.

### US-7: See my items
**As a** solo user, **I want** to list my active items, list my history, and show one item in full, **so that** I can check what I wrote (AC-6.4, RG-6.3, RG-19.2).

**Acceptance Criteria:**
- [ ] AC-7.1: The list of active items shows, for each item: title, type, due date, overdue mark, priority, urgency, duration and its origin, creator.
- [ ] AC-7.2: The history lists the done items with the same fields.
- [ ] AC-7.3: Showing one item gives all its fields.
- [ ] AC-7.4: An item is overdue when it is active and its due date is before today, in the user's time zone; an item due today is not overdue.
- [ ] AC-7.5: An empty list says so in words (human output) and is an empty list (structured output).
- [ ] AC-7.6: The order of the lists is stable (creation order) `[HYPOTHESIS]`; the ordered pile with its score is ST-06.

## Global business rules
- **Same result on every surface** (RG-6.4): the actions come from the catalogue; the CLI now, the MCP (ST-07) and the local interface (ST-35/36) get them without new code, and the generic conformance test replays them.
- **The module must be enabled** (ST-04): `arbitre plan …` on a device where `plan` is off says so and changes nothing.
- **Fully offline** (RG-1.1): no action of this story needs the network or an AI provider.
- **The item is the foundation's**: this story never redefines the item's common form, its statuses or who may close it; it uses what ST-A1 freezes and only adds the planning extension.
- **Nothing changes on refusal**: a refused action writes nothing.

## Out of scope
- The item, its edges, playable/unblocks, the `unknown` status, the closure rule: ST-A1 (lane F).
- Declaring done or choosing an option on any item from the local interface (pilot actions): ST-A1 PR 2, offered by ST-36.
- The ordered pile, rank, score, current gesture, insertion: ST-06.
- Learning durations from corrections, "similar" items (RG-7.3 "never rewritten by a later proposal", RG-7.5, 7.6): ST-08.
- Calendar: planned day, blocks, removing a block when an item ends (RG-6.5), the overdue rule's "planned after the due date" half, urgency derived from placement: after V1.
- Creating "blocks" edges or parents between items from the planning command (no producer here).
- The public subject of an item (US-11): after V1.
- Creating items from the phone (US-6 AC-6.5, phone part): after V1; the catalogue makes it free when the surface exists.

## Hypotheses
- [HYPOTHESIS] Items typed by the user carry the planning module as creator, since ST-A1 forces the creator of an item to the module that writes it (archi `ItemOp::Create`, "creator := module id, forced"). The planning command may close exactly the items the closure rule lets it close (its own and user-created ones).
- [HYPOTHESIS] Priority, urgency and duration may be set on any work item addressed to the pilot, an agent's gesture included: the extension lives in the planning module's own data, so this touches nothing of the agents module, and ST-06's score needs it.
- [HYPOTHESIS] A finished (done or deleted) item cannot be changed.
- [HYPOTHESIS] Lists are in creation order until ST-06 gives the pile its rank.
- [HYPOTHESIS] Spaces-only titles count as empty.

## Open questions
- AMB-10: may the user reopen a done item, and recover a deleted one? (Question for Quentin, in `02_specs.md`, with options.)
- MANQUE-5 (default duration per type) and RENVOI-1 (input side: duration longer than a day): settled with a recorded recommendation in `02_specs.md`, reversible.
