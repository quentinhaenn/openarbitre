# C · Framing 9 — Answers to the independent review

[Contracts](08-contracts.md) · [Prototype](06-prototypes/index.html) · One answer per objection of the two independent review passes (DA-C01 to DA-C12 on `728b6ad8`, DA-C13 to DA-C21 on round 5). The second pass is answered from the objections as the pilot listed them; its full text is not in the repository. URLs are relative to `06-prototypes/g-forge-folio.html`; `t=3` is the default.

**Status.** *Prototype*: shown on screen. *Requirement*: written in [03](03-requirements.md) and testable. *Contract*: depends on a row of [08](08-contracts.md). *Hypothesis*: to evaluate in the pilot session, not settled.

## Objections

| Id | Objection | Answer | Where | Status |
|---|---|---|---|---|
| DA-C01 | The pilot may believe they validate another decision (#33: alert on permissions, verdict on the lock) | Every review frame keeps six notions apart, in order: alert, decision under review, evidence, unexplained changes, verdict on a decision, merge authorisation. Every verdict control names its object in its own label, in the fixed bar and at 390 px. | RC-R7, RC-R13; `?view=pilot&ask=k3` | Prototype, requirement |
| DA-C02 | Accepting a decision is confused with authorising the merge | Accepting is never blocked by an unexplained line elsewhere. The merge is its own line, from the common A × B verdict. After accepting the lock on #33: lock accepted, line 43 unexplained, merge blocked, and a receipt that says so. | RC-R9; `?ask=k3&demo=accepted` | Prototype, requirement |
| DA-C03 | The review contract is behind B and A × B | Rewritten on B `ace8d53a` and A × B `766f543f`: outstanding refusals read from `outstanding_rejections(pr)`, independent of the current report; inheritance by successors; withdrawn after refusal with Acknowledge; report unavailable keeps the refusals; unreadable refusals read as unknown with the merge blocked; the verdict carries decision id, review revision and head; the heading names the real history (since your acceptance, refusal, request, last review). | RC-R8, RC-R14; B-X1–X3; `?scn=x02`, `x03`, `x04` | Prototype, requirement, contract (available in B) |
| DA-C04 | The editor depends on actions nobody owns | Confirmed and worse: A's architecture assigns saving to "C's flow through existing file writes", and no such action exists. Split proposed: C owns tokenizing, colouring, navigation, the draft, the conflict view and the interaction; A owns `law.check`, `law.save` (base revision, conflict, lock, `main` protection, pilot authorisation) and the published diagnostics and verdicts. To agree with A before launch. Without it, C.4 ships no save. | A-C5a, A-C5b; C.4 | Contract, **pilot arbitration P-2** |
| DA-C05 | A mandatory ask can vanish when snoozed | A snooze defers and never hides: one count, a "Snoozed" fold that says what wakes each row and what it blocks. | RC-W4; `?view=pilot&snz=k2,k1` | Prototype, requirement |
| DA-C06 | Grounds opening is remembered too broadly | Keyed by PR × decision × review revision × head; a new head or revision resets it and says so. Opening a tab proves nothing: see C-AR-3. | RC-R7; C-AR-3 | Prototype, hypothesis |
| DA-C07 | The Bench may look like execution | Three provenances with their own mark and word: declared, evaluated, executed. When the engine cannot evaluate a rule, the Bench shows the degraded state and the declared examples only. | RC-B2; `?view=law&eval=1`, `?scn=x07` | Prototype, requirement |
| DA-C08 | No global PR list leaves a hole | Work has three projections of the same objects: Stories, Pull requests, Sessions. A PR without a work item is reachable there. | C-AR-6; `?view=work&projection=pulls` | Prototype |
| DA-C09 | Sessions do not match A's model | C uses A's words only: reserved, running, ended, lost, released, and the observations apart. No `silent`, `waiting_peer` or `failed`: A has none, and silence changes nothing (INV-A5). Silence is shown as an age. The AT-11 fixture shows a lost attempt, a newer attempt, an unavailable observation, a refused resume and "declare the old session ended". | RC-W7, A-C2; `?view=work&item=AT-11`, `?scn=x05` | Prototype, requirement, contract (available in A) |
| DA-C10 | Visibility time is confused with active work | Five measures kept apart: calendar time to verdict, visibility, active time in Anvil (focus and input, idle cut after 60 s), reopenings, verdicts changed later. Time spent outside Anvil cannot be seen by Anvil: the pilot marks it. Only the protocol's external pilot clock compares the two arms; C's events are descriptive. | RC-M1–M4 | Requirement |
| DA-C11 | The excerpt must sometimes be the main content | Three depths; the excerpt with context at full width in the main column is MVP. | RC-R6; `?ask=k3` | Prototype, requirement |
| DA-C12 | Mobile not demonstrated | Consultation and verdicts must be excellent at 390 px; editing must stay functional. The law editor keeps its colouring and diagnostics at 390 px, with Check, Save and Read in a toolbar; a stale decision is shown at 390 px. | RC-V4, RC-L11; `?scn=x10` and `?view=law&edit=1` at 390 | Prototype, requirement |
| DA-C13 | Opening Grounds marks every decision consulted | Only the decision in focus is marked, under its full key. | RC-R7 | Prototype |
| DA-C14 | A refresh marks the new revision consulted | A new head or review revision starts unopened, and the frame says "Grounds changed with the new head: open them again". | RC-R7 | Prototype |
| DA-C15 | Human refusals must persist | A refusal is its own row ("Refused by you · r3 · still owed") fed by the outstanding rejections, across new heads, withdrawal and an unavailable report. Only a human verdict on the carrier clears it (RB-L6). | RC-R14; `?scn=x02`, `x03`, `x04` | Prototype, requirement |
| DA-C16 | Target of a clarification on an unexplained fragment | The request names the fragment (`file:line @ head`), its recipient (the PR's session, or "unrouted: no session owns this PR") and is distinct from a request on a decision. No contract exists in A or B: put to the A × B × C review. | RC-R9; B-X4; `?ask=k3` | Prototype, **contract pending** |
| DA-C17 | Exact scope of passing checks | A pass names its set and head ("4 of 4 required · on head 9f8e7d6"). After a new head: "not run on head …", never a green carried over. | RC-PR2; AB-X2; `?scn=x06` | Prototype, requirement |
| DA-C18 | Provenance of a situation versus of its result | Two fields: "Raised by" (B report r3, A lifecycle, CI) and "Result from" (your verdict at r3 and head, the A × B merge verdict). | RC-F7 | Prototype, requirement |
| DA-C19 | Counters after a snooze | One count everywhere (rail, heading, 390 bottom bar), equal to "to handle now" plus "snoozed". | RC-W6 | Prototype, requirement |
| DA-C20 | PR without a story, unrouted clarification | #37 appears in Needs you as an unrouted clarification with "Route to a session…", and in Work › Pull requests. A serves the `unrouted` list (RA-Q2). | RC-W8; A-C6; `?ask=k8`, `?scn=x09` | Prototype, contract (available in A) |
| DA-C21 | Generalise #33's behaviour | The six notions and the generic renderer apply to every review frame, #476 included. Specialised views (the #33 permission table, matrices, timelines, diagrams) are optional and drawn only from data with its provenance. C never fills a layout with invented content. | RC-R13, RC-R15; `?ask=k2` | Prototype, requirement |

## Scenarios of the first pass

| Id | Situation | URL | What the pilot must understand |
|---|---|---|---|
| C-X01 | #33, lock accepted and permission unexplained | `?ask=k3&demo=accepted` | What is accepted and why the merge stays blocked |
| C-X02 | Decision refused then withdrawn | `?scn=x02` | Why the refusal still requires an action (Acknowledge) |
| C-X03 | Report unavailable after a refusal | `?scn=x03` | What the system does not know and what it still knows |
| C-X04 | Refusal inherited by two successors | `?scn=x04` | Why accepting the first does not release the second |
| C-X05 | Session lost, then a new attempt | `?scn=x05` | Which session still holds authority |
| C-X06 | Main integrated, identical patch | `?scn=x06` | Why checks must run again although the verdict holds |
| C-X07 | Proposed rule with an unresolved name | `?scn=x07` | Intent versus evaluation versus execution |
| C-X08 | Concurrent save of a law | `?scn=x08` | What changed and what would be overwritten (nothing can be) |
| C-X09 | PR without a work item, open clarification | `?scn=x09` | Where to find the request |
| C-X10 | Stale decision on a phone | `?scn=x10` at 390 px | Which earlier verdict no longer applies and why |
| x11 | Common scenario 5: understanding an existing product | `?scn=x11` | How the product works and why, from documents, rules, diagrams and decisions |

## Coverage of the five common scenarios

The orchestrator owns their definition; this is C's coverage, to check once it is written.

| Common scenario | C screens and states it relies on |
|---|---|
| 1. A business change to the grace period of an expired link | Laws: the rule in words and source, editing with the same colouring, Check, a refused concurrent save (C-X08), the Bench with its three provenances and the not-evaluable state (C-X07); Work: the story and its plan |
| 2. #33: read lock and unexplained permission | The six notions, the receipt, the merge line, the fragment request (C-X01, DA-C16) |
| 3. #476: an optimisation contradicting a specification | Contradicting evidence first, the spec line reached from Knowledge and from Laws, the generic renderer without a specialised view |
| 4. An interrupted orchestration, a resume and a persistent refusal | Sessions with A's lifecycle (C-X05), outstanding refusals across heads and withdrawal (C-X02–X04), stale decision (C-X10) |
| 5. Understanding an existing product through Knowledge | Knowledge (`?view=knowledge`, path `?scn=x11`): a specification, a link to the rule in Laws and back through "Explained in", a diagram with its source, a decision record and its superseded predecessor, ST-88's phase documents, the graph; full text and history labelled as not available yet |

## Still not answered

- The full text of the second pass (DA-C13 to DA-C21) was not available: if it holds more than the titles, the answers above may miss part of it.
- C-AR-3 (Grounds before the verdict) stays a hypothesis: the prototype offers `?gate=warn`, a non-blocking warning, to compare in the session.
- DA-C04 and DA-C16 depend on decisions outside C (P-2, P-3 in [07](07-breakdown.md)).
