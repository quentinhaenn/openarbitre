# Implementation plan — ST-210 (MVP C.2): Needs you

Inputs: `01_story.md`, `02_specs.md` (N-01..N-84), `03_archi.md`, `zones.toml` (all `Gen`), `.ctdd/cadre/mvp/workshop/07-breakdown.md` C.2, `.ctdd/cadre/mvp/execution.md` (stops, delegation, border reviews). Language: English. No Rust, no `docs/contract/`, no new dependency, no `scripts/` or `.github/` change (no `ci-change` label).

Defaults assumed until the pilot answers the arbitrations of `05_da_review.md`: every recommendation (A-1 to A-10).

## Four PRs: fixtures first (wave 2), wiring last and small (wave 3)

| PR | Branch | Wave | Unit | Starts after | Waits for (engine unit) | Size |
|---|---|---|---|---|---|---|
| 1 | `story/st-210-prelude` | 2 | Shortcuts-off setting, `roving.ts`, More menu keys, runner test | plan batch | nothing | S |
| 2 | `story/st-210-needs-you` | 2 | Model, order, snooze, count, screen, fixture, Cockpit retired | PR 1 merged | nothing (labelled fixtures) | M |
| 3 | `story/st-210-wire-a` | 3 | A's conditions, `unrouted`, served verbs | PR 2 merged | **S-A3** (T-11, T-13), **S-A6** (T-12, T-13) | S |
| 4 | `story/st-210-wire-b` | 3 | B's `review_summary`, `diff.version`, close-out | PR 2 merged | **B.3** (T-14, T-15); PR 3 (T-16) | S |

PR 1 and PR 2 contain everything that needs neither A nor B. PRs 3 and 4 are independent of each other (disjoint adapters; both touch `needsSource.tsx`'s status flips, one line each, so they merge in order of readiness and the second rebases). Each PR flips its own tasks to `done` in `state.json` inside that PR; `state.json` phases close in PR 4.

## Test-first split (AGENTS.md, `docs/decisions/tests-first-coder.md`)

- **Story session** (Sonnet) writes, per PR: the red tests (`*.test.ts`), the skeleton (signatures, frozen tables with their fail-safe rows, stub components that render nothing), the fixture data (`needsFixture.ts` is data, written with the tests), and the render rules and their thresholds in `render/rules.mjs` (named constants).
- **Fresh coder** (Haiku for mechanical tasks; Sonnet for T-9, which carries layout judgment) makes them green **without touching a test file or `rules.mjs`**; a test it finds wrong is reported, not edited.
- **Guard on return:** the dispatching session runs `git diff --name-only <start>..HEAD` and rejects any coder diff in `*.test.ts`, `render/rules.mjs`, or a file outside the task's list.
- **Wrong case tried:** per task, one deliberate break (inverted condition, wrong literal, dropped role), watched red, noted in the PR body.
- Logic stays in pure `.ts` (`node --test` strips types but cannot load `.tsx`); components look a value up. `[R]` rules are run by the lead (Chrome needed); a coder greens `[U]`/`[F]` and `tsc`.

## Tasks

`state.json` mirrors status (`todo|in_progress|done|blocked`, `note`, `at`, `started`, `pr`). All start `todo`. **Waits** names the engine unit a task needs merged; **Start after** names plan or task prerequisites. Sizes: S about 1 session, M about 2.

### PR 1: prelude (wave 2, S)

**T-1 Red tests, PR 1** — `pr: 1`, wave 2, size S, owner story session. Start after: plan batch validated. Waits: none.
- Rules: N-38, N-41..N-44 (`[U]`), N-45 (`[R]`, `[F]`), N-64 (`[R]`), N-65, N-66 (`[U]`).
- Files: `src/roving.test.ts`, `src/shortcuts.test.ts`, `src/renderServer.test.ts`, rules `N-45`, `N-64` in `render/rules.mjs`, `src/guards.test.ts` (pins the new rule ids and the call-site guard).
- Reuse: `moveCur` (`inbox.ts`) is imported, not copied; the `Storage` fake style of `theme.test.ts`; `findChrome`-free: `renderServer.test.ts` imports `serveDist` from `render/check.mjs`; `inbox.test.ts`'s key-event literals for `captureKey`/`inboxKey` (same `KeyEvent` shape).

**T-2 Skeleton, PR 1** — `pr: 1`, wave 2, S, story session. Start after: T-1.
- Files: `src/roving.ts`, `src/shortcuts.ts` (typed stubs; `captureKey`/`inboxKey` throw), `render/check.mjs` (only the `export` and the entry guard, so the import in T-1's test resolves).

**T-3 Green, PR 1** — `pr: 1`, wave 2, S, fresh coder (Haiku). Start after: T-2.
- Rules: N-38, N-41..N-45, N-64..N-66.
- Files: `src/roving.ts`, `src/shortcuts.ts`, `screens/Settings.tsx` (the control beside Theme, `aria-pressed`, the sentence of N-45), `App.tsx` `TopBar` and `screens/Inbox.tsx` (call `captureKey`/`inboxKey`; the React hook `useShortcuts()` lives in `shell.tsx`, because `shortcuts.ts` stays pure), `shell.tsx` (More menu keys through `stepFocus`, `useShortcuts`), `render/check.mjs` (hardening: `normalize(distDir) + sep` prefix, try/catch on the decode, `statSync(file).isFile()`).
- Reuse: `pref`/`setPref` shape of `theme.ts`; `typingIn`/`plain` stay inside `inbox.ts` (not exported again); `MoreMenu` in `ui.tsx` is the existing arrow-key pattern (do not copy it, use `stepFocus`).
- Not touched: `inbox.ts` logic, `isCaptureKey`, `inboxStep`, `WorkTabs` (C.5).

**T-4 PR 1 checks, review, evidence** — `pr: 1`, wave 2, S, lead. Start after: T-3.
- Local checks (below); phase 8 review (reviewer and ponytail-review, `07_review.md` "PR 1"); the PR body names the minors it closes (More menu `role=menu` arrows, served-headers test, M-1 hardening) and says **C.5 owns the Work tabs at 44 px**.

### PR 2: Needs you on fixtures (wave 2, M)

**T-5 Red tests, PR 2 (pure)** — `pr: 2`, wave 2, S, story session. Start after: PR 1 merged (T-4). Waits: none.
- Rules: N-01..N-29, N-46, N-49, N-50, N-57, N-59, N-61, N-62, N-63, N-80, N-82 (`[U]`), with the amendments Am-2, Am-3, Am-4, Am-4b, Am-8, Am-9; the `[F]` guard of N-30.
- Files: `src/needs.test.ts`, `src/needsAdapters.test.ts`, `src/snooze.test.ts`, `src/counters.test.ts` (extended), `src/route.test.ts` (`fx`, title, `closeTo`), `src/cockpit.test.ts` (reduced), `src/guards.test.ts` (rule ids pinned; R-65 file list is derived from `zones.toml`).
- Reuse: `age`/`stillOf` literals of `motion.test.ts` (do not re-test them); `Card` and `Question` builders of `cards.test`-style fixtures (`card.test.ts`); `toCard`'s sample documents; the `Storage` fake; the R-05/R-52/R-62 render helpers (`txt`, live-region reader, request log).
- Hostile and boundary cases are the ones written in the specs (N-03, N-07, N-10, N-26, N-37, N-63, Am-4). Guard on `needsFixture.ts`: the order literals `[k3, k1, k5, k2, k4]`, `[k3, k7, ...]`, `[k8, k3, ...]` are asserted against the fixture, so editing the fixture breaks a test.

**T-5b Red render rules, PR 2** — `pr: 2`, wave 2, S, story session. Start after: T-5 (same session; split so each commit stays reviewable, DA O-18).
- Rules: N-27, N-30..N-37, N-35b, N-39, N-40, N-47, N-48, N-51..N-56, N-58, N-60, N-81, N-83, N-84 (`[R]`), Am-1, Am-5, Am-7 (`[R]` side).
- Files: `render/rules.mjs` (new rules, named constants, new `HELPERS` for row ids, band texts, live-region text and the request log; `PAGE_CASES.cockpit.title` and R-67's screenshot name amended), `src/guards.test.ts` (rule ids pinned).
- Reuse: the R-05/R-52/R-62 helpers and `page.press`; `FIXTURE`-style constants (`NEEDS = '#/cockpit?fx=needs'`).

**T-6 Skeleton, PR 2** — `pr: 2`, wave 2, S, story session. Start after: T-5b.
- Files: `src/needs.ts`, `src/needsAdapters.ts`, `src/snooze.ts` (types, frozen tables with fallback rows, throwing bodies), `src/needsFixture.ts` (the data, complete), `src/counters.ts` (stubs), `src/route.ts` (`fx` type and `closeTo` stub), `src/needsSource.tsx` and `screens/NeedsYou.tsx` (stubs that render nothing), probe: every old page still loads with the stubs (the ST-203 T-12 probe).
- Reuse: archi section 3 types verbatim; the own-key lookup pattern of `registers.ts` (`Object.hasOwn` on a frozen table).

**T-7 Pure logic green** — `pr: 2`, wave 2, M, fresh coder (Haiku). Start after: T-6.
- Rules: N-01..N-20, N-28, N-29, N-46, N-49, N-50, N-57, N-59, N-80, N-82 (`summaryReading`, `emptyView`, `returnPlan` in `needs.ts`; both pure, no clock, no storage, no `history`).
- Files: `src/needs.ts`, `src/needsAdapters.ts`, `src/counters.ts`.
- Reuse: `registerOf` for statement marks (not needed in the pure layer; gist is data), `isDeferred`/`deferredLine` (`card.ts`) for `fromCard`, `age` (`frame.ts`), `inScope` (`scope.ts`) for the scope filter (applied in the provider, not in `composeAsks`), `needsEntries` output shape for `fromPlan`.
- Do not: read the clock, storage or the network in any of these files.

**T-8 Snooze, provider, route, count wiring, retirement of helpers** — `pr: 2`, wave 2, M, fresh coder (Sonnet: hooks, announcement diff and prune-per-source need judgment, DA O-23). Start after: T-7.
- Rules: N-21..N-26, N-60 (partly), N-61..N-63; UX fold-in: the fixture controls `Simulate: analysis unavailable (PR #41)` (`k10`), `Simulate: complete analysis, no decision, unexplained lines (PR #42)` (`k11`, 12 lines) and `Simulate: sources read late` (`FIXTURE_LATE_MS` 600) and the `window.__needsFx.bump` accessor (both on `fx=needs` only, labelled, sending nothing), and saving `{id, source, version, verb}` into `history.state` before a verb navigates away (N-82..N-84).
- Files: `src/snooze.ts`, `src/needsSource.tsx` (reads the old Cockpit did, source status, announcements through `newAsks` and `useAnnounce`, snooze state, `fx` switch), `src/route.ts` (`fx`, `closeTo`, title), `src/cockpit.ts` (reduced), `shell.tsx` (`NeedsBadge` in `Places`, `StatusLine` fixture flag), `App.tsx` (`NeedsProvider`, `needs: <NeedsYou />`, fixture flag), `screens/Panel.tsx` (`close = go(closeTo(route))`).
- Reuse: the `useStories`, `useProjects`, `useRead`, `toQuestions`, `QLIST` code of `Cockpit.tsx` (moved, not rewritten); `useAnnounce`; the `LevelCount` visual (reuse `levelSplit` for the pill split inside `NeedsBadge`).

**T-9 The screen** — `pr: 2`, wave 2, M, fresh coder (Sonnet: layout and focus judgment). Start after: T-8.
- Rules: N-27, N-30..N-37, N-39, N-40, N-47, N-48, N-51..N-56, N-58, N-60 (render side), N-45 untouched; N-81, N-83, N-84 (`data-presentation` values `unavailable`, `analysis-unavailable`, `unexplained-remainder`, `unknown-rationale`, `open-elsewhere`, and `[data-residue-count]` in the expansion of `k11`; `data-focus-key` on row title and verbs; the restore effect applies `returnPlan` once when its source reads and never after a touch). Does **not** edit `Frame.tsx` (ST-205 owns the keyed-focus and settle-gate fix there; see N-82).
- Files: `screens/NeedsYou.tsx`, `index.css`, delete `screens/Cockpit.tsx`.
- Reuse: `Statement`, `Rune`, `Moment` (`marks.tsx`), `stepFocus` (`roving.ts`, from PR 1), `Empty`, `Loading`, `Button`, `Panel`, `useAnnounce`, the band and row rules of `index.css` roles (`--rule`, hairlines; no card edge on lists), `min-h-11`, 13 px floor.
- Brief: the DOM contract of the specs ("Conventions") is exact; each of the five verbs is a link or a button with `data-verb`; no `post`, `pilot`, `read`, `fetch` import (N-71 guard applies from PR 3 but holds now).

**T-10 PR 2 render rules green, evidence, review** — `pr: 2`, wave 2, M, lead. Start after: T-9.
- Run `npm run render` (all N rules and ST-203's; **N-83 in its four variants** at 1440 and 390, recorded in the PR body, and the five presentations of N-81 screenshotted), screenshots at 1440 and 390 in g3, g1, g2 (default, one expanded, one snoozed); **measure** the engine calls of one page load on `#/review` and `#/cockpit` before and after the provider with the `observe` hook of `api.ts` and put both in the PR body (Am-10); phase 8 review (`07_review.md` "PR 2"), hand-off list for C.3 to C.6 (route and `App.tsx` rules, `useNeeds()` is the one count source, the fixture is deleted in PR 4), `state.json`.

### PR 3: wiring to A (wave 3, S)

**T-11 Bind A's conditions** — `pr: 3`, wave 3, S. **Waits: S-A3** (blocking view merged). Start after: PR 2 merged; S-A3 merged and its golden sample captured from its own tests.
- Rules: N-67 (`[W]`), N-04..N-06 re-run on the sample.
- Files: `src/needsAdapters.ts` (`fromCondition` field names checked against the sample), `src/needsSource.tsx` (read `agents.chantier.list` for the scope's repos, flip `conditions` to `read`/`failed`), `src/needsAdapters.test.ts` (the sample as a literal), `src/needsFixture.ts` (regenerated from the sample's shapes).
- Reuse: `useLastRead`/`useRead` of `store.tsx`, `list`/`str` of `api.ts`, `catalogueOf`/`can` to grey the source when the action is absent.
- **First step:** diff the sample against `04-architecture.md` §6 and `08-contracts.md`; any difference is reported to the orchestrator (stop 3), not fixed. In particular: the row must carry the work item's PR (repo and number), without which the dedupe of N-18 cannot be keyed (DA O-5); if it does not, that is a stop 3 and a request to A.

**T-12 Bind unrouted and delivery facts** — `pr: 3`, wave 3, S. **Waits: S-A6** (delivery of B's requests, `unrouted`, `request_open`, `delivery_failed`). Start after: PR 2 merged; T-11 (shared provider lines).
- Rules: N-68 (`[W]`), N-57, N-58 re-run on the sample.
- Files: `src/needsAdapters.ts` (`fromUnrouted`), `src/needsSource.tsx`, tests and fixture as T-11.

**T-13 Served verbs and the one write path** — `pr: 3`, wave 3, S. **Waits: S-A3 and S-A6** (the descriptor `allowed actions` with `expects`, and the notes schema). Start after: T-11, T-12.
- Rules: N-69, N-70 (`[U]`, red first, story session), N-71 (`[F]`), N-72 (`[W]`, border review).
- Files: `src/pilotWrites.ts` (+ `.test.ts`), `screens/NeedsYou.tsx` (render served verbs, a note field only for `takesNote`), `src/needsSource.tsx` (`sendVerb` through `store.runInWindow`).
- Reuse: `store.runInWindow` and its presence-window flow (`presence.ts` untouched), `isPresenceLost` and `setOnPresenceLost` (`api.ts`), `outcomeLine` (`card.ts`) for the refusal sentence style.
- Not touched: `Panel.tsx`'s `Bar`, `api.ts`, `presence.ts`, any Rust. **Independent review** (execution.md): the reviewer reads `04-architecture.md` §6 and S4 steps 1, 4, 7, not the summary.

### PR 4: wiring to B and close-out (wave 3, S)

**T-14 Bind B's review summary** — `pr: 4`, wave 3, S. **Waits: B.3** (`review_summary`, `outstanding_rejections`). Start after: PR 2 merged; B.3 merged with its golden sample.
- Rules: N-73, N-74, N-75 (`[W]`), N-17, N-18, N-59 re-run on the sample.
- Files: `src/needsAdapters.ts` (`fromSummary` against the sample, with A's conditions as context), `src/needsSource.tsx` (one summary read per open PR of `prs.list` in scope, `summaries` status per N-74), tests, fixture regenerated.
- Reuse: `usePrLists` (`store.tsx`) for the open PRs, `reviewRows` filtering, `list`/`str` of `api.ts`.

**T-15 The PR wake and polling** — `pr: 4`, wave 3, S. **Waits: B.3** (`diff.version`). Start after: T-14.
- Rules: N-76 (`[U]`, red first), N-77 (`[W]`).
- Files: `src/needsAdapters.ts` (`version` of a PR ask), `src/needsSource.tsx` (poll `diff.version` at the store's pace like `prs.version`; re-read one PR's summary on change), tests.
- Reuse: the `prs.version` polling in `snapshot.ts`/`store.tsx` (same cadence constant `POLL_MS`).

**T-16 S4 restart demonstration and close-out** — `pr: 4`, wave 3, S, lead with the pilot. **Waits: S-A3, S-A6, B.3, and PR 3 merged.** Start after: T-13, T-15.
- Rules: N-78 (journey, now with steps 7 and 8: the source round trip and the head moved while away, on real engines), N-79 (evidence); N-45's call-site check with real keys (setting off: `f` and `j` do nothing).
- Files: delete `src/needsFixture.ts`, the `fx` key of `route.ts`, the fixture controls and their rules (the labelled fixture is gone: every row is real); `state.json` phases closed; hand-off notes.
- The pilot runs the S4 acceptance 1 checklist (specs N-78) on a scratch repository with the real engines; the report records what they understood and what they had to reopen (RC-M spirit, not scored).

**UX review fold-in (no new task, no new PR).** "Residue" is B's unexplained remainder (RB-R3), read from B-X5 `lines` only; F-05 of the specs holds the open question for B. T-5/T-5b/T-7 cover `summaryReading` and `emptyView` (kind `openElsewhere`), T-8 the fixture controls for `k10`, `k11`, T-9 the five `data-presentation` values, T-10 five screenshots. AC-18 and AC-19 ride on T-5, T-5b, T-7, T-8, T-9, T-10 and T-16 as listed above. `Open` still goes to existing screens in PR 2, so N-83 proves the Needs you side of the trip; the document side (a document reopened at its old revision) is ST-204's KN-79..KN-81. `Frame.tsx` stays ST-205's (T-21).

## Dependencies and order

```
PR 1: T-1 -> T-2 -> T-3 -> T-4 -> merge
PR 2: [PR 1 merged] T-5 -> T-5b -> T-6 -> T-7 -> T-8 -> T-9 -> T-10 -> merge
PR 3: [PR 2] + [S-A3] T-11 -> [S-A6] T-12 -> T-13 -> merge
PR 4: [PR 2] + [B.3] T-14 -> T-15 ; [PR 3 merged + all] T-16 -> merge
```

T-5 can start while PR 1 is in review (it needs only `roving.ts`'s signature, which T-2 fixed); it cannot merge before it. T-7 and the fixture-based `[R]` rules need no engine; T-11 to T-16 are the only tasks that do.

Merge order: PR 1, PR 2, then PR 3 and PR 4 in the order their engine units land (A's `agents_chantier.rs` order S-A1 → ... → S-A6 does not affect C files, but the C wiring merges after the engine unit it reads). Merge commit, never squash; `main` merged into the branch first; `anvil diff summarize` before push; the orchestrator merges. Downstream: C.3, C.5, C.6 start their routes after PR 2 merges (the shared-file rule).

## Local checks (each PR, on `crates/web/ui`)

`npm test`, `npx tsc --noEmit`, `npm run build`, `npm run render` (Chrome via `CHROME_BIN` or the macOS path), and `make ui` and `make ui-render` (the Makefile targets that run the same). No Rust crate is touched, so no `cargo` run. No `scripts/build-ui.sh` (its `npm ci` and served-copy side effects are not needed; ST-203 O-12). `git diff --name-only origin/main..HEAD` is checked against `zones.toml` before each push (no Full-zone file, no dependency file).

## Pilot stops

None of the five mandatory stops is expected (see `01_story.md`). One batch of **thirteen arbitrations** (A-1 to A-13 in `05_da_review.md`) is asked with the plan batch so that no task waits mid-story; A-1 to A-4, A-6, A-7 and A-12 gate PR 2's tasks T-5 to T-9, the others gate only the wiring, the age of PR asks or the wording. If a wiring task finds a contract mismatch it stops (stop 3) and asks.

## Effort and delivery (for `state.json` `plan`)

About 10 agent-sessions: PR 1 about 2 (T-1/T-2 one story session, T-3 one coder, T-4 short), PR 2 about 5 (T-5/T-5b/T-6 one story session, T-7 one coder, T-8 one Sonnet coder, T-9 one Sonnet coder, T-10 lead), PR 3 about 2, PR 4 about 2 (plus the demonstration with the pilot). Human estimate 2 to 3 days, divided by 3 (`feedback_estimations_agents`): about a day for PR 1 and PR 2, then the time the engine units take to land. **Bottleneck:** the wiring dependencies (S-A3, S-A6, B.3 sit on the critical path), then the render rules (Chrome), then the arbitrations. Code volume is not the limit.
