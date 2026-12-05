# Requirements — ST-34: sources and reconciliation, a stack that tells the truth

Sources: `.ctdd/cadre/04_plan.md` v4.1 § ST-34 (lane U, edge ST-34 → ST-36), § "Règles partagées" (RG-21.7, RG-23.5), § A-5/A-6, § Collisions (`arbitre-sources`, `core/source.rs`); `.ctdd/cadre/01_story.md` US-20, US-23 and every "Arbitrages de Quentin" section; `.ctdd/cadre/02_specs.md` RG-19.10, RG-20.1 to 20.7, RG-22.7, RG-23.1 to 23.7 (INV-91 to 93, 107 to 110, 156; PROP-25 to 27, 30 to 32); `.ctdd/cadre/03_archi.md` (`arbitre-sources`: git through the git CLI, GitHub through `gh`; flow "Rapprochement"; Q-A2 performance guard); `.ctdd/cadre/bande-agents-2026-12-05.md` § 9 pain points 6 and 7; merged code: ST-A1 (`Forge`, `SimForge`, `item::status`, `SourceFreshness`), ST-33 (`arbitre-agents`, typed objects, git adapter), ST-35 (`serve/refresh.rs` seam, watcher, idle guard).

Names follow the `CONTRIBUTING.md` glossary. New terms:

| Spec term (French) | Code name |
|---|---|
| rapprochement | reconciliation (`reconcile_source`) |
| lecture (d'une source) | reading |
| objet principal / secondaire | main / secondary object |
| « déjà fait ? » | "already done?" question |
| âge de lecture | reading age |
| `A_source` | max age of a source (`sources.max_age`) |

## Context
The pilot's stack lists gestures that agents deposited, each citing the code reviews and CI runs it is about. Nothing today checks them against the forge: a merged review stays in the stack, and a closed review cited inside another gesture's command can come back first (pain points 6 and 7 of the harness strip, two months of real use). ST-34 makes the stack tell the truth: before display, each gesture whose main object the forge can read is reconciled with the forge; what is done is closed; what cannot be verified goes into one grouped question; a forge that cannot be reached shows "unknown", never "up to date". `arbitre serve` is a permanent process under a performance guard: reconciliation must cost nothing at rest.

## Target users
- **Pilot** (Quentin): sees a stack without finished work, and an honest "unknown" when the forge is unreachable.
- **Agent sessions**: a gesture they deposited disappears when the forge says it is done; they cannot close one addressed to the pilot.
- **Lane U agents** (ST-36): call `arbitre_sources::refresh` periodically and show reading ages; (ST-37, ST-39) read reconciled state.

## User Stories

### US-1: A gesture done at the forge leaves the stack
**As a** pilot, **I want** a gesture whose main object is closed at the forge to be closed too, **so that** I never act on work already done (pain point 6, US-23).

**Acceptance Criteria:**
- [ ] AC-1.1: A gesture whose main object is a merged or closed code review, or a finished CI run, becomes done (author: the source) and no longer appears in the pile, but stays in the history.
- [ ] AC-1.2: A gesture whose main object is still open is untouched.
- [ ] AC-1.3: A gesture closed by the forge that the pilot had authorised but no execution ever took is marked "done outside the executor" (alert); a reading received during an execution is applied after its outcome.
- [ ] AC-1.4: A done gesture whose main object the forge reports open again returns to active, with an alert. Same item, no replacement.
- [ ] AC-1.5: Reading the same object twice creates nothing twice.

**Edge cases:**
- A decision or authorisation addressed to the pilot whose closer is an agent's own source (deposit tool, task list) is never "done": it becomes "withdrawn by the agent" (RG-20.7). The agent-side action is ST-44; here the rule is enforced on the source path (a source that is not third-party never produces done for a pilot-addressed gesture).
- Object not found at the forge: unreadable for that object, flagged, never done.
- Malformed object in a batch: that one is refused and reported, the others are processed.

### US-2: A closed object is purged from every gesture that cites it
**As a** pilot, **I want** a merged review cited inside other gestures to be dealt with everywhere, **so that** a stale action never comes back on top (pain point 7).

**Acceptance Criteria:**
- [ ] AC-2.1: When an object is closed, every active gesture citing it as a secondary object is flagged "cites a closed object", with the object named.
- [ ] AC-2.2: A flagged gesture is never the current gesture and never first in the pile until the pilot has answered (see Open questions). ST-34 delivers the flag and the predicate; the ordering is verified in ST-36 (DA F-5).
- [ ] AC-2.3: A gesture whose main object is the closed one is done (US-1), whatever else it cites.
- [ ] AC-2.4: Nothing the agent signed is rewritten (command, fingerprint): flagging is a separate fact.

### US-3: One grouped "already done?" question for what cannot be verified
**As a** pilot, **I want** the gestures no tool can check to come to me as one question, **so that** I am not asked one by one.

**Acceptance Criteria:**
- [ ] AC-3.1: While at least one candidate exists, exactly one open "already done?" question lists them all (title of each, plain words); never one per gesture. Candidates are hand gestures only: a decision or an authorisation is never offered as "all done" (DA F-4).
- [ ] AC-3.2: The question disappears when no candidate remains; it is refreshed, not duplicated, when the set changes.
- [ ] AC-3.3: Answering is a pilot action: "all done" closes the listed ones without caveat; "none" postpones them; "one by one" leaves them to the existing per-gesture actions.
- [ ] AC-3.4: A hand gesture declared done by the pilot is done at once, with no warning and no counter-check (pain point 8).

### US-4: An unreachable forge shows "unknown", never "up to date"
**As a** pilot, **I want** the stack to say when the forge could not be read, **so that** a stale stack never looks right.

**Acceptance Criteria:**
- [ ] AC-4.1: Every display carries the age of the oldest reading.
- [ ] AC-4.2: When the forge is unreachable or the last reading is older than the max age, the affected gestures are shown with status unknown and the time of the last successful reading; they stay in the pile and keep blocking what they block.
- [ ] AC-4.3: An empty pile with a stale source says "not up to date", never "nothing to do".
- [ ] AC-4.4: The rest of the tool works as usual while the forge is down.

### US-5: Reconciliation costs nothing at rest
**As a** pilot, **I want** `arbitre serve` to stay quiet, **so that** my machine is never slowed by it (Q-A2).

**Acceptance Criteria:**
- [ ] AC-5.1: No timer, no resident thread, no forge call while nothing asks: reconciliation runs only on the explicit refresh action, which the page calls when the pile reports its readings stale. A read never writes (DA F-2, F-3).
- [ ] AC-5.2: One run makes at most a fixed number of forge calls per source; the rest waits for the next run, oldest reading first. Display never waits for a run.
- [ ] AC-5.3: Two runs never overlap; a request during a run joins it.
- [ ] AC-5.4: The ST-35 idle bench stays green.
- [ ] AC-5.5: The forge is reached only through the `gh` command, as the user, honouring the user's proxy; no other outgoing path (PROP-2).

## Business rules (global)
- A source never closes a gesture addressed to the pilot unless it is a third-party source reading that gesture's main object (RG-20.7).
- Unknown is derived, never stored, and never reassuring (RG-19.10).
- Only the main object decides done; secondary objects only flag.
- Everything shown is in plain words (repo + object), never bare numbers.

## Out of scope
- The periodic call from `serve` while a page is open and the "within one minute" criterion: ST-36.
- The pile view and the display of the question: ST-36 / ST-06.
- Pain points 8 to 20 apart from the sources path; closing by agent sessions (ST-44); the executor (ST-37).
- Objects the forge port cannot read: branches deleted, secrets set, IAM, databases (V1 readable kinds are code review and CI run); they stay in the "already done?" question.
- Sources other than git and GitHub, several sources for one object (RENVOI-10), synchronisation between devices.
- Knowing whether a finished CI run passed or failed (the frozen port reports finished only; see Open questions).

## Assumptions
- [ASSUMPTION] Max age of a source defaults to 2 minutes and the per-run budget to 20 calls, both settings with defaults (minor, recorded).
- [ASSUMPTION] An object is closed when the forge says merged or closed.
- [ASSUMPTION] `gh` installed and authenticated for the user; otherwise the forge is unreachable.

## Open questions
- Q1: what a flagged gesture (cites a closed secondary object) does to ordering.
- Q2: whether a finished but failed CI run counts as done.
- Q3: which unverifiable gestures are candidates for the grouped question, and when.
