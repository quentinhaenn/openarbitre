# ST-211 — Architecture (phase 3): C.5 Work

Inputs: `01_story.md`, `02_specs.md` (WK-01 to WK-98), `03-requirements.md` RC-W7 and RC-F, `04-information-architecture.md` ("Work item"), `08-contracts.md`, `cycle/03-requirements.md` §5 to §7, `cycle/04-architecture.md` §6, the UI as it stands on `main` after ST-203 (`crates/web/ui/src`, `render/`), and the sibling plan ST-210 (read only). This file decides **how**, never **what**: a scope, navigation, contract or dependency decision is an arbitration in `05_da_review.md`, and the design assumes its recommendation until answered.

No Rust, no new npm dependency, no `docs/contract/`, no authorization, presence or executor code. Everything is `Gen` (`zones.toml`).

## 1. Reality check (what exists today, verified in the code; what S-A2 and S-A3 will deliver)

- **Work tabs.** `shell.tsx` `WorkTabs` renders `nav[aria-label="Work"]` with `px-8 pt-4 text-sm` and links `rounded-md px-3 py-1.5` (about 32 px high). `route.ts`: `WORK_TABS = ['review', 'agents', 'roadmap']`, `PLACE_ENTRY.work = 'review'`. R-48 pins three tabs, R-49 loads every page, R-62 pins 44 px for the places bar only.
- **Agents tab = `SessionsScreen`** (`screens/Sessions.tsx`, 129 lines) mounted by `App.tsx` for page `agents`. One read `agents.session.list` through `useRead`; rows from `toSession` (`model.ts`: `id, role, state, tool, chantier, branch, copy, alert, watched, parent, orchestrates, shown, silentSecs`); words from `SHOWN` and `STATE`; filters `SESSION_FILTERS` (All, Waiting for you, Working, **Silent**, Idle or finished); Stop, Clean up and Start through `post('agents.session.stop' | 'agents.session.launch')`; Terminal through `attachCommand` and `openTerminal` (presence-gated). With the service down `r` stays `null` and the page shows `Loading` for ever; with a read and no session it says `No session here`. `SessionRow` and `useSessionAct` are also used by `screens/Project.tsx`.
- **Roadmap tab** (`screens/Roadmap.tsx`, 95 lines): `What's left` cards (`useStories` + `agents.session.list` for the tier badge + `tierLabel`), Epics, Gantt, and `if (r.g) return <StoryPage id={r.g} />`. `StoryPage` (`Story.tsx`) finds the story and renders `PlanReview`: back link, title, eight-step card (`cells`, `CellMark`), alert banner (`alertWord`, "Allow one more round" through `decide`), warnings from `agents.chantier.show`, **the plan-waiting card** (Approve, note, Request changes through `store.decide`, `windowMessage`), `PhaseReview` (documents, Approve, Request changes through `store.run`), `RulesCard`, the tasks table. It is not in the `Frame`.
- **What the engine serves today** (`crates/cli/src/wiring/agents_chantier.rs`, `agents_session.rs`): `agents.chantier.list` rows `{chantier, project, current, end, alert, review}`; `show` `{chantier, project, cycle, source (until S-A4 PR 2, then the integer `store` level 0/1/2, S-A4 RG-197-24), current, end, alert, review, freed, proposal, sheet_digest, sheet_commit, warnings, decision, question, phases, history[{at, kind, phase, by, note, base, warnings}]}`; `agents.session.list` rows with `state` and `shown`. **No `blocking`, no `attempt`, no `actions`, no `lifecycle` (`lost`, `released`), no `observation_unavailable`.** `agents.progress.list` gives stories with steps, tasks and plan.
- **S-A2 (recovery) adds** (shape ANSWERED by A 2026-12-21, see F-01, F-03, F-07; the word list that follows is the older assumption), per `cycle/05-breakdown.md`: `lost`, declare-lost, declare-ended, observation unavailable, `agents.reconcile`, prerequisites. Which fields reach `agents.session.list` is **assumption F-01**, not a merged fact.
- **S-A3 (blocking view) will add** `blocking {condition, owner, since, detail}`, `last_transition`, `attempt`, `actions` on `show` and `list` (RA-C1, RA-C2), and `pr` (integer or null, **S-A3 confirms**): **assumptions F-02, F-03**. `other_actions` is S-A2's, on session rows: always five entries `stop`, `declare_lost`, `declare_ended`, `reconcile_now`, `resume`, each `enabled`, closed `reason`, `expects` (ANSWERED, Q-2 in part).
- **Single-key shortcuts and a11y**: C.5 adds none.
- **Helpers to reuse, not re-implement:** `age` (`motion.ts` via `frame.ts`), local `hh:mm` (`hhmm` in `motion.ts`, exported if private), `STATE`/`SHOWN`/`shownOf`/`toSession` (`model.ts`), `ageWords` (`orchestrator.ts`), `needsWindow` (`orchestrator.ts`), `windowMessage`/`WINDOW_CLOSED`/`TASK_WORDS`/`cells`/`titleOf`/`toStories`/`withAlerts`/`absolute` (`progress.ts`), `inScope` (`scope.ts`), `sessionsInScope` (`projects.ts`), `projectOf` (`roadmap.ts`), `attachCommand`/`openTerminal`/`refusalSentence` (`terminal.ts`), `Rune`, `Moment` (`marks.tsx`), `Frame` (`screens/Frame.tsx`), `useAnnounce` (`shell.tsx`), `runningLine` (`counters.ts`, unchanged), and from ST-210: `clean`, `parseOwner`, `ALWAYS_YOURS`, the `fx` key, `pilotWrites.sendVerb`/`noteOk`.

## 2. Module map

Legend: **A** created, **M** modified, **D** deleted. P = pure (`.ts`, no DOM; `node --test` imports it; `.tsx` cannot be loaded by `node --test`). I = impure. PR = which PR owns it (section 10).

### Pure modules (P), under `crates/web/ui/src/`

| File | | PR | Content |
|---|---|---|---|
| `work.ts` | A | 1 | Types `Session` facts (`SessionFacts`), `ServedVerb`, `WorkItem`, `Unattached`, `Blocking`; `lifecycleMark`, `endedWords`, `observationLine`, `lastSign`, `attemptLabel`, `authority(attempt, sessions, final)`, `orderSessions` (WK-10 to WK-15); `conditionWords`, `ownerLabel`, `isPilotOwned`, `blockingSentence`, `verbsOf`, `toServed` (WK-20 to WK-24, WK-67; its descriptor type `ServedVerb` is **ST-210's**, from `pilotWrites.ts`, Am-12); `joinWork`, `orderItems`, `inScopeItems` (WK-30 to WK-33); `liveness`, `livenessLine` (WK-45); `verbState`, `refusalWords`, `needsConfirm` (WK-60, WK-61, WK-65, WK-66); `planButtons`, `planCall`, `verdictButtons`, `verdictCall` (WK-59); `viewOf` (WK-74); `LAYER_OF`, `ALL_SECTIONS`, `layerOfSection` (WK-51); `itemIdOf`, `findItem` (WK-04). The only place that knows the words of A's conditions and lifecycle. One file: the pure surface is about 300 lines; it splits only if it passes 400. |
| `workFixture.ts` | A | 1 | `F-WORK`: the seven items, the unattached sessions, the seven snapshots, each with its own `now` (Am-20), `FIXTURE_NOW`; stories in `progress.ts` shape. Data, written by the story session with the tests. Exactly one importer (`workSource.tsx`). |
| `route.ts` | M | 1 | `Route.fx` widened to `'needs' \| 'work'`; `parseRoute` accepts `work` only for `agents` and `roadmap`; `hashOf` writes it only there (WK-03). The same lines ST-210 PR 2 adds; C.5 starts after it (A-9). |
| `frame.ts` | M | 1 | `listRoute(r)` (WK-05). |
| `model.ts` | M | 1 | `SESSION_FILTERS` without `Silent`; `Working` also holds `silent` (WK-46). `silentLine` kept for `SessionRow` without facts (`Project.tsx`). |
| `shell.tsx` | M | 1 | `WorkTabs` only: `min-h-11`, narrow padding (WK-01, WK-02). Disjoint from ST-210's More menu and `useShortcuts`. |
| `guards.test.ts`, `model.test.ts`, `route.test.ts`, `frame.test.ts` | M | 1, 2 | Extended; one amended literal in `model.test.ts` (WK-46). |

### Impure modules (I)

| File | | PR | Content |
|---|---|---|---|
| `workSource.tsx` | A | 1 | `useWork()`: the one place that reads (`agents.progress.list`, `agents.chantier.list`, `agents.session.list`, through `useRead` and the existing `toStories`, `withAlerts`, `toSession`), builds the views and calls `joinWork`; returns `{ items, unattached, status, fixture, snap, setSnap }`. Switches to `workFixture.ts` when `route.fx === 'work'` (page `agents` or `roadmap`). A module-level signal (`useSyncExternalStore`) holds the fixture snapshot so the Agents page, the Roadmap list and the frame agree. |
| `screens/Sessions.tsx` | M | 1 | `SessionsScreen` rendered from `useWork()`: header `Agents`, `runningLine`, group per item, `SessionRow` with optional `facts` (lifecycle, observation, last sign, attempt, authority mark), unattached group, `not read` line. `SessionRow` keeps its props and renders today's row when `facts` is absent (`Project.tsx` unchanged). Stop/Clean up/Start unchanged (A-10). |
| `screens/WorkItem.tsx` | A | 2 | The frame page: `Frame` with `layers` composed from `LAYER_OF` (header actions: Talk only, Am-11); the verbs in layer 1's `verbs` section; the note drafts (`useState` above the layers, WK-76); the authority and blocking blocks; the sessions section; the history; the fixture snapshot group. |
| `screens/Story.tsx` | M | 2 | `PlanReview` cut into exported pieces (`StepsCard`, `AlertBanner`, `WarningsCard`, `PlanCard`, `TasksCard`) with their JSX bodies unchanged and their props and hooks hoisted (Am-14: reviewed with `git diff --color-moved=dimmed-zebra` and a table of hoisted props in the PR body); `PhaseReview` cut into `PhaseDocuments` (layer 4) and `PhaseVerdict` (layer 1) sharing one `usePhaseReview` read (Am-15); button lists and calls through the pure builders of WK-59; `RulesCard` exported; `StoryPage` removed (replaced by `WorkItem`); `openStory` emits `sel`. |
| `screens/Roadmap.tsx` | M | 2 | `if (itemIdOf(r)) return <WorkItem id=... />`; What's-left cards use `useWork()` and show the condition line and attempt; card links use `sel`. |
| `screens/Frame.tsx` | M | 1 | `toList` calls `listRoute` (one line). |
| `index.css` | M | 1, 2 | A `/* Work */` block at a marked anchor (not end of file: ST-210 and ST-211 would conflict at EOF, I-10), for any class a role token needs; Tailwind classes first. |
| `render/rules.mjs` | M | 1, 2 | Rules WK-01, 02, 40..44, 47 (PR 1); WK-50..56, 63, 64, 70..73, 80..82 (PR 2). Thresholds as named constants (`WORK_TAB_MIN_PX = 44`). |

`App.tsx`: **no change by C.5** when ST-210 PR 2 already lights `Fixture data` for any `fx`; otherwise one line (the `fixture` prop), handed to the integrator.

## 3. Data flow

```
 agents.progress.list ─┐ toStories + withAlerts ─► stories ┐
 agents.chantier.list ─┤ fromView (S-A3 fields)  ─► views   ├─► joinWork ─► items, unattached ─► orderItems ─► screens
 agents.session.list ──┘ toSession + F-01 fields ─► sessions┘                                   (Agents, What's left, WorkItem)
 fx=work ─► workFixture snapshot (the same three shapes) ─────────┘
 agents.chantier.show {chantier} ─► history, warnings (WorkItem layer 4 and 3, one read per opened item)
```

- **One join, three views.** The Agents tab shows items with their sessions; the Roadmap list shows items with their phase bar and condition; the frame shows one item. All three read `useWork()`; none joins by itself. Read count of a page load is measured (O-1 below, recorded in the PR body, WK-97); the Roadmap page does today the same three reads (`progress`, `chantier`, `session`), so no read is added by PR 1 or PR 2.
- **Absent is absent.** Each view field is optional; a screen draws a line only when its field is present. Before S-A2 and S-A3 the pages show what exists today (observation, phase, alert) and the lines of A's fields are simply not there, with `Authority is not reported yet.` the one explicit absence (WK-14 case 6).
- **No C-side state machine.** The fixture snapshots are whole documents; switching one replaces the view (WK-74). Nothing computes a transition, an owner or an action.

## 4. The work item in the frame

`WorkItem` renders C.1b's `Frame`: `id` = the item id, `title` = `<id> · <title>`, `status` = `<phase> · <attempt label> · <lead words>` (absent parts dropped), `actions` = the frame's Talk button only (Am-11: the served verbs are in layer 1), `layers` as `LAYER_OF` says:

| Layer | Sections (ids of `LAYER_OF`) | Source of the content |
|---|---|---|
| 1 Gist | `head` (kind badge, state word), `alert` (banner), `blocking`, `authority`, `verbs` (the note field of a verb that takes one), `pr` (locator text and link), `plan` (the plan-waiting card, moved), `verdict` (`PhaseVerdict`, stories whose documents are readable: store level 2, or repository documents through `repo.file`; moved, Am-15; the plan card's `canReview` tests the work item and its pending decision, not the level) | view, sessions, story |
| 2 Behaviour | `steps` (eight cells), `tasks` (table) | story |
| 3 Grounds | `sessions` (ordered, with lifecycle, observation, age, attempt, authority, Terminal), `warnings`, `rules` (`RulesCard`) | sessions, `show.warnings`, laws |
| 4 Source | `history` (`show.history`), `documents` (`PhaseDocuments`; store level 2 from the store, a hand-run story from `repo.file`/`repo.files` under `.ctdd/stories/<id>/` (B.1, ST-206 PR 1) or a labelled fixture until then; `No phase documents read.` otherwise; no `repo` input after S-A4, `agents.story.documents {story}`) | `show` |

The mapping is a choice of C (arbitration A-3): Gist answers "why is it not moving, who has authority, what may I do", Behaviour "how far is it", Grounds "which sessions and facts say so", Source "what happened and what was written". The layer memory, the `l` URL key, Back and the scroll/focus memory are C.1b's and not re-implemented.

**Route.** `#/roadmap/<project>?sel=<id>&l=<n>`; `g` stays an alias (`itemIdOf`); `openStory` and the What's-left links emit `sel`; ST-210's plan ask (`{page:'roadmap', g}`) keeps working. `Frame.toList` now goes through `listRoute` (clears `g`). `layer` and `at` are honoured as C.1b does (`at` only at layer 4: the frame passes none here).

**Moved, not changed.** The plan-waiting card, the alert banner, the warnings card, the phase-verdict card, the tasks table and the steps card keep their JSX and their store calls (`decide`, `run`, `windowMessage`); only their container changes. This is the one place the story touches pilot-write code; the proof is WK-59 (pure builders: the option, project and note of each call, literal), WK-55 (renders, disabled) and a review reading `git diff --color-moved=dimmed-zebra` (`-M` detects moved files, not blocks moved inside one; amended by I-6) with S-A1's `rev` edit of `Story.tsx` and `progress.ts` merged first or sequenced by the orchestrator (A-11, risk R2). Props, hooks and closures of the pieces necessarily change (state shared by the pieces: `note`, `project`, `hasOrchestrator`, `msg`, `counts`, `filter`, the `setSelection` effect): the PR body lists each.

## 5. Fixture mode

`fx=work` on `agents` or `roadmap` makes `useWork()` return `F-WORK`. It is a labelled test fixture (status line `Fixture data`, the group `Fixture snapshots`), it is the only way the render rules see items with the engine down, and it is **kept** (A-7): it is not on a study path, it is reachable only by that key, and a place link never writes it (`hashOf` writes `fx` only for the two pages and only when the route has it). A served verb in fixture mode announces `Fixture: nothing was sent` and sends nothing (WK-63); everything the page reads is data.

## 6. Writes

- **Served verbs (PR 4).** `pilotWrites.sendVerb(transport, verbs, action, note?)` (ST-210 PR 3, owned by ST-210, keyed by the verb id, taking descriptors and not an `Ask`) sends a verb built from the served descriptor (`expects`; `name` and `input` when served, completed for `validate` and `resume` from `OPTION`/`decideInput`, Am-12), through `store.runInWindow(action, input, why)` (the Touch ID window first, so `verbState` has no window clause, Am-13) for a verb that changes a work item; a `null` answer is `Nothing was sent.`. C never builds an action name, never reads a revision from page memory, never reads `X-Anvil-Presence`. `verbState` (WK-60) disables a verb with a sentence; `refusalWords` (WK-61) turns a refusal into a sentence and a re-read; nothing is resent (XR-14).
- **Existing writes stay.** Stop, Clean up and Start on the Agents tab keep `post('agents.session.stop' | 'agents.session.launch')` (WK-62 pins the two literals). Once a session row serves its five `other_actions` (S-A2, ANSWERED by A 2026-12-21: `stop` is always listed, enabled only for a `running` session), **Stop** on that row is the served `stop` (PR 3, not S-A3), **Stop** is that served verb, drawn in the group head and in layer 1, and the item's session rows have no `Stop` of their own (Am-18); a session with no work item keeps today's call. During the transition the two senders differ in window behaviour (today's `post` does not open the window; the served verb does): A-10 records it. The plan-review and phase-verdict writes are unchanged (A-11).
- **Fixture.** No write.
- `[F]` WK-62 keeps `WorkItem.tsx` and `workSource.tsx` away from `post`, `pilot`, `read`, `send` and `fetch(`.

## 7. Liveness and restart

`conn` (`loading | live | down`) and whether a read has ever answered give `liveness` (WK-45): `live`, `loading`, `last known`, `not read`. The shell already shows the red banner when the service is down (`App.tsx`); C.5 adds the line next to the data it qualifies, disables the verbs with the service sentence (WK-60) and never says an empty claim (`No session here`, `Nothing is running`) for a read that did not happen. After `serve` restarts, the store's generation (`gen`) moves, `useRead` re-reads, and `viewOf` (WK-74) replaces the old view whole: no field survives the restart by accident. A refused verb (`rev_stale`) triggers `store.reload()`, which is the same re-read. The restart demonstration (T-16) exercises exactly this path.

## 8. Authority (the one derived fact, A-6)

`authority(attempt, sessions, final)` (WK-14) is the only place C compares two served numbers to say a thing A has not said in one field: a session of the **current attempt** whose lifecycle is `reserved` or `running` holds authority (RA-S4: fenced iff its attempt is not current or its work item is final; RA-S1: live = `reserved` or `running`). A served `fenced` wins (WK-14 case 7); a `lost` session is never a holder and is named "may still be running"; two holders are shown as such; no attempt number means no authority is named. If A serves `fenced` per session (Q-1), the comparison disappears in one line.

## 9. Risks (carried)

- **R1 Contract drift** (F-01..F-06, the `other_actions` names, `detail` shape): the first step of T-11 and T-13 reads the merged engine and the golden sample; any difference is stop 3, not a fix.
- **R2 Moved pilot-write code with no unit test**: WK-55 and the `-M` diff read; the review checks the moved blocks character by character.
- **R3 Shared integrator files**: section 11.
- **R4 Render rules run with the engine down**: real data is exercised only by `[U]` on literals, `[X]` on golden samples, and T-16.
- **R5 The real S4 restart is not C's** (amended 2026-12-21): stream A runs it (ST-216 T-18, ignored live test on a scratch repository built from F-STORE, paid, only on the pilot's go). C's walk-through (T-17) uses the fixture snapshots and A's golden samples; no launcher, no scratch repository, no cost. If A's evidence block is late T-17 runs on fixtures alone and says so.
- **R6 `isPilotOwned` and the order of the Agents groups disagree with C.2's bands if either changes** (both read `parseOwner` and `ALWAYS_YOURS`): one test imports both and compares on the six literal owners.

## 10. PRs and waves

| PR | Branch | Wave | Content | Waits for |
|---|---|---|---|---|
| 1 | `story/st-211-agents` | 2 | Work tabs 44 px, `work.ts` (all pure rules), `workFixture.ts`, `workSource.tsx`, Agents tab on the fixture and on today's reads, `route.ts`, `frame.ts`, `model.ts` | plan batch; **ST-210 PR 1 merged** (`clean.ts`, generic `FIXTURES` map, zones-wide colour guard; A-9) |
| 2 | `story/st-211-work-item` | 2 | `WorkItem` frame, `Story.tsx` split, Roadmap list and route, fixture snapshots and S4 rendering | PR 1 merged; S-A1's `Story.tsx`/`progress.ts` edit merged or sequenced (I-6) |
| 3 | `story/st-211-wire-a2` | 3 | Session rows from S-A2 | **S-A2** merged |
| 4 | `story/st-211-wire-a3` | 3 | Work-item view and served verbs from S-A3; the demonstration | **S-A2 and S-A3** merged (A's order; **not S-A6**, execution.md §1: C.5 wiring `← S-A2, S-A3`); ST-210 PR 3 (`pilotWrites.ts`, which waits S-A3 only) |

PR 2 branches from `main` after PR 1 merges (no stacking). Each PR flips its own tasks in `state.json`; the phases close in PR 4.

## 11. Integrator files shared with ST-210 (C.2), precisely

| File | ST-210 (PR 1, 2, 3) | ST-211 | Rule |
|---|---|---|---|
| `crates/web/ui/src/route.ts` | generic `FIXTURES` map (PR 1), `closeTo`, `PAGE_TITLE.cockpit` | adds the `work` entries for `agents`, `roadmap` and its `route.test.ts` case (WK-03); no other line | ST-211 starts after ST-210 PR 1; the integrator edits both in the lead's own stories |
| `crates/web/ui/src/shell.tsx` | More menu arrow keys, `useShortcuts` hook | `WorkTabs` only | disjoint regions; no conflict expected, rebase on whichever merges second |
| `crates/web/ui/src/App.tsx` | `cockpit` screen entry, `TopBar` shortcuts, `NeedsProvider` mount, `fixture` flag | none (or the `fixture` flag line if not generic) | ST-211 reads main first |
| `crates/web/ui/src/index.css` | appends a Needs section | a `/* Work */` block | marked anchors, one block each, not end of file (I-10) |
| `crates/web/ui/render/rules.mjs`, `src/guards.test.ts` | append N-rules and pins | append WK-rules; pin the WK ids as a per-story subset (`filter(startsWith('WK-'))`) | the shared one-line id pin is not edited by this story (it is one 300-character array: every story editing it conflicts, I-10); the hex half of the guard is widened by ST-210 PR 1, no ST-211 edit (I-3) |
| `crates/web/ui/src/pilotWrites.ts` | creates it (PR 3) | calls `sendVerb` (PR 4) | ST-211 PR 4 after ST-210 PR 3 (`ServedVerb`, `sendVerb` keyed by `action`: Am-12) |
| `crates/web/ui/src/needs.ts` | owns `clean`, `parseOwner`, `ALWAYS_YOURS` | imports them | no copy |

Not shared: `screens/Review.tsx`, `review.ts`, `prs.ts` (C.3), `Cockpit.tsx`/`NeedsYou.tsx` (ST-210), `Sessions.tsx`, `WorkItem.tsx`, `Story.tsx`, `Roadmap.tsx` (ST-211 only; A's S-A1 `rev` change to `Story.tsx` and `progress.ts` reaches C through the integrator: ST-211 PR 2 rebases on it first). `Frame.tsx`: one line here (`toList`); the Talk button and the header stay as shipped (Am-11); C.3 consumes it later. `route.ts`: one entry in ST-210 PR 1's `FIXTURES` map (`agents: 'work'`, `roadmap: 'work'`), no edit of `parseRoute`/`hashOf` lines.

## 12. Findings of this phase (F-ARCH)

- **F-ARCH-1** `Frame` takes the object id in `sel`; Roadmap used `g`. Resolved by `itemIdOf` (alias) and `listRoute` (Back clears `g`).
- **F-ARCH-2** `useStories` and Roadmap's `WhatsLeft` each read `agents.chantier.list` and `agents.session.list`; `useWork` becomes the one reader for Work pages. `Milestones`, `Project`, `Cockpit` keep `useStories`.
- **F-ARCH-3** `Project.tsx` (More › Projects) still renders `SessionRow` with the `Silent` badge from `SHOWN.silent`: it is outside Work and keeps today's words (listed for the polish pass).
- **F-ARCH-4** `silent_secs` is a server threshold (ST-70) while A has none (INV-A5): the page shows the age and not the word (A-5); Q-5 ANSWERED by A 2026-12-21: S-A2 keeps `state`, `shown`, `silent_secs`.
- **F-ARCH-5** The Frame layer links are 36 px (A-13); not changed here.
