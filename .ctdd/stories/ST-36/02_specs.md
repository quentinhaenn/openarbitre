# Functional specifications — ST-36: The stack on screen, the presence window and the go

## Traceability
- Source: `01_story.md` (US-1 to US-6), `01b_ux.md` (UX-1 to UX-14); frame `.ctdd/cadre/02_specs.md` SPEC-US-25 (RG-25.1 to 25.3, 25.5, 25.8, 25.10 to 25.13, 25.15), RG-21.7, RG-23.5, RG-23.6, RG-24.3; `.ctdd/cadre/04_plan.md` v4.1 § ST-36, PL-14; `03_archi.md` (cadre) "Fenêtre de présence et WebAuthn"; `05b_da_specs_v4.md` (threat model); spike S6; merged code at `9c2a051`: ST-35 (`serve/`, `crates/web`, `expose.rs`, `refresh.rs`, `presence_required` seam in `routes.rs`), ST-A1 (`pilot_only`, `Actor`, `arbitre.item.*`, `arbitre.settings.set`), ST-33, ST-06; ST-44 (`st-44/story`, not merged: five pilot actions, list columns).
- Date: 2026-12-05. Status: DRAFT v2 (folds DA iteration 1: F-1 to F-7; v1 in `history/02_specs_v1.md`). Rule ids `RG-ST36-n.m` (n = US); frame rule in brackets. Mutation: suspended this sprint, no rule depends on it.

## Domain glossary

| Term | Definition |
|---|---|
| presence window | In-memory state of the serving machine: open from a valid proof until `W` has passed, the screen locked, the pilot closed it, or the process restarted. Pure type `PresenceWindow` in `core/presence.rs`. |
| proof | A WebAuthn assertion by an enrolled authenticator over a challenge of the machine, user presence and user verification set. |
| challenge | 32 random bytes made by the machine, bound to a purpose (`open`, `enrol`, or `go` with a gesture id and fingerprint), valid 2 minutes, usable once. |
| authenticator | An enrolled public key (SPKI, ES256) with a label; record `arbitre/authenticator/<id>`, format declared here (`core/presence.rs`). |
| pilot route | `POST /api/pilot/<action>`: the only way a catalogue action marked `pilot_only` runs from the interface. |
| gate | The ordered checks the machine runs on a pilot route request before it calls the action (RG-ST36-4.1). |
| card | The pure view of one gesture: kind, state, facts, the closed list of actions it offers. |
| main object | The first object of a gesture (ST-33), read again at the forge at the go. |
| critical | The gesture's target is in the pilot's critical targets (ST-44 `settings`); the deposit already forces scope `production` for it. |
| seen | What the page displayed and sends back with an action: gesture fingerprint and the main object's version. |
| `W` | The window duration in minutes, setting `arbitre.presence_minutes`, default 15. |
| refresh loop | The thread of `serve/refresh.rs` that calls `arbitre_sources::refresh` (ST-34) at a fixed pace. |

## Decided inputs (recorded with their reason)

| # | Decision | Rule |
|---|---|---|
| D-1 | **Pilot actions run on their own route**, `POST /api/pilot/<action>`, whose body wraps the action input with `seen`, `confirm`, `proof`. The generic `/api/<action>` keeps refusing `pilot_only` actions with `presence_required` (the ST-35 parity behaviour), with a new message. Reason: the action schemas are frozen by the catalogue; extra fields would fail `conforms`. | 5.1 |
| D-2 | **Screen lock is polled every 2 s while a window is open, and read at every request**; no notification observer, no run loop on the main thread. Reason: S6 recommends the poll as the source of truth; the notification names are private; the poll costs nothing at rest and meets the 2 s criterion. A lock shorter than the poll period is not seen (unlocking needs the pilot's own credential). | 3.1, 3.2 |
| D-3 | **A challenge is consumed when its verification completes**, valid or not. A refused go after a valid proof therefore needs a new proof. Reason: no oracle, simplest state. | 3.3 |
| D-4 | **Refresh pace 30 s, each run bounded to 10 s, one at a time.** Worst case from "done on the forge" to "gone from the screen": 30 + 10 + about 2 s, under 60 s. The pace is a constant of `serve`, not a setting. | 1.2, 1.3 |
| D-5 | **`W` limits 1 to 480 minutes**, validated by the pilot route before it calls `arbitre.settings.set` (the generic action cannot know the key); a stored value out of limits reads as 15. | 6.2 |
| D-6 | **The last authenticator cannot be removed** (refusal `last_authenticator`). Reason: with none enrolled, enrolment is open without a proof; keeping one closes that door. Amends AC-3.7 of the story. | 3.5 |
| D-7 | **Origin for proofs is `http://localhost:<port>` exactly**; a page loaded from `127.0.0.1` cannot enrol or prove (WebAuthn needs a host name) and says so. | 3.3 |
| D-8 | **Production confirmation text** is the gesture's target; if it has none, the main object's locator; if it has neither, a production go is refused `nothing_to_name`. | 4.4 |
| D-9 | **Gesture facts come from `agents.gesture.show`** (read-only, lane A, Q1 (a)): command, scope, target, critical, objects with versions, fingerprint, revision, copy, steps, address, question, options, `modified_at` (the machine time at which the command content last changed: first deposit, or a redeposit that changed the fingerprint; never moved by a grant, a stale marker, a send-back or a read; F-5), state. ST-36 writes no file of `arbitre-agents` (plan, § Collisions). | 2.1, 4.1 |
| D-10 | **Platforms**: the window opens only where the lock state can be read (macOS); elsewhere the open refuses `lock_unreadable`. Tests inject the lock reader and the clock. | 3.2 |

## Specifications per user story

### SPEC-US-1 : The stack on screen
**Réf :** US-1; [RG-21.7, RG-23.5, RG-23.6, RG-34.x].

**RG-ST36-1.1 : Stack screen model** `@Invariant` [US-1/AC-1.1, 1.4, 1.6]
- **Expression formelle :** `screen(docs, now) = f(plan.now doc, stack list doc, source ages)` is a pure function of its inputs: stack rows in the order of the documents, one current gesture with its `why`, at most one pinned question with the count of others; `stack = ∅ ∧ ∃ source: age > max_age ⇒ NotUpToDate(oldest age)`, never `Empty`; a source in error shows `unknown` with the age of its last good reading; a document that is refused shows its message as a banner; an unexpected document shows the ST-35 "does not understand" banner.
- **Cas d'erreur :** document of an unknown shape → banner, never a panic.

**RG-ST36-1.2 : Refresh loop** `@Property` [RG-21.7, RG-23.5; US-1/AC-1.3, 1.5]
- **État externe requis :** clock, sources (ST-34 `refresh`).
- **Simulateur nécessaire :** clock + simulated `refresh` (counts calls, can block, can fail).
- **Expression formelle :** while the server runs, at most one `refresh` is in flight; a run starts every 30 s (D-4); each run is given a deadline of 10 s that `refresh` must honour (ST-34's `gh` runner kills its subprocess at the deadline; contract in Dependencies); the loop never detaches a run and never starts a second one while one runs; a run still going 20 s after it started is logged once (`refresh stuck`) and counted as a failed reading, so the screen shows the age growing (F-4); no run starts when no source module is enabled; the loop adds no other timer; the loop thread is in the documented thread set of the idle test; `refresh` itself writes the results, the loop writes nothing.
- **Cas d'erreur :** `refresh` panics → contained, the next run starts at its time; the process does not stop.

**RG-ST36-1.3 : Done on the forge leaves the screen within a minute** `@Property` [RG-21.7; US-1/AC-1.3]
- **Expression formelle :** `status(g) := done at forge time t ⇒ g ∉ stack on screen at t + 60 s`, by RG-ST36-1.2 (read at most 30 s later, 10 s bound), the store write signal of ST-35 and the page's re-read on the signal (at most 2 s).
- **Cas d'erreur :** source unreachable → RG-ST36-1.1 (`unknown` with age), never silently kept as up to date.

**RG-ST36-1.4 : The page re-reads on the change signal** `@Invariant` [US-1/AC-1.2]
- **Expression formelle :** the page asks `/api/changes` as in ST-35 and, on a new generation, re-reads the stack documents and the cards on screen; it sets no other timer while no window is open.

#### Matrice de cas — US-1

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Nominal | Nominal | docs with 3 items, a current, a question | — | rows in order; current with why; question with "2 more waiting" | 1.1 |
| 2 | Empty, fresh | Nominal | empty stack | sources read 20 s ago | "Nothing to do. Sources read 20 s ago." | 1.1 |
| 3 | Empty, stale | Erreur | empty stack | a source age 5 min over limit | "Not up to date: <source> not read since <time>" | 1.1 |
| 4 | Source unreachable | Erreur | items depending on it | last good reading 14:02 | rows show `unknown` and the age | 1.1 |
| 5 | Done on the forge | Nominal | refresh reads "merged" | gesture in stack | gone at most 42 s later (bound 60 s) | 1.2, 1.3 |
| 6 | Refresh overruns its deadline | Edge | simulated `refresh` ignores the 10 s deadline | — | logged once at 20 s, counted as failed, no second run in flight, next run after it ends | 1.2 |
| 7 | Refresh panics | Erreur | — | — | contained; loop continues | 1.2 |
| 8 | Sent back gesture | Edge | recipient agent | — | not in the pilot's stack (the stack action's own rule) | 1.1 |
| 9 | Module not enabled | Erreur | catalogue refuses | — | banner with the message | 1.1 |
| 10 | Unknown document shape | Erreur | garbage | — | "does not understand" banner | 1.1 |

### SPEC-US-2 : The gesture cards
**Réf :** US-2; [RG-25.1, RG-24.3, RG-25.8, RG-25.3 (branch info), RG-25.5].

**RG-ST36-2.1 : Card model** `@Invariant` [US-2/AC-2.1 to 2.3, 2.5]
- **Expression formelle :** `card(show doc) = (kind, state, facts, actions)`, a pure function. Kind `authorize` shows command, scope, target, copy, revision, directory, main object, category, fingerprint and the branch line; kind `by_hand` shows address, steps, category; kind `decision` shows the question and the options. Every card shows the depositor marker (`unverified depositor` unless verified), the category in words, and `critical target` when `critical`.
- The branch line: `protected branch` / `a working branch revision` / absent when not known; never a refusal (N3-10).

**RG-ST36-2.2 : Actions offered, closed table** `@Invariant` [US-2/AC-2.4; RG-25.8; UX-8]
- **Expression formelle :** `actions(card)` by state, and no other:

| State (from the reading of ST-44 / the stored fields) | Offered | Instead shown |
|---|---|---|
| waiting, authorize kind, playable, recipient pilot | go, send back, done | — |
| waiting, by_hand | done, send back | — |
| waiting, decision | one per option, send back | — |
| blocked (not playable) | none | `Blocked by: <ids>`, an unknown blocker named as such |
| authorized | withdraw go, send back | authorization time, fingerprint |
| stale | send back | the reason and its instruction (ST-44 words) |
| executing | none | `Executing since <time>` |
| answered / done | none | the answer / `Done` |
| sent back (recipient agent) | none | `Sent to the agent` with the note |
| withdrawn by the agent | none | `Withdrawn by the agent` |

- A `next gesture` link is always offered when another gesture is in the stack.

**RG-ST36-2.3 : Refusal wording** `@Invariant` [US-2/AC-2.6; UX-7]
- **Expression formelle :** each refusal id the pilot route can return maps to one plain sentence beginning "Refused:": `presence_required`, `proof_required`, `proof_invalid`, `proof_expired`, `confirmation_required`, `production_too_recent` (with seconds left), `nothing_to_name`, `object_changed`, `not_verifiable`, `gesture_changed`, `gesture_not_playable` (blockers), `gesture_revision_stale` (reason and instruction), `gesture_executing`, `gesture_not_authorizable`, `gesture_note_invalid`, `last_authenticator`, `lock_unreadable`, `settings_invalid`, `storage_unavailable`, and a catch-all that prints the server's message verbatim. The id is never the only text.

**RG-ST36-2.4 : Addresses** `@Invariant` [US-2/AC-2.7; UX-13]
- **Expression formelle :** `link(address) = anchor(rel="noopener noreferrer", new tab)` iff the address starts with `https://`; else plain text.

#### Matrice de cas — US-2

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Authorize card | Nominal | show doc | waiting, playable | all facts, Go offered | 2.1, 2.2 |
| 2 | By hand card | Nominal | show doc | waiting | address link, steps, Done offered, no Go | 2.1, 2.2 |
| 3 | Decision card | Nominal | 3 options | waiting | 3 buttons | 2.2 |
| 4 | Blocked | Erreur | blocker active | — | no actions, blockers named | 2.2 |
| 5 | Unknown blocker | Edge | blocker `unknown` | — | named "unknown (source unreachable)" | 2.2 |
| 6 | Stale card | Edge | `stale: head_moved` | — | instruction sentence, no Go | 2.2 |
| 7 | Authorized | Nominal | authorization present | — | Withdraw go | 2.2 |
| 8 | Unverified depositor | Nominal | verified false | — | marker as text | 2.1 |
| 9 | Critical | Nominal | `critical` true | — | "critical target" marker | 2.1 |
| 10 | `http://` address | Erreur | address http | — | not a link | 2.4 |
| 11 | Branch unknown | Edge | no branch info | — | no branch line, no refusal | 2.1 |
| 12 | Unknown refusal id | Edge | new id | — | "Refused: " + the message verbatim | 2.3 |

### SPEC-US-3 : The presence window
**Réf :** US-3; [RG-25.11, AC-25.9].

**RG-ST36-3.1 : The window machine** `@Property` [RG-25.11; US-3/AC-3.1 to 3.5]
- **État externe requis :** clock, screen lock state.
- **Simulateur nécessaire :** manual clock + lock reader returning locked, unlocked or unreadable.
- **Expression formelle :** `PresenceWindow` is a value `{opened_at, minutes, closed}`; `open(proof_ok, now, minutes)`: `¬proof_ok → closed state`; `is_open(now, lock) ⇔ ¬closed ∧ now − opened_at < minutes·60 s ∧ lock = unlocked`; an observation of `locked` or `unreadable` sets `closed` for good (a later unlock does not reopen); `close()` sets `closed`; `remaining(now)` is `minutes·60 − (now − opened_at)`, never negative; a clock that goes backwards counts as elapsed 0 (never extends). Held in the memory of `serve` only.
- **Cas d'erreur :** proof invalid → state unchanged; open while open → a new proof is verified and restarts `opened_at` (extension is a new opening).

**RG-ST36-3.2 : Lock watch** `@Property` [RG-25.11; US-3/AC-3.3; D-2, D-10]
- **Expression formelle :** while a window is open, a watcher reads the lock state every 2 s and feeds `is_open`; every request that needs the window reads the lock state first; while no window is open nothing reads it and the thread does not exist (no wake-up at rest). `locked` observed ⇒ window closed within 2 s, and the next `GET /api/presence` says `closed` with reason `screen_locked`. A read failure counts as `unreadable`.
- **Cas d'erreur :** non-macOS: the open is refused `lock_unreadable` (D-10).

**RG-ST36-3.3 : Challenge and assertion** `@Invariant` for the verification function, `@Property` for the challenge store [RG-25.11, 25.13; US-3/AC-3.2, 3.6]
- **Expression formelle :** `verify(assertion, challenge, key, origin) = ok ⇔` `clientDataJSON.type = "webauthn.get" ∧ clientDataJSON.challenge = challenge ∧ clientDataJSON.origin = "http://localhost:<port>" ∧ crossOrigin ∈ {absent, false} ∧ rpIdHash = SHA-256("localhost") ∧ flags.UP ∧ flags.UV ∧ authenticatorData has no trailing bytes ∧ credential id is enrolled ∧ ES256(key, authData ‖ SHA-256(clientDataJSON)) valid`. The signature counter is ignored (S6). Each alteration of each field makes it fail.
- Challenge store (memory): at most 8 live; the oldest is dropped when a ninth is made; a challenge older than 120 s is `proof_expired`; consumed when its verification completes (D-3); a challenge presented for another purpose, gesture id or fingerprint than the one it was made for fails `proof_invalid`.
- **Cas d'erreur :** unknown challenge, replay → `proof_invalid`; stale → `proof_expired`; page loaded from another host name → `proof_invalid` with the sentence "open http://localhost:<port>" (D-7).

**RG-ST36-3.4 : Enrolment** `@Property` [RG-25.11; US-3/AC-3.7, 6.3]
- **Expression formelle :** `enrol(attestation, challenge)` verifies `type = "webauthn.create"`, challenge, origin, `rpIdHash`, UP and UV, `alg = −7`, SPKI P-256 parsed, attestation `none`, and stores `arbitre/authenticator/<id>` = `{credential_id, spki, alg, label, created_at}` with `id` = first 16 bytes of SHA-256 of the credential id, base64url. Allowed `⇔ no authenticator is enrolled ∨ window open`. At most 8 authenticators; a ninth → `authenticator_limit`. A label is 1 to 40 characters, one line, no control character; empty → "Authenticator <n>". Enrolling the same credential twice changes nothing.
- A first enrolment does not open the window (the pilot opens it with a proof afterwards).
- **Cas d'erreur :** `alg ≠ −7`, SPKI not P-256, attestation not `none`, bad origin, wrong challenge → refused, nothing stored.

**RG-ST36-3.5 : Removal** `@Invariant` [US-3/AC-3.7; D-6]
- **Expression formelle :** `remove(id)` needs the open window; unknown id → success `changed = false`; removing the only enrolled authenticator → `last_authenticator`. Removing the one that opened the open window does not close it.

**RG-ST36-3.6 : Reading the state** `@Invariant` [US-3/AC-3.3]
- **Expression formelle :** `GET /api/presence` returns `{open, remaining_s, expires_at, reason_closed, minutes, authenticators: [{id, label, created_at}]}` with no key material and no challenge; it never writes; it reads the lock only when a window is open.

**RG-ST36-3.7 : Close** `@Invariant` [US-3/AC-3.4, 3.5]
- **Expression formelle :** `POST /api/presence/close` sets `closed` (no proof needed); a restart of the process leaves no window open.

#### Matrice de cas — US-3

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Open with a valid proof | Nominal | assertion | enrolled, challenge fresh | open, 15 min | 3.1, 3.3 |
| 2 | Replay of the same proof | Erreur | same assertion | challenge consumed | `proof_invalid` | 3.3 |
| 3 | Proof for another challenge | Erreur | — | — | refused | 3.3 |
| 4 | Another origin | Erreur | clientData origin evil | — | refused | 3.3 |
| 5 | UV flag missing | Erreur | flags 0x01 | — | refused | 3.3 |
| 6 | Altered signature | Erreur | one bit flipped | — | refused | 3.3 |
| 7 | Trailing bytes in authData | Erreur | — | — | refused | 3.3 |
| 8 | Challenge 3 min old | Erreur | — | — | `proof_expired` | 3.3 |
| 9 | Ninth challenge | Edge | 9 requests | — | the oldest fails when used | 3.3 |
| 10 | Window expires | Nominal | clock +15 min | open | closed, reason `expired` | 3.1 |
| 11 | Screen locks | Nominal | lock = locked | open | closed within 2 s, reason `screen_locked`; unlock does not reopen | 3.1, 3.2 |
| 12 | Lock unreadable | Erreur | reader fails | open | closed | 3.2 |
| 13 | Closed, nothing reads the lock | Edge | no window | — | zero reads, no thread | 3.2 |
| 14 | Clock goes back | Edge | now < opened_at | open | remaining not above `W` | 3.1 |
| 15 | First enrolment | Nominal | attestation none, alg −7 | none enrolled | stored; window stays closed | 3.4 |
| 16 | Enrolment, alg −257 | Erreur | — | — | refused, nothing stored | 3.4 |
| 17 | Second enrolment, window closed | Erreur | — | one enrolled | `presence_required` | 3.4 |
| 18 | Ninth authenticator | Erreur | — | 8 enrolled | `authenticator_limit` | 3.4 |
| 19 | Remove the last | Erreur | — | one enrolled | `last_authenticator` | 3.5 |
| 20 | Restart | Nominal | process restarted | window open | closed | 3.7 |
| 21 | Page at 127.0.0.1 | Erreur | origin `http://127.0.0.1:8406` | — | refused with the sentence naming localhost | 3.3 |
| 22 | Cancel at the OS prompt | Edge | page error | — | window stays closed, message | (page) |

### SPEC-US-4 : The go
**Réf :** US-4; [RG-25.2, 25.3, 25.5, 25.8, 25.10, 25.13].

**RG-ST36-4.1 : The gate** `@Property` [RG-25.13; US-4/AC-4.1 to 4.3, 4.8; US-5/AC-5.1]
- **État externe requis :** window, clock, store, forge, authenticators.
- **Simulateur nécessaire :** clock + simulated authenticator (valid, refused proofs) + simulated `Forge` (version changes, unreachable) + lock reader.
- **Expression formelle :** a pilot route request for action `a` on item `x` is accepted `⇔` all hold, checked in this order, first failure wins and writes nothing:
  1. route and exposure (RG-ST36-5.1) and `a ∈ pilot_only`;
  2. window open (lock read now): else `presence_required`;
  3. if `x` is a gesture: `seen.fingerprint = current fingerprint`: else `gesture_changed`;
  4. if `a = grant`: `critical(x) ⇒` a valid proof bound to `(x, fingerprint)` (RG-ST36-4.5): else `proof_required` / `proof_invalid` / `proof_expired`;
  5. if `a = grant ∧ scope = production`: confirmation and 30 s (RG-ST36-4.4);
  6. if `a = grant`: re-read of the main object (RG-ST36-4.3);
  6b. the window is read again, lock included (F-3): closed since step 2 ⇒ `presence_required`, nothing written;
  7. the action is called with author `UiUser`, whose own checks (ST-44: playable, copy conforming, not executing, first answer wins) decide the rest.
- Pilot actions other than `grant` stop after step 3; `arbitre.settings.set` and `agents.settings.set` after step 2 and the validation of RG-ST36-6.2.
- **Cas d'erreur :** a refusal at 4 to 6 is logged (RG-ST36-5.3), nothing is written, the answer is the standard refusal document.

**RG-ST36-4.2 : The card read** `@Invariant` [D-9]
- **Expression formelle :** steps 3 to 6 take the gesture's facts from one `agents.gesture.show` read made at the start of the gate; the gate does not parse the store itself. A `show` that fails or lacks a required field refuses the go `storage_unavailable` (never accepted by default).

**RG-ST36-4.3 : Fresh read of the main object** `@Property` [RG-25.10; US-4/AC-4.2]
- **Expression formelle :** `main(x)` absent ⇒ step skipped. Else `Forge::read(kind, locator)` once, bounded by the port's own time limit: `Ok(o) ∧ o.version = seen.version ∧ o.version = card.main_version` ⇒ pass; `o.version ≠ seen.version` ⇒ `object_changed` with both versions; `Err` ⇒ `not_verifiable` with the port's reason. The time between display and go is never a reason (a 60 s old display passes if nothing changed).
- The call is made without holding any lock of the store or the window, by blocking on the port's future from the worker thread; its time limit is the adapter's (ST-34), at most 10 s; the gate adds no thread (F-7).

**RG-ST36-4.4 : Production confirmation and delay** `@Invariant` for the decision, `@Property` for the clock [RG-25.3; US-4/AC-4.4]
- **Expression formelle :** `scope = production ⇒ confirm.target = expected(x)` (D-8, exact comparison after trimming one pair of surrounding spaces) else `confirmation_required`; `expected` empty ⇒ `nothing_to_name`; then `now − modified_at(x) ≥ 30 s` on the machine's clock, else `production_too_recent` with `seconds_left = ceil(30 − elapsed)`. A window never replaces this (N-14).
- A scope other than production ignores `confirm`.

**RG-ST36-4.5 : Fresh proof for a critical target** `@Property` [RG-25.11; US-4/AC-4.5]
- **Expression formelle :** `critical(x) ⇒` the request carries a proof whose challenge was made for purpose `go`, gesture `x`, fingerprint `f = seen.fingerprint`; the proof is verified (RG-ST36-3.3) and consumed. A proof made for `(x', f')` or `(x, f')` fails `proof_invalid`. An open window does not replace it. `¬critical(x)` ⇒ a proof, if sent, is ignored (and left unconsumed).
- Challenge request: `POST /api/presence/challenge` with `{purpose: "open" | "enrol" | "go", id?, fingerprint?}`. Purpose `open` never needs a window (F-1). Purpose `enrol` needs an open window unless no authenticator is enrolled. Purpose `go` needs an open window, the gesture must exist and the fingerprint must equal its current one, else `gesture_changed`.

**RG-ST36-4.6 : First answer wins** `@Property` [RG-25.9 (V1), RG-25.13; US-4/AC-4.6]
- **Expression formelle :** two identical go requests for one gesture leave one `authorized` value; the second answer carries `changed = false` and the page says "Already authorized". The gate never turns the second into an error.

**RG-ST36-4.7 : The other pilot answers** `@Invariant` [US-4/AC-4.7, 4.8]
- **Expression formelle :** the screen maps: go → `agents.gesture.grant(id, fingerprint)`; withdraw → `agents.gesture.revoke(id)`; send back → `agents.gesture.send-back(id, note?)` (note 0 to 200 characters, one line, checked on the page and again by the action); done on a gesture → `agents.gesture.done(id)`; done on another item → `arbitre.item.done(id)`; an option → `arbitre.item.choose(id, option)`. For a gesture, step 3 of the gate applies to all of them; there is no production or critical rule outside the go.

#### Matrice de cas — US-4

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Go nominal | Nominal | grant, seen ok | window open, not critical, scope merge | authorized, `changed = true` | 4.1 |
| 2 | Go, no window | Erreur | grant | closed | `presence_required`, nothing written | 4.1 |
| 3 | Go on changed gesture | Erreur | old fingerprint | redeposited | `gesture_changed` | 4.1 |
| 4 | Main object moved on | Erreur | seen v7 | forge says v8 | `object_changed`, nothing written | 4.3 |
| 5 | Forge unreachable | Erreur | — | `Err` | `not_verifiable`, nothing written | 4.3 |
| 6 | Display 60 s old, nothing changed | Edge | — | forge v7 | accepted | 4.3 |
| 7 | No main object | Edge | gesture without object | — | step skipped, accepted | 4.3 |
| 8 | Production, no confirmation | Erreur | confirm absent | scope production | `confirmation_required` | 4.4 |
| 9 | Production, wrong text | Erreur | "prod" vs "prod-eu" | — | `confirmation_required` | 4.4 |
| 10 | Production, changed 10 s ago | Erreur | confirmation ok | clock | `production_too_recent`, 20 s | 4.4 |
| 11 | Production, exactly 30 s | Edge | — | modified 30.0 s ago | accepted | 4.4 |
| 12 | Production, nothing to name | Erreur | no target, no object | — | `nothing_to_name` | 4.4 |
| 13 | Critical, no proof | Erreur | — | window open | `proof_required` | 4.5 |
| 14 | Critical, proof for another gesture | Erreur | — | — | `proof_invalid` | 4.5 |
| 15 | Critical, proof for old fingerprint | Erreur | — | redeposited | `proof_invalid` | 4.5 |
| 16 | Critical, valid proof | Nominal | — | — | authorized; the next critical go needs a new proof | 4.5 |
| 17 | Critical, proof then forge unreachable | Edge | — | — | `not_verifiable`; the proof is spent | 4.5, D-3 |
| 18 | Double click | Edge | grant twice | — | one authorization, second `changed = false` | 4.6 |
| 19 | Blocked / stale / executing | Erreur | grant | ST-44 refusals | the action's error shown on the card | 4.1 (7) |
| 20 | Withdraw the go | Nominal | revoke | authorized | waiting | 4.7 |
| 21 | Done on a changed display | Erreur | done | redeposited | `gesture_changed` | 4.7 |
| 22 | Done on a plain item | Nominal | `arbitre.item.done` | not a gesture | done | 4.7 |
| 23 | Option on a decision | Nominal | choose | window open | chosen | 4.7 |
| 24 | Send back with 201 characters | Erreur | note | — | `gesture_note_invalid` | 4.7 |
| 25 | Show fails | Erreur | — | store error | refused, not accepted by default | 4.2 |
| 26 | Non-production go | Edge | confirm present | scope merge | confirm ignored | 4.4 |
| 27 | Screen locks during the forge read | Edge | lock flips while `read` blocks | window open at step 2 | `presence_required`, nothing written | 4.1 (6b) |
| 28 | Challenge for `open`, window closed | Nominal | purpose open | closed | challenge returned | 4.5 |
| 29 | Challenge for `go`, window closed | Erreur | purpose go | closed | `presence_required` | 4.5 |

### SPEC-US-5 : Only the interface
**Réf :** US-5; [RG-25.12, 25.13, 25.15].

**RG-ST36-5.1 : The pilot route** `@Invariant` [US-5/AC-5.1, 5.2; D-1]
- **Expression formelle :** `POST /api/pilot/<action>` is served `⇔` the ST-35 exposure rules hold (host, own `Origin`, fetch site) **and** `Origin` is present and equal to the interface's origin **and** `Sec-Fetch-Site = same-origin` (the value `none` is refused here) **and** the action exists in the catalogue with `pilot_only`; any other method, a `GET`, a non-pilot action or a pilot action on another path ⇒ refused. The action is always called with author `UiUser`.
- The generic `POST /api/<pilot action>` still answers `presence_required` with the message "pilot actions run from the interface's own route", logged as before.

**RG-ST36-5.2 : Defence in depth** `@Invariant` [US-5/AC-5.1; RG-25.12]
- **Expression formelle :** a pilot action called with author `CliUser`, `Assistant` or `System` is refused `pilot_only` by the foundation even when the gate passed (tested by calling the function that runs the action with each author). The conformance checks of ST-A1 and ST-35 stay green with the new routes (`GUI \ pilot_only ⊆ CLI ⊆ MCP`).

**RG-ST36-5.3 : Refusal log** `@Invariant` [US-5/AC-5.3]
- **Expression formelle :** each refusal of the gate or of the presence routes is one line on standard error in the ST-35 format (time, rule id, method, path, value) under the same rate limit and size cap; the logged value is never a proof, an assertion, a challenge, a signature or a public key; rule ids are added to the stable list of ST-35.

**RG-ST36-5.4 : Presence routes** `@Invariant` [US-3, US-6]
- **Expression formelle :** the routes `GET /api/presence`, `POST /api/presence/{challenge,open,close,enrol,remove}` are served under the same exposure rules; `GET` never writes; `open`, `enrol` and `remove` write only their own state; body size is bounded as in ST-35; JSON bodies are read as `serde_json::Value` and any malformed field is `input_invalid` (400).

#### Matrice de cas — US-5

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Pilot action, window open, own origin | Nominal | pilot route | — | runs | 5.1 |
| 2 | Same request, foreign `Origin` | Erreur | evil origin | window open | refused (3.2 rule), nothing written | 5.1 |
| 3 | No `Origin` | Erreur | curl | window open | refused | 5.1 |
| 4 | `Sec-Fetch-Site: none` | Erreur | typed URL | — | refused | 5.1 |
| 5 | `GET /api/pilot/...` | Erreur | GET | — | 405 | 5.1 |
| 6 | Non-pilot action on the pilot route | Erreur | `plan.now` | — | refused | 5.1 |
| 7 | Generic route, pilot action | Erreur | `/api/agents.gesture.grant` | window open | `presence_required` | 5.1 |
| 8 | Author `CliUser` | Erreur | runner called directly | — | `pilot_only` | 5.2 |
| 9 | Foreign Host (rebinding) | Erreur | Host evil | — | 421 | 5.1 |
| 10 | Log content | Edge | refused go with proof | — | line has no proof bytes | 5.3 |
| 11 | Parity | Nominal | conformance | — | green | 5.2 |

### SPEC-US-6 : Settings
**Réf :** US-6; [RG-25.12].

**RG-ST36-6.1 : Critical targets** `@Invariant` [US-6/AC-6.1]
- **Expression formelle :** the screen reads the list from `agents.settings.get`-equivalent read of ST-44 (list column or `show`; [DEPENDENCY], Q1) and writes the whole list with `agents.settings.set(critical_targets)`; each change goes through the gate (window open). Validation messages of the action are shown verbatim.

**RG-ST36-6.2 : Window duration** `@Invariant` [US-6/AC-6.2; D-5]
- **Expression formelle :** the pilot route for `arbitre.settings.set` with key `arbitre.presence_minutes` accepts an integer `1 ≤ n ≤ 480`, else `settings_invalid` naming the limits; any other `arbitre.*` key through the interface is passed unchanged. A stored value not an integer in limits reads as 15. The change applies to the next opening.

**RG-ST36-6.3 : Authenticators screen** `@Invariant` [US-6/AC-6.3]
- **Expression formelle :** the list shows label and creation date from `GET /api/presence`; enrol and remove follow RG-ST36-3.4 and 3.5.

#### Matrice de cas — US-6

| # | Cas | Type | Input | État | Résultat attendu | Réf règle |
|---|-----|------|-------|------|-------------------|-----------|
| 1 | Add a critical target | Nominal | ["prod-eu"] | window open | stored | 6.1 |
| 2 | Same, window closed | Erreur | — | closed | `presence_required` | 6.1 |
| 3 | Duplicate target | Erreur | ["a","a"] | — | `settings_invalid` (ST-44) shown | 6.1 |
| 4 | `W` = 30 | Nominal | 30 | open | stored; next opening 30 min | 6.2 |
| 5 | `W` = 0 / 481 / "x" | Erreur | — | — | `settings_invalid` with limits | 6.2 |
| 6 | Stored `W` = 99999 | Edge | store edited | — | reads as 15 | 6.2 |
| 7 | List authenticators | Nominal | — | 2 enrolled | label and date, no key | 6.3 |

## Dépendances identifiées

| Dépendance | Type | Description | Impact |
|---|---|---|---|
| ST-44 (A) | Interne, **not merged** | `agents.gesture.{grant,revoke,send-back,done}`, `agents.settings.set`, list columns, error ids | Bloquant |
| `agents.gesture.show` (A) | Interne, **absent** | read-only card facts (D-9, Q1) | Bloquant |
| ST-34 (U) | Interne, **not merged** | `arbitre_sources::refresh`, `Forge::read` adapter, source ages and `core/source.rs` | Bloquant (loop, go re-read, age) |
| ST-06 | Interne, merged | `plan.now`, stack list | — |
| ST-35 | Interne, merged | `serve/`, exposure, change channel, `arbitre-web` | — |
| `p256`, `sha2`, `getrandom`, `serde_json`, `libc` | Externe (A-7) | signatures, hashing, challenges, bodies, lock FFI | declared once in ST-A1; base64url hand-written (S6), no `base64ct` (architecture) |
| Browser | Externe | WebAuthn on `localhost`, Safari and Chrome | S6 proved; real run by Quentin at the end |

## Conflits et ambiguïtés

| # | Règles | Description | Résolution proposée |
|---|---|---|---|
| CONFLIT-1 | AC-3.7 vs RG-ST36-3.5 | Story allows removing the last authenticator "after a warning"; this opens enrolment to anyone with local HTTP access | D-6: refuse; story amended |
| CONFLIT-2 | RG-25.3 vs deposit | "named object" for the production confirmation: a production gesture may have no target | D-8 and `nothing_to_name`; [CLASSIFICATION À VALIDER] at DA |
| CONFLIT-3 | RG-25.13 vs ST-44 D-1 | The gate does checks 4 to 6 before the action; the action repeats fingerprint and copy checks | Intended: the gate is the machine's own check, the action the module's; no duplication of rules, only of the fingerprint comparison (step 3) |
| CONFLIT-4 | Plan "no wake-up added at rest" vs the 30 s refresh loop | A periodic loop is a wake-up | The CI bench allows timers not shorter than `A_source`; D-4 keeps 30 s; DA to confirm the bench threshold (2 voluntary switches per second) holds |
| AMB-1 | RG-25.10 | Which object is "main" when a gesture has several | First object (ST-33 deposit order); stated in the card |
| AMB-2 | Lock detection | Lock and unlock inside 2 s unseen | accepted (D-2) |
| RISK-1 | RG-ST36-3.4, 5.1 | A local process of the same account can enrol while none is enrolled, forge `Origin` and `Sec-Fetch-Site`, and drive the pilot route while a window is open | accepted by the threat model (mistakes, not malice); written here so no one reads the gate as a defence against it (F-6) |
| RISK-2 | ST-34 contract | `refresh` takes a deadline and honours it; `Forge::read` has its own time limit | to be stated in ST-34's specs; ST-36 tests use simulators |

## Invariants candidats (synthèse C-TDD)

### @Invariant (stateless, bloquant)
- `INV-ST36-1` : the screen model is a pure function of the documents; an empty stack with a stale source is never "nothing to do" — RG-ST36-1.1
- `INV-ST36-2` : a card offers exactly the actions of its state's row; none for blocked, stale, executing, answered — RG-ST36-2.2
- `INV-ST36-3` : every refusal id has a sentence beginning "Refused:" — RG-ST36-2.3
- `INV-ST36-4` : only https addresses become links, with `noopener noreferrer` — RG-ST36-2.4
- `INV-ST36-5` : `verify` fails for each single alteration of type, challenge, origin, cross-origin, rpIdHash, UP, UV, trailing bytes, signature, credential id; the counter is ignored — RG-ST36-3.3
- `INV-ST36-6` : enrolment accepts only alg −7, SPKI P-256, attestation none — RG-ST36-3.4
- `INV-ST36-7` : the last authenticator is never removed — RG-ST36-3.5
- `INV-ST36-8` : `GET /api/presence` carries no key material and never writes — RG-ST36-3.6
- `INV-ST36-9` : production go needs the exact confirmation text and 30 s on the machine's clock — RG-ST36-4.4
- `INV-ST36-10` : pilot route only with own `Origin`, `Sec-Fetch-Site = same-origin`, `UiUser`; any other author is refused by the foundation — RG-ST36-5.1, 5.2
- `INV-ST36-11` : logs never carry proofs, challenges or keys — RG-ST36-5.3
- `INV-ST36-12` : `W` between 1 and 480, invalid stored value reads as 15 — RG-ST36-6.2

### @Property (stateful, nécessite simulateur)
- `PROP-ST36-1` : at most one refresh in flight; a done-on-forge gesture is off the screen within 60 s; a blocked refresh is abandoned at 10 s — simulateur : clock + simulated `refresh` — RG-ST36-1.2, 1.3
- `PROP-ST36-2` : the window is open iff proof, time, no lock since opening and not closed; closes within 2 s of a lock; none after restart; nothing reads the lock when closed — simulateur : clock + lock reader — RG-ST36-3.1, 3.2
- `PROP-ST36-3` : a challenge is usable once, only for its purpose and binding, within 120 s, at most 8 live — simulateur : clock + simulated authenticator — RG-ST36-3.3
- `PROP-ST36-4` : the gate accepts a go only if window, unchanged fingerprint, proof when critical, confirmation and delay when production, and a fresh read that matches, in that order, the first failure wins and nothing is written on refusal — simulateur : clock + authenticator + forge — RG-ST36-4.1, 4.3, 4.5
- `PROP-ST36-5` : two identical goes leave one authorization — simulateur : two concurrent requests — RG-ST36-4.6
- `PROP-ST36-6` : foreign-origin or no-origin requests never run a pilot action nor open a window — simulateur : request builder — RG-ST36-5.1
- `PROP-ST36-7` : the idle thread set and wake-ups are unchanged at rest, except the refresh loop's 30 s timer — simulateur : the ST-35 idle test — RG-ST36-1.2, 3.2

## Amendment 2026-12-05 (Q3 (b)): reordering on screen

### SPEC-US-7 : Move to place
**RG-ST36-7.1 : Reorder** `@Invariant` [cadre arbitration: the manual order is final; RG-ST06-1.3]
- The stack rows can be reordered: pick up a row then drop it at a place ("move to place"), or drag and drop. Both end in one call `plan.move {id, to}` (`to` is 1-based, in the stack as displayed). `plan.move` is not `pilot_only`, so it runs on the generic route as `UiUser` and needs no presence window (it is a rank change, not an answer to an agent; Q2 covers pilot answers only).
- Pure rule (`stack::move_request(rows, id, to)`): `id` unknown, `to` outside `1..=len`, or `to` equal to the current place gives no call. A refusal of the action (`item_not_in_stack`, `position_out_of_range`) is shown verbatim; the page re-reads after the call.
| # | Cas | Résultat |
|---|---|---|
| 1 | row 3 dropped on place 1 | `plan.move {id, to: 1}` |
| 2 | dropped on its own place | no call |
| 3 | place 0 or len+1 | no call |
| 4 | unknown id | no call |

## Amendment 2026-12-06 (Quentin's feedback on gestures; real `agents.gesture.show`)

Gestures were "not clear, not precise" (a `key: value` dump). Rule **RG-ST36-2.5** (`@Invariant`): a card says first, in one plain line, what is asked of the pilot, on what (repo, target) and with which command; then one line for what yes does and one for what no does; secondary facts below, labelled in words, never a raw field dump. `card.rs` carries `ask`, `on_yes`, `on_no`; tests: `an_authorize_card_says_what_is_asked_on_what_and_what_yes_and_no_do`, `the_ask_names_production_and_falls_back_to_the_copy_folder_for_the_repo`, `secondary_facts_are_labelled_in_words_never_a_field_dump`.

Aligned with the merged contract (ST-44 R-6): `form` (not `kind`), `objects[].seen_version` (string), options as `{key, label}`, `fingerprint` absent for by-hand and decision gestures, times as milliseconds shown "HH:MM UTC". The branch line of RG-ST36-2.1 is dropped: the show document has no branch field.

RG-ST36-1.2 amended: the refresh loop asks `arbitre.source.status` and runs `arbitre.source.refresh` when it says `due` (ST-34 handoff); the 10 s bound is the forge adapter's timeout, and a run of 20 s or more is logged after it ends (no second thread watches it).

Gaps reported, not built: the critical-target list has no read action; drag and drop (RG-ST36-7.1 allows "or") is not built, "move to place" is.
