# C · Framing 3 — Requirements and contracts

[References](02-references.md) · Consolidated after the pilot chose direction G and four places (Needs you, Work, Laws, Knowledge). Contracts with A, B and the engine are in [08](08-contracts.md); answers to the independent review in [09](09-review-answers.md). Each requirement is testable. The "Checked by" column says how: **unit** is a pure `.ts` test (`node --test`), **render** a component test or a browser check on fixtures, **journey** a pilot session in C7. C presents; it never decides what is true. Semantics belong to A (work, transitions, laws engine) and B (reports, decisions, evidence).

## RC-W · Needs you (attention)

| Id | Requirement | Checked by |
|---|---|---|
| RC-W1 | Every ask row shows kind (word and glyph), verb and object, a one-line reason, owner, age and the actions its engine serves for it (A-X1, B-X6). An ask with no reason from the engine shows "no reason given" rather than nothing. | unit on fixtures |
| RC-W2 | The bands are *Yours*, *Waiting on others*, *Under way* and *Settled today*. A condition owned by the pilot and a condition owned by someone else (an agent, a provider, another story: A's `owner`) are never in the same band. | unit |
| RC-W3 | Order inside *Yours*: critical targets (an ask whose object is in a Full zone, or that blocks a merge), then the number of items blocked (descending), then age. The order is total and deterministic. | unit with ties |
| RC-W4 | A snooze defers, never hides (Codex DA-C05): a snoozed ask stays counted in Needs you and listed under "Snoozed" with what will wake it; a mandatory kind (approval, question, error, recheck) also shows what it blocks. A snoozed ask wakes when a refresh finds a new version of its object (C-O1). | unit |
| RC-W5 | Expanding a row shows layers 1–2 of its object in place. Acting from the expansion uses the same verbs and presence rules as the object frame. | render |
| RC-W6 | Every count comes from `counters.ts`, and a count shown in two places is the same number (extends R-CNT-1 to sessions and stories). The Needs you count is "to handle now" plus "snoozed", on the rail, the heading and the 390 px bar alike (DA-C19). | unit guard |
| RC-W7 | A session shows role, story, phase, attempt, A's lifecycle word (reserved, running, ended, lost, released) and, apart, the observation (active, waiting for permission, inactive, unknown, unavailable since). Silence is an age, never a state (A has no threshold, INV-A5). A lost session, a newer attempt, a refused resume and "declare ended" are shown with the actions A allows (DA-C09). | unit on fixtures |
| RC-W8 | A clarification no session owns (A's `unrouted`) appears in Needs you as unrouted, with the PR and the action A offers; a PR without a work item is reachable from Work › Pull requests (DA-C20). | unit |
| RC-W9 | Needs you is composed, never computed (XR-06): A's conditions per work item (A-C1) ∪ B's `review_summary(pr)` for every open PR (B-X5), ordered by C's rule (RC-W3), one count. **The band is the engines' owner, never C's inference** (DA-C23): a work item sits under *Yours* or *Waiting on others* by A's `blocking.owner`; a part of `review_summary` on a PR without a work item is the pilot's, since no agent can take it. Having given every verdict never takes a PR out of Needs you: while `outstanding_rejections` lists a refusal, A shows `rejection_outstanding` (owner pilot, ranked above `working`, RA-W2) and the PR stays under *Yours*, with the lower conditions from `detail` (for example a correction attempt working). C leaves *Yours* only when A serves another owner: the responsibility is transferred when A says so, not when a session starts. Unrouted requests, `delivery_failed`, `rejection_unknown` and any `unknown` part stay under *Yours*. | unit on composed fixtures: every verdict given with a refusal outstanding (stays, *Yours*); the same while a correction attempt works (stays, owner as A serves it); the refusal cleared by a later acceptance (leaves); `unknown` parts |

## RC-F · Object frame and depth

| Id | Requirement | Checked by |
|---|---|---|
| RC-F1 | Every object (story, PR, decision, rule) opens in one frame with a title, status, actions and the layer bar Gist · Behaviour · Grounds · Source. | render |
| RC-F2 | The layer, the selected item and the scroll position are in the URL or the history state. Back returns to the same place. | unit on route state; render |
| RC-F3 | Every statement carries its register (fact, intent, reading, unknown) as a glyph and a word. It is never shown by colour or italics alone. | unit mapping B bases → register |
| RC-F4 | Unknowns and open questions appear at layer 1. | render |
| RC-F5 | "Show in source" from any statement opens layer 4 at the exact range, and returning restores the previous layer and scroll. | render |
| RC-F6 | Every engine output shown carries its age and revision. A stale or superseded output says so in words and offers the action that refreshes it. | unit |
| RC-F7 | An ask and its outcome carry separate provenances: "Raised by" (B report and revision, A condition, CI) and "Result from" (a verdict with its revision and head, the A × B merge verdict). | unit |

## RC-R · Review by decision

| Id | Requirement | Checked by |
|---|---|---|
| RC-R1 | The report header shows status in words (`complete` → "All analyzers ran", `partial` → "Partial: <limits>", `unavailable` → "Unavailable: <reason>"), the profile, the comparison and the line accounting. The words "complete review", "fully covered" and "safe" never appear. | unit on the wording function; grep guard |
| RC-R2 | `unavailable` shows no decision list and no residuals, and implies nothing. `complete` with zero decisions still lists blocks and residuals. | unit, two fixtures |
| RC-R3 | The body order is: decisions by importance, unaddressed observations, unexplained and partial lines, mechanical changes (collapsed), with the full diff one key away. | render |
| RC-R4 | Evidence with role `contradicts` is shown before `supports` and is counted on the decision's row. | unit |
| RC-R5 | Each evidence item shows all its qualifications with their scope. A `resolved` excerpt is never labelled as fact. Model-only evidence reads as "Anvil reads". | unit |
| RC-R6 | Excerpts show old and new sides with gutter signs, unchanged context in a lighter tone, and expanders of context in both directions. The full file at both revisions and the raw PR diff are reachable from every decision. Three depths: a preview in the side panel, the excerpt with context **at full width in the main column** (MVP, Codex DA-C11), the full file or raw diff. | render on #476 fixture |
| RC-R7 | Review controls are exactly those `allowed_actions(pr, head, target)` serves (B-X6, XR-07), with their input schemas: Accept, Reject (one-line reason, 1–200 characters, no control character), Ask (question) and Acknowledge (withdrawn decision with an outstanding refusal); no list, no control. They send the decision id, the **review revision shown** and the **PR head shown** (B refuses a verdict on a stale head). Every verdict control names its object in its own label, in the fixed bar and at 390 px too ("Accept this decision · read lock"), so the pilot can always answer "what did I just authorise?" (Codex DA-C01). The verdict controls sit after the grounds (C-AR-3); the grounds-opened state is keyed by PR × decision × review revision × head, marks only the decision in focus (DA-C13), and a new head or revision found by a refresh starts unopened and says so (DA-C06, DA-C14). When A or B refuses an act as stale (`rev_stale`, head or review revision not current), the frame shows what changed and requires a new act; nothing is retried (XR-14). | unit on payload and on a refused act; render |
| RC-R8 | A `stale` decision opens on what changed since the pilot's last act, named for what it was: "since you accepted", "since you refused", "since you asked", "since your last review", built from B's `Changed` and the presented snapshot. A `withdrawn` decision shows its last state, its reason and any outstanding refusal with **Acknowledge**. | unit on fixtures |
| RC-R9 | Partial and unexplained lines stay listed when every decision is accepted. Accepting a decision is never blocked by an unexplained line elsewhere: an unexplained change has its own actions (examine, ask the coder to explain, ask for a revert) and no Accept, and the merge state is a separate line that comes from the common A × B verdict, never from a decision verdict (Codex DA-C02). Counts are in changed lines, not fragments. After a verdict, a one-line receipt names the object, the head, and what still blocks the merge. Three moves stay distinct and are labelled by their effect (XR-05): **Ask about these lines** is B's request on a fragment set `{report, block, lines}` (RB-L3), history only once the lines no longer change; **Ask for a correction** (for example a revert of the lines) is A's `back-code` or `resume` with `cites` (RA-T8), which starts a new attempt; a citation is bound to what the pilot is reading, `{pr, head, path, side, lines}` or `{pr, decision, review_revision}` (CX-05, A 3.6), and on `cite_stale` the frame shows what changed and lets the pilot cite again, never resending on its own (XR-14); **Refuse** is a verdict on a decision, never on a line (DA-C16). | unit, including a `cite_stale` refusal: what changed shown, no resend |
| RC-R10 | The merge line and gate panel show `merge_verdict(pr, head)` rows as served (AB-X1, RB-X4): each dimension with its state (`ok`, `warning`, `refused`) and reasons, A's Cycle row first, an override control only on a reason with `override_allowed`. C never recomputes the gate (XR-16). | unit on served rows, including a non-overridable reason |
| RC-R11 | A clarification shows its question, its request id, its state (open, answered, answered for an older revision) and the answer. It survives a reload. | unit; journey with A5 |
| RC-R13 | Every review frame keeps six notions apart, labelled and in this order: the **alert** (why it reached the pilot), the **decision under review** ("Decision n of N"), the **evidence**, the **unexplained changes**, the **verdict on this decision**, the **merge authorisation**. A part with no data is not drawn (DA-C01, DA-C21). | render on #33 and #476 |
| RC-R14 | Outstanding refusals come from `outstanding_rejections(pr)` and are shown as their own rows ("Refused by you · r3 · still owed"), independent of the current report: across new heads, withdrawal, inheritance by successors (one obligation each) and an unavailable report. `unknown` reads "cannot read your refusals: merge blocked", never "no refusal" (DA-C03, DA-C15). C never computes persistence: it shows what `outstanding_rejections(pr)` serves. The test contract includes the sequence **refuse → new review revision → accept the same decision**: after the acceptance the earlier obligation is gone, because a later human verdict on the carrier clears it (RB-L6) (DA-C24). | unit on B's fixtures and on that sequence |
| RC-R15 | A generic renderer draws what B provides: facts before and after, intent, interpretation, excerpts, evidence, contradictions, guarantees, consequences, unknowns, each in its register. A specialised view (a roles table, a consequence matrix, a timeline, a diagram) is drawn only when the data and its provenance exist, and is labelled with that provenance. The UI never fills a layout with invented content; the #33 permission table illustrates the possibility, it is not generated for every decision. | unit on an empty and a full fixture |
| RC-R12 | The PR list keeps the triage groups and sort modes of ST-183. A column whose value is the same for every visible row is hidden (for example "impact unknown"). | unit |

## RC-B · Bench (behaviour)

| Id | Requirement | Checked by |
|---|---|---|
| RC-B1 | Each Bench row carries **two provenances, never merged** (DA-C25): the origin of the situation (*declared* by a sheet or B, *generated* from a rule's `examples` marks by the compiler, *entered* by the pilot, or the input of an executed test) and the origin of the result (*executed*: a test ran on the product at a revision; *evaluated*: computed from the rule by an engine). | unit |
| RC-B2 | No evaluator exists in the MVP (A-C7: no engine evaluates a rule, XR-12): every proposed or entered situation without an executed result reads **"not evaluable"** and shows no value. A *generated* or *entered* row never becomes *evaluated* by itself; a *generated* row shows the mark the compiler gives (in, out, probe), not an outcome. Bench rows never feed the gate. | unit, including an entered value and a generated row |
| RC-B3 | A list of situations **not covered** is shown with the examples. It is empty only if the engine states so. | render |
| RC-B4 | No row is invented by the UI. Without a source, the layer says "No behaviour example". | unit on an empty fixture |

## RC-L · Laws: reader and editor

| Id | Requirement | Checked by |
|---|---|---|
| RC-L1 | `.law` source is highlighted by token class (keyword, rule id, title, term, operator, literal, comment) with a tokenizer whose keyword list is checked against the compiler's (45 keywords today, `crates/ctdd/src/lex.rs`). | unit comparing lists |
| RC-L2 | Diagnostics are shown on their range (start and end) with code, kind and message, and listed in a panel that moves the cursor. Diagnostics outside the text are listed separately. | render |
| RC-L3 | Names resolve through `law.status`'s per-rule facts (`resolves` with `exact`, `ambiguous` or `missing`; `checks`; `examples` with their mark, RA-G10), not through a parser in C. Go to definition and hover work by keyboard. | unit on the RA-G10 shape |
| RC-L4 | Each rule shows its verdict as a hallmark: result, activations versus minimum, tests run, revision and age. `vacuous`, `missing`, `drift`, `not_run` and `none` never look like success. | unit |
| RC-L5 | A draft is tied to a base revision of the file in a named worktree. Unsaved changes are marked. Discard needs one confirmation. Leaving with unsaved changes asks. | unit on the draft reducer |
| RC-L6 | Save calls `law.save {repo, worktree, path, base, text}` (RA-G12): explicit, to the named worktree, with the sha256 the draft was opened from. `save_to_main`, `path_invalid` and `conflict {theirs}` are shown in words; a conflict opens a three-way view (base, theirs, mine). **Save commits** (RA-G12, A 3.6, the pilot's decision of 2026-12-20): before saving, the control says a commit will be created in the named copy, authored by the pilot, touching only this file. After a save the frame shows the new hash, the commit id and one of two outcomes from A's result `{hash, commit, next_base: moved \| unchanged, rev}` (A 3.7): **passed to the next phase** (`moved`) or **saved in this copy only** (`unchanged`). C never infers the outcome, and any further action on the work item sends the returned `rev`. | unit: the pre-save wording names the copy and the pilot; `moved` and `unchanged` each render their wording with the commit id; the next action on the work item carries the returned `rev`; integration with S-A5 |
| RC-L7 | After a save, verdicts of the rules whose hash changed read "stale: law changed" until the next verify. | unit |
| RC-L8 | Locked skeletons open read-only with the holder named. A save asks for the presence window at the save button. | render |
| RC-L9 | The generated `.spec` is viewable, read-only, and labelled generated. Authored text and generated reading are labelled differently. | render |
| RC-L10 | A's four guarantee words are distinct words and hallmarks: test passed, rule exercised ("N distinct cases, minimum M": declared test breadth, not domain coverage), model checked (with its bound), proof (RA-G9). | unit on labels |
| RC-L11 | **Reading and editing are one component**, configured read-only or editable: the same colouring, type, line numbers, rule ids, diagnostics on their ranges and guarantee marks in both modes. Switching keeps the reading position and the rule in focus. While the text differs from the last check, diagnostics are marked "stale until checked", never removed. Editing stays functional at 390 px. | render in both modes; unit on the draft reducer |
| RC-L13 | Refusals around a commit (DA-F01). `copy_busy {session, state}` (state `reserved`, `running` or `lost`) reads in words with the owner session, its state and why: a session holds that copy, so a commit would race its index; A's lock is per copy (A 3.7); the way out is offered, **resolve that session in Work**, and nothing is retried. A new save first settles any interrupted one (DA-F08, A 3.7), so there is no refusal for it; when A serves the fact `law_save_unbound {commit}` (a commit the reconciler could not bind because `rev` had moved), C reads **this save was not passed to the next phase**, with the commit id. When a save moved the work item's base, an open validation of that item is refused `rev_stale` (A-C3) and the frame shows the new base and the save's commit; the pilot validates again (XR-14). | unit: `copy_busy` with `reserved`, `running` and `lost` names the session and links to it in Work; `law_save_unbound` renders its wording with the commit id; a validation opened before a `moved` save is refused and shows the new base; neither case resends |
| RC-L12 | Check calls `law.check {domain, text, worktree?}` (RA-G11; read-only, no presence, C-AR-10) in **S-A5 PR 1**, and Save `law.save` (RA-G12) in **S-A5 PR 2** (A 3.7). Check is wired after PR 1; until then it reads "unavailable". Save stays unavailable, with its reason shown ("saving arrives with A's S-A5 PR 2"), until PR 2; nothing writes through another path. A concurrent save never offers to overwrite. | unit; integration with S-A5 |

## RC-K · Knowledge and documents (MVP, four places)

Knowledge answers "how does the product work and why?". It reuses what ships: the graph reads of ST-175 (`kg.*`), the phase documents of ST-88 (`agents.story.documents`), `law.status`. What does not ship is labelled as such (contracts K-1 to K-6 in [08](08-contracts.md)). **K-3 is an explicit need of S5**: reading product documents, decision records and committed images at an allowed revision. `repo.files` and `repo.file`, owner B in B.1 (XR-17, B 2.5). Until it lands, Knowledge serves phase documents and the graph, and says what it cannot read.

| Id | Requirement | Checked by |
|---|---|---|
| RC-K1 | The Knowledge place lists the same material four ways: **Documents** (product framing and specifications, C-TDD phase documents per story), **Decisions** (decision records with date, story, status, and their reasons), **Diagrams** (existing diagrams), **Graph** (nodes with class, provenance, freshness, neighbours by hop, lineage, open questions). | render on fixtures |
| RC-K2 | One search field covers graph statements (`kg.search`) and document titles and headings, and says under it what it covers and what it does not ("graph, document titles and headings; full text not searched") until K-4 exists. | unit; render |
| RC-K3 | A document reads as data, never HTML (R-UI-8): headings, paragraphs, lists, **tables**, links, emphasis, inline code, code blocks, blockquotes, images from the repository; an outline, anchors, and a source toggle that keeps the position. | unit on real `.ctdd` and `docs/decisions` files |
| RC-K4 | A relative link opens its document in the frame; a rule id opens the rule in Laws; a story id opens its work item in Work; an external link opens outside, marked. | unit |
| RC-K5 | Relations shown are only those that exist (links written in a document, rule ids and `\checks`, graph relations), each with its source. No relation is reconstructed by the UI. | unit |
| RC-K6 | A diagram is its source, shown labelled: a PlantUML file, or a Mermaid block in a document (A's `cycle/04-architecture.md`); the committed image sits beside it only when one exists at the same path. No renderer, no generated image (XR-10, XR-18). On `main`, 20 PlantUML sources, a PNG beside 3 (DA-C26). | render on a source with an image and one without (`formal/session.puml`) |
| RC-K7 | Every document and node shows where it comes from (repository, path, revision read, `by`) and its history when the engine serves it; otherwise "history: not readable in Anvil yet". A superseded decision record says so and links its successor. | unit |
| RC-K8 | An absence is always scoped (CX-08). Four wordings stay distinct: **found** (a source answers, and it is named); **not stated in this document** (the document opened does not contain it); **none found in the sources searched**, with the scope named ("graph, document titles and headings; full text not searched"); **search unavailable** (a source could not be read, and it is named). C never says something "is not recorded" anywhere: RC-K2 does not search full text. S5 step 6 and acceptance 2 use these wordings. | unit: an absence rendered without its scope fails; one case per wording |

## RC-V · Identity and accessibility

| Id | Requirement | Checked by |
|---|---|---|
| RC-V1 | Parchment and Forge meet 4.5:1 for text and 3:1 for hallmark rims and focus rings. The test extends `theme.test.ts` to the new roles. | unit |
| RC-V2 | Every moment of the motion catalogue has a still equivalent, and nothing moves with reduced motion or `no-anim`. Nothing loops. | render with emulated preference |
| RC-V3 | Every action is reachable by keyboard, focus is visible, and new asks and finished verifications are announced politely. A setting turns single-key shortcuts off (WCAG 2.1.4). | journey (keyboard only) |
| RC-V4 | At 390 px wide: consultation and verdicts are complete (Needs you, a decision with its six notions, a stale decision, a rule, a document); editing a law is functional (toolbar, diagnostics under the text). One column, no horizontal scroll except inside code and diagrams (DA-C12). | render at 390 px |
| RC-V5 | No component uses a palette name (zinc, amber…) or a hex value (R-UI-1 kept); a grep guard covers the new folders. | grep guard |

## Pull requests, terminals and talk (MVP); agenda and Ask Anvil (after the study)

**Scope (pilot decisions of 2026-12-19, revised at consolidation).** The MVP keeps **RC-PR (pull requests), RC-T (terminals), RC-C (talk)** and **RC-K (Knowledge and documents, above)**. **RC-P (agenda and load) and RC-G (Ask Anvil)** come after the study: A plans no source for load, and Ask Anvil would add a second AI to the treatment arm only, so a gain could not be credited to decision review. Also after the study: automatic diagram generation, automatic relation reconstruction, a drawn global graph.

### RC-P · Agenda and load — after the study

| Id | Requirement | Checked by |
|---|---|---|
| RC-P1 | Every screen shows today's load in one line: minutes asked of the pilot against review time left, and the word "over" or "fits". | render |
| RC-P2 | The Agenda shows the day (meetings, focus, off), the demand list with minutes and why each is due today, and Anvil's proposals to close the gap, each with its consequence as a reading. Apply and Dismiss are pilot actions; nothing moves on its own. | journey |
| RC-P3 | The week shows each work item's phases by day, with blocked lanes in attention and their blocker named. | render |
| RC-P4 | Agent slots in use and the quota used are shown with their reset time, in words. | render |

### RC-PR · Pull requests

| Id | Requirement | Checked by |
|---|---|---|
| RC-PR1 | Every PR of the project shows one state among draft, open, queued, merged, closed, with conflicts as a separate mark. | unit on the state mapping |
| RC-PR2 | Each check is named with its state (pass, fail, running with progress, skipped, suspended, not run) and the head it ran on. A pass says its set and head ("4 of 4 required · on head 9f8e7d6"); a result from another head reads "not run on this head" (DA-C17). A suspended check says why. | unit; render |
| RC-PR3 | The merge queue position (only if A exposes it: `prs` has none today), the review state and the merge line (from AB-X1) are on the row. | render |
| RC-PR4 | A PR with a decision report opens its review in one action. | journey |

### RC-T · Terminals

| Id | Requirement | Checked by |
|---|---|---|
| RC-T1 | Each agent session's terminal is one key away from every screen, read-only, with the session's state as a rune and a word. | journey |
| RC-T2 | The pilot has their own shell in the same dock. Agent output is never written into it. | render |

### RC-C · Talk with agents

| Id | Requirement | Checked by |
|---|---|---|
| RC-C1 | A thread per agent session, tied to its work item, reachable from the object in focus and from the session. Blocked threads come first. | journey |
| RC-C2 | Talking authorises nothing: an answer that unblocks a session is a pilot action with presence, and a decision is still a button. | unit on the action mapping |
| RC-C3 | A message may cite a knowledge entry, a rule or a decision; the citation opens it. | render |

### RC-G · Ask Anvil (general agent) — after the study

Ask Anvil sends the screen's context and project content to a model: it is the one place where content leaves the machine, against RC-M2's spirit, and it must say so where it is opened. Its read-only limit is enforced on the server by the tools the agent may call (an authorization change, so a full cycle), not by a UI test.

| Id | Requirement | Checked by |
|---|---|---|
| RC-G1 | One key (`/`; `?` shows the key hints) from every screen opens Ask Anvil with the screen in focus as context: place, object, layer, selection. | journey |
| RC-G2 | Each answer is a reading: it is labelled "Anvil reads", cites what it read, and offers no action that writes. | unit; render |
| RC-G3 | Each screen offers one or two suggested questions about what it shows. | render |
| RC-G4 | The question, the context sent and the answer are recorded locally with RC-M's events. | unit |

## RC-M · Measurement (local, descriptive)

The study compares the two arms with the protocol's external pilot clock and transcripts. C's events have no control-arm counterpart and stay descriptive (DA-C10).

| Id | Requirement | Checked by |
|---|---|---|
| RC-M1 | C records locally: layer changed, excerpt opened, context expanded, full diff opened, verdict with its snapshot, clarification asked. Each event carries decision id, review revision, PR, head and time. | unit on the event builder |
| RC-M2 | Nothing leaves the machine. The pilot can see, export and turn off the log. | review of network calls; render |
| RC-M3 | Five durations are kept apart and never summed: calendar time to verdict; visibility (decision on screen, window visible); active time in Anvil (window focused with input, cut after 60 s without input); reopenings of the same decision; verdicts changed later. | unit on the timer with a synthetic event stream |
| RC-M4 | Time outside Anvil (an editor, a terminal) is not observable: the pilot may mark "investigating outside" and "back"; nothing is inferred. A visibility timer is never reported as active time. | unit |

## Contracts

Moved to [08 Contracts](08-contracts.md), rewritten against A 3.4 `a14819f2` and B 2.4 `cb9acab5` (merged) and the orchestrator's PR #487 (`e3b80dce`, A × B × C review concluded favourable). **Study comparability.** Terminals and talk exist in the control arm too (orchestre). Comparable measures are the orchestrator's protocol (XR-15); C's are descriptive.

## Phenomena that must be measurable

Time to the first verdict per decision; number of excerpts opened and context expansions per decision; full-diff openings; layer changes; verdicts reversed later; clarifications asked and their round-trip time; asks handled from Needs you without opening the frame; stale decisions re-reviewed versus overridden. All are local (RC-M).

## Out of the MVP

Ask Anvil; Agenda and load; a general behaviour simulator; automatic diagram generation; automatic relation reconstruction; a drawn global graph; full-text search of documents (K-4); the visual polish of the four generic themes; notifications outside the browser; autocompletion in the law editor beyond names from the `.spec`.
