# Requirements: ST-36, The stack on screen, the presence window and the go

Sources: `.ctdd/cadre/04_plan.md` v4.1 § ST-36 (and F-7, F-13, F-14, PL-14); `01_story.md` US-21 (AC-21.7), US-24, US-25 (AC-25.1, 25.3, 25.5, 25.8 to 25.11), US-34 and every "Arbitrages de Quentin" section; `02_specs.md` RG-25.1 to 25.3, 25.5, 25.8, 25.10 to 25.13, 25.15, RG-21.7, RG-23.5, RG-24.3, RG-34.x; `05b_da_specs_v4.md` (threat model, presence window on the model of `sudo`); spike S6 (`.ctdd/spikes/S6.md`: WebAuthn GO in Safari and Chrome, counter stays 0, screen-lock read with reservations); merged ST-35 (`arbitre serve`, `crates/web`, `docs/decisions/ST-35-serve.md`), ST-A1 (`pilot_only`, item actions, `settings`), ST-33 (`crates/agents`), ST-06 (stack, `plan.now`); ST-44 (the five pilot actions, branch `st-44/story`). Written in English as of ST-02.

## Context

Today the pilot's stack exists only on the command line, and the gestures the agents deposit wait for an answer that the pilot cannot give from a screen: the interface server refuses every pilot action ("presence is required; the proof arrives with ST-36"). This story makes the local interface the pilot's cockpit. It shows the stack, the current gesture and the pinned question, kept true to the forge. It lets the pilot prove presence once with a fingerprint (Touch ID, passkey), like `sudo` does, and then answer, authorize ("go"), declare done or send back with one click, while the machine that executes checks every action again. Each pilot action stays a refusal everywhere except in this interface.

## Target users

- **The pilot** (Quentin, solo developer driving several agents): looks at the screen many times a day, acts in one click, wants to be sure that the go he gave is on exactly what he saw.
- **A web page or a process on the same machine that is not the pilot**: must not be able to produce a pilot action.
- **Lane A and F agents** (ST-37, ST-38a, ST-42): consume the pilot actions this interface produces.

## User Stories

### US-1 : See the stack, the current gesture and the question, true to the forge (RG-21.7, RG-23.5, F-13)
**As** the pilot, **I want** the interface to show my stack, the one gesture to do now and the pinned question, **so that** I know what to do without a terminal.

**Acceptance Criteria:**
- [ ] AC-1.1 : The first screen shows the pilot's stack in the order of the command line, the current gesture (with why it is current) and the pinned question (with how many others wait), as the command line shows them.
- [ ] AC-1.2 : The screen updates by itself when the store changes or when a source is read; no reload.
- [ ] AC-1.3 : A gesture done on the forge (merged, closed) leaves the stack on screen in under a minute, without any action by the pilot.
- [ ] AC-1.4 : A source that cannot be read shows "unknown" with the age of the last good reading, never "up to date"; an empty stack with a stale source says "not up to date", not "nothing to do".
- [ ] AC-1.5 : The sources are read at the periodic pace the rules set (budgeted calls), only while the server runs; at rest no extra wake-up is added (the ST-35 bench stays green).
- [ ] AC-1.6 : A gesture sent back to an agent is not in the pilot's stack on screen.

**Edge cases:** store empty: a sentence naming the command that adds an item; module `plan` or `agents` not enabled: the catalogue's own message in a banner; server unreachable: "reconnecting", last data greyed.

### US-2 : Act on a gesture from its card, one card per kind (RG-25.1, RG-24.3, RG-25.8)
**As** the pilot, **I want** each gesture shown as a card that fits its kind and offers only the actions that make sense, **so that** I never copy a command back to a session.

**Acceptance Criteria:**
- [ ] AC-2.1 : A "to authorize" gesture shows the full command, scope, target, working copy, revision, directory, the object it concerns, its category, its fingerprint, and whether the revision is on the protected branch ("a working branch revision" otherwise: information, never a refusal).
- [ ] AC-2.2 : A "by hand" gesture shows its address (opens in a new tab), its two to four steps and its category, and offers "done" and "send back".
- [ ] AC-2.3 : A "decision" gesture shows the question and its options and offers one button per option; choosing one is final (first answer wins).
- [ ] AC-2.4 : The actions offered are: go, withdraw the go, done, choose an option, send back (with a one-line note of at most 200 characters), next gesture. An action that cannot apply (blocked, executing, already answered) is not offered; the card says why and names the blockers.
- [ ] AC-2.5 : The unverified depositor marker and the critical-target marker are always visible, in words, not by colour alone.
- [ ] AC-2.6 : Every refusal of an action is shown on the card with its reason in plain words (changed since displayed, stale revision with its instruction, blocked, executing, already answered), and the card refreshes to what is now true.
- [ ] AC-2.7 : An address is opened only if it is https; anything else is shown as text.

### US-3 : Open a presence window with a fingerprint (RG-25.11, AC-25.9, N-1)
**As** the pilot, **I want** to prove I am here once, and then act freely for a while, **so that** I am not asked for a fingerprint at every click, and nothing is accepted when I am away.

**Acceptance Criteria:**
- [ ] AC-3.1 : Without an open window, every pilot action is refused with the reason "open your presence window"; the interface offers the button that opens it.
- [ ] AC-3.2 : The button asks the authenticator (Touch ID or a passkey) for a proof on a challenge made by the machine; a valid proof opens the window, a refused or invalid one leaves it closed, with the reason shown.
- [ ] AC-3.3 : The window stays open for 15 minutes by default (adjustable), or until the screen locks, whichever comes first; the interface shows it is open and the time left.
- [ ] AC-3.4 : The pilot can close the window himself at any time.
- [ ] AC-3.5 : Restarting the server closes the window (the window lives in the memory of the machine that executes only).
- [ ] AC-3.6 : A proof is accepted once: a replayed proof, a proof for another challenge, another origin, a missing user-verification flag or an altered signature each open nothing.
- [ ] AC-3.7 : The very first launch invites the pilot to enrol his authenticator; the stack stays readable before that. Another authenticator is enrolled later from the settings, and an enrolled one can be removed, except the last one (specs D-6).

**Edge cases:** the browser has no authenticator or the pilot cancels: the window stays closed, plain message; the reading of the lock state fails: the window is treated as closed (never open by default).

### US-4 : Give the go on exactly what was seen (RG-25.2, 25.3, 25.5, 25.10, 25.13, AC-25.3, 25.5)
**As** the pilot, **I want** my go to apply to the command I saw and nothing else, **so that** I cannot authorize a changed or stale gesture by mistake.

**Acceptance Criteria:**
- [ ] AC-4.1 : The go is one click on the card, inside an open window, and carries the gesture, its fingerprint and the version of the main object that was displayed.
- [ ] AC-4.2 : Before accepting, the machine reads the main object again at the forge and refuses when its version differs from the one displayed, with the reason; when the forge cannot be reached the go is refused "cannot be verified now", never accepted by default. A go on a display 60 seconds old is accepted if nothing changed.
- [ ] AC-4.3 : A go on a gesture changed since it was displayed, blocked, executing, or whose working copy moved (stale revision) is refused with the reason and nothing is authorized; the stale case tells the pilot the session must deposit again.
- [ ] AC-4.4 : A go on a production-scope gesture needs a dedicated full confirmation (the object named, the full command shown, no shortcut) and is refused with the time left when the gesture changed less than 30 seconds before (clock of the machine).
- [ ] AC-4.5 : A go on a critical target asks for a new fingerprint proof bound to this gesture and this fingerprint, even inside an open window; a proof given for another gesture or another version of it is refused.
- [ ] AC-4.6 : The same go received twice (double click, two tabs) is applied once; the second reports it is already authorized.
- [ ] AC-4.7 : The pilot can withdraw a go that was given (while not executing).
- [ ] AC-4.8 : The pilot's other answers (done, option, send back) need the open window, are one click, and are not accepted on a changed display either.

### US-5 : Only the interface produces a pilot action (RG-25.12, 25.13, AC-25.10)
**As** the pilot, **I want** the pilot actions to be produced by this interface only, and checked again by the machine, **so that** a script or a web page cannot answer in my place.

**Acceptance Criteria:**
- [ ] AC-5.1 : A pilot action that does not come from the interface (command line, tool server, another author, a request without the interface's origin) is refused even if a window is open.
- [ ] AC-5.2 : A page of another origin, or a request that does not name the local address, cannot trigger any pilot action or open a window (the ST-35 exposure rules hold for the new routes).
- [ ] AC-5.3 : Every refusal of a pilot action is logged on standard error like the other refusals, with the rule, never with a proof or a challenge value.

### US-6 : Read and change the security settings from the interface (RG-25.12; AC-1.10 of ST-44)
**As** the pilot, **I want** a settings screen for the critical targets and the window duration, **so that** I tune the protection without a file.

**Acceptance Criteria:**
- [ ] AC-6.1 : The pilot lists, adds and removes critical targets; each change is a pilot action (needs the open window).
- [ ] AC-6.2 : The pilot sets the window duration within the limits given in the specs; a value out of limits is refused with the limits.
- [ ] AC-6.3 : The pilot lists the enrolled authenticators (label, date) and enrols or removes one (US-3).

## Global business rules

- Threat model (arbitration 2026-12-05): mistakes and traceability, not a malicious agent of the same account. The window is held in memory by the machine that executes.
- No pilot action is accepted without an open window, except opening the window itself and reading.
- The machine decides alone, from its own clock, its own store and a fresh read of the forge; what the screen displays never counts as proof.
- First answer wins: a second go on an authorized gesture changes nothing.
- Nothing refreezes by itself: a stale revision is repaired by the session depositing again and by a new go.
- The signature counter of the authenticator is not used (it stays 0 on platform keys); freshness comes from a one-time challenge.
- Idle cost: no timer is added at rest; the lock state is read only while a window is open.

## Out of scope

- Executing the authorized command, the lease, the outcome, "interrupt" (ST-37); the screen shows the stored outcome only once ST-37 writes it.
- The pilot actions of ST-37, ST-38a, ST-38b, ST-39, ST-41, ST-42 (sessions, roles, workstreams, TBox, projects); their screens come with their stories.
- The phone, the replica mode and relayed answers (`[after sync]`, RG-25.7, 25.9).
- Reordering the stack on screen (move, apply the proposed order): stays on the command line (see Q3).
- A security key as a fallback (gate G-7 did not trigger: S6 passed).
- Mutation testing (suspended this sprint; catch-up session at the end).

## Hypotheses

- [HYPOTHESIS] The stack screen reads the same catalogue actions the command line uses, and gesture facts through a read action of the agents module (Q1).
- [HYPOTHESIS] The default window is 15 minutes; limits are 1 minute to 8 hours.
- [HYPOTHESIS] A challenge is valid 2 minutes and once; at most 8 are kept.
- [HYPOTHESIS] Safari and Chrome on macOS are supported; Firefox is not tested.
- [HYPOTHESIS] The age of a source reading comes from the reading time ST-34 stores.
- [HYPOTHESIS] Declaring a gesture done goes through the gesture's own guarded action of ST-44, never the generic item action (ST-44 Q2, recommended option).

## Open questions

- Q1 : the card needs the gesture's command, scope, target, fingerprint, critical flag and last-modified time; `agents gesture list` shows none of them and `arbitre-agents` is lane A's alone. Who adds a read action `agents.gesture.show`? (a) lane A, a small read-only PR before ST-36 starts (recommended); (b) ST-36 adds it in `arbitre-agents` with lane A's agreement.
- Q2 : does every pilot answer need the window, even a decision that is not critical? The frame says yes (RG-25.13). (a) keep it, uniform (recommended); (b) relax for non-engaging answers.
- Q3 : the stack is read-only on screen in this story (move and apply stay on the command line): (a) yes (recommended, not in the plan's list for ST-36); (b) add "move to place".
