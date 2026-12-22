# Functional specifications — ST-44: Pilot actions on gestures and return to the session

## Traceability
- Source: `01_story.md` (US-1 to US-4), `01b_ux.md` (UX-1 to UX-8); frame `.ctdd/cadre/02_specs.md` SPEC-US-25 (RG-25.2, 25.4, 25.6, 25.8, 25.9, 25.12, 25.13), SPEC-US-24 (RG-24.4), RG-20.7, RG-21.10; `.ctdd/cadre/04_plan.md` v4.1 § ST-44, PL-14; `05b_da_specs_v4.md` (threat model, first answer wins, stale go); every "Arbitrages de Quentin" section; merged code at `0bc8d33`: ST-A1 (`pilot_only`, `check_pilot`, `Actor`, `Context.caller`, `arbitre.item.*`), ST-33 (`crates/agents`, `wiring/agents.rs`, extension `agents/gesture/<id>`), S7.
- Date: 2026-12-05. Status: DRAFT v2 (folds DA iteration 1: F-1, F-3, F-4; v1 in `history/02_specs_v1.md`). Rule ids `RG-ST44-n.m` (n = US); frame rule in brackets. Mutation: suspended this sprint, no rule depends on it.

## Domain glossary

| Term | Definition |
|---|---|
| pilot action | An action of the agents module marked `pilot_only`: offered by the interface surface only, refused with `pilot_only` on the CLI and absent from the tool server (ST-A1). |
| gesture | As ST-33: an item of type `gesture` or `pending_decision` created by `agents`, with extension `agents/gesture/<item id>`. |
| authorization | The pilot's agreement on one fingerprint of a "to authorize" gesture. Stored in the extension field `authorized`. |
| fingerprint | The gesture's stored `fingerprint` field (canonical encoding of command, scope, target, repo, copy, revision, directory, seen version of the main object; ST-33 D-3). |
| conforming copy | `Repo::head(copy)` equals the stored `revision`, `tracked_clean(copy)` is true, the copy exists (RG-25.2). |
| stale | An authorization or a go attempt met a non-conforming copy. The reason is kept in the extension field `stale`; the gesture is playable again. |
| carrier identity | `(session, tool, copy)` stored at deposit: `session` = `Context.caller` or empty, `tool` and `copy` as declared. |
| reader | The caller of `agents.reply` or `agents.gesture.resolve`: `Context.caller` (or empty) plus declared `--tool`, `--copy`. |
| reading | The result of `agents.reply` for one gesture: one state word, its facts, one `next` instruction. |
| playable | `arbitre_core::graph::playable` (no active or unknown blocker). |
| executing | Extension field `executing` non-empty (written by ST-37; read only here). |
| outcome | Extension field `last_outcome` (written by ST-37; read only here). |

Extension fields added by this story (add-only, canonical JSON in text fields, empty = absent): `authorized` = `{"fingerprint","at"}`; `stale` = `{"reason","seen_head","at"}`; `sent_back` = `{"note","at"}`. Fields read, defined here for ST-37: `executing` = `{"started"}`; `last_outcome` = `{"result": "success"|"failure"|"unknown", "at", "copy_changed": bool}` (ST-37 may add keys, never rename). **Rule for the taker (ST-37, DA F-4):** a take is valid only if `authorized` is present, `authorized.fingerprint = fingerprint` (the stored one), `recipient = pilot` and `stale` is empty; a grant that raced a redeposit is thereby inert.

## Decided inputs (architect-free, recorded with their reason)

| # | Decision | Rule |
|---|---|---|
| D-1 | **The go checks what it can check from the store and the copy** (fingerprint, playable, conforming copy, not executing). The presence window, Touch ID, the 30 s production delay, the full confirmation and the re-read of the main object (RG-25.3, 25.10, 25.11, 25.13) stay in ST-36/ST-34, which call this action only after their own checks. Reason: ST-36 may not touch `arbitre-agents` (F-7), and the copy check needs the `Repo` the module holds. | 1.1 |
| D-2 | **No automatic refreeze.** A go on a stale copy is refused, the session is told by the reading, the session deposits again (arbitration "stale go", itération 3). | 1.1, 3.6 |
| D-3 | **Reading is live and writes nothing.** `agents.reply` is not `mutating`. A stale marker is written only by the go attempt (and later by ST-37 at the take); the reading additionally derives `stale` live when an authorization exists and the copy moved. | 3.2 |
| D-4 | **Strict carrier identity.** The same `(session, tool, copy)` as at deposit; no chantier-wide reading ("no other session", RG-25.6). Consequence: a session resumed under a new id reads again only after ST-38b re-attaches it (Q3). | 3.1 |
| D-5 | **One refusal for "unknown" and "not yours"** (`gesture_unknown`), same message and exit code, so a session cannot probe other sessions' gestures. | 3.1 |
| D-6 | **Agents settings writer is here** (ST-33 D-1): `agents.settings.set`, pilot-only, own namespace, because a module's store view cannot read `arbitre/settings`. Only `critical_targets` exists. | 1.7 |
| D-7 | **A gesture-aware "declare done"** `agents.gesture.done` (pilot-only) carries RG-25.8 and RG-25.4 for "fait"; the foundation's `arbitre.item.done` does not know them (frozen). The interface calls the gesture action for gestures (Q2). "Choose an option" stays the foundation's `arbitre.item.choose`; its blocked-decision case is not guarded (`ponytail:` a blocked decision is never offered in the stack). | 1.4 |
| D-8 | **Sending back withdraws any authorization** and refuses while executing. Reason: a go was given for a pilot-addressed gesture; an agent-addressed one has no pilot go. | 1.3 |
| D-9 | **`resolve` is the session-side close of an agent-addressed gesture** (RG-20.7); session withdrawal of its own gesture is not specified (Q1). | 2.1 |
| D-10 | **Redeposit refreezes only when the copy's head moved** from the stored revision (cheap check on the existing replay path). A same-head replay is ST-33's unchanged "already deposited". | 3.6 |

## Specifications per user story

### SPEC-US-1 : Pilot actions on gestures
**Réf :** US-1; [US-25 RG-25.12], [US-24 RG-24.4].

**RG-ST44-1.1 : Authorize (the go)** `@Property` [RG-25.2, 25.4, 25.8, 25.9]
- **Réf AC :** [US-1/AC-1.1 to 1.5]
- **État externe requis :** the store, the working copy's git state, the item graph.
- **Simulateur nécessaire :** `SimRepo` (moving head, dirty, absent copy) and a real temporary git repository for the acceptance run.
- **Action :** `agents.gesture.grant(id, fingerprint)`, `pilot_only`, mutating. Output `{id, authorized: true, changed}`.
- **Expression formelle :** checks in this order, the first failure wins:
  1. item `id` has an extension and type `gesture`, else `gesture_unknown`; `form ≠ authorize` → `gesture_not_authorizable` ("nothing to execute");
  2. `status = done` or `deleted`, or `recipient = agent` → `gesture_not_authorizable` with the reason;
  3. `authorized` present with `fingerprint = input.fingerprint` → success, `changed = false`, nothing written (first answer wins); present with another fingerprint → `gesture_changed`;
  4. `executing` non-empty → `gesture_executing`;
  5. `input.fingerprint ≠ stored fingerprint` → `gesture_changed`;
  6. `id ∉ playable(items, edges)` → `gesture_not_playable`, `data.blockers` = ids of the active or unknown blockers;
  7. copy not conforming → write `stale = {reason, seen_head, at}` (reason `head_moved` | `tracked_modified` | `copy_missing`), clear `authorized`, return `gesture_revision_stale`; `Repo` failure other than absence → tool error `copy_unreadable`, nothing written;
  8. success: write `authorized = {fingerprint, at}`, clear `stale`, `changed = true`.
- **Post-condition :** after a success, `reading(g).state = authorized` while the copy stays conforming.
- **Cas d'erreur :** as listed; a refusal at step 7 is the only refusal that writes (the stale notice).

**RG-ST44-1.2 : Withdraw an authorization** `@Property` [RG-25.4]
- **Réf AC :** [US-1/AC-1.6]
- **Action :** `agents.gesture.revoke(id)`, `pilot_only`. Output `{id, changed}`.
- **Expression formelle :** unknown id → `gesture_unknown`; `executing` → `gesture_executing`; `authorized` present → cleared, `changed = true`; absent → success, `changed = false`. The gesture is then `waiting` (playable). `stale` is left as it is. On a done or deleted gesture: `gesture_not_authorizable`.

**RG-ST44-1.3 : Send back to an agent** `@Property` [RG-24.4]
- **Réf AC :** [US-1/AC-1.7]
- **Action :** `agents.gesture.send-back(id, note?)`, `pilot_only`. Output `{id, changed}`.
- **Expression formelle :** unknown → `gesture_unknown`; done or deleted → `gesture_not_authorizable`; `executing` → `gesture_executing`; `note` after control stripping longer than 200 characters or multi-line → `gesture_note_invalid`; recipient already `agent` → success, `changed = false` (a given note replaces `sent_back.note`); otherwise one atomic apply: item `SetRecipient agent`, `sent_back = {note, at}`, `authorized` cleared. The item stays `active`, keeps its `blocks` edges, leaves the pilot's stack (recipient ≠ pilot).
- **Cas d'erreur :** as listed.

**RG-ST44-1.4 : Declare done, gesture-aware** `@Property` [RG-25.8, RG-25.4, RG-23.4]
- **Réf AC :** [US-1/AC-1.8]
- **Action :** `agents.gesture.done(id)`, `pilot_only`. Output `{id, status, changed}`.
- **Expression formelle :** unknown → `gesture_unknown`; already `done` → success, `changed = false`; deleted → `gesture_not_authorizable`; `executing` → `gesture_executing`; not playable → `gesture_not_playable` with blockers; else `SetStatus done` through the module (the module created the item). Any `authorized` is left as it was (consumed by the done).
- **Cas d'erreur :** as listed.

**RG-ST44-1.5 : First answer wins** `@Property` [RG-25.9, V1 one machine]
- **Réf AC :** [US-1/AC-1.5], global rules
- **Expression formelle :** a pilot action on a gesture that is `done` or `deleted` is refused (`gesture_not_authorizable`) except the idempotent repeats of 1.1 (3), 1.2, 1.3, 1.4, which succeed with `changed = false`. Two concurrent grants of one gesture leave one `authorized` value (same fingerprint, field-identical) and the second reports `changed = false` or `changed = true` with the same stored result; `exec` count is not touched here.

**RG-ST44-1.6 : Offered by the interface only** `@Invariant` [RG-25.12, RG-25.13]
- **Réf AC :** [US-1/AC-1.9]
- **Expression formelle :** `∀ a ∈ {agents.gesture.grant, .revoke, .send-back, .done, agents.settings.set} : a.pilot_only ∧ a.mutating`; on the CLI and the tool server `a` is absent from every help and listing, and called by name it fails with `pilot_only` (exit 1) before any input check; called with author `UiUser` it runs. No other action of this story is `pilot_only`.
- **Cas d'erreur :** foundation `check_pilot` (not reimplemented here).

**RG-ST44-1.7 : Critical targets setting** `@Invariant` [RG-25.12, ST-33 D-1]
- **Réf AC :** [US-1/AC-1.10]
- **Action :** `agents.settings.set(critical_targets: list of string)`, `pilot_only`. Output `{critical_targets}`.
- **Expression formelle :** writes `agents/settings/pilot.critical_targets = encode(list)`, replacing the whole list; each element non-empty, single line, no control or invisible character, at most 200 characters, no duplicate; an empty list clears. `Settings::from_text` of the written text equals the input. Gestures already deposited are not re-evaluated (the rule applies at deposit).
- **Cas d'erreur :** element empty, multi-line, too long or duplicated → `settings_invalid` with `data.field = critical_targets`.

#### Matrice de cas — US-1

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Go nominal | Nominal | grant(id, fingerprint) | authorize gesture, playable, copy conforming | `authorized` stored, `changed = true` | 1.1 |
| 2 | Go twice, same fingerprint | Edge | grant, grant | authorized | second `changed = false`, record count unchanged | 1.1(3), 1.5 |
| 3 | Go on a changed gesture | Erreur | old fingerprint | redeposited since display | `gesture_changed`, nothing written | 1.1(5) |
| 4 | Go on a blocked gesture | Erreur | grant | one active blocker | `gesture_not_playable`, blocker id in `data` | 1.1(6) |
| 5 | Go with an unknown blocker | Erreur | grant | blocker read stale from a source | refused (unknown counts) | 1.1(6) |
| 6 | Head moved since deposit | Erreur | grant | head ≠ revision | `gesture_revision_stale`, `stale` written, no authorization | 1.1(7) |
| 7 | Tracked file modified | Erreur | grant | dirty copy | refused, reason `tracked_modified` | 1.1(7) |
| 8 | Copy deleted | Erreur | grant | copy gone | refused, reason `copy_missing` | 1.1(7) |
| 9 | git unreachable | Erreur | grant | tool missing | tool error, nothing written | 1.1(7) |
| 10 | Go on a by-hand or decision gesture | Erreur | grant | form ≠ authorize | `gesture_not_authorizable` | 1.1(1) |
| 11 | Go on a gesture sent to an agent | Erreur | grant | recipient agent | `gesture_not_authorizable` | 1.1(2) |
| 12 | Go while executing | Erreur | grant | `executing` set, not yet authorized | `gesture_executing` | 1.1(4) |
| 13 | Revoke an authorization | Nominal | revoke | authorized | cleared, `waiting` | 1.2 |
| 14 | Revoke while executing | Erreur | revoke | executing | `gesture_executing` | 1.2 |
| 15 | Revoke with nothing to revoke | Edge | revoke | not authorized | success, `changed = false` | 1.2 |
| 16 | Send back with a note | Nominal | send-back(id, "fix the test first") | pilot-addressed | recipient agent, `sent_back` written, still active, edges kept | 1.3 |
| 17 | Send back an authorized gesture | Edge | send-back | authorized | authorization cleared | 1.3, D-8 |
| 18 | Send back, note of 201 characters | Erreur | send-back | — | `gesture_note_invalid` | 1.3 |
| 19 | Send back a done gesture | Erreur | send-back | done | `gesture_not_authorizable` | 1.5 |
| 20 | Done on a blocked gesture | Erreur | done | blocked | `gesture_not_playable` | 1.4 |
| 21 | Done while executing | Erreur | done | executing | `gesture_executing` | 1.4 |
| 22 | Done twice | Edge | done, done | done | second `changed = false` | 1.4 |
| 23 | Pilot action from the CLI | Erreur | any of the five | author CliUser | `pilot_only`, exit 1, nothing written, absent from `--help` | 1.6 |
| 24 | Settings set, empty list | Edge | critical_targets = [] | list present | cleared | 1.7 |
| 25 | Settings set, duplicate | Erreur | ["prod","prod"] | — | `settings_invalid` | 1.7 |

### SPEC-US-2 : A session closes a gesture sent back to it
**Réf :** US-2; [RG-20.7], [RG-24.4].

**RG-ST44-2.1 : Resolve** `@Property` [RG-20.7]
- **Réf AC :** [US-2/AC-2.1 to 2.3]
- **Action :** `agents.gesture.resolve(gesture, tool, copy)`, not `pilot_only`, mutating. Output `{id, result: "resolved"|"already"}`.
- **Expression formelle :** reader not matching the carrier identity or unknown id → `gesture_unknown` (RG-ST44-3.1); recipient `pilot` → `gesture_not_sent_back`; deleted → `gesture_not_sent_back`; `done` → success `already`; else (active, recipient agent) `SetStatus done` through the module. A session never closes a pilot-addressed gesture (RG-20.7).
- **Cas d'erreur :** as listed.

**RG-ST44-2.2 : Withdraw one's own gesture** `@Property` [RG-20.2, RG-20.7, cadre 05b N-3] (arbitration Q1 (b), 2026-12-05)
- **Action :** `agents.gesture.resolve(gesture, tool, copy, as: "withdrawn")`; `as` is `resolved` (default, RG-ST44-2.1) or `withdrawn`. Not `pilot_only`, mutating. Output `result: "withdrawn"|"already"`.
- **Expression formelle :** reader not matching the carrier identity or unknown → `gesture_unknown`; `deleted` → `already`; `done` → `gesture_not_authorizable` (a decision already taken is never retracted); `executing` → `gesture_executing`; else, whatever the recipient, one apply: `SetStatus deleted` and `authorized` cleared. The reading is then `withdrawn` ("withdrawn by the agent"), never `answered` nor `done`: the item is `deleted`, not `done`.

#### Matrice de cas — US-2

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Resolve a sent-back gesture | Nominal | carrier identity | recipient agent | `done`, its edges stop blocking | 2.1 |
| 2 | Resolve a pilot-addressed gesture | Erreur | carrier identity | recipient pilot | `gesture_not_sent_back`, nothing written | 2.1 |
| 3 | Resolve twice | Edge | twice | done | second `already` | 2.1 |
| 4 | Resolve by another session | Erreur | other identity | — | `gesture_unknown` | 2.1, 3.1 |
| 5 | Withdraw own gesture (pilot-addressed, authorized) | Nominal | `as=withdrawn` | active | `deleted`, authorization cleared, reading `withdrawn` | 2.2 |
| 6 | Withdraw twice / withdraw a decided gesture / while executing | Edge | `as=withdrawn` | deleted / done / executing | `already` / `gesture_not_authorizable` / `gesture_executing` | 2.2 |

### SPEC-US-3 : The session reads what became of its gesture
**Réf :** US-3; [RG-25.6] readable-by-the-session route, [AC-25.6].

**RG-ST44-3.1 : Reader identity** `@Invariant` [RG-21.10, PL-14, PROP-33]
- **Réf AC :** [US-4/AC-4.1, 4.3]
- **Expression formelle :** `allowed(g, reader) ⇔ clean(reader.caller ∨ "") = clean(g.session) ∧ clean(reader.tool) = clean(g.tool) ∧ clean(reader.copy) = clean(g.copy)`, `clean` = `strip_control`; both `tool` and `copy` required (usage error if missing). `¬allowed ∨ g unknown ∨ g has no extension` → the same refusal `gesture_unknown`, message `no such gesture for this identity`, no field naming which case. No side effect on refusal. Every reading carries `depositor: unverified` while `verified = 0` (always, until ST-38a, which adds the verified path: launched session token).
- **Portée :** the rule governs `agents.reply` and `agents.gesture.resolve` only. It is a rule of delivery, not of secrecy: the observation views of RG-ST44-3.7 stay open.
- **Cas d'erreur :** as above. Accepted risk: another process of the same account that declares the same `(session, tool, copy)` reads the answer (threat model).

**RG-ST44-3.7 : Observation views stay open and stay minimal** `@Invariant` [AC-4.5, DA F-1]
- **Réf AC :** [US-4/AC-4.5]
- **Expression formelle :** `agents.gesture.list` rows gain exactly three columns from stored fields (no git): `to` (`pilot` | `agent`), `authorization` (`yes` | `no`), `stale` (`yes` | `no`). No column carries a reason, a head, a note, an option label or a `next` line. `arbitre item list|show` are unchanged. None of the three applies the identity rule.
- **Cas d'erreur :** none.

**RG-ST44-3.2 : State of the reading** `@Property` [RG-25.4, 25.6, 25.2]
- **Réf AC :** [US-3/AC-3.1 to 3.4]
- **État externe requis :** the item, its extension, `playable`, the copy's git state (only for an authorized "to authorize" gesture).
- **Simulateur nécessaire :** `SimRepo` (head, dirty, absent, error) and sessions simulated by distinct `ARBITRE_SESSION` values.
- **Expression formelle :** first matching row wins:

| # | Condition | State |
|---|---|---|
| 1 | item `deleted` | `withdrawn` |
| 2 | item `done` ∧ `chosen` present | `answered` (`option` = key, `label` from the item's options) |
| 3 | item `done` | `done` |
| 4 | `recipient = agent` | `sent_back` (`note` from `sent_back` if present) |
| 5 | `executing` non-empty | `executing` |
| 6 | `stale` non-empty | `stale` (reason from the field) |
| 7 | `authorized` non-empty ∧ form `authorize` ∧ (`authorized.fingerprint ≠ fingerprint` ∨ copy not conforming) | `stale` (live reason: `gesture_changed` \| `head_moved` \| `tracked_modified` \| `copy_missing`) |
| 8 | `authorized` non-empty | `authorized` |
| 9 | otherwise | `waiting` |

  `blocked = id ∉ playable`. `outcome` is shown whenever `last_outcome` decodes, in any state. The copy is read only for row 7; a `Repo` failure other than absence keeps row 8 and adds `warning: copy not checked (<reason>)`. A field that does not decode is treated as absent and adds `warning: <field> unreadable`. `next` is one line per state (UX table), never empty; for `stale` it depends on the reason: `head_moved` and `gesture_changed` → "deposit it again from your current head (same deposit command); the pilot will give a new go"; `tracked_modified` → "commit or revert your changes to tracked files, then deposit it again from your current head; the pilot will give a new go"; `copy_missing` → "the working copy is missing: restore it, or deposit from another copy; the pilot will give a new go" (DA F-3).
- **Cas d'erreur :** row order is the tie-break (a deleted gesture is `withdrawn` whatever else is stored).

**RG-ST44-3.3 : Reading writes nothing** `@Invariant` [D-3]
- **Réf AC :** [US-3/AC-3.8]
- **Expression formelle :** `agents.reply` has `mutating = false`; the store's records are identical before and after any number of readings.

**RG-ST44-3.4 : Reading all** `@Invariant` [AC-3.5]
- **Réf AC :** [US-3/AC-3.5], [US-4/AC-4.2]
- **Expression formelle :** without `--gesture`, the result lists exactly the gestures `g` with `allowed(g, reader)`, in deposit order (item creation order), each as `{id, state, form, title}`; none for others; empty list is success, not an error.

**RG-ST44-3.5 : Outcome contract with ST-37** `@Invariant` [AC-3.3]
- **Réf AC :** [US-3/AC-3.3]
- **Expression formelle :** `last_outcome` absent → `outcome` absent from the reading ("empty"); `{"result":"success","at":t,"copy_changed":b}` → `outcome: success`; `copy_changed = true` adds the line `copy changed during the run`. Any `result` outside the three words is unreadable (warning). This story writes neither field.

**RG-ST44-3.6 : Redeposit after a stale revision** `@Property` [RG-25.2 "stale", AC-3.6]
- **Amended 2026-12-22** (RG-ST37-1.2): a redeposit from the same head is also sealed again when the gesture is marked stale, or when the work item or the project is no longer the sealed one; the reading then says `stale`, reason `origin_changed`.
- **Réf AC :** [US-3/AC-3.2, 3.6]
- **État externe requis :** the copy's head.
- **Expression formelle :** a deposit of form `authorize` whose key matches an **active** item (ST-33 RG-ST33-1.7) first reads `head(copy)`. If `head = stored revision` the result is ST-33's `already deposited`, unchanged. Otherwise the deposit is sealed against the copy as a new deposit (RG-ST33-5.1: refusal if the copy is absent, dirty or the declared revision differs from head), then, in one atomic apply, `revision` and `fingerprint` take the new values, `authorized` and `stale` are cleared, missing `--unblocks` edges are added, and the result is `redeposited <id>` (JSON `result: "redeposited"`). If `executing` is non-empty the deposit is refused with `gesture_executing`. The item id, creation time and edges are kept. `deposited_at` is not changed.
- **Cas d'erreur :** copy dirty or absent → ST-33's `gesture_copy_invalid`, nothing changed (the gesture stays `stale`).

#### Matrice de cas — US-3

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Nothing answered yet | Nominal | reply | active, pilot | `waiting`, `blocked: no` | 3.2(9) |
| 2 | Blocked gesture | Nominal | reply | blocker active | `waiting`, `blocked: yes` | 3.2(9) |
| 3 | Authorized | Nominal | reply | authorized, copy conforming | `authorized`, `outcome` empty | 3.2(8), 3.5 |
| 4 | Authorized then the session committed | Erreur | reply | authorized, head moved | `stale`, reason `head_moved`, sentence "deposit it again…" | 3.2(7) |
| 5 | Go refused as stale | Erreur | reply | `stale` written by the go | `stale` until redeposit | 3.2(6) |
| 6 | Redeposit from the new head | Nominal | same deposit command | `stale`, copy clean at new head | `redeposited`, new revision, next reading `waiting` | 3.6 |
| 7 | Redeposit, copy dirty | Erreur | same command | stale, tracked file modified | `gesture_copy_invalid`, still `stale` | 3.6 |
| 8 | Redeposit while executing | Erreur | same command | executing | `gesture_executing` | 3.6 |
| 9 | Same-head replay | Edge | same command | authorized | `already deposited`, authorization kept | 3.6 |
| 10 | Option chosen | Nominal | reply | decision done via `arbitre.item.choose` | `answered`, `option: b`, label | 3.2(2) |
| 11 | By-hand declared done | Nominal | reply | done | `done` | 3.2(3) |
| 12 | Execution succeeded | Nominal | reply | done, `last_outcome` success | `done`, `outcome: success` | 3.2(3), 3.5 |
| 13 | Failure on a non-critical target | Edge | reply | authorized, `last_outcome` failure | `authorized`, `outcome: failure` | 3.2(8), 3.5 |
| 14 | Failure on a critical target | Edge | reply | authorization consumed (ST-37), failure | `waiting`, `outcome: failure` | 3.2(9), 3.5 |
| 15 | Executing | Nominal | reply | `executing` set | `executing` | 3.2(5) |
| 16 | Sent back with note | Nominal | reply | recipient agent | `sent_back`, note | 3.2(4) |
| 17 | Deleted | Nominal | reply | deleted | `withdrawn` | 3.2(1) |
| 18 | git unreachable while authorized | Edge | reply | authorized | `authorized` + `warning: copy not checked` | 3.2 |
| 19 | Corrupt `last_outcome` | Edge | reply | undecodable | warning, no outcome | 3.2 |
| 20 | Several sessions | Nominal | reply per session | three sessions, one gesture each | each reads only its own, in every state | 3.1, 3.4 |
| 21 | Another session asks | Erreur | other identity | — | `gesture_unknown` | 3.1 |
| 22 | Unknown id | Erreur | any identity | — | identical `gesture_unknown` (same message and exit code as row 21) | 3.1 |
| 23 | No session id at deposit, same tool and copy | Nominal | reply | unverified depositor | read, `depositor: unverified` | 3.1 |
| 24 | Same tool, another copy | Erreur | reply | — | `gesture_unknown` | 3.1 |
| 25 | Session id at deposit, reader without | Erreur | reply | — | `gesture_unknown` | 3.1 |
| 26 | No gesture | Edge | reply, no id | none | `no gesture for this identity`, exit 0 | 3.4 |
| 27 | Many reads | Edge | reply ×50 | any | record count unchanged | 3.3 |
| 28 | Stale because tracked files are modified | Edge | reply | authorized, dirty copy | `stale`, reason `tracked_modified`, `next` says commit or revert first | 3.2 |
| 29 | Stale because the copy is missing | Edge | reply | authorized, copy deleted | `stale`, reason `copy_missing`, `next` says restore or deposit from another copy | 3.2 |
| 30 | Grant races a redeposit | Edge | grant on F1 while a redeposit writes F2 | both interleave | final reading is `stale` (`gesture_changed`), never `authorized`; the take would be refused | 1.1, 3.2(7) |
| 31 | List columns | Nominal | `agents gesture list` | authorized and stale gestures | `to`, `authorization`, `stale` as yes/no only | 3.7 |

## Dépendances identifiées

| Dépendance | Type | Description | Impact |
|-----------|------|-------------|--------|
| ST-33 (merged) | Interne | gesture items, extension, deposit path, `Settings`, `Git` | Bloquant (met) |
| ST-A1 PR 2 (merged) | Interne | `pilot_only`, `check_pilot`, `arbitre.item.choose`, `playable`, `Context.caller` | Bloquant (met) |
| ST-37 | Interne | writes `executing`, `last_outcome`; reuses the conforming-copy function and the stale writer of this story | Non-bloquant ici (fields read as absent) |
| ST-36 | Interne | calls the five pilot actions after its presence checks; uses `agents.gesture.done` for gestures | Non-bloquant ici |
| ST-34 | Interne | re-read of the main object at go (RG-25.10) happens before the call | Non-bloquant |
| ST-38a, ST-38b | Interne | verified identity; re-attach a resumed session; `send_reply` push | Non-bloquant (pull channel is here) |
| `arbitre-core` | Interne | frozen; no amendment needed | Non-bloquant |

## Conflits et ambiguïtés

| # | Règles en conflit | Description | Résolution proposée |
|---|-------------------|-------------|---------------------|
| [CONFLIT-1] | RG-25.12 (« déclarer fait » du socle) vs RG-25.8/25.4 | The foundation's generic `item.done` does not know that a blocked or executing gesture cannot be declared done | D-7: gesture-aware action here; Q2 |
| [CONFLIT-2] | RG-25.2 "au go: ST-36" (plan shared rules) vs "ST-36 touches no `arbitre-agents` file" | The copy check at go needs the module's `Repo` | D-1: the check lives in `grant`; ST-36 calls it |
| [CONFLIT-3] | ST-33 RG-ST33-1.7 (re-deposit writes nothing) vs "the session re-deposits from its new head" | A same-key deposit from a new head would otherwise return `already deposited` with the old revision forever | RG-ST44-3.6, D-10 |
| [AMB-1] | RG-20.7 "session of its chantier" vs RG-25.6 "that session alone" | Who may resolve a sent-back gesture and who may read | Strict carrier identity for both (D-4, D-9); widened by ST-38a/b |
| [AMB-2] | RG-20.2/20.7 session withdrawal | No story owns a session withdrawing its own gesture | Q1 |

## Invariants candidats (synthèse C-TDD)

### @Invariant (stateless, bloquant)
- `INV-ST44-1` : `allowed(g, reader)` is equality of the three cleaned components; unknown and not-allowed are indistinguishable (same id, message, exit code) — source : RG-ST44-3.1
- `INV-ST44-2` : the five pilot actions are `pilot_only ∧ mutating`; `agents.reply` and `agents.gesture.resolve` are not `pilot_only` — source : RG-ST44-1.6
- `INV-ST44-3` : `agents.reply` is not `mutating` and writes nothing — source : RG-ST44-3.3
- `INV-ST44-4` : the state of a reading is the first matching row of the closed table; the word set is closed and every state has a non-empty `next` — source : RG-ST44-3.2
- `INV-ST44-5` : reading all returns exactly `{g : allowed(g, reader)}` — source : RG-ST44-3.4
- `INV-ST44-6` : `settings set` writes a list that `Settings::from_text` reads back unchanged; invalid elements are refused — source : RG-ST44-1.7
- `INV-ST44-7` : `last_outcome` reading: absent → no outcome; the three results map to the three words — source : RG-ST44-3.5
- `INV-ST44-8` : `resolve` never closes a pilot-addressed gesture — source : RG-ST44-2.1

### @Property (stateful, nécessite simulateur)
- `PROP-ST44-7` : a grant racing a redeposit never leaves a reading `authorized` for an old fingerprint — simulateur : two store handles on one file, interleaved — source : RG-ST44-1.1, 3.2(7)
- `PROP-ST44-1` (PROP-33, read route; delivery, not secrecy, RG-ST44-3.1, 3.7) : with several simulated sessions each reading only its own gestures through `agents.reply` in every state; unverified depositor: same tool and copy → read, other copy → refused — simulateur : sessions by `ARBITRE_SESSION`, real temporary store — source : RG-ST44-3.1, 3.4
- `PROP-ST44-2` : the go order of checks; a refusal writes nothing except the stale notice of step 7; a repeated go changes nothing — simulateur : `SimRepo`, real git repository — source : RG-ST44-1.1, 1.5
- `PROP-ST44-3` : an authorization never survives a send-back, a redeposit from a new head, or a non-conforming copy at reading — simulateur : same — source : RG-ST44-1.3, 3.2(7), 3.6
- `PROP-ST44-4` : redeposit after stale: one item, new revision and fingerprint, no authorization, next reading `waiting`; same-head replay unchanged — simulateur : real git repository with a commit between — source : RG-ST44-3.6
- `PROP-ST44-5` : two concurrent grants (two processes, one store) leave one stored authorization and neither fails — simulateur : two processes on one SQLite file — source : RG-ST44-1.5
- `PROP-ST44-6` : `done` and `send-back` refuse while `executing` and the item, edges and extension are unchanged — simulateur : extension written through the store view (ST-37 absent) — source : RG-ST44-1.3, 1.4

## Questions pour Quentin

- **Q1 (answered (b), 2026-12-05, RG-ST44-2.2): may a session withdraw its own gesture (RG-20.7 "retired by the agent")?** (a) not in this story, the pilot closes or deletes it; (b) add `agents.gesture.resolve --as withdrawn`, about 30 minutes. *Recommendation: (a)*: the specs place retirement with sources (ST-34) and cleanup (ST-39); a stale gesture is already handled by redeposit. Default if unanswered: (a).
- **Q2 : how does the interface declare a gesture done?** (a) through `agents.gesture.done`, which refuses blocked and executing gestures (this story, as specified); (b) amend the frozen foundation `arbitre.item.done`; (c) leave the generic action unguarded. *Recommendation: (a)*: no amendment, small. ST-36 must call it for gestures.
- **Q3 : a resumed session under a new identifier cannot read until ST-38b re-attaches it. Accept?** (a) yes, strict "that session alone" (as specified); (b) also accept another session of the same work stream. *Recommendation: (a)*: it is the arbitrated rule (RG-25.6); S7 shows a resume without flags keeps the same id.
- **Q4 : the observation views stay open (DA F-1).** Any session can already see, through `arbitre item show` and `agents gesture list`, that another session's gesture is done and which option was chosen. (a) accept: RG-25.6 is about delivery and about no other session being tasked to verify, the threat model is errors and traceability; (b) make those views identity-aware (a foundation amendment for `item show`, and the pilot's own view would need an author-based exception). *Recommendation: (a)*; this story adds only yes/no facts to the list.
