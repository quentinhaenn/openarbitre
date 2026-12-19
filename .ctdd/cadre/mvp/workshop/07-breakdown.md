# C · Framing 7 — Epic, stories and arbitrations

[Prototypes](06-prototypes/README.md) · Following the pilot's guidance to B, this is not over-split: **one epic, five MVP stories and one after the study** (four from round 1, two added in round 2 for the modules the pilot found missing). Each story has an exit that can be judged on its own. Story ids are allocated at launch (check open branches first); here they are C.1–C.6.

## Epic C — The Workshop

**Outcome.** The pilot finds what needs them and why without opening a terminal. They read a PR as its decisions, check each one down to the exact excerpt, see what stays unexplained, and read and edit a law safely, with its behaviour shown on concrete situations. One Anvil identity runs across the journeys, in Forge and Parchment, on desktop and narrow screens, with and without motion.

**Mapping to the brief's packages.** C1 (audit, direction) is this framing plus the pilot's choice. C2 (journeys) is the prototypes in `06-prototypes/` plus one pilot session before launch. C3 → **C.1**, C5 → **C.2**, C6 → **C.3**, C4 → **C.4**. C7 is the epic exit.

## Before launch (pilot, not a story)

1. **Choose the direction** between E and F after the devil's-advocate reviews, following the 30-minute session (C-AR-7, C-AR-16), and answer the other arbitrations below.
2. **One 30-minute session on the prototypes.** Explain the #476 decision, the #33 unexplained line and the 12:01 outcome. Note what had to be reopened. The result adjusts C.2–C.4 scope and C-AR-3. It is not scored.
3. Contracts A-C1…A-C5, A-C9 and A-C10 (MVP) and B-C1…B-C8 are acknowledged by A and B, or answered with a counter-proposal.

## Stories

### C.1 Foundations, object frame and documents

| | |
|---|---|
| **Objective** | Make the identity, the four registers, hallmarks and the depth ladder real once, so the three journeys are built from them. Fix narrow screens. Make cycle documents readable. |
| **Scope** | Tokens and roles (C-AR-1, C-AR-2), fonts (C-AR-4), Anvil glyphs, hallmark and statement components, motion catalogue with still equivalents. The shell of the chosen hybrid (E or F, C-AR-7): places Needs you, Work, Laws and More (C-AR-6); list, frame (work item, decision, plan, unblock), side panel (Inspect) and status line; a single scope selector, no sidebar project subtree, no bubble. At 390 px: list or frame, a five-entry bottom bar. The object frame with title, status, actions and a layer bar whose state lives in the route. Agent panel anchored to the frame. Markdown reader extended (tables, links, inline marks, blockquote, outline, source toggle). |
| **Components** | `index.css`, `theme.ts`, `ui.tsx` (reduced `Card`/`Badge`), new `registers.ts`, `hallmark.ts`, `frame.ts` (pure); `route.ts` (layer, selection); `App.tsx` shell; `markdown.ts`; `AgentPanel.tsx` placement |
| **Requirements** | RC-F1–F6, RC-V1–V5, RC-D1–D3 |
| **Indicative tasks** | T-1 red tests: B basis → register and words (every basis, unknown); verdict result → hallmark class and words (all 13 results, none reads as success when it is not); route round-trip of layer and selection. T-2 tokens, fonts, contrast test on both themes. T-3 glyphs and components. T-4 shell and frame (fixture object). T-5 markdown tables, links and inline marks, red tests on three real `.ctdd` files. T-6 390 px layout of shell and frame. T-7 remove duplicate navigation and the floating bubble; old screens stay reachable under More. |
| **Depends on** | Pilot direction and C-AR-1/2/4/6 |
| **Parallel** | Starts at launch with A1 and B.1. T-5 is independent of everything. |
| **Size** | L |
| **Zone and cycle** | UI only, `Gen`. Size L, so the **full cycle** (the light cycle is for S and M only, `docs/decisions/light-cycle.md`). Split option: C.1a tokens, fonts, glyphs, components (M, light) and C.1b shell and frame (M, light). |
| **Exit** | Contrast tests green on both signature themes; a fixture decision opens in the frame at each layer and survives Back; motion off shows every still equivalent; ST-04 specs render with their tables; screenshots at 1440 and 390 px in both themes in the PR. |
| **Arbitrations** | C-AR-1, 2, 4, 5b, 6 |

### C.2 Needs you

| | |
|---|---|
| **Objective** | Replace Cockpit with Needs you: asks ordered by consequence, each saying why, what it blocks and what the pilot may do; snooze until the object changes; an arriving ask announced without taking focus; after a verdict, the next ask opens. Autonomous work lives in Work (C.5), not here. |
| **Scope** | Asks of four kinds (decide, review with recheck, unblock sized to its question, plan review with its tasks table), row anatomy, in-place expansion (Gist, Behaviour), verbs with keys, snooze that wakes on an event, unified counts. Agenda capacity and PR KPI cards leave the home. Built first on an A-C1/A-C2 fixture, then wired to A3. |
| **Components** | New `needs.ts` (pure: order, snooze and wake rules), `screens/NeedsYou.tsx`; `counters.ts` extended to sessions and stories; `cockpit.ts` and `Cockpit.tsx` deleted when Needs you covers them; `pilotWrites.ts` for A's ask actions |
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

### C.5 The work item: pull requests, terminal, thread and session controls (round 2, restructured in round 4)

| | |
|---|---|
| **Objective** | Everything one story or session produced is one step away: its phase and tasks, its sessions (Stop, Redirect, Archive), its PR with named checks and gate, its terminal and its thread, without a place per module. |
| **Scope** | The Work place (items grouped by state, agents shown once; projections Stories · Pull requests · Sessions, PRs without a work item included, C-AR-6); sessions shown with A's lifecycle and observations kept apart (lost, a newer attempt, observation unavailable, a refused resume, "declare it ended": Codex DA-C09); the work-item frame with tabs Asks · Pull request · Terminal · Thread; session controls restored from the old Sessions screen (Stop, start, clean up idle); citations that open their target. No global PR list, dock or Talk place. |
| **Components** | New `work.ts` (pure: join sessions, PR, terminal, thread and asks by story id; group by state), `pulls.ts` (pure: state and check mapping), `screens/Work.tsx`, `WorkFrame.tsx`; the existing xterm terminal mounted in the frame; `Thread.tsx` replacing the floating bubble's thread logic |
| **Requirements** | RC-PR1–PR4, RC-T1–T2, RC-C1–C3 |
| **Indicative tasks** | T-1 red tests: one PR has one state wherever it is shown (a single record), grouping by state, PR state and check mapping (suspended, running with progress, closed versus merged), an answer that unblocks is a pilot write. T-2 Work place and frame on A-C2, A-C9 fixtures. T-3 Terminal and Thread tabs on A-C10. T-4 Stop, Redirect, Archive on the existing session routes. T-5 wiring. |
| **Depends on** | C.1; A-C9, A-C10 |
| **Size** | M |
| **Zone and cycle** | A pilot write (answer that unblocks), so **full cycle** |
| **Exit** | The pilot tells, from the place alone, why #29 cannot merge and where #31 is in the queue; answers the blocked coder from the thread; reads a running agent's terminal in one key. |
| **Arbitrations** | C-AR-15 |

### C.6 Ask Anvil, load and knowledge (round 2) — after the study

| | |
|---|---|
| **Objective** | *Not in the MVP (C-AR-15, decided).* From any screen the pilot asks Anvil about what they see and gets a cited reading; they see today's load at a glance and search what the project knows. |
| **Scope** | Ask Anvil on `/` with the screen's context and suggested questions (RC-G); the load line in the header and the Agenda place (day, demand, week, agent slots and quota); Knowledge search, entry and links. Anvil's own load proposals and the knowledge map are behind C-AR-15. |
| **Components** | New `askContext.ts` (pure: screen → context), `AskPanel.tsx`; `load.ts` (pure: demand against capacity), `screens/Agenda.tsx` reworked; `screens/Knowledge.tsx` reworked |
| **Requirements** | RC-G1–G4, RC-P1–P4, RC-K1–K3 |
| **Indicative tasks** | T-1 red tests: the context of each place names place, object, layer and selection; an answer never carries a write action; load arithmetic with ties and a must-do item over capacity. T-2 Ask panel on an A-C11 fixture. T-3 load line and Agenda on A-C8. T-4 Knowledge on A-C12. T-5 wiring. |
| **Depends on** | C.1; A-C8, A-C11, A-C12 |
| **Size** | L |
| **Zone and cycle** | **Full cycle**: size L, and Ask Anvil's read-only limit is an authorization rule enforced on the server |
| **Exit** | On the #476 decision, `/` answers why it contradicts the spec and cites the spec line; the header says "60 min over" on the fixture day; searching "grace" finds the term, the rule and the meeting note. |
| **Arbitrations** | C-AR-15 |

## Order and lanes

```
launch ─► C.1 ───────────────┬─► C.2 (fixture) ──► C.2 wiring (after A3)
                              ├─► C.3 (fixtures) ─► C.3 wiring (after B.3, A5)
                              ├─► C.4 (fixtures) ─► C.4 wiring (after A4)
                              ├─► C.5 (fixtures) ─► C.5 wiring (after A-C9, A-C10)
                              └─  C.6 after the study (A-C8, A-C11, A-C12)
C.1 T-5 (documents) starts at launch, independent.
```

One integrator owns `App.tsx`, `route.ts` and `pilotWrites.ts` across C stories (README: one integrator per shared path). C.2, C.3 and C.4 touch different screens and pure modules and can run in three worktrees once C.1's frame is on `main`.

## Epic exit (C7 of the brief)

- [ ] The three journeys on real engines: Needs you → ask → decision → excerpt; PR #476 replayed; the expiry rule edited, checked, saved to a worktree and verified.
- [ ] Keyboard only, 390 px, both signature themes, reduced motion: each journey completes. Screenshots and a short note in the PR.
- [ ] Every remaining fixture is labelled. Study-critical paths use the real engines.
- [ ] The pilot records what they understood and what they had to reopen. That record feeds the comparison protocol and is not scored.

## Indispensable for the MVP versus after the study

| MVP | After the study |
|---|---|
| Needs you, Work, Laws, the four frames, four layers, registers, hallmarks | Notifications outside the browser, snooze by time |
| Review by decision with excerpts, residuals, stale view, gate panel | Full-diff viewer with annotations (re-evaluate `@pierre/diffs`) |
| Law reader and editor, `.spec` viewer, Bench on explicit examples | General behaviour simulator; autocompletion beyond names from the `.spec` |
| Markdown reader with tables and links | Comments anchored on cycle documents (Kiro-like) |
| Local measurement log | Register merging the knowledge graph |
| Parchment and Forge, ornament levels 0–2 | Visual polish of Light, Tokyo, Dracula, Solarized; ornament level 3 as a default (C-AR-14) |
| Pull requests, terminals dock, Talk | Ask Anvil, load line, Agenda, Knowledge search and map, load proposals (C-AR-15, C.6) |

## Arbitrations for the pilot

| Id | Question | Recommendation |
|---|---|---|
| **C-AR-1** | Keep "cards have a full edge" for every block? | No: frames only for the open object, dialogs and the editor; hairline rules elsewhere. Colour values unchanged. |
| **C-AR-2** | Support level of Light, Tokyo, Dracula, Solarized | Kept selectable, roles mapped, contrast-tested; designed and screenshot-tested only in Parchment and Forge |
| **C-AR-3** | Verdict controls after the grounds, not on the gist | Yes, **as an ergonomic hypothesis** tested in the pilot session, not as proof of reading: opening a tab shows nothing was understood. Keyed by PR × decision × review revision × head; the session also counts mechanical openings (Codex DA-C06). |
| **C-AR-4** | Vendor Cinzel 500, Alegreya, Alegreya Sans (and SC) and JetBrains Mono (OFL, 232 KB, 10 files). Round 1 proposed Source Serif 4. | Yes, listed like a dependency in C.1's PR. Cinzel 700 dropped (unused). |
| **C-AR-5a** | Adopt CodeMirror 6 (state, view, language, lint, merge) and Lezer highlighting | Yes, lazily loaded on the law route, ~120–150 kB gzip estimated, MIT, no install script. Base UI deferred; `@pierre/diffs`, `@pierre/trees`, Shiki rejected for the MVP.. The spike (tree-shaken size, CSP, VoiceOver on a long file) runs **before** C.4 starts, not inside it. |
| **C-AR-5b** | Markdown: extend `markdown.ts` or adopt `marked` | Extend first; `marked` (0 deps) if the parser fails on real files or grows past ~250 lines |
| **C-AR-6** | One vocabulary (round 4) | Three places with plain labels: **Needs you, Work, Laws**, plus More. Pull requests, Terminal and Thread are tabs of the work item; Knowledge and Agenda come back after the study inside Laws and Needs you. The identity's names may sit above the plain label. "Watch", "Register" and "Review" are no longer place names. Work offers three projections of the same objects, **Stories · Pull requests · Sessions**, so a PR without a work item (opened outside Anvil, historical, an unrouted clarification) stays reachable without a fourth place (Codex DA-C08). |
| **C-AR-7** | Art and interaction direction | **E, F or G, chosen by the pilot after the 30-minute session.** E and F stay as references; G (round 5) fuses them, E's structure and instruments with F's reading surfaces, in three treatments (C-AR-18). One structure in any case (C-AR-16). |
| **C-AR-8** | Remove Agenda capacity and PR KPI cards from the home | Yes. The load line and Agenda come back after the study (C-AR-15); pull requests are a projection of Work (C-AR-6), not a place. |
| **C-AR-9** | Local measurement log on by default during the study | Yes, visible and exportable, can be turned off; nothing leaves the machine |
| **C-AR-10** | Read-only engine actions (law check) without the presence window | Yes if the server allows it; C checks the action's `pilot_only` flag before changing the UI |
| **C-AR-11** | One epic, six stories (five in the MVP) | Yes; C.3's wiring may leave for its own PR by the split rule |
| **C-AR-12** | New palette values: verdigris `#4A7068`, stone ×4, plate bronzes ×3, `#08121D`, a `--lintel` role (05, Material tokens) | **Decided** for verdigris: material only, never text (3.15:1 on Forge). The other values are listed in 05 for the pilot's go as a `palette.css` amendment. |
| **C-AR-13** | Runes for states (a `palette.md` amendment: it freezes bell, cross, check, circle) | **Open.** The pilot likes the uniform rune identity. Redrawn after the review: distinct silhouettes in greyscale, Jēra and the Hagal shape removed. The prototypes switch between state runes and the frozen icons (`?glyphs=icons`) to compare; registers and seals keep runes either way. |
| **C-AR-14** | Default ornament level | 2 (plates, knots, vines) on reading places, 0 on the editor, terminals and talk; 3 only for the brand plate and empty states until paint time is measured on the Mac |
| **C-AR-15** | Round-2 modules in the MVP | **Decided:** pull requests, terminals and Talk are MVP (C.5, on `prs`, xterm and sessions). Ask Anvil, the load line, Agenda and Knowledge go after the study (C.6): A plans none of their sources, and Ask Anvil would be a second AI in the treatment arm only. |
| **C-AR-16** | Identity as a theme family | E and F are two **shells**, not one theme: places sit on a pillar or in a running head, the bottom strip differs. One shell in the MVP (C-AR-7). The other identity may come back after the study only as what CSS can change alone (materials, type treatment, names), on the chosen shell. |
| **C-AR-17** | How "render" and "journey" checks fail (about 25 requirements) | The UI tests run `node --test` without a DOM. Proposal: scripted headless-browser checks driven by Chrome's DevTools protocol, as the prototypes' screenshot tool already does, with no npm dependency; each journey asserts text and state on the page, and samples contrast over textures. A DOM test library would be a dependency amendment. |
| **C-AR-18** | G's treatment (round 5): 1 Night forge, 2 Day ledger, 3 Lamp-lit desk (forge chrome, a parchment leaf for what is read) | Treatment 3 by default if G is chosen, with 1 and 2 as the two themes the user switches to; to confirm in the pilot session over a full working day. |
