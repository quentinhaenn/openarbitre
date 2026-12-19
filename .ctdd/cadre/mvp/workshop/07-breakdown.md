# C · Framing 7 — Epic, stories and arbitrations

[Prototypes](06-prototypes/README.md) · Following the pilot's guidance to B, this is not over-split: **one epic, six stories** (four from round 1, two added in round 2 for the modules the pilot found missing). Each story has an exit that can be judged on its own. Story ids are allocated at launch (check open branches first); here they are C.1–C.4.

## Epic C — The Workshop

**Outcome.** The pilot finds what needs them and why without opening a terminal. They read a PR as its decisions, check each one down to the exact excerpt, see what stays unexplained, and read and edit a law safely, with its behaviour shown on concrete situations. One Anvil identity runs across the journeys, in Forge and Parchment, on desktop and narrow screens, with and without motion.

**Mapping to the brief's packages.** C1 (audit, direction) is this framing plus the pilot's choice. C2 (journeys) is the prototypes in `06-prototypes/` plus one pilot session before launch. C3 → **C.1**, C5 → **C.2**, C6 → **C.3**, C4 → **C.4**. C7 is the epic exit.

## Before launch (pilot, not a story)

1. **Choose the direction** among A to F; E and F are the recommended combination in two identities (C-AR-7, C-AR-16), and answer the other arbitrations below.
2. **One 30-minute session on the prototypes.** Explain the #476 decision, the #33 unexplained line and the 12:01 outcome. Note what had to be reopened. The result adjusts C.2–C.4 scope and C-AR-3. It is not scored.
3. Contracts A-C1…A-C5 and B-C1…B-C8 are acknowledged by A and B, or answered with a counter-proposal.

## Stories

### C.1 Foundations, object frame and documents

| | |
|---|---|
| **Objective** | Make the identity, the four registers, hallmarks and the depth ladder real once, so the three journeys are built from them. Fix narrow screens. Make cycle documents readable. |
| **Scope** | Tokens and roles (C-AR-1, C-AR-2), fonts (C-AR-4), Anvil glyphs, hallmark and statement components, motion catalogue with still equivalents. A new shell: Watch, Review, Register, More, a single scope selector, no sidebar project subtree, no bubble. The object frame with title, status, actions and a layer bar whose state lives in the route. Agent panel anchored to the frame. Markdown reader extended (tables, links, inline marks, blockquote, outline, source toggle). |
| **Components** | `index.css`, `theme.ts`, `ui.tsx` (reduced `Card`/`Badge`), new `registers.ts`, `hallmark.ts`, `frame.ts` (pure); `route.ts` (layer, selection); `App.tsx` shell; `markdown.ts`; `AgentPanel.tsx` placement |
| **Requirements** | RC-F1–F6, RC-V1–V5, RC-D1–D3 |
| **Indicative tasks** | T-1 red tests: B basis → register and words (every basis, unknown); verdict result → hallmark class and words (all 13 results, none reads as success when it is not); route round-trip of layer and selection. T-2 tokens, fonts, contrast test on both themes. T-3 glyphs and components. T-4 shell and frame (fixture object). T-5 markdown tables, links and inline marks, red tests on three real `.ctdd` files. T-6 390 px layout of shell and frame. T-7 remove duplicate navigation and the floating bubble; old screens stay reachable under More. |
| **Depends on** | Pilot direction and C-AR-1/2/4/6 |
| **Parallel** | Starts at launch with A1 and B.1. T-5 is independent of everything. |
| **Size** | L |
| **Zone and cycle** | UI only, `Gen`. **Light cycle** (no pilot write, no presence change). |
| **Exit** | Contrast tests green on both signature themes; a fixture decision opens in the frame at each layer and survives Back; motion off shows every still equivalent; ST-04 specs render with their tables; screenshots at 1440 and 390 px in both themes in the PR. |
| **Arbitrations** | C-AR-1, 2, 4, 5b, 6 |

### C.2 The Watch

| | |
|---|---|
| **Objective** | Replace Cockpit with the Watch: asks ordered by consequence, each saying why, what it blocks and what the pilot may do, with autonomous work visible and blocked work explained. |
| **Scope** | Bands (Yours, Waiting on others, Under way, Settled today), row anatomy, in-place expansion (Gist, Behaviour), verbs with keys, snooze that wakes on an event, unified counts. Agenda capacity and PR KPI cards leave the home. Built first on an A-C1/A-C2 fixture, then wired to A3. |
| **Components** | New `watch.ts` (pure: bands, order, wake rules), `screens/Watch.tsx`; `counters.ts` extended to sessions and stories; `cockpit.ts` and `Cockpit.tsx` deleted when Watch covers them; `pilotWrites.ts` for A's ask actions |
| **Requirements** | RC-W1–W7 |
| **Indicative tasks** | T-1 fixture of A-C1/A-C2 agreed with A2 (shared with A). T-2 red tests: order with ties, band membership (blocked vs waiting on peer), never-hidden kinds, snooze wake, counts equal across screens (the Cockpit "0 working" vs Roadmap "3 running" case as a regression test). T-3 display and keyboard. T-4 wiring to A3's read and actions under presence. T-5 restart demo: close the browser mid-ask, reopen, same place and state. |
| **Depends on** | C.1 (frame), A2 for the contract, A3 for wiring |
| **Parallel** | T-1 to T-3 run during A2–A3 on fixtures |
| **Size** | M |
| **Zone and cycle** | UI `Gen`, but it adds pilot writes to `pilotWrites.ts`, so **full cycle** (AGENTS.md: authorization and presence) |
| **Exit** | The pilot names what needs them and why without opening anything else; a blocked agent and an agent waiting for a peer are told apart; one count everywhere; acting from a row asks presence at the verb. |
| **Arbitrations** | C-AR-8 |

### C.3 Review by decision

| | |
|---|---|
| **Objective** | A reviewer reads a PR as its decisions, checks each one down to its excerpts, sees contradicting evidence and unexplained lines, and gives a verdict that covers exactly what was shown. |
| **Scope** | PR triage kept on the left; report header and its wording; decision list; decision frame at four layers; evidence by role with qualifications; excerpts with context expanders, both sides and full-file and raw-diff links; residuals; verdicts (accept, reject, ask, acknowledge) with the review revision; stale view "What changed since you accepted"; clarification state; gate panel from B's gate read; local measurement events. |
| **Components** | `review.ts` rewritten for contract v1 (keep triage sort); new `excerpt.ts` (pure: alignment, context windows), `reportWords.ts`; `screens/Review.tsx` split into list and frame; Lezer highlighting for excerpts (C-AR-5a); a small Rust action to append local measurement events, or reuse of B's review log if B.3 carries enough (to settle with B) |
| **Requirements** | RC-R1–R12, RC-M1–M2, RC-F3–F5 |
| **Indicative tasks** | T-1 red tests on B's six fixtures: report wording (no "complete review"), zero decisions versus unavailable, contradicts first, `resolved` never labelled fact, partial lines kept after all accepted, verdict payload carries the review revision, stale view from `Changed`, gate table rows. T-2 excerpt alignment and context expansion on #476. T-3 display at four layers, keyboard verbs. T-4 measurement events and their opt-out. T-5 wiring to B.3 (reviews, clarifications through A), refresh by version poll. T-6 replay #476 in both profiles with the pilot. |
| **Depends on** | C.1; B.1 fixtures (start); B.3 and A5 (wiring of verdicts and clarification) |
| **Parallel** | T-1 to T-4 run against fixtures while B.2 works. Split rule: if B.3 is late or the diff stops being reviewable, T-5 leaves for a second PR. |
| **Size** | L |
| **Zone and cycle** | UI plus pilot writes (`diff.review` new verdicts, clarification), so **full cycle** |
| **Exit** | #476: the pilot finds the contradicting spec line and the unknown speed-up from the gist; #33: the unexplained authorization line blocks the merge until overridden with a reason; the stale case shows what changed; nothing is presented as fully covered; raw diff one key away on every decision. |
| **Arbitrations** | C-AR-3, C-AR-5a, C-AR-9 |

### C.4 Laws: reader, editor and Bench

| | |
|---|---|
| **Objective** | A law can be read in words, explored on concrete situations, edited as a draft on the right worktree, checked, saved safely and verified, with every guarantee's meaning visible. |
| **Scope** | Three panes (Reading, Source, Proof); `.law` highlighting with the compiler's keyword list; diagnostics on ranges; symbols and tests from the `.spec`; verdict hallmarks with activations; generated `.spec` viewer; draft lifecycle (base revision, unsaved, discard, conflict three-way, explicit save to a named worktree, never `main`); stale-after-save; lock and presence; the Bench as the Behaviour layer of a rule, ask or decision, fed by executed tests and compiler boundary examples, with "evaluated" rows only when A-C7 exists, otherwise "not evaluable". |
| **Components** | CodeMirror 6 subset (C-AR-5a), loaded lazily on the law route; new `lawMode.ts` (tokenizer), `specRead.ts` (`\resolve`, `\checks`, `\example`), `draft.ts` (reducer), `bench.ts` (rows, provenance, uncovered); `screens/Law.tsx` replacing `Laws.tsx` |
| **Requirements** | RC-L1–L10, RC-B1–B4 |
| **Indicative tasks** | T-1 dependency amendment PR body (versions, licence, size, no install script). T-2 red tests: keyword list equals the compiler's 45; `.spec` parsing on `laws/agents.spec`; draft reducer (edit, discard, save refused on conflict, never `main`); hallmark of each verdict; Bench provenance and "not evaluable". T-3 editor and panes on A-C4 fixture. T-4 wiring to A4's `law.status` v2, `law.check`, `law.save`. T-5 the expiry scenario end to end in a scratch repository. |
| **Depends on** | C.1; A4 contract (A-C4, A-C5); A-C7 optional |
| **Parallel** | T-1 to T-3 on fixtures while A4 settles |
| **Size** | L |
| **Zone and cycle** | New dependency (foundation amendment) and a pilot write (save), so **full cycle**; a devil's advocate on the draft and save plan |
| **Exit** | The agents law reads in words with its six "unstruck: 0 of 10" verdicts explained; an edit shows unsaved, a diagnostic on its range, a refused save on a changed base with a three-way view, and stale verdicts after a save; the Bench shows the 12:00 and 12:15 boundaries with provenance. |
| **Arbitrations** | C-AR-5a, C-AR-10 |

### C.5 The bench's tools: pull requests, terminals and talk (round 2)

| | |
|---|---|
| **Objective** | The pilot sees where every PR stands and why, watches any agent's terminal and talks with any session without leaving the object in focus. |
| **Scope** | Pull requests place (states, named checks, queue, review, gate, conflicts, open its review); the terminal dock reachable from every screen (agents read-only, the pilot's shell); Talk threads per session, blocked first, answer-as-action with presence; citations that open their target. |
| **Components** | New `pulls.ts` (pure: state and check mapping), `screens/Pulls.tsx`; the existing xterm terminal moved into a dock; `talk.ts`, `Talk.tsx` replacing the floating bubble's thread logic |
| **Requirements** | RC-PR1–PR4, RC-T1–T2, RC-C1–C3 |
| **Indicative tasks** | T-1 red tests: PR state and check mapping (suspended, running with progress, closed versus merged), blocked threads first, an answer that unblocks is a pilot write. T-2 Pull requests place on an A-C9 fixture. T-3 dock and Talk on A-C10 fixtures. T-4 wiring. |
| **Depends on** | C.1; A-C9, A-C10 |
| **Size** | M |
| **Zone and cycle** | A pilot write (answer that unblocks), so **full cycle** |
| **Exit** | The pilot tells, from the place alone, why #29 cannot merge and where #31 is in the queue; answers the blocked coder from the thread; reads a running agent's terminal in one key. |
| **Arbitrations** | C-AR-15 |

### C.6 Ask Anvil, load and knowledge (round 2)

| | |
|---|---|
| **Objective** | From any screen the pilot asks Anvil about what they see and gets a cited reading; they see today's load at a glance and search what the project knows. |
| **Scope** | Ask Anvil on `/` with the screen's context and suggested questions (RC-G); the load line in the header and the Agenda place (day, demand, week, agent slots and quota); Knowledge search, entry and links. Anvil's own load proposals and the knowledge map are behind C-AR-15. |
| **Components** | New `askContext.ts` (pure: screen → context), `AskPanel.tsx`; `load.ts` (pure: demand against capacity), `screens/Agenda.tsx` reworked; `screens/Knowledge.tsx` reworked |
| **Requirements** | RC-G1–G4, RC-P1–P4, RC-K1–K3 |
| **Indicative tasks** | T-1 red tests: the context of each place names place, object, layer and selection; an answer never carries a write action; load arithmetic with ties and a must-do item over capacity. T-2 Ask panel on an A-C11 fixture. T-3 load line and Agenda on A-C8. T-4 Knowledge on A-C12. T-5 wiring. |
| **Depends on** | C.1; A-C8, A-C11, A-C12 |
| **Size** | L |
| **Zone and cycle** | Read-only except Apply on a proposal; **light cycle** if proposals stay out, full otherwise |
| **Exit** | On the #476 decision, `/` answers why it contradicts the spec and cites the spec line; the header says "60 min over" on the fixture day; searching "grace" finds the term, the rule and the meeting note. |
| **Arbitrations** | C-AR-15 |

## Order and lanes

```
launch ─► C.1 ───────────────┬─► C.2 (fixture) ──► C.2 wiring (after A3)
                              ├─► C.3 (fixtures) ─► C.3 wiring (after B.3, A5)
                              ├─► C.4 (fixtures) ─► C.4 wiring (after A4)
                              ├─► C.5 (fixtures) ─► C.5 wiring (after A-C9, A-C10)
                              └─► C.6 (fixtures) ─► C.6 wiring (after A-C8, A-C11, A-C12)
C.1 T-5 (documents) starts at launch, independent.
```

One integrator owns `App.tsx`, `route.ts` and `pilotWrites.ts` across C stories (README: one integrator per shared path). C.2, C.3 and C.4 touch different screens and pure modules and can run in three worktrees once C.1's frame is on `main`.

## Epic exit (C7 of the brief)

- [ ] The three journeys on real engines: Watch → ask → decision → excerpt; PR #476 replayed; the expiry rule edited, checked, saved to a worktree and verified.
- [ ] Keyboard only, 390 px, both signature themes, reduced motion: each journey completes. Screenshots and a short note in the PR.
- [ ] Every remaining fixture is labelled. Study-critical paths use the real engines.
- [ ] The pilot records what they understood and what they had to reopen. That record feeds the comparison protocol and is not scored.

## Indispensable for the MVP versus after the study

| MVP | After the study |
|---|---|
| Watch, object frame, four layers, registers, hallmarks | Notifications outside the browser, snooze by time |
| Review by decision with excerpts, residuals, stale view, gate panel | Full-diff viewer with annotations (re-evaluate `@pierre/diffs`) |
| Law reader and editor, `.spec` viewer, Bench on explicit examples | General behaviour simulator; autocompletion beyond names from the `.spec` |
| Markdown reader with tables and links | Comments anchored on cycle documents (Kiro-like) |
| Local measurement log | Register merging the knowledge graph |
| Parchment and Forge, ornament levels 0–2 | Visual polish of Light, Tokyo, Dracula, Solarized; ornament level 3 as a default (C-AR-14) |
| Pull requests, terminals dock, Talk, Ask Anvil, load line, Agenda day and week, Knowledge search | Anvil's load proposals, knowledge map (C-AR-15) |

## Arbitrations for the pilot

| Id | Question | Recommendation |
|---|---|---|
| **C-AR-1** | Keep "cards have a full edge" for every block? | No: frames only for the open object, dialogs and the editor; hairline rules elsewhere. Colour values unchanged. |
| **C-AR-2** | Support level of Light, Tokyo, Dracula, Solarized | Kept selectable, roles mapped, contrast-tested; designed and screenshot-tested only in Parchment and Forge |
| **C-AR-3** | Verdict controls after the grounds, not on the gist | Yes, to test in the pilot session: it trades one key for a verdict that follows reading |
| **C-AR-4** | Vendor Cinzel, Alegreya, Alegreya Sans (and SC) and JetBrains Mono (OFL, 248 KB, 11 files). Round 1 proposed Source Serif 4. | Yes, listed like a dependency in C.1's PR |
| **C-AR-5a** | Adopt CodeMirror 6 (state, view, language, lint, merge) and Lezer highlighting | Yes, lazily loaded on the law route, ~120–150 kB gzip estimated, MIT, no install script. Base UI deferred; `@pierre/diffs`, `@pierre/trees`, Shiki rejected for the MVP. |
| **C-AR-5b** | Markdown: extend `markdown.ts` or adopt `marked` | Extend first; `marked` (0 deps) if the parser fails on real files or grows past ~250 lines |
| **C-AR-6** | UI names: Watch, Review, Register (replacing Cockpit, Roadmap & C-TDD, Knowledge in the primary navigation) | Yes; French working names stay in documents |
| **C-AR-7** | Art and interaction direction (round 2: four directions) | **D's identity on B's structure**: D's lintel, pillar, hearth and lore wall with ornament 2; B's list, frame, keyboard and status line inside; A's reading surfaces (gist, law in words, documents, knowledge entry); C's instruments (balance, PR pipeline, Bench) when data supports them. D's carved names stay over plain labels. See 06 README. |
| **C-AR-8** | Remove Agenda capacity and PR KPI cards from the home | Yes. Round 2: the load becomes one line in the header of every screen, and Agenda and Pull requests become places of their own |
| **C-AR-9** | Local measurement log on by default during the study | Yes, visible and exportable, can be turned off; nothing leaves the machine |
| **C-AR-10** | Read-only engine actions (law check) without the presence window | Yes if the server allows it; C checks the action's `pilot_only` flag before changing the UI |
| **C-AR-11** | One epic, six stories | Yes; C.3's wiring may leave for its own PR by the split rule |
| **C-AR-12** | Add **verdigris** (`#4A7068`, the logo's patina) to the palette for `.law` clauses, the grace band and "may move" | Yes, as a material colour with the gold's restrictions: never a button, never body text on light. Without it, clauses fall back to secondary ink. |
| **C-AR-13** | Runes for states and registers | Yes everywhere a state is shown, always with its word; Lucide stays for chevrons, close and search. Loaded runes (Othala, Algiz, Sowilo, Tiwaz, Hagal) are excluded. |
| **C-AR-14** | Default ornament level | 2 (plates, knots, vines) on reading places, 0 on the editor, terminals and talk; 3 only for the brand plate and empty states until paint time is measured on the Mac |
| **C-AR-15** | Round-2 modules in the MVP | Pull requests, terminals, Talk, Ask Anvil, the load line and Agenda's day and week: MVP. Anvil's load proposals and the knowledge map: after the study, unless A-C8 and A-C12 arrive early |
| **C-AR-16** | Identity as a theme family (round 3): offer both the Relic identity (E) and the elven identity (F) over one structure? | One identity in the MVP, chosen by the pilot between E and F; the other becomes a theme after the study. Both share tokens, components and layout; the identity changes materials, type treatment, names and where places sit (pillar or running head). Supporting both doubles visual checks (two identities × two palettes), which is the cost to weigh. |
