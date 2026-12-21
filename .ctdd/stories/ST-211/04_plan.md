# Implementation plan — ST-211 (MVP C.5): Work

Inputs: `01_story.md`, `02_specs.md` (WK-01..WK-99, amended and extended by the independent pass, `05_da_review.md` "Disposition of the independent pass"), `03_archi.md`, `zones.toml` (all `Gen`), `.ctdd/cadre/mvp/workshop/07-breakdown.md` C.5, `.ctdd/cadre/mvp/execution.md` (stops, delegation, border reviews). Language: English. No Rust, no `docs/contract/`, no new dependency, no `scripts/` or `.github/` change (no `ci-change` label).

Defaults assumed until the pilot answers the arbitrations of `05_da_review.md`: every recommendation (A-1 to A-15; A-14 and A-15 keep the text as written: Talk stays 32 px, no client-side destructive list).

## Four PRs: fixtures first (wave 2), wiring last and small (wave 3)

| PR | Branch | Wave | Unit | Starts after | Waits for (engine unit) | Size |
|---|---|---|---|---|---|---|
| 1 | `story/st-211-agents` | 2 | Work tabs 44 px, pure model, fixture, Agents tab | plan batch; **ST-210 PR 1 merged** (`clean.ts`, generic `FIXTURES` map, zones-wide colour guard; A-9) | nothing | M+ |
| 2 | `story/st-211-work-item` | 2 | Work-item frame, Roadmap list and route, S4 snapshots | PR 1 merged; S-A1's edit of `Story.tsx`/`progress.ts` merged, or sequenced by the orchestrator (I-6) | nothing (labelled fixture) | M |
| 3 | `story/st-211-wire-a2` | 3 | Session rows from A's recovery | PR 2 merged | **S-A2** (T-13, T-14) | S |
| 4 | `story/st-211-wire-a3` | 3 | Work-item view, served verbs, refusals; demonstration | PR 3 merged | **S-A2 and S-A3** (T-15, T-16; A's order; **never S-A6**, execution.md §1) and ST-210 PR 3 (`pilotWrites.ts`, which waits S-A3 only) | S |

PR 1 and PR 2 contain everything that needs neither S-A2 nor S-A3. Wiring is isolated in PR 3 and PR 4: each wiring task names the unit it waits for in **Waits**; a task with `Waits: none` runs on fixtures. `state.json` phases close in PR 4. All PRs open as drafts, ready when their local checks pass. **Stop 5 is measured on PR 1** (I-15): if PR 1 takes more than twice its estimate (about 3 agent-sessions), the lead stops and reports before PR 2.

## Test-first split (AGENTS.md, `docs/decisions/tests-first-coder.md`)

- **Story session** (Sonnet) writes, per PR: the red tests (`*.test.ts`), the skeleton (signatures, frozen tables with their fail-safe rows, stub components that render nothing), the fixture data (`workFixture.ts` is data, written with the tests), and the render rules with named constants in `render/rules.mjs`.
- **Fresh coder** (Haiku for mechanical tasks; Sonnet for T-4b, T-5, T-10, T-11 and T-16, which carry judgment, layout, focus and refusal) makes them green **without touching a test file or `rules.mjs`**; a test it finds wrong is reported, not edited.
- **Guard on return:** the dispatching session runs `git diff --name-only <start>..HEAD` and rejects any coder diff in `*.test.ts`, `render/rules.mjs`, or a file outside the task's list.
- **Wrong case tried:** per task, one deliberate break (inverted condition, wrong literal, dropped `disabled`, removed `min-h-11`), watched red, noted in the PR body. Mutation testing is suspended (sprint v4.1).
- Logic stays in pure `.ts` (`node --test` strips types but cannot load `.tsx`); components look a value up. **A coder of a screen task (T-5, T-10, T-11) runs `npm run render -- --rule WK-nn` itself** (Chrome is on the same machine: `CHROME_BIN` or the macOS path; the runner takes one rule id) and fixes until its `[R]` rules are green, **never a rule** (amended by I-15, as ST-210). The lead re-runs all rules in T-6 and T-12; a rule still red there goes back to a **fresh coder with the rule's failing line**, at most two rounds (stop 4), the lead never edits product code. A rule the coder finds wrong is reported, not edited.
- **Owners of tests and fixtures (I-11).** `*.test.ts`, `rules.mjs`, `workFixture.ts` and golden-sample literals are written by the story session, red first; a coder never edits them. Wiring tasks add adapters and new `[X]` literals and **leave `workFixture.ts` alone** unless a rule changes in the story session's own commit (the render rules pin its literals).

## Tasks

`state.json` mirrors status (`todo|in_progress|done|blocked`, `note`, `at`, `started`, `pr`). All start `todo`. **Waits** names the engine unit a task needs merged; **Start after** names plan or task prerequisites. Sizes: S about 1 session, M about 2.

### PR 1: Work tabs, model, fixture, Agents tab (wave 2, M)

**T-1 Red unit tests, PR 1** — `pr: 1`, wave 2, size M (about 60 rules over three files, I-15), owner story session. Start after: plan batch validated; **ST-210 PR 1 merged** (names of `clean`, `parseOwner`, `ALWAYS_YOURS`, the `FIXTURES` map verified on `main`). Waits: none.
- Rules: WK-03 (`route.test.ts`; one `FIXTURES` entry, not a type edit), WK-10..15, WK-20..24, WK-30..33, WK-45, WK-60, WK-65, WK-66, WK-67 (`work.test.ts`), WK-46 (`model.test.ts`, one amended literal). WK-14 with case 9 and the `final` argument; WK-22 and WK-30 with the I-18 literals.
- Files: `src/work.test.ts` (new), `src/route.test.ts`, `src/model.test.ts`.
- Reuse: `STATE`/`toSession` builders of `model.test.ts`; `Storage`-free; `GLYPHS` for the rune-exists assertion; `ageWords` literals of `orchestrator.test.ts` (do not re-test `age`); the `hostile` string list style of `route.test.ts` (`constructor`, `__proto__`).
- Literal expected values are the ones of the specs, including the `s4-1` order `AT-13, AT-14, AT-10, AT-11, AT-12, AT-8, AT-7` and the authority sentences of WK-14. Hostile and boundary cases are the ones written in the specs (WK-10, WK-12, WK-13, WK-20, WK-22, WK-23, WK-24). One test imports `isPilotOwned` and ST-210's `bandOf` and compares them on six owners (R6).

**T-2 Red render rules, PR 1** — `pr: 1`, wave 2, S, story session. Start after: T-1 (same session; split so each commit stays reviewable). Waits: none.
- Rules: WK-01, WK-02, WK-40..44, WK-47, WK-48, WK-49 (`[R]`); in `guards.test.ts` the **per-story pinned subset** of ids (`ids.filter(startsWith('WK-'))` equals the literal list; the shared one-line `RULES.map(id)` pin is **not** edited, I-10) and the constants (`WORK_TAB_MIN_PX = 44`, the per-snapshot `now` map). No edit to the colour guard: ST-210 PR 1 widens it to every story's `zones.toml` (I-3).
- Files: `render/rules.mjs` (new rules, named constants, `HELPERS` for `[data-*]` reads, the `WORK = '#/agents?fx=work'` constant), `src/guards.test.ts`.
- Reuse: the R-48/R-49/R-62/R-63 helpers (`txt`, `name`, rect readers), `page.press`, `settle`/`must`, R-46's polled wait for `not answering`, R-39b's font-floor helper. WK-42 and WK-44 each first assert a positive control (the row, the `h1`).

**T-3 Skeleton and fixture, PR 1** — `pr: 1`, wave 2, S, story session. Start after: T-2. Waits: none.
- Files: `src/work.ts` (types, frozen tables with their fallback rows, throwing bodies), `src/workFixture.ts` (the data, complete: seven items, unattached, seven snapshots each with its own `now`, stories), `src/workSource.tsx` (stub returning nothing), `src/route.ts` (**one `FIXTURES` map entry** for `agents` and `roadmap`, ST-210 PR 1's mechanism), `src/frame.ts` untouched.
- Probe: every page still loads with the stubs (the ST-203 T-12 probe; R-49).
- Reuse: archi section 2 types verbatim; the own-key lookup pattern of `registers.ts` (`Object.hasOwn` on a frozen table).

**T-4 Pure tables and formatters green, PR 1** — `pr: 1`, wave 2, S, fresh coder (Haiku). Start after: T-3. Waits: none.
- Rules: WK-03, WK-10..13, WK-20, WK-21, WK-45, WK-46, WK-60, WK-65.
- Files: `src/work.ts`, `src/route.ts`, `src/model.ts`.
- Reuse: `age` (`frame.ts`), `hhmm` (`motion.ts`, export it), `STATE` and `shownOf` (`model.ts`), `clean`, `parseOwner`, `ALWAYS_YOURS` (ST-210, imported), `titleOf` (`progress.ts`).
- Do not: read the clock, storage or the network in any of these files (the page passes `now`).

**T-4b Joins, order, authority, verbs green, PR 1** — `pr: 1`, wave 2, S, fresh coder (Sonnet: judgment over many literals, I-15). Start after: T-4. Waits: none.
- Rules: WK-14, WK-15, WK-22, WK-23, WK-24, WK-30..33, WK-66, WK-67.
- Files: `src/work.ts`.
- Reuse: `needsWindow` (`orchestrator.ts`), `inScope` (`scope.ts`), `OPTION` and `decideInput` (`progress.ts`) for the W-event completion, `ServedVerb` of ST-210's `pilotWrites.ts` (if PR 3 of ST-210 is not merged, a local type with a `ponytail:` comment naming it).
- Do not: a `Record`/object keyed by a served string (use a `Map` or `Object.hasOwn` on a frozen table); the project of a session is read only when served.

**T-5 Tabs at 44 px, `useWork`, the Agents tab** — `pr: 1`, wave 2, M, fresh coder (Sonnet: layout and group semantics). Start after: T-4b. Waits: none.
- Rules: WK-01, WK-02, WK-40..44, WK-47, WK-48, WK-49, WK-80, WK-81 (render side). The coder runs `npm run render -- --rule <id>` for each until green.
- Files: `src/shell.tsx` (`WorkTabs`: `min-h-11 min-w-11`, `px-4 md:px-8`), `src/workSource.tsx`, `screens/Sessions.tsx` (`SessionsScreen`, `SessionRow` with optional `facts`, the not-read line, unattached group, filters of WK-46, `Start a session` disabled with its `title` when not live), `src/index.css` (append `/* Work */` only if a role token needs a class).
- Reuse: `useRead`, `can`, `useScope`, `useProjects`, `toStories`, `withAlerts`, `absolute`, `runningLine` (unchanged), `groupSessions` (`orchestrator.ts`, kept for the orchestrator-first order inside a group), `attachCommand`/`openTerminal`/`refusalSentence`, `Rune`, `Button`, `Badge`, `Empty`, `Loading` (`ui.tsx`). The existing Stop, Clean up, Start and project select are moved with their code, unchanged.
- Brief: the DOM contract of the specs ("Conventions") is exact. No `style=`, no hex, no palette name (R-65 reads `zones.toml`). Text at or above 13 px; `min-h-11` on every control at 390. Served verbs render only from `verbsOf`, in the **group head** (WK-48), enabled/disabled through `verbState`; the `h2` of a group links to the item and carries `fx` only when the route has it; in the fixture a verb announces `Fixture: nothing was sent`. New action strings are named constants (`inputs.test.ts` scans literals, I-19).
- Not touched: `Project.tsx` (it keeps today's `SessionRow` without `facts`), `Review.tsx`, `App.tsx` (unless the `fixture` flag is not generic: then one line, reported).

**T-6 PR 1 checks, review, evidence** — `pr: 1`, wave 2, S, lead. Start after: T-5. Waits: none.
- Local checks (below); `npm run render` with all WK rules of PR 1 and ST-203's; screenshots (WK-82 images for the Agents page); **measure** the engine calls of one page load on `#/agents` and `#/roadmap` before and after `useWork` with the `observe` hook of `api.ts` (WK-97 form) and put both in the PR body; phase 8 review (`07_review.md` "PR 1": reviewer and ponytail-review); the PR body names the carried minor it closes (Work tabs at 44 px, ST-203 review m-2), the integrator files touched, the **measured duration of PR 1 against its estimate** (stop 5), and the owed minor (the frame's Talk button stays 32 px, A-14).

### PR 2: the work-item frame (wave 2, M)

**T-7 Red tests, PR 2** — `pr: 2`, wave 2, M, story session. Start after: PR 1 merged. Waits: none.
- Rules: WK-04, WK-05, WK-51, WK-59, WK-61, WK-74 (`[U]`); WK-62, WK-84 (`[F]`); WK-50, WK-52..56, WK-63, WK-64, WK-70..73, WK-75, WK-76, WK-80..82, WK-99 (`[R]`); WK-83 (`[F]`).
- Files: `src/work.test.ts` (extended), `src/frame.test.ts` (`listRoute`), `src/guards.test.ts` (importer counts, the two `post(` literals, no `post`/`fetch` in `WorkItem.tsx` and `workSource.tsx`, no `prs.ts`/`review.ts` import in the Work files, the per-story id subset), `render/rules.mjs`. `index.css`: the `/* Work */` block is created at a marked anchor, not at end of file (I-10).
- Reuse: the fixture literals of T-1; R-52's request log helper for WK-63; R-53..R-55's frame helpers (layer links, `data-layer`, scroll/focus memory); R-67b's blank-image sampler for WK-82.
- Split into two commits (units, then rules) so each is reviewable (C.2's O-18).

**T-8 Skeleton, PR 2** — `pr: 2`, wave 2, S, story session. Start after: T-7.
- Files: `screens/WorkItem.tsx` (a stub that renders nothing), `src/work.ts` (stubs for `itemIdOf`, `findItem`, `LAYER_OF`, `refusalWords`, `viewOf`), `src/frame.ts` (`listRoute` stub). Probe: every page loads. **Header probe (I-1):** a 20-line check at 390 of the frame header height with the stub `WorkItem`, the longest fixture title (`AT-12 · Grace period after a link expires`) and the shipped 32 px Talk; if it exceeds `HEADER_MAX_PX` the lead stops and asks the pilot (A-14) before T-10.

**T-9 Pure logic green, PR 2** — `pr: 2`, wave 2, S, fresh coder (Haiku). Start after: T-8.
- Rules: WK-04, WK-05, WK-51, WK-61, WK-74.
- Files: `src/work.ts`, `src/frame.ts`.
- Reuse: `listRoute` is the only new route helper; `closeTo` of ST-210 is not reused (different fields cleared; noted in the PR, one follow-up line to unify after both merged).

**T-10 Story split, the frame, the Roadmap list** — `pr: 2`, wave 2, M, fresh coder (Sonnet: moved pilot-write code, focus and layout). Start after: T-9; S-A1's `Story.tsx`/`progress.ts` edit merged (or the orchestrator has sequenced it: the author of the later one rebases on the split).
- Rules: WK-50, WK-52..56, WK-59, WK-62, WK-76, WK-80, WK-83, WK-84. The coder runs `npm run render -- --rule <id>` until green.
- Files: `screens/Story.tsx` (cut `PlanReview` into exported `StepsCard`, `AlertBanner`, `WarningsCard`, `PlanCard`, `TasksCard`, and `PhaseReview` into `PhaseDocuments` and `PhaseVerdict` sharing `usePhaseReview`; **after S-A4 (waits on S-A4 PR 2 T-10 and S-A1 PR 1)** the hook reads `agents.story.documents {story}` and calls `verdictInput(...)` with no `repos`/`repo[]` input; a hand-run story's documents come from `repo.file`/`repo.files` under `.ctdd/stories/<id>/` (B.1, ST-206 PR 1) or stay on labelled fixtures until then; assumed: `agents.story.verdict(s)` keeps its action but also loses `repo` (S-A4 says "inputs `repo` of four actions" without naming them; its l.42 keeps the verdict action, Q-A4); JSX bodies unchanged, props and hooks hoisted, button lists and calls through the pure builders of WK-59; `StoryPage` removed; `openStory` emits `sel`), `screens/WorkItem.tsx`, `screens/Roadmap.tsx` (`itemIdOf` branch, What's-left cards from `useWork` with the condition line and attempt, links with `sel`), `screens/Frame.tsx` (`toList` via `listRoute`), `screens/Requests.tsx` untouched (it calls `openStory`).
- Reuse: `Frame` and its props as ST-203 left them; `setSelection('story', ...)` effect moved with the plan card (keep it in `WorkItem`); `useOrchestrators`, `windowMessage`, `WINDOW_CLOSED`, `decide`, `run`, `RulesCard`, `PhaseReview` (exported as they are).
- Brief: **moved, not changed** (Am-14): the JSX bodies and calls are moved as they are; props, hooks and closures necessarily change (state shared by the pieces: `note`, `project`, `hasOrchestrator`, `msg`, `counts`, `filter`, the `setSelection` effect): list each in the PR body. Review with `git diff --color-moved=dimmed-zebra` (`-M` detects renamed files, not blocks moved inside one). Any other change inside a moved block is reported, not made. The note drafts live in `WorkItem` (WK-76). Served verbs in layer 1 `verbs` section, header actions Talk only (Am-11). Old links `#/roadmap?g=<id>` must open the same frame (WK-54). Not touched: `Review.tsx`, `review.ts`, `prs.ts`.

**T-11 Snapshots and S4 rendering** — `pr: 2`, wave 2, S, fresh coder (Sonnet: the snapshot group and the per-snapshot sentences). Start after: T-10.
- Rules: WK-63, WK-64, WK-70..73, WK-75 (snapshot `s4-2`). The coder runs `npm run render -- --rule <id>` until green.
- Files: `screens/WorkItem.tsx` (the `Fixture snapshots` group, the verb bar, the note field), `src/workSource.tsx` (the snapshot signal), `screens/Sessions.tsx` (the same group on the Agents page).
- Reuse: `useAnnounce` for `Fixture: nothing was sent`; `verbState`, `verbsOf`.
- Brief: a snapshot switch replaces the whole view (WK-74); the page computes nothing from a snapshot.

**T-12 PR 2 render rules green, evidence, review** — `pr: 2`, wave 2, M, lead. Start after: T-11.
- Run `npm run render` (all WK rules and ST-203's; a red rule goes back to a fresh coder per the test-first split, never edited by the lead); screenshots at 1440 and 390 in g3, g1, g2 (Agents page; frame at layers 1 and 3; each S4 snapshot once); phase 8 review (`07_review.md` "PR 2"), hand-off list for C.3 and C.6 (route rules: `sel` is the frame's id and `g` an alias; `listRoute`; the one `useWork`), `state.json`. The PR body states: moved blocks list, the `--color-moved` diff read and the table of hoisted props, and that **C.3 owns the PR state and checks** (A-1). **Added (UX review fold-in):** the PR body states, in its own line, that delivering Agents and Roadmap **does not validate the PR review journey** (WK-99 only proves Work shows none of it); that journey is C.3's acceptance, later.

### PR 3: wiring to S-A2 (wave 3, S)

**T-13 Bind A's session rows (check and red)** — `pr: 3`, wave 3, S, story session. **Waits: S-A2** (recovery merged). Start after: PR 2 merged; S-A2 merged and a golden `agents.session.list` sample. **Nobody owns that sample yet (I-11):** the orchestrator asks A, with the A-10 ask, for a sample-emitting ignored test per story in S-A2's plan (or a capture from `F-STORE`'s fault-injecting launcher, K0.4); until it exists T-13 does not start.
- Rules: WK-90, WK-91, WK-92 (`[X]`), WK-10..15 re-run on the sample.
- Files: `src/work.test.ts` (the sample as a literal). `src/workFixture.ts` is **left alone** unless a rule changes in the story session's own commit (the render rules pin its literals, I-11).
- **First step:** diff the sample against F-01 and `08-contracts.md` A-C2; any difference is reported to the orchestrator (stop 3), not fixed. Q-1 and Q-5 are ANSWERED by A (2026-12-21): `fenced` is served, derived; `attempt` is 1-based; `shown`, `silent_secs` stay; the five `other_actions` are on every row. The first step checks the sample against that, not asks.

**T-14 Adapter green, Agents tab on the real rows, PR 3 checks and review** — `pr: 3`, wave 3, S, fresh coder (Haiku), then lead. **Waits: S-A2.** Start after: T-13.
- Rules: WK-90..92.
- Files: `src/model.ts` (`toSession` reads the F-01 fields), `src/workSource.tsx` (`fromSession`), `screens/Sessions.tsx` only if a field changes a line (expected: none).
- Reuse: `str`/`num` of `api.ts`; the `fenced ?? derived` line of `authority`.
- **Independent review** at the border (execution.md): a reviewer reads `08-contracts.md` A-C2, `cycle/03-requirements.md` §5 and S4 step 3, not the summary. Local checks; evidence; `state.json`.

### PR 4: wiring to S-A3, verbs, demonstration (wave 3, S)

**T-15 Bind A's work-item view (check and red)** — `pr: 4`, wave 3, S, story session. **Waits: S-A2 and S-A3** (blocking view merged; S-A2 before it; **not S-A6**, I-2). Start after: PR 3 merged; S-A3 merged with its golden `list` and `show` samples (asked of A as above); ST-210 PR 3 merged (`pilotWrites.ts`; it waits S-A3 only).
- Rules: WK-93..97 (`[X]`; WK-94 with the 20 literal rows of §6).
- Files: `src/work.test.ts` (samples as literals), `render/rules.mjs` and `src/workFixture.ts` untouched (I-11).
- **First step:** diff the samples against `04-architecture.md` §6, `08-contracts.md` (A-C1, A-X1, A-X5) and F-02..F-06; ask Q-4, Q-6 and QA-4 (Q-2 and Q-3 are ANSWERED by A: the five `other_actions` with `expects`, and `pr` on `list`, which S-A3 confirms). Any difference is stop 3. In particular: that `actions` and `pr` match, the shape of `detail`; and (I-17, Q-4 territory, noted not fixed) the word for a rejected decision under correction (S4 step 4 says "under correction", A's §6 says "the coder is correcting 1 rejected decision"), the reason of `launch_refused` (transient versus terminal, `quota_reserved`, `repo_not_trusted`), and counts in `detail`.

**T-16 View, served verbs, refusals; PR 4 checks and review** — `pr: 4`, wave 3, S, fresh coder (Sonnet: the sender wiring and refusal display), then lead. **Waits: S-A2 and S-A3** and ST-210 PR 3. Start after: T-15.
- Rules: WK-93..97, WK-60, WK-61 on the samples; WK-62 (`[F]`) holds.
- Files: `src/workSource.tsx` (`fromView`, one `show` read for the opened item), `screens/WorkItem.tsx` and `screens/Sessions.tsx` (served verbs through `pilotWrites.sendVerb(transport, verbs, action, note?)` (keyed by the verb id, owned by ST-210) and `store.runInWindow`, no window clause in `verbState` (Am-13), `null` shown as `Nothing was sent.`, the refusal rows of WK-61 and WK-66; **Stop** becomes the served verb where the item serves it, A-10), `src/work.ts` (`toServed` against the samples), `src/workFixture.ts`.
- Reuse: `pilotWrites.sendVerb` and `noteOk` (ST-210), `ServedVerb` (ST-210), `refusalWords`, `verbState`, `store.reload`, `OPTION`/`decideInput` (W-event completion).
- Not touched: `Panel.tsx`, `api.ts`, `presence.ts`, any Rust. **Independent review** at the border: a reviewer reads `04-architecture.md` §6, RA-C2 and S4 steps 3 to 5, and confirms by one test that no verb absent from the served lists can be sent. Local checks; evidence; `state.json` phases closed.

**T-17 S4 walk-through on fixtures** (was "restart demonstration"; the real restart is A's ST-216 T-18) — `pr: 4`, wave 3, **XS** (was S), lead with the pilot. **Waits: S-A2 and S-A3 merged (not S-A6), and PR 3 and PR 4 merged.** Start after: T-16.
- Rules: WK-98 (journey).
- No code. No launcher, no scratch repository, no paid call: the real `serve` kill and restart is stream A's ignored live test (ST-216 T-18, paid only on the pilot's go; C's task is removed). On the fixture snapshots (and A's T-18 evidence JSON when it is attached): read the Agents tab and the work item (`Lost` or observation unavailable, `No session holds authority`), declare it ended with the served verb, resume (note only, A-8), read the new session as holding authority. Record the screens, the `chantier.show` output and screenshots (1440 and 390, g3, g1, g2) in the PR body; the pilot says what they understood and what they had to reopen (not scored). The cite step of S4 step 4 is rehearsed with C.3 at R-stage. The cite step of S4 step 4 is rehearsed with C.3 at R-stage and is **not** part of this task's exit: T-17 and the PR it lands in claim S4 acceptance 1 and nothing about the PR review journey (S2, S3), whose acceptance is C.3's. The PR body says so in one line.

## Dependencies and order

```
PR 1: [ST-210 PR 1] T-1 -> T-2 -> T-3 -> T-4 -> T-4b -> T-5 -> T-6 -> merge
PR 2: [PR 1 merged] + [S-A1 sequenced]  T-7 -> T-8 -> T-9 -> T-10 -> T-11 -> T-12 -> merge
PR 3: [PR 2] + [S-A2]            T-13 -> T-14 -> merge
PR 4: [PR 3] + [S-A2, S-A3] + [ST-210 PR 3]  T-15 -> T-16 -> merge ; [S-A2, S-A3, PR 3, PR 4 merged] T-17   (never S-A6)
```

T-7 can start while PR 1 is in review (it needs only the signatures T-3 fixed); it cannot merge before it. T-1 to T-12 need no engine; T-13 to T-17 are the only tasks that do.

Merge order: PR 1, PR 2, then PR 3, then PR 4, each after the engine unit it reads. Merge commit, never squash; `main` merged into the branch first; `anvil diff summarize` before push; the orchestrator merges. C.3 and C.6 start their route and frame work after PR 2 merges (the shared-file rule).

## Local checks (each PR, on `crates/web/ui`)

`npm test`, `npx tsc --noEmit`, `npm run build`, `npm run render` (Chrome via `CHROME_BIN` or the macOS path), and the `Makefile` UI targets that run the same. During the engine-first rebuild the GitHub workflows are off: the PR body lists these checks (AGENTS.md). No Rust crate is touched, so no `cargo` run. `git diff --name-only origin/main..HEAD` is checked against `zones.toml` before each push (no Full-zone file, no dependency file). The PR body lists the checks.

## Pilot stops

None of the five mandatory stops is expected (see `01_story.md`). One batch of **fifteen arbitrations** (A-1 to A-15 in `05_da_review.md`) is asked with the plan batch so that no task waits mid-story. A-1, A-2, A-3 (amended by I-7), A-4, A-5, A-9, A-12 and A-14 gate PR 1 and PR 2; A-6, A-8, A-10, A-11 and A-15 gate wording or wiring only. If a wiring task finds a contract mismatch it stops (stop 3) and asks.

## Effort and delivery (for `state.json` `plan`)

About 10.5 agent-sessions (the demonstration is now XS), size **M+** (I-15): PR 1 about 4 (T-1 to T-3 one story session or two, T-4 short, T-4b one Sonnet coder, T-5 one Sonnet coder, T-6 lead), PR 2 about 4 (T-7 to T-8, T-9, T-10, T-11, T-12), PR 3 about 1, PR 4 about 2 (plus the demonstration with the pilot). Human estimate 2 to 3 days, divided by 3 (`feedback_estimations_agents`): about a day for PR 1 and PR 2, then the time the engine units take to land. **Bottleneck:** S-A2 and S-A3 on the critical path, then the render-fix loop (a coder runs its own rules; a red rule at T-6 or T-12 goes back to a fresh coder), then the arbitrations. Code volume is not the limit; stop 5 is measured on PR 1.
