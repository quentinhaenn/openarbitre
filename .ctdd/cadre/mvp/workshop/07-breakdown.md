# C · Framing 7 — Epic, stories, feasibility and arbitrations

[Prototype](06-prototypes/README.md) · [Contracts](08-contracts.md) · [Review answers](09-review-answers.md) · Consolidated after the pilot's decisions of 2026-12-19: **direction G is the only reference, treatment G3 (Lamp-lit desk) by default, G1 and G2 as its dark and light variants; four places; Knowledge back in the MVP**. Not over-split: **one epic, six MVP stories and one after the study**. Each story has an exit that can be judged on its own. Story ids are allocated at launch (check open branches first); here they are C.1–C.7.

## Epic C — The Workshop

**Outcome.** The pilot finds what needs them and why without opening a terminal. They read a PR as its decisions, check each one down to the exact excerpt, see what stays unexplained and what still blocks the merge, read and edit a law in one continuous surface, and understand how the product works and why through its documents, diagrams, decisions and knowledge. One identity (G) runs across the journeys, on desktop and narrow screens, with and without motion.

**Mapping to the brief's packages.** C1 (audit, direction) is this framing and the choice of G. C2 (journeys) is the prototype in `06-prototypes/`. C3 → **C.1**, C5 → **C.2**, C6 → **C.3**, C4 → **C.4**. **C.5** (Work) and **C.6** (Knowledge) were added by the pilot. C7 is the epic exit.

## Four places

| Place | The pilot's question | Holds |
|---|---|---|
| **Needs you** | What must I decide? | Asks derived from A's conditions and B's states, snoozed asks still counted, unrouted clarifications |
| **Work** | What is going on? | Work items by state, projections Stories · Pull requests · Sessions, the work-item frame (phase and tasks, sessions, PR, terminal, thread) |
| **Laws** | How must the product behave? | Rules in words and source, one reading-and-editing surface, the Bench |
| **Knowledge** | How does it work and why? | Documents (framing, specifications, C-TDD phase documents), decision records, existing diagrams, the knowledge graph, search |

Ask Anvil, Agenda and load, automatic diagrams and relations, and a drawn global graph stay after the study (C.7).

## Before launch (pilot, not a story)

1. P-1 and P-5 are decided (see Pilot validation); P-6 stays a hypothesis.
2. K-3, the repository read needed for S5, is owned by B in B.1 (XR-17, B 2.5). Every other contract is defined in A 3.4 and B 2.4, on `main`, or deferred by name ([08](08-contracts.md)).
3. Optional, recommended: one 30-minute session on G's scenarios (C-X01 to C-X10 and the Knowledge path) to settle C-AR-3. It is not scored.

## Stories

### C.1 Foundations and the G shell

| | |
|---|---|
| **Objective** | Make G real once (tokens, type, glyphs, registers, hallmarks, the iron and vellum materials, the object frame and its four depths), with the shell of the four places, so every journey is built from them. |
| **Scope** | Tokens and roles (C-AR-1, C-AR-2, C-AR-12), fonts (C-AR-4), glyphs (C-AR-13), statement and hallmark components, motion catalogue with still equivalents; treatments G1, G2, G3 as themes; the shell: places Needs you, Work, Laws, Knowledge and More, list, frame, Inspect panel, status line; at 390 px list or frame with a five-entry bottom bar; the frame's layer bar in the route; agent panel anchored to the frame. |
| **Components** | `index.css`, `theme.ts`, `ui.tsx` (reduced `Card`/`Badge`), new `registers.ts`, `hallmark.ts`, `frame.ts` (pure); `route.ts` (place, layer, selection); `App.tsx` shell; `AgentPanel.tsx` placement |
| **Requirements** | RC-F1–F7, RC-V1–V5 |
| **Indicative tasks** | T-1 red tests: B basis → register and words; verdict result → hallmark and words (none reads as success when it is not); route round-trip of place, layer and selection. T-2 tokens, fonts, contrast tests on G1, G2 and the G3 leaf. T-3 glyphs and components. T-4 shell and frame on a fixture. T-5 390 px. T-6 remove duplicate navigation and the floating bubble; old screens stay reachable under More. |
| **Depends on** | P-1, P-5 |
| **Size, zone, cycle** | L, UI `Gen`: **full cycle**. Split option: C.1a tokens, fonts, glyphs, components (M, light) and C.1b shell and frame (M, light). |
| **Exit** | Contrast tests green on the three treatments; a fixture decision opens in the frame at each layer and survives Back; motion off shows every still equivalent; screenshots at 1440 and 390 px in the PR. |

### C.2 Needs you

| | |
|---|---|
| **Objective** | Replace Cockpit with Needs you: asks ordered by consequence, each saying why, what it blocks and what the pilot may do; snooze that never hides; unrouted clarifications; after a verdict, the next ask opens. |
| **Scope** | Needs you composed from A's pilot-owned conditions and B's `review_summary(pr)` for every open PR (C-O4, RC-W9, XR-06), with the existing gestures; four kinds (decide, review with recheck, unblock, plan review); row anatomy; in-place expansion; verbs with keys; snooze that wakes on a new version; one count; unrouted asks (RC-W8). |
| **Components** | New `needs.ts` (pure: derivation, order, snooze and wake), `screens/NeedsYou.tsx`; `counters.ts` extended; `cockpit.ts` and `Cockpit.tsx` deleted; `pilotWrites.ts` for A's actions |
| **Requirements** | RC-W1–W9 |
| **Indicative tasks** | T-1 composition rules written in the specs. T-2 red tests: each A condition and each `review_summary` part, a PR with every verdict given and a refusal outstanding, with and without a correction attempt working, its band from A's owner only (DA-C23), unknown parts, order with ties, owner bands, never-hidden kinds, snooze wake, one count everywhere. T-3 display and keys. T-4 wiring to A's view (S-A3) and `review_summary` (B.3). T-5 restart demo. |
| **Depends on** | C.1; A S-A3, S-A6 and B.3 (`review_summary`) for wiring |
| **Size, zone, cycle** | M; pilot writes in `pilotWrites.ts`: **full cycle** |
| **Exit** | The pilot names what needs them and why; a condition they own and one owned by someone else are told apart; one count everywhere, snoozed included. |

### C.3 Review by decision

| | |
|---|---|
| **Objective** | A reviewer reads a PR as its decisions, checks each one down to its excerpt, sees contradicting evidence, unexplained lines and outstanding refusals, gives a verdict that covers exactly what was shown, and sees the merge state apart. |
| **Scope** | The six notions (RC-R13); the generic renderer (RC-R15) with no specialised view in the MVP unless B's data carries one; evidence by role; excerpts at three depths (`diff.excerpt`); controls from `allowed_actions` only; unexplained changes with B's fragment request and A's correction request, labelled by effect; outstanding refusals as served, and Acknowledge; the stale view named by history; the merge line from `merge_verdict`; checks with their head; local measurement events. |
| **Components** | `review.ts` rewritten for B's contract (keep triage sort); new `excerpt.ts`, `reportWords.ts`, `renderDecision.ts` (pure: what to draw from what B gives); `screens/Review.tsx` split into list and frame; excerpt highlighting (C-AR-5a); measurement events (C-O2) |
| **Requirements** | RC-R1–R15, RC-M1–M4 |
| **Indicative tasks** | T-1 red tests on B's fixtures: wording, unavailable versus zero decisions, contradicts first, `resolved` never fact, partial lines kept, payload with revision and head, history-named stale view, outstanding refusals including `unknown`, the sequence refuse → new revision → accept the same decision clearing the obligation (DA-C24), no control that `allowed_actions` does not serve, no override where `override_allowed` is false, a refused act never retried, nothing drawn without data. T-2 excerpt alignment and context on #476. T-3 display and keys. T-4 measurement events and their opt-out. T-5 wiring to B.1 (`diff.excerpt`), B.3 (`allowed_actions`, requests, `diff.snapshot`, `diff.version`, `merge_verdict` rows), A's routing and citations (S-A1, S-A6). T-6 replay #33 and #476 with the pilot. |
| **Depends on** | C.1; B-C1 fixtures (start); B.1, B.3, S-A1, S-A6 (wiring) |
| **Size, zone, cycle** | L; pilot writes (verdicts, clarification): **full cycle**. Split rule: T-5 leaves for a second PR if B.3 is late. |
| **Exit** | #33: the pilot accepts the lock while line 43 keeps the merge blocked and says exactly what they authorised; #476: the contradicting spec line found from the gist; a refusal survives a new head and a withdrawal; nothing presented as fully covered. |

### C.4 Laws: one surface to read and edit, and the Bench

| | |
|---|---|
| **Objective** | A law is read in words, explored on concrete situations, edited in the same coloured surface, checked, saved safely and verified, with every guarantee's meaning visible. |
| **Scope** | One component read-only or editable (RC-L11): `.law` colouring with the compiler's keywords, diagnostics on ranges, rule ids, guarantee marks, position kept between modes; the per-rule facts of `law.status` (`resolves`, `checks`, `examples`, RA-G10) for go-to-definition and the Bench; A's four guarantee words; draft lifecycle (base revision, unsaved, discard, three-way conflict, `law.check`, `law.save` to a named copy, never `main`, one commit by the pilot with its outcome, `copy_busy` (RC-L6, RC-L13)); stale after save; lock and presence; the Bench with two provenances per row and "not evaluable" wherever no executed result exists (XR-12, DA-C25). |
| **Components** | CodeMirror 6 subset (C-AR-5a, after its spike), lazily loaded on the law route; `lawMode.ts`, `draft.ts`, `bench.ts`; `screens/Law.tsx` replacing `Laws.tsx` |
| **Requirements** | RC-L1–L12, RC-B1–B4 |
| **Indicative tasks** | T-0 (before the story) the CodeMirror spike: tree-shaken size, CSP, VoiceOver on a long file, read-only and editable from one instance. T-1 dependency amendment. T-2 red tests: keyword list equals the compiler's; RA-G10 facts to go-to-definition and Bench rows; draft reducer (edit, discard, `conflict`, `save_to_main`, `path_invalid`); hallmarks; Bench: an entered value and a generated row stay not evaluable. T-3 editor and panes on fixtures. T-4 wiring to A's `law.status` v2, `law.check`, `law.save`. T-5 the grace-period scenario end to end in a scratch repository. |
| **Depends on** | C.1; A S-A5 PR 1 (RA-G7, RA-G10, RA-G11: facts and Check); A S-A5 PR 2 (RA-G12: Save) |
| **Size, zone, cycle** | L; new dependency and a pilot write: **full cycle**, devil's advocate on the draft and save plan |
| **Cut line** | Check is wired after S-A5 PR 1; Save stays unavailable, with its reason shown, until S-A5 PR 2. If either is late, C.4 ships the reader, the editing surface and the Bench on fixtures; the matching part of T-4, and T-5, follow when it lands. |
| **Exit** | The agents law reads in words with its guarantees; reading and editing look the same; an edit shows unsaved, a diagnostic on its range, a refused concurrent save with a three-way view, stale verdicts after a save; the Bench shows the compiler's boundary examples with their marks and the proposed rule as not evaluable (S1-V1, S1-V9). |

### C.5 Work: the work item, pull requests, sessions, terminal and thread

| | |
|---|---|
| **Objective** | Everything one story or session produced is one step away, and every PR, including one without a story, is reachable. |
| **Scope** | The Work place with projections Stories · Pull requests · Sessions over the same objects; sessions with A's lifecycle and observations apart, attempts, a refused resume, "declare ended"; the work-item frame with tabs Asks · Pull request · Terminal · Thread; checks with their head; session controls from A's `actions`; citations that open their target. |
| **Components** | New `work.ts` (pure: join sessions, PR, terminal, thread and asks by work item), `pulls.ts`, `screens/Work.tsx`, `WorkFrame.tsx`; the existing xterm terminal; `Thread.tsx` replacing the bubble's thread logic |
| **Requirements** | RC-PR1–PR4, RC-T1–T2, RC-C1–C3, RC-W7 |
| **Indicative tasks** | T-1 red tests: one PR one state everywhere, projections over the same records, A's lifecycle words only, check rows carry their head, an unblocking answer is a pilot write. T-2 place and frame on fixtures. T-3 Terminal and Thread. T-4 actions from A's `actions`. T-5 wiring. |
| **Depends on** | C.1; A S-A2, S-A3; A-C9, A-C10 |
| **Size, zone, cycle** | M; a pilot write: **full cycle** |
| **Exit** | The pilot tells from Work alone why a PR cannot merge, which session holds authority after a lost attempt, and finds a PR opened outside Anvil. |

### C.6 Knowledge and documents

| | |
|---|---|
| **Objective** | The pilot understands how the product works and why: they navigate and search its documents, phase documents, existing diagrams, decision records and knowledge, follow the relations that exist, and see where each item comes from. |
| **Scope** | The Knowledge place with Documents · Decisions · Diagrams · Graph (RC-K1); search over graph statements and document titles (RC-K2); Markdown as data with tables, links and images (RC-K3, C-AR-5b); links to rules, stories and documents (RC-K4); relations that exist, with their source (RC-K5); diagrams as their labelled source (PlantUML file or Mermaid block), with the committed image beside it only where one exists (RC-K6, XR-10, XR-18); provenance and "history not readable yet" (RC-K7); "Related knowledge" from a decision and "Explained in" from a rule where the data links them. Reuses ST-175's `kg.*` reads and ST-88's `agents.story.documents`. |
| **Components** | `markdown.ts` extended; `screens/Knowledge.tsx` reworked into the G frame; new `docs.ts` (pure: list, title and heading index, link resolution) |
| **Requirements** | RC-K1–K7 |
| **Indicative tasks** | T-1 red tests: Markdown tables, links and images on three real files (an ST-04 spec, a decision record, `kg-model.md`); link resolution to rule, story and document; search scope; superseded record. T-2 the place on `kg.*` and phase documents. T-3 Documents, Decisions, Diagrams on K-3 when it lands, labelled fixtures before. |
| **Depends on** | C.1; K-1 (existing, unchanged); K-3 `repo.files`, `repo.file` for documents beyond phase documents (owner B, B.1, XR-17); A-X2 after S-A4 (ST-197 moves the same documents into the store) |
| **Size, zone, cycle** | M; read-only UI, `Gen`, no authorization: **light cycle**, K-3 being B's (B.1) |
| **Exit** | S5's acceptance: from a search, in under five steps, the pilot reaches the rule text, the decision record, the code and the tests; an absence reads with its scope ("none found in the sources searched: graph, document titles and headings; full text not searched", RC-K8), never "not recorded"; every item shows its revision; the session state diagram (`formal/session.puml`, no image) opens as its labelled source, and so does a Mermaid block of A's `cycle/04-architecture.md` (DA-C26, XR-18). |

### C.7 After the study: Ask Anvil, Agenda and load

*Not in the MVP.* Ask Anvil on `/` with the screen's context (RC-G), the load line and the Agenda (RC-P), a drawn knowledge map, automatic diagrams and relations, diagram rendering, document full-text search (K-4), the graph's node provenance and relation words (K-2, deferred). Sources: RC-G, RC-P, K-2, K-4, K-5.

## Order and lanes

```
spike CodeMirror (T-0 of C.4) ─┐
launch ─► C.1 ──┬─► C.2 (fixtures) ─► wiring after S-A3, S-A6, B.3
                ├─► C.3 (fixtures) ─► wiring after B.1, B.3, S-A1, S-A6
                ├─► C.4 (fixtures) ─► Check after S-A5 PR 1 ─► Save after S-A5 PR 2
                ├─► C.5 (fixtures) ─► wiring after S-A2, S-A3
                └─► C.6 on kg.* and phase documents ─► documents and diagrams after K-3
C.6 T-1 (Markdown) starts at launch, independent of C.1.
```

One integrator owns `App.tsx`, `route.ts` and `pilotWrites.ts` across C stories. After C.1's frame is on `main`, C.2 to C.6 touch different screens and pure modules and can run in parallel worktrees.

## Feasibility of the MVP

**What C can build at launch without anything new from A or B:** C.1 entirely; C.6 on what ships (`kg.*`, phase documents) and its Markdown work; the fixture parts of C.2 to C.5; C.4's reader and Bench on today's `law.status`. That is most of C's surface.

**What is blocked, and by what:**

| Story | Blocked part | By | Effect if late |
|---|---|---|---|
| C.2 | Real asks | A S-A3, S-A6; B.3 (`review_summary`) | Needs you runs on fixtures; the integrated rehearsal waits |
| C.3 | Verdicts, requests, merge line | B.1, B.3; A S-A1, S-A6 | Split rule: wiring in a second PR |
| C.4 | Check and save | A S-A5 PR 1 for Check, S-A5 PR 2 for Save (owner A, XR-01) | Fixtures until they land; Save unavailable with its reason until PR 2; S1 waits for both |
| C.5 | Lifecycle and actions | A S-A2, S-A3 | Fixtures |
| C.6 | Documents beyond phase documents, decision records, images | K-3 (owner B, B.1, XR-17); ST-197 moving documents | Knowledge shows phase documents and the graph only; S5 steps 3, 4 and 8 cannot be rehearsed |

**Size.** Two L (C.1, C.3), one L with a spike and a dependency (C.4), three M (C.2, C.5, C.6). The critical path is C.1 then C.3's wiring after B.3; the riskiest story is C.4 (a new dependency and a pilot write: Check on S-A5 PR 1, Save on S-A5 PR 2).

**Assessment.** Feasible as scoped. Since A 3.4 and B 2.4 every engine contract C consumes has an owner and a story; the repository read K-3 is B's, in B.1 (XR-17, B 2.5); until it lands, S5 runs on phase documents and the graph only. The MVP keeps the generic renderer (no specialised views), diagrams as committed images or labelled sources, title search only, and no evaluator on the Bench.

## Epic exit (C7 of the brief)

The orchestrator's common scenarios are the journeys of the exit ([scenarios](../scenarios/README.md), on PR #487); the C-X cases are their variants ([09](09-review-answers.md)).

- [ ] S1 (grace period of an expired link), S2 (#33, unexplained permission), S3 (#476, conformance trade-off), S4 (interrupted orchestration) and S5 (product understanding) pass on real engines, with C's acceptance criteria and the variants that carry C-X01 to C-X10.
- [ ] Keyboard only, 390 px, the three treatments, reduced motion: each journey completes. Screenshots and a short note in the PR.
- [ ] Every remaining fixture is labelled. Study-critical paths use the real engines.
- [ ] The pilot records what they understood and what they had to reopen. That record feeds the comparison protocol and is not scored.

## Pilot validation

2026-12-20, pilot, on `03ea9aeb`: breakdown C.1 to C.6 approved, C.7 after the study. P-1: runes, always with a word. P-5: the new palette values, as a `palette.css` amendment after the contrast tests. P-6 stays a hypothesis for the optional 30-minute session. XR-17 decided: B owns `repo.files` and `repo.file`, in B.1 (B 2.5). XR-19 sent to A (3.5): while a correction citing the rejected decision runs, `working`, owned by the session, leads and the rejection stays a fact that still blocks the merge; `rejection_outstanding`, owned by the pilot, leads again at `to_validate` or when the session ends. RC-W9 stands as written. No implementation is launched.

## Polish is not the reference

Materials, grounds, textures, ornaments and motion in the prototype are a direction, not the quality bar: they are refined during implementation and in a final polish pass. The prototype fixes the structure, the hierarchy, the interaction and the identity's rules (05).

## Arbitrations

### Short list (decided 2026-12-20)

| Id | Question | Recommendation |
|---|---|---|
| **P-1** | Runes or the frozen icons for states (C-AR-13, a `palette.md` amendment) | **Decided:** runes, always with a word |
| **P-5** | New palette values (C-AR-12) | **Decided:** a `palette.css` amendment after the contrast tests: verdigris `#4A7068` (material only), stones `#ECE5D9`, `#DDD3C3`, `#102032`, `#0A1622`, plate bronzes `#5B4426`, `#3A2B17`, `#2C2112`, terminal ground `#08121D`, and G3's leaf values `#F4EFE6` (inset) and `#D5CDC0` (leaf rule) |
| **P-6** | Evidence opened before the verdict (C-AR-3) | **Hypothesis:** compare the gate with the non-blocking warning (`?gate=warn`) in the optional 30-minute session, then decide |

Closed since the consolidation: the owner of `law.check` and `law.save` (A, XR-01, RA-G11–G12, the former P-2) and requests on an unexplained line (B, XR-04, RB-L3, the former P-3). The former P-4 became XR-17: the repository read, owned by B in B.1.

### All arbitrations

| Id | Question | State |
|---|---|---|
| C-AR-1 | Full card edges everywhere? | **Recommended:** frames only for the open object, dialogs and the editor; hairlines elsewhere |
| C-AR-2 | Themes | **Recommended:** G3 by default, G1 (Forge) and G2 (Parchment) as variants, designed and tested; Light, Tokyo, Dracula, Solarized kept selectable with mapped roles and contrast tests only |
| C-AR-3 | Verdict after the evidence | **Open (P-6):** an ergonomic hypothesis keyed by PR × decision × review revision × head, marking only the decision in focus; never proof of reading |
| C-AR-4 | Vendored fonts: Cinzel 500, Alegreya, Alegreya Sans (and SC), JetBrains Mono, OFL, 232 KB, 10 files | **Recommended:** yes, listed like a dependency in C.1's PR |
| C-AR-5a | CodeMirror 6 and Lezer, one instance for reading and editing | **Recommended:** yes, lazily loaded on the law route, ~120–150 kB gzip estimated, MIT; the spike runs before C.4 |
| C-AR-5b | Markdown | **Recommended:** extend `markdown.ts` (tables, links, images as data); `marked` (0 deps) only if the parser fails on real files or grows past ~250 lines |
| C-AR-6 | Places | **Revised:** four places, **Needs you, Work, Laws, Knowledge**; More is a menu (settings, inbox, scenarios), not a fifth place (XR-11). Pull requests, Terminal and Thread are tabs of the work item; Work offers Stories · Pull requests · Sessions so a PR without a work item stays reachable. Plain labels only |
| C-AR-7 | Art and interaction direction | **Decided:** G, the only reference. A to F are in git history (`00c61900`) |
| C-AR-8 | Agenda capacity and PR KPI cards off the home | **Decided:** yes; load and Agenda after the study (C.7); pull requests are a projection of Work |
| C-AR-9 | Local measurement log on during the study | **Recommended:** yes, visible, exportable, can be turned off, descriptive only (RC-M3–M4) |
| C-AR-10 | Read-only engine actions (`law.check`) without the presence window | **Decided:** `law.check` is read-only and has no presence (RA-G11; the catalog refuses `pilot_only` on a non-mutating action) |
| C-AR-11 | One epic, six MVP stories, one after the study | **Recommended:** as above; C.1 may split in two light stories |
| C-AR-12 | New palette values | **Decided (P-5):** after the contrast tests; verdigris as material only |
| C-AR-13 | Runes for states | **Decided (P-1):** runes, always with a word |
| C-AR-14 | Ornament | **Decided:** G's rules (iron flat, vellum editorial, the seam, no texture by default); the execution is refined during implementation and the final polish |
| C-AR-15 | Modules in the MVP | **Revised:** pull requests, terminals, talk **and Knowledge with documents and diagrams** are MVP (C.5, C.6). Ask Anvil, Agenda and load, automatic diagrams and relations, and a drawn global graph come after the study (C.7) |
| C-AR-16 | One interaction structure and one design system | **Decided** |
| C-AR-17 | How "render" and "journey" checks fail | **Recommended:** scripted headless-browser checks over Chrome's DevTools protocol, no npm dependency, asserting text and state |
| C-AR-18 | G's treatment | **Decided:** G3 Lamp-lit desk is the reference; G1 and G2 are its dark and light variants |
