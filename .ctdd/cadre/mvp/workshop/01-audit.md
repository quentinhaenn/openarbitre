# C · Framing 1 — Audit of the current interface

[Brief](../workshop.md) · Read on `main` at `225e5c23`, 2026-12-19. The rendering was checked in a browser on a **sandbox copy** of the pilot's store (`anvil sandbox init --copy-from`, `anvil serve --port 8499`). The real store was never opened for writing. Screenshots of real data stay outside the repository; the prototypes use fictional data only.

## Verdict

The pilot's impression holds, and it is not cosmetic. The interface is organised **by engine module** (Agenda, Review, Roadmap, Knowledge, Inbox, Agents, Terminals, Settings). It is not organised by the pilot's questions. It answers "what exists?" well and "what do I owe, why, and what happens if I say yes?" badly. The generic look follows from that structure. Every module gets a page, every page gets a stack of equal cards, and every card gets the same bronze or gold border. Hierarchy has to come from somewhere, so it falls back to big numbers, pills and badges.

Five findings carry most of the weight.

1. **The attention queue gives no reasons.** In Cockpit "Needs you" every row is a title, a project and a kind badge. In the sandbox all four rows read "Plan review". No row says why it waits, what it blocks, who produced it or what the pilot may do. You must open each row to learn whether it matters.
2. **Counts disagree between screens.** Cockpit shows "Agents · 0 working" while Roadmap shows "3 running" in the same sandbox. One plan review is attributed to a project in Cockpit and to "No project" in Roadmap. ST-185 unified the PR and Inbox counters, but session and story counters are still derived in several places. A pilot cannot trust a number seen twice.
3. **Review shows labels, not decisions.** A decision is an id, a template summary and a comma-joined file list (`Review.tsx` l.217). It has no excerpt, no before and after, and no evidence. `review.ts` drops the `locations` the engine sends (B audit). In the PR list every row of the sandbox reads "impact unknown" (11 of 11), a column that carries no information.
4. **Laws are a source dump.** `Laws.tsx` renders the `.law` in a `<pre>` with red text lines under faulty lines. There is no highlighting, no symbol link and no reading in plain words. Six amber "VACUOUS" badges sit under the agents law with no explanation that each rule had 0 activations of 10 required. The heading is an absolute local path.
5. **Small screens are broken.** At 420 px the 240 px sidebar stays and the two-column grids collapse to one letter per line. This is a layout defect, not a missing feature.

## Shell (`App.tsx`)

| Aspect | Observed | Effect |
|---|---|---|
| Sidebar | 7 primary entries, then a Projects list where the selected project expands into 6 more (Cockpit, Roadmap, Agenda, Agents, Review, Knowledge), then Terminals, Agents, Settings at the bottom | "Agents" appears twice, with the same icon as "Terminals". Scope lives both in the sidebar tree and in the top-bar filter. That is two ways to say "project". |
| Top bar | 9 controls: environment pills ×3, two quota chips, quota mode, Touch ID chip, friction pen, a **disabled** bell, avatar | Permanent chrome. The disabled bell is a dead control. The quota chips render "5 hreset / 7 dreset" in the sandbox (label glued, already in the Inbox as a friction). |
| Banners | Connection, origin, authenticator and usage alerts stack full width above every screen | Useful, but each one pushes the content down and none is tied to the object it concerns. |
| Agent bubble | Floating round chat button, bottom right, on every screen | The customer-support widget pattern. It reads as an add-on, not as part of the work. |
| Breadcrumb | Shows only the page title | No object path (project › story › decision), so depth has no visible trail. |

## Screens

Frequency: **H** several times an hour, **D** daily, **W** weekly or less. Each row gives the purpose, the pilot's question, the frequency, what is essential, the problems and the verdict.

| Screen | Purpose | Pilot question it serves | Freq. | Essential | Problems | Keep / change |
|---|---|---|---|---|---|---|
| **Cockpit** (`Cockpit.tsx`) | Queue of what needs the pilot, plus KPIs | What waits for me? | H | Each ask with reason, owner, blocking, allowed actions | No reason or action in rows. KPI cards (PR count 11, Agents 0, capacity, next slots) compete with the queue. Calendar capacity sits on the home of a code-steering tool. About 60 % of the viewport is empty below the queue. | Keep the queue idea and its data (`needsQueue`). Replace the card dashboard. |
| **Request panel** (`Panel.tsx`) | One gesture or request: what, sub-steps, notes, actions | Can I authorise this? | H | What happens, risk, presence | Good honest content (critical, Touch ID). It opens as a separate sheet, so the queue's context is lost. | Keep the content, move it into an in-place expansion |
| **Review list** (`Review.tsx`, `review.ts`) | PR triage | What should I review first? | D | Grouping (waiting for me, mine, drafts), checks, size | Groups are good (ST-183). "impact unknown" on every row, and `+N −M` dominates. Rows expand as an accordion inside the list, so decisions get a narrow, nested space. | Keep the grouping. Give the review its own frame. |
| **Decision-Diff** (`Review.tsx` Detail) | Accept or reject decisions, merge | What did this change decide? Can I merge? | D | Decision, excerpt, evidence, residuals, gate | Summary plus file names only. Accept/Reject on every card with no evidence. The stale banner is generic. Merge sits at the bottom of the accordion. Memory notes are a separate list. | Rebuild (see 04). Keep the gate wording, the stale handling and the merge-anyway reason. |
| **Roadmap · What's left** (`Roadmap.tsx`, `Story.tsx`) | Progress per story | Where is each story? What's mine? | D | Phase, owner of next action, blocker | One gold-bordered card per story. The 8-segment bar has no labels. "no live session" is printed on every card. The global bar "171/178 done" is fine. | Fold into the queue (asks) and an object page (story). |
| **Story page** | 8 steps, plan review, phase documents, verdicts | What did the agent produce? Do I validate? | D | Documents readable, verdict, what changed | Markdown is rendered by `markdown.ts`, which knows headings, paragraphs, lists and code only. **Tables render as paragraphs of pipes**, and the `.ctdd` documents are table-heavy. No links, emphasis, inline code or blockquote. | Keep R-UI-8 (data, never HTML). Extend the reader. |
| **Roadmap · Epics, Gantt** | Planning | When will it land? | W | Milestones | Out of the MVP's question set | Keep as is, secondary |
| **Roadmap · Laws** (`Laws.tsx`, `laws.ts`) | Rules, diagnostics, verdicts, compile and verify | Which guarantees hold? Why not? | D | Rule in words, verdict and its meaning, link to tests and code | See finding 4. Compile and Verify are disabled until the Touch ID window opens. Verdicts arrive as text lines (`id VERDICT detail`) parsed by a regex. Diagnostics carry line and column only, with no end. | Rebuild as the law reader and editor (see 03 and 07) |
| **Knowledge** (`Knowledge.tsx`) | Memory nodes, questions | What do we know? Why is it so? | W | Statement, provenance, freshness, links | "Questions for you" is a 200 px card even when empty. List and inspector are reasonable. The id is shown in full (a 70-character hash). | Becomes the source of the Register. Keep the inspector. |
| **Inbox** (`Inbox.tsx`) | Frictions and needs, triage | What did I note? | W | Text, proposal, accept | Dense and keyboard-driven (`j/k/a/d`), a good pattern. A 30-item amber-free list is fine. | Keep. Out of the MVP's core. |
| **Agenda** (`Agenda.tsx`) | Calendar and capacity | Do I have time? | D | Slots | Off-topic for the MVP mission | Keep, remove from the home |
| **Agents** (`Sessions.tsx`) | Session list, stop, terminal | What runs? | H | Role, story, state, last activity, waiting reason | Titled "Sessions" but called "Agents" in the sidebar. Shows branch and session hashes before the purpose. "ended without returning" is in small attention text. | Fold the meaning into the queue's "autonomous" band. Keep the list for engineers. |
| **Agent panel** (`AgentPanel.tsx`) | Talk to an orchestrator or session, attaching a reference | Can I redirect this? | D | Target, reference chip, "talking authorises nothing" | Good principle (references, not content). The bubble placement is weak (see shell). | Keep the principle. Anchor the panel to the object. |
| **Settings, Projects, Environments** | Setup | — | W | — | Long forms in cards | Out of scope |

## Primitives and theme (`ui.tsx`, `index.css`, `theme.ts`)

- **Cards everywhere.** 88 `<Card>` uses in `screens/`, each with a full bronze (light) or gold (dark) edge and a shadow, as `palette.md` requires. Framing every block equally removes the signal a frame should carry. The identity is spent on borders instead of on structure.
- **Badges.** 37 `<Badge>` uses. They mix status, kind, scope and counts in the same shape.
- **Typography.** One sans (Inter) at 13–14 px for everything. Headings are `text-2xl font-medium`. Long-form reading has no measure, serif or rhythm. The pilot can switch the whole UI to JetBrains Mono, which shows typography is treated as a preference rather than as a role.
- **Motion.** 4 transition uses in total, and `prefers-reduced-motion` is honoured globally. There is no signature moment: a new revision, a verified result or an unblocked task all look like a re-render.
- **Themes.** Parchment and Forge follow the frozen palette. Four more themes (Light, Tokyo, Dracula, Solarized) keep generic values. `ui.tsx` states that contrast is verified for Light only.
- **Iconography.** Lucide only. The bell, cross, check and circle rule of `palette.md` is applied in places (`LevelBadge`), not systematically.

## States

| State | Handled today | Gap |
|---|---|---|
| Loading | Skeleton bars, then "did not load" with Retry after 20 s (`Loading`) | Fine |
| Server down | Full-width red banner, last known state kept | Fine; also say per object how old it is |
| Snapshot stale | `snapshotLabel` ("updated 10 h ago"). Merge off when old | Good model. Generalise to every engine output (report, verdict). |
| Module off | `ModuleOff` with a link to Settings | Fine |
| Not built yet | `NotYet` / `GreyButton` naming the story (12 entries in `greyed.ts`) | Honest. Keep the rule, but remove a dead control (bell) from the chrome rather than showing it greyed. |
| Empty | Centred icon and sentence, emblem on Cockpit | Generic. Empty cards take full height. |
| Sandbox | `sandbox_no_write` surfaced as "Refused: a sandbox store cannot reach the outside" | Good. Add a permanent "sandbox" mark in the chrome. |
| Partial or unavailable analysis | `absent`, `too_large`, generic stale banner | No `partial`, no per-analyzer limit, no "complete ≠ fully understood" wording (B requirements RB-R2/R3) |

## Presence and authorization

The model is sound and must survive the redesign. The Touch ID window covers pilot writes, critical targets ask on every go, and production needs a typed confirmation. Pilot-only writes are listed in `pilotWrites.ts`, and `X-Anvil-Presence` is sent while the window is open. Two observations:

- Read-only engine actions are gated with the writes in the UI. Laws "Compile (check)" is disabled until the window opens, although `law.compile {check: true}` writes nothing. Check whether the server requires presence there. If it does not, the UI should not either.
- The window's state is a chip in the top bar. When it closes, the pilot learns it from disabled buttons. The state belongs at the place where an action is attempted.

## Tests

50 `*.test.ts` files (`node --test src/`), covering pure logic in `src/*.ts`. That split (logic in `.ts`, thin `.tsx`) is the most valuable architectural asset of the UI and stays. No visual or accessibility test exists. The sandbox journeys (`docs/journeys/*.toml`) check engine flows, not rendering.

## Engine limits that shape the design

| Need | Today | Owner |
|---|---|---|
| Why an item waits, who owes the next action, what it blocks | Assembled in the UI from gestures, plan reviews and questions (`needsQueue`). No reason field, no blocking link. | A (A2: owed action, reason, blockers) |
| Session states with meaning (waiting on pilot, on peer, blocked, silent) | ST-70 states, session list, "ended without returning" | A |
| Decision ranges, excerpts, evidence, residuals, report status | Not in `diff.summary` | B (contract v1, fixtures) |
| Structured law verdicts (activations, minimum, tests run, revision) | Text lines | A4 |
| Diagnostic ranges (start and end), symbol table, resolution targets | Line and column only. The `.spec` holds `\resolve` and `\checks`, not exposed in a structured way. | A4 |
| Boundary examples per rule | **Exist in the compiler** (`crates/ctdd/src/examples.rs`, `\example` lines in `.spec`), not exposed to the UI | A4. This is the cheapest real source for the Bench (see 04). |
| Save a `.law` from the UI with an expected base revision | No action | A4 |

## What to keep

- Logic in `src/*.ts` with red tests, thin `.tsx`, `store.tsx` reads, `counters.ts` as the single source of counts.
- Snapshots with a stated age and an honest stale or failed state (chantier 6b).
- Presence, critical targets, typed production confirmation, `pilotWrites.ts`.
- Colour never alone, the R-UI-3 colour discipline, the semantic tokens of `palette.css`.
- Native `<dialog>`, `MoreMenu` keyboard handling, `j/k` in the Inbox.
- PR triage groups and sort modes; the merge refusal wording and the "merge anyway" reason.
- The agent panel principle: a reference, never the content, and "talking authorises nothing".

## What to remove or demote

- The card dashboard on the home (KPI cards, capacity, next slots). Agenda keeps its own page.
- Duplicate navigation (project subtree versus scope filter, two "Agents").
- Columns that never vary ("impact unknown"), permanent "no live session" labels, the disabled bell.
- The `<pre>` law view and the table-less Markdown reader.
