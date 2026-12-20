# Implementation plan — ST-211 (MVP C.5): Work

Inputs: `01_story.md`, `02_specs.md` (WK-01..WK-98), `03_archi.md`, `zones.toml` (all `Gen`), `.ctdd/cadre/mvp/workshop/07-breakdown.md` C.5, `.ctdd/cadre/mvp/execution.md` (stops, delegation, border reviews). Language: English. No Rust, no `docs/contract/`, no new dependency, no `scripts/` or `.github/` change (no `ci-change` label).

Defaults assumed until the pilot answers the arbitrations of `05_da_review.md`: every recommendation (A-1 to A-13).

## Four PRs: fixtures first (wave 2), wiring last and small (wave 3)

| PR | Branch | Wave | Unit | Starts after | Waits for (engine unit) | Size |
|---|---|---|---|---|---|---|
| 1 | `story/st-211-agents` | 2 | Work tabs 44 px, pure model, fixture, Agents tab | plan batch; ST-210 PR 2 merged (A-9) | nothing | M |
| 2 | `story/st-211-work-item` | 2 | Work-item frame, Roadmap list and route, S4 snapshots | PR 1 merged | nothing (labelled fixture) | M |
| 3 | `story/st-211-wire-a2` | 3 | Session rows from A's recovery | PR 2 merged | **S-A2** (T-13, T-14) | S |
| 4 | `story/st-211-wire-a3` | 3 | Work-item view, served verbs, refusals; demonstration | PR 3 merged | **S-A3** (T-15, T-16; S-A2 before it, A's order) and ST-210 PR 3 (`pilotWrites.ts`) | S |

PR 1 and PR 2 contain everything that needs neither S-A2 nor S-A3. Wiring is isolated in PR 3 and PR 4: each wiring task names the unit it waits for in **Waits**; a task with `Waits: none` runs on fixtures. `state.json` phases close in PR 4. All PRs open as drafts, ready when their local checks pass.

## Test-first split (AGENTS.md, `docs/decisions/tests-first-coder.md`)

- **Story session** (Sonnet) writes, per PR: the red tests (`*.test.ts`), the skeleton (signatures, frozen tables with their fail-safe rows, stub components that render nothing), the fixture data (`workFixture.ts` is data, written with the tests), and the render rules with named constants in `render/rules.mjs`.
- **Fresh coder** (Haiku for mechanical tasks; Sonnet for T-5, T-10, T-11 and T-16, which carry layout, focus and refusal judgment) makes them green **without touching a test file or `rules.mjs`**; a test it finds wrong is reported, not edited.
- **Guard on return:** the dispatching session runs `git diff --name-only <start>..HEAD` and rejects any coder diff in `*.test.ts`, `render/rules.mjs`, or a file outside the task's list.
- **Wrong case tried:** per task, one deliberate break (inverted condition, wrong literal, dropped `disabled`, removed `min-h-11`), watched red, noted in the PR body. Mutation testing is suspended (sprint v4.1).
- Logic stays in pure `.ts` (`node --test` strips types but cannot load `.tsx`); components look a value up. `[R]` rules are run by the lead (Chrome needed); a coder greens `[U]`/`[F]` and `tsc`.

## Tasks

`state.json` mirrors status (`todo|in_progress|done|blocked`, `note`, `at`, `started`, `pr`). All start `todo`. **Waits** names the engine unit a task needs merged; **Start after** names plan or task prerequisites. Sizes: S about 1 session, M about 2.

### PR 1: Work tabs, model, fixture, Agents tab (wave 2, M)

**T-1 Red unit tests, PR 1** — `pr: 1`, wave 2, size S, owner story session. Start after: plan batch validated; ST-210 PR 2 merged (names of `clean`, `parseOwner`, `ALWAYS_YOURS`, `fx` verified on `main`). Waits: none.
- Rules: WK-03 (`route.test.ts`), WK-10..15, WK-20..24, WK-30..33, WK-45, WK-60 (`work.test.ts`), WK-46 (`model.test.ts`, one amended literal).
- Files: `src/work.test.ts` (new), `src/route.test.ts`, `src/model.test.ts`.
- Reuse: `STATE`/`toSession` builders of `model.test.ts`; `Storage`-free; `GLYPHS` for the rune-exists assertion; `ageWords` literals of `orchestrator.test.ts` (do not re-test `age`); the `hostile` string list style of `route.test.ts` (`constructor`, `__proto__`).
- Literal expected values are the ones of the specs, including the `s4-1` order `AT-13, AT-14, AT-10, AT-11, AT-12, AT-8, AT-7` and the authority sentences of WK-14. Hostile and boundary cases are the ones written in the specs (WK-10, WK-12, WK-13, WK-20, WK-22, WK-23, WK-24). One test imports `isPilotOwned` and ST-210's `bandOf` and compares them on six owners (R6).

**T-2 Red render rules, PR 1** — `pr: 1`, wave 2, S, story session. Start after: T-1 (same session; split so each commit stays reviewable). Waits: none.
- Rules: WK-01, WK-02, WK-40..44, WK-47 (`[R]`); the pinned id list and constants (`WORK_TAB_MIN_PX = 44`, `FIXTURE_NOW`) in `guards.test.ts`.
- Files: `render/rules.mjs` (new rules, named constants, `HELPERS` for `[data-*]` reads, the `WORK = '#/agents?fx=work'` constant), `src/guards.test.ts`.
- Reuse: the R-48/R-49/R-62/R-63 helpers (`txt`, `name`, rect readers), `page.press`, `settle`/`must`, R-46's polled wait for `not answering`, R-39b's font-floor helper. WK-42 and WK-44 each first assert a positive control (the row, the `h1`).

**T-3 Skeleton and fixture, PR 1** — `pr: 1`, wave 2, S, story session. Start after: T-2. Waits: none.
- Files: `src/work.ts` (types, frozen tables with their fallback rows, throwing bodies), `src/workFixture.ts` (the data, complete: seven items, unattached, six snapshots, stories), `src/workSource.tsx` (stub returning nothing), `src/route.ts` (`fx` type), `src/frame.ts` untouched.
- Probe: every page still loads with the stubs (the ST-203 T-12 probe; R-49).
- Reuse: archi section 2 types verbatim; the own-key lookup pattern of `registers.ts` (`Object.hasOwn` on a frozen table).

**T-4 Pure logic green, PR 1** — `pr: 1`, wave 2, S, fresh coder (Haiku). Start after: T-3. Waits: none.
- Rules: WK-03, WK-10..15, WK-20..24, WK-30..33, WK-45, WK-46, WK-60.
- Files: `src/work.ts`, `src/route.ts`, `src/model.ts`.
- Reuse: `age` (`frame.ts`), `hhmm` (`motion.ts`, export it), `STATE` and `shownOf` (`model.ts`), `needsWindow` (`orchestrator.ts`), `clean`, `parseOwner`, `ALWAYS_YOURS` (ST-210, imported), `inScope` (`scope.ts`), `titleOf` (`progress.ts`).
- Do not: read the clock, storage or the network in any of these files (the page passes `now`).

**T-5 Tabs at 44 px, `useWork`, the Agents tab** — `pr: 1`, wave 2, M, fresh coder (Sonnet: layout and group semantics). Start after: T-4. Waits: none.
- Rules: WK-01, WK-02, WK-40..44, WK-47, WK-80, WK-81 (render side).
- Files: `src/shell.tsx` (`WorkTabs`: `min-h-11 min-w-11`, `px-4 md:px-8`), `src/workSource.tsx`, `screens/Sessions.tsx` (`SessionsScreen`, `SessionRow` with optional `facts`, the not-read line, unattached group, filters of WK-46, `Start a session` disabled with its `title` when not live), `src/index.css` (append `/* Work */` only if a role token needs a class).
- Reuse: `useRead`, `can`, `useScope`, `useProjects`, `toStories`, `withAlerts`, `absolute`, `runningLine` (unchanged), `groupSessions` (`orchestrator.ts`, kept for the orchestrator-first order inside a group), `attachCommand`/`openTerminal`/`refusalSentence`, `Rune`, `Button`, `Badge`, `Empty`, `Loading` (`ui.tsx`). The existing Stop, Clean up, Start and project select are moved with their code, unchanged.
- Brief: the DOM contract of the specs ("Conventions") is exact. No `style=`, no hex, no palette name (R-65 reads `zones.toml`). Text at or above 13 px; `min-h-11` on every control at 390. Served verbs render only from `verbsOf`, enabled/disabled through `verbState`; in the fixture a verb announces `Fixture: nothing was sent`.
- Not touched: `Project.tsx` (it keeps today's `SessionRow` without `facts`), `Review.tsx`, `App.tsx` (unless the `fixture` flag is not generic: then one line, reported).

**T-6 PR 1 checks, review, evidence** — `pr: 1`, wave 2, S, lead. Start after: T-5. Waits: none.
- Local checks (below); `npm run render` with all WK rules of PR 1 and ST-203's; screenshots (WK-82 images for the Agents page); **measure** the engine calls of one page load on `#/agents` and `#/roadmap` before and after `useWork` with the `observe` hook of `api.ts` (WK-97 form) and put both in the PR body; phase 8 review (`07_review.md` "PR 1": reviewer and ponytail-review); the PR body names the carried minor it closes (Work tabs at 44 px, ST-203 review m-2) and the integrator files touched.

### PR 2: the work-item frame (wave 2, M)

**T-7 Red tests, PR 2** — `pr: 2`, wave 2, M, story session. Start after: PR 1 merged. Waits: none.
- Rules: WK-04, WK-05, WK-51, WK-61, WK-74 (`[U]`); WK-62 (`[F]`); WK-50, WK-52..56, WK-63, WK-64, WK-70..73, WK-80..82, WK-99 (`[R]`); WK-83 (`[F]`).
- Files: `src/work.test.ts` (extended), `src/frame.test.ts` (`listRoute`), `src/guards.test.ts` (importer counts, the two `post(` literals, no `post`/`fetch` in `WorkItem.tsx` and `workSource.tsx`, pinned ids), `render/rules.mjs`.
- Reuse: the fixture literals of T-1; R-52's request log helper for WK-63; R-53..R-55's frame helpers (layer links, `data-layer`, scroll/focus memory); R-67b's blank-image sampler for WK-82.
- Split into two commits (units, then rules) so each is reviewable (C.2's O-18).

**T-8 Skeleton, PR 2** — `pr: 2`, wave 2, S, story session. Start after: T-7.
- Files: `screens/WorkItem.tsx` (a stub that renders nothing), `src/work.ts` (stubs for `itemIdOf`, `findItem`, `LAYER_OF`, `refusalWords`, `viewOf`), `src/frame.ts` (`listRoute` stub). Probe: every page loads.

**T-9 Pure logic green, PR 2** — `pr: 2`, wave 2, S, fresh coder (Haiku). Start after: T-8.
- Rules: WK-04, WK-05, WK-51, WK-61, WK-74.
- Files: `src/work.ts`, `src/frame.ts`.
- Reuse: `listRoute` is the only new route helper; `closeTo` of ST-210 is not reused (different fields cleared; noted in the PR, one follow-up line to unify after both merged).

**T-10 Story split, the frame, the Roadmap list** — `pr: 2`, wave 2, M, fresh coder (Sonnet: moved pilot-write code, focus and layout). Start after: T-9.
- Rules: WK-50, WK-52..56, WK-62, WK-80, WK-83.
- Files: `screens/Story.tsx` (cut `PlanReview` into exported `StepsCard`, `AlertBanner`, `WarningsCard`, `PlanCard`, `TasksCard`; **JSX unchanged**; `StoryPage` removed; `openStory` emits `sel`), `screens/WorkItem.tsx`, `screens/Roadmap.tsx` (`itemIdOf` branch, What's-left cards from `useWork` with the condition line and attempt, links with `sel`), `screens/Frame.tsx` (`toList` via `listRoute`), `screens/Requests.tsx` untouched (it calls `openStory`).
- Reuse: `Frame` and its props as ST-203 left them; `setSelection('story', ...)` effect moved with the plan card (keep it in `WorkItem`); `useOrchestrators`, `windowMessage`, `WINDOW_CLOSED`, `decide`, `run`, `RulesCard`, `PhaseReview` (exported as they are).
- Brief: **moved, not changed**: run `git diff -M --stat` and read the moved blocks; any change inside a moved block is reported, not made. Old links `#/roadmap?g=<id>` must open the same frame (WK-54). Not touched: `Review.tsx`, `review.ts`, `prs.ts`.

**T-11 Snapshots and S4 rendering** — `pr: 2`, wave 2, S, fresh coder (Sonnet: the snapshot group and the per-snapshot sentences). Start after: T-10.
- Rules: WK-63, WK-64, WK-70..73.
- Files: `screens/WorkItem.tsx` (the `Fixture snapshots` group, the verb bar, the note field), `src/workSource.tsx` (the snapshot signal), `screens/Sessions.tsx` (the same group on the Agents page).
- Reuse: `useAnnounce` for `Fixture: nothing was sent`; `verbState`, `verbsOf`.
- Brief: a snapshot switch replaces the whole view (WK-74); the page computes nothing from a snapshot.

**T-12 PR 2 render rules green, evidence, review** — `pr: 2`, wave 2, M, lead. Start after: T-11.
- Run `npm run render` (all WK rules and ST-203's); screenshots at 1440 and 390 in g3, g1, g2 (Agents page; frame at layers 1 and 3; each S4 snapshot once); phase 8 review (`07_review.md` "PR 2"), hand-off list for C.3 and C.6 (route rules: `sel` is the frame's id and `g` an alias; `listRoute`; the one `useWork`), `state.json`. The PR body states: moved blocks list, the `-M` diff read, and that **C.3 owns the PR state and checks** (A-1). **Added (UX review fold-in):** the PR body states, in its own line, that delivering Agents and Roadmap **does not validate the PR review journey** (WK-99 only proves Work shows none of it); that journey is C.3's acceptance, later.

### PR 3: wiring to S-A2 (wave 3, S)

**T-13 Bind A's session rows (check and red)** — `pr: 3`, wave 3, S, story session. **Waits: S-A2** (recovery merged). Start after: PR 2 merged; S-A2 merged and a golden `agents.session.list` sample captured from its own tests.
- Rules: WK-90, WK-91, WK-92 (`[X]`), WK-10..15 re-run on the sample.
- Files: `src/work.test.ts` (the sample as a literal), `src/workFixture.ts` (regenerated from the sample's shapes where they differ).
- **First step:** diff the sample against F-01 and `08-contracts.md` A-C2; any difference is reported to the orchestrator (stop 3), not fixed. Ask in the same step (Q-1, Q-5): is `fenced` served per session? does `shown` or `silent_secs` survive?

**T-14 Adapter green, Agents tab on the real rows, PR 3 checks and review** — `pr: 3`, wave 3, S, fresh coder (Haiku), then lead. **Waits: S-A2.** Start after: T-13.
- Rules: WK-90..92.
- Files: `src/model.ts` (`toSession` reads the F-01 fields), `src/workSource.tsx` (`fromSession`), `screens/Sessions.tsx` only if a field changes a line (expected: none).
- Reuse: `str`/`num` of `api.ts`; the `fenced ?? derived` line of `authority`.
- **Independent review** at the border (execution.md): a reviewer reads `08-contracts.md` A-C2, `cycle/03-requirements.md` §5 and S4 step 3, not the summary. Local checks; evidence; `state.json`.

### PR 4: wiring to S-A3, verbs, demonstration (wave 3, S)

**T-15 Bind A's work-item view (check and red)** — `pr: 4`, wave 3, S, story session. **Waits: S-A3** (blocking view merged; S-A2 before it). Start after: PR 3 merged; S-A3 merged with its golden `list` and `show` samples; ST-210 PR 3 merged (`pilotWrites.ts`).
- Rules: WK-93..97 (`[X]`; WK-94 with the 20 literal rows of §6).
- Files: `src/work.test.ts` (samples as literals), `src/workFixture.ts` (snapshots regenerated from the samples' shapes), `render/rules.mjs` untouched.
- **First step:** diff the samples against `04-architecture.md` §6, `08-contracts.md` (A-C1, A-X1, A-X5) and F-02..F-06; ask Q-2, Q-3, Q-4, Q-6. Any difference is stop 3. In particular: the engine action names and inputs of `other_actions`, whether `list` carries `review`, the shape of `detail`.

**T-16 View, served verbs, refusals; PR 4 checks and review** — `pr: 4`, wave 3, S, fresh coder (Sonnet: the sender wiring and refusal display), then lead. **Waits: S-A3** and ST-210 PR 3. Start after: T-15.
- Rules: WK-93..97, WK-60, WK-61 on the samples; WK-62 (`[F]`) holds.
- Files: `src/workSource.tsx` (`fromView`, one `show` read for the opened item), `screens/WorkItem.tsx` and `screens/Sessions.tsx` (served verbs through `pilotWrites.sendVerb` and `store.runInWindow`; **Stop** becomes the served verb where the item serves it, A-10), `src/work.ts` (`toServed` against the samples), `src/workFixture.ts`.
- Reuse: `pilotWrites.sendVerb` and `noteOk` (ST-210), `refusalWords`, `verbState`, `store.reload`.
- Not touched: `Panel.tsx`, `api.ts`, `presence.ts`, any Rust. **Independent review** at the border: a reviewer reads `04-architecture.md` §6, RA-C2 and S4 steps 3 to 5, and confirms by one test that no verb absent from the served lists can be sent. Local checks; evidence; `state.json` phases closed.

**T-17 S4 restart demonstration** — `pr: 4`, wave 3, S, lead with the pilot. **Waits: S-A2 and S-A3 merged, and PR 3 and PR 4 merged.** Start after: T-16.
- Rules: WK-98 (journey).
- No code. In a scratch repository with the real launcher: kill a session of a work item, restart `serve`, read the Agents tab and the work item (`Lost` or observation unavailable, `No session holds authority`), declare it ended with the served verb, resume (note only, A-8), read the new session as holding authority. Record the screens, the `chantier.show` output and screenshots (1440 and 390, g3, g1, g2) in the PR body; the pilot says what they understood and what they had to reopen (not scored). The cite step of S4 step 4 is rehearsed with C.3 at R-stage. The cite step of S4 step 4 is rehearsed with C.3 at R-stage and is **not** part of this task's exit: T-17 and the PR it lands in claim S4 acceptance 1 and nothing about the PR review journey (S2, S3), whose acceptance is C.3's. The PR body says so in one line.

## Dependencies and order

```
PR 1: [ST-210 PR 2] T-1 -> T-2 -> T-3 -> T-4 -> T-5 -> T-6 -> merge
PR 2: [PR 1 merged]  T-7 -> T-8 -> T-9 -> T-10 -> T-11 -> T-12 -> merge
PR 3: [PR 2] + [S-A2]            T-13 -> T-14 -> merge
PR 4: [PR 3] + [S-A3] + [ST-210 PR 3]  T-15 -> T-16 -> merge ; [S-A2, S-A3, PR 3, PR 4 merged] T-17
```

T-7 can start while PR 1 is in review (it needs only the signatures T-3 fixed); it cannot merge before it. T-1 to T-12 need no engine; T-13 to T-17 are the only tasks that do.

Merge order: PR 1, PR 2, then PR 3, then PR 4, each after the engine unit it reads. Merge commit, never squash; `main` merged into the branch first; `anvil diff summarize` before push; the orchestrator merges. C.3 and C.6 start their route and frame work after PR 2 merges (the shared-file rule).

## Local checks (each PR, on `crates/web/ui`)

`npm test`, `npx tsc --noEmit`, `npm run build`, `npm run render` (Chrome via `CHROME_BIN` or the macOS path), and the `Makefile` UI targets that run the same. No Rust crate is touched, so no `cargo` run. `git diff --name-only origin/main..HEAD` is checked against `zones.toml` before each push (no Full-zone file, no dependency file). The PR body lists the checks.

## Pilot stops

None of the five mandatory stops is expected (see `01_story.md`). One batch of **thirteen arbitrations** (A-1 to A-13 in `05_da_review.md`) is asked with the plan batch so that no task waits mid-story. A-1, A-2, A-3, A-4, A-5, A-9 and A-12 gate PR 1 and PR 2; A-6, A-8, A-10 and A-11 gate wording or wiring only. If a wiring task finds a contract mismatch it stops (stop 3) and asks.

## Effort and delivery (for `state.json` `plan`)

About 10 agent-sessions: PR 1 about 3 (T-1 to T-3 one story session, T-4 short, T-5 one Sonnet coder, T-6 lead), PR 2 about 4 (T-7 to T-8, T-9, T-10, T-11, T-12), PR 3 about 1, PR 4 about 2 (plus the demonstration with the pilot). Human estimate 2 to 3 days, divided by 3 (`feedback_estimations_agents`): about a day for PR 1 and PR 2, then the time the engine units take to land. **Bottleneck:** S-A2 and S-A3 on the critical path, then the render rules (Chrome), then the arbitrations. Code volume is not the limit.
