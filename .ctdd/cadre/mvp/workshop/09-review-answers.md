# C · Framing 9 — Answers to the independent review

[Contracts](08-contracts.md) · [Prototype](06-prototypes/index.html) · One answer per objection of the three independent review passes (DA-C01 to DA-C12 on `728b6ad8`, DA-C13 to DA-C21 on round 5, DA-C22 to DA-C26 on `f2fb768f`). Contracts read on A 3.4 `a14819f2` and B 2.4 `cb9acab5` (on `main`) and the orchestrator's A × B × C review, concluded favourable (PR #487, `e3b80dce`). The second pass is answered from the objections as the pilot listed them; its full text is not in the repository. URLs are relative to `06-prototypes/g-forge-folio.html`; `t=3` is the default.

**Status.** *Prototype*: shown on screen. *Requirement*: written in [03](03-requirements.md) and testable. *Contract*: depends on a row of [08](08-contracts.md). *Hypothesis*: to evaluate in the pilot session, not settled.

## Objections

| Id | Objection | Answer | Where | Status |
|---|---|---|---|---|
| DA-C01 | The pilot may believe they validate another decision (#33: alert on permissions, verdict on the lock) | Every review frame keeps six notions apart, in order: alert, decision under review, evidence, unexplained changes, verdict on a decision, merge authorisation. Every verdict control names its object in its own label, in the fixed bar and at 390 px. | RC-R7, RC-R13; `?view=pilot&ask=k3` | Prototype, requirement |
| DA-C02 | Accepting a decision is confused with authorising the merge | Accepting is never blocked by an unexplained line elsewhere. The merge is its own line, from the common A × B verdict. After accepting the lock on #33: lock accepted, line 43 unexplained, merge blocked, and a receipt that says so. | RC-R9; `?ask=k3&demo=accepted` | Prototype, requirement |
| DA-C03 | The review contract is behind B and A × B | Now on B 2.4: outstanding refusals from `outstanding_rejections(pr)`, independent of the current report, inheritance, withdrawn with Acknowledge, `unknown` blocking the merge; verdicts carry decision id, review revision and head and go only through `allowed_actions`; the heading names the real history. | RC-R7, RC-R8, RC-R14; B-X1–X6; `?scn=x02`, `x03`, `x04` | Prototype, requirement, contract (B 2.4) |
| DA-C04 | The editor depends on actions nobody owns | **Settled** (XR-01, pilot's decision): A owns `law.check {domain, text, worktree?}` (RA-G11, read-only, no presence) and `law.save {repo, worktree, path, base, text}` (RA-G12, pilot-only; `save_to_main`, `path_invalid`, `conflict {theirs}` in that order; commits since A 3.6, see DA-F01), Check in S-A5 PR 1 and Save in S-A5 PR 2 (A 3.7). C owns the surface; the cut line is gone. | A-C5a, A-C5b; RC-L6, RC-L12; C.4 | Contract (A 3.4) |
| DA-C05 | A mandatory ask can vanish when snoozed | A snooze defers and never hides: one count, a "Snoozed" fold that says what wakes each row and what it blocks. | RC-W4; `?view=pilot&snz=k2,k1` | Prototype, requirement |
| DA-C06 | Grounds opening is remembered too broadly | Keyed by PR × decision × review revision × head; a new head or revision resets it and says so. Opening a tab proves nothing: see C-AR-3. | RC-R7; C-AR-3 | Prototype, hypothesis |
| DA-C07 | The Bench may look like execution | Corrected by DA-C25: each row keeps the origin of its situation and the origin of its result apart; with no evaluator in the MVP, every situation without an executed result reads "not evaluable". | RC-B1, RC-B2; `?view=law&eval=1`, `?scn=x07` | Requirement (the prototype's evaluated rows are a simulation) |
| DA-C08 | No global PR list leaves a hole | Work has three projections of the same objects: Stories, Pull requests, Sessions. A PR without a work item is reachable there. | C-AR-6; `?view=work&projection=pulls` | Prototype |
| DA-C09 | Sessions do not match A's model | C uses A's words only: reserved, running, ended, lost, released, and the observations apart. No `silent`, `waiting_peer` or `failed`: A has none, and silence changes nothing (INV-A5). Silence is shown as an age. The AT-11 fixture shows a lost attempt, a newer attempt, an unavailable observation, a refused resume and "declare the old session ended". | RC-W7, A-C2; `?view=work&item=AT-11`, `?scn=x05` | Prototype, requirement, contract (available in A) |
| DA-C10 | Visibility time is confused with active work | Five measures kept apart: calendar time to verdict, visibility, active time in Anvil (focus and input, idle cut after 60 s), reopenings, verdicts changed later. Time spent outside Anvil cannot be seen by Anvil: the pilot marks it. Only the protocol's external pilot clock compares the two arms; C's events are descriptive. | RC-M1–M4 | Requirement |
| DA-C11 | The excerpt must sometimes be the main content | Three depths; the excerpt with context at full width in the main column is MVP. | RC-R6; `?ask=k3` | Prototype, requirement |
| DA-C12 | Mobile not demonstrated | Consultation and verdicts must be excellent at 390 px; editing must stay functional. The law editor keeps its colouring and diagnostics at 390 px, with Check, Save and Read in a toolbar; a stale decision is shown at 390 px. | RC-V4, RC-L11; `?scn=x10` and `?view=law&edit=1` at 390 | Prototype, requirement |
| DA-C13 | Opening Grounds marks every decision consulted | Only the decision in focus is marked, under its full key. | RC-R7 | Prototype |
| DA-C14 | A refresh marks the new revision consulted | A new head or review revision starts unopened, and the frame says "Grounds changed with the new head: open them again". | RC-R7 | Prototype |
| DA-C15 | Human refusals must persist | A refusal is its own row ("Refused by you · r3 · still owed") fed by the outstanding rejections, across new heads, withdrawal and an unavailable report. Only a human verdict on the carrier clears it (RB-L6). | RC-R14; `?scn=x02`, `x03`, `x04` | Prototype, requirement |
| DA-C16 | Target of a clarification on an unexplained fragment | **Settled.** Three moves labelled by their effect: *Ask about these lines* is B's request on a fragment set (RB-L3, XR-04), history only once the lines stop changing; *Ask for a correction* is A's `back-code` or `resume` with `cites` on the lines (RA-T8, XR-05), a new attempt; *Refuse* applies to a decision, never a line. | RC-R9; A-X5, B-X4; `?ask=k3` | Prototype, requirement, contract (A 3.4, B 2.4) |
| DA-C17 | Exact scope of passing checks | A pass names its set and head ("4 of 4 required · on head 9f8e7d6"). After a new head: "not run on head …", never a green carried over. | RC-PR2; AB-X2; `?scn=x06` | Prototype, requirement |
| DA-C18 | Provenance of a situation versus of its result | The first answer read it as the ask's provenance (kept as RC-F7). **The subject is the Bench: see DA-C25.** | RC-F7; RC-B1 | Corrected |
| DA-C19 | Counters after a snooze | One count everywhere (rail, heading, 390 bottom bar), equal to "to handle now" plus "snoozed". | RC-W6 | Prototype, requirement |
| DA-C20 | PR without a story, unrouted clarification | #37 appears in Needs you as an unrouted clarification with "Route to a session…", and in Work › Pull requests. A serves the `unrouted` list (RA-Q2). | RC-W8; A-C6; `?ask=k8`, `?scn=x09` | Prototype, contract (available in A) |
| DA-C21 | Generalise #33's behaviour | The six notions and the generic renderer apply to every review frame, #476 included. Specialised views (the #33 permission table, matrices, timelines, diagrams) are optional and drawn only from data with its provenance. C never fills a layout with invented content. | RC-R13, RC-R15; `?ask=k2` | Prototype, requirement |
| DA-C22 | The contracts must follow A 3.4, B 2.4 and the orchestrator's decisions | 08 rewritten on the merged sources with exact signatures: RA-G10 (`law.status` facts), RA-G11 `law.check`, RA-G12 `law.save`, RA-T8 citations; RB-L3 fragment-set requests, RB-L9 `review_summary`, RB-L10 `allowed_actions`, RB-X1–X4 (`diff.excerpt`, `diff.snapshot`, `diff.version`, `merge_verdict` rows). Ids kept stable. Moot items removed: P-2, P-3, C.4's cut line, the "no owner" feasibility rows, four of the five "agree before launch" items. B-C3, B-C4, B-C5 take B's answers. | 08; 07 short list and feasibility | Contract |
| DA-C23 | A PR with all its verdicts may leave Needs you while a refusal is active | Needs you is A's conditions ∪ B's `review_summary(pr)`, and the band is the engines' owner, never C's inference. Giving every verdict takes nothing out: while a refusal is outstanding, A shows `rejection_outstanding`, owner pilot, ranked above `working` (RA-W2), so the PR stays under *Yours*, with a correction attempt shown from `detail`. It changes band only when A serves another owner. | RC-W9; C.2 T-2 | Requirement |
| DA-C24 | Refusal, new revision, new acceptance of the same decision | In the test contract: after the acceptance the earlier obligation is gone, because a later human verdict on the carrier clears it (RB-L6). C shows `outstanding_rejections(pr)` as served and never computes persistence. | RC-R14; C.3 T-1 | Requirement |
| DA-C25 | The Bench: origin of the example versus origin of the result | Each row has two provenances never merged: situation (*declared*, *generated* from the compiler's marked examples, *entered*, or an executed test's input) and result (*executed* or *evaluated*). *Generated* and *entered* never become *evaluated*; with no evaluator (XR-12), the row reads "not evaluable" and shows no value; Bench rows never feed the gate. | RC-B1, RC-B2; C.4 T-2 | Requirement |
| DA-C26 | 20 `.puml`, only 3 with a PNG | A diagram is its labelled source (PlantUML file or Mermaid block), with the committed image beside it only where one exists; no renderer (XR-10, XR-18). C.6's exit opens the session diagram (`formal/session.puml`, no image) as its source. | K-6; RC-K6; C.6 exit | Requirement, contract |

### Independent A × B × C review (Codex), points on C

| Id | Objection | Answer | Where | Kind |
|---|---|---|---|---|
| CX-08 | Knowledge cannot claim something "is not recorded": its search covers the graph and document titles and headings only | Four wordings kept distinct: found (source named), not stated in this document, none found in the sources searched (scope named), search unavailable. A test fails on an absence without its scope. S5 step 6 and acceptance 2 use them (#487 `3aae97c5`). The prototype already scopes its empty search. | RC-K2, RC-K8; C.6 exit | Requirement |
| CX-05 | Correction citations must be bound to what the pilot saw | Citations carry `{pr, head, path, side, lines}` or `{pr, decision, review_revision}` from the frame being read; on `cite_stale` C shows what changed and the pilot cites again, never an automatic resend (XR-14). A adds it in 3.6. | RC-R9; A-X5 | Requirement, contract |

The common scenarios changed with it (S1 runs the real Full cycle; S2 step 7, d-lock withdrawn as ambiguous and its successor re-accepted; S4 steps 3 and 4, `rejection_outstanding` leading beside `session_lost`, then `working` under correction). No prototype scenario stated the old outcomes: C-X05 and C-X06 are variants (S4-V10, S1-V8), unchanged.

### Final Codex passes on `main` (`d6efa771`) and #492 (`ed3158d1`), points on C

| Id | Objection | Answer | Where | Kind |
|---|---|---|---|---|
| DA-F01 | C still says `law.save` does not commit | Since A 3.6 and the pilot's decision of 2026-12-20, Save commits the law file alone in the named copy, authored by the pilot. The editor says so before saving; after, it shows the commit id and A's outcome (`next_base`, A 3.7): *passed to the next phase* or *saved in this copy only*. `copy_busy` names the session and its state, `lost` included, and offers to resolve it in Work. A validation opened before a moved base is refused `rev_stale` and shows the new base. | RC-L6, RC-L13; 04 editing lifecycle; A-C5b | Requirement, contract |
| DA-F07 | Sync with A 3.7 (#493, `07b691c2`) | `law.save` moves to S-A5 PR 2 (`law.check` stays in PR 1): Check is wired after PR 1, Save stays unavailable with its reason until PR 2. The lock is per copy. The result adds `rev`, which C sends on its next action on the work item. `copy_busy` covers `reserved`, `running` and `lost`; No `save_pending` refusal: a new save first settles an interrupted one (DA-F08); the fact `law_save_unbound {commit}` reads "this save was not passed to the next phase", with the commit id. | RC-L6, RC-L12, RC-L13; A-C5b; C.4 | Requirement, contract |

## Scenarios of the first pass

Each is a variant of a common scenario (in brackets), per the A × B × C review.

| Id | Situation | URL | What the pilot must understand |
|---|---|---|---|
| C-X01 | #33, lock accepted and permission unexplained (S2-V1) | `?ask=k3&demo=accepted` | What is accepted and why the merge stays blocked |
| C-X02 | Decision refused then withdrawn (S2-V4, S4-V1) | `?scn=x02` | Why the refusal still requires an action (Acknowledge) |
| C-X03 | Report unavailable after a refusal (S4-V3) | `?scn=x03` | What the system does not know and what it still knows |
| C-X04 | Refusal inherited by two successors (S4-V2) | `?scn=x04` | Why accepting the first does not release the second |
| C-X05 | Session lost, then a new attempt (S4-V10) | `?scn=x05` | Which session still holds authority |
| C-X06 | Main integrated, identical patch (S1-V8) | `?scn=x06` | Why checks must run again although the verdict holds |
| C-X07 | Proposed rule with an unresolved name (S1-V1) | `?scn=x07` | Intent versus evaluation versus execution |
| C-X08 | Concurrent save of a law (S1-V2) | `?scn=x08` | What changed and what would be overwritten (nothing can be) |
| C-X09 | PR without a work item, open clarification (S3-V4, S4-V8) | `?scn=x09` | Where to find the request |
| C-X10 | Stale decision on a phone (S2-V10) | `?scn=x10` at 390 px | Which earlier verdict no longer applies and why |
| x11 | Common scenario 5: understanding an existing product | `?scn=x11` | How the product works and why, from documents, rules, diagrams and decisions |

## Coverage of the common scenarios S1–S5

Defined by the orchestrator in `.ctdd/cadre/mvp/scenarios/` (PR #487); they are the journeys of C's epic exit ([07](07-breakdown.md)).

| Scenario | C screens and states it relies on |
|---|---|
| S1 Grace period of an expired link | Laws: the rule in words and source, one surface for reading and editing, Check (`law.check`), Save to a worktree (`law.save`), a refused concurrent save (C-X08), stale verdicts after a save, the Bench with two provenances and "not evaluable" (C-X07); checks rerun after a main merge (C-X06) |
| S2 #33, unexplained permission | The six notions, the receipt, the merge line from `merge_verdict` rows, *Ask about these lines* and *Ask for a correction* (C-X01, DA-C16), a stale act refused and shown (C-X10) |
| S3 #476, conformance trade-off | Contradicting evidence first, the spec line reached from Knowledge and Laws, the generic renderer, a PR without a work item (C-X09) |
| S4 Interrupted orchestration | A's lifecycle (C-X05), outstanding refusals across heads, withdrawal, inheritance and `unknown` (C-X02–X04), Needs you keeping the PR while a refusal is outstanding (DA-C23) |
| S5 Product understanding | Knowledge (`?view=knowledge`, path `?scn=x11`): search, a specification, the rule in Laws, a diagram as its labelled source, a decision record, absences read with their scope (RC-K8); repository files need K-3 (XR-17) |

## Still open, and remaining disagreements

- **K-3 / XR-17, decided.** S5 needs repository files at a revision: `repo.files`, `repo.file`, owner B in B.1 (B 2.5). Until it lands, Knowledge reads phase documents and the graph only.
- **Owner during a correction (DA-C23), settled by XR-19 (A 3.5).** While a correction citing the rejected decision runs, A serves `working`, owned by the session, and the rejection stays a fact that still blocks the merge; `rejection_outstanding`, owned by the pilot, leads again at `to_validate` or when the session ends. RC-W9 already follows A's owner, so C is unchanged.
- **Prototype simulations.** Its `evaluated` Bench rows, its local verdict and snooze behaviour, and its fixed contracts are simulations. They are covered by the requirements and tests above, not by a new prototype iteration.
- C-AR-3 (grounds before the verdict) stays a hypothesis: `?gate=warn` offers the non-blocking warning to compare in the session.
- The full text of the second pass (DA-C13 to DA-C21) was not available; the answers are from its titles.
