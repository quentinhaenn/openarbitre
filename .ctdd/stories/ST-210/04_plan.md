# Implementation plan — ST-210 (MVP C.2): Needs you

Inputs: `01_story.md`, `02_specs.md` (N-01..N-88, amended by the independent pass: Am-12..Am-17, rules tagged "amended by I-n"), `03_archi.md`, `zones.toml` (all `Gen`), `.ctdd/cadre/mvp/workshop/07-breakdown.md` C.2, `.ctdd/cadre/mvp/execution.md` (stops, delegation, border reviews). Language: English. No Rust, no `docs/contract/`, no new dependency, no `scripts/` or `.github/` change (no `ci-change` label).

Defaults assumed until the pilot answers the arbitrations of `05_da_review.md`: every recommendation (A-1 to A-15; A-14 and A-15 keep the text as written).

## Five PRs: fixtures first (wave 2), wiring last and small (wave 3)

| PR | Branch | Wave | Unit | Starts after | Waits for (engine unit) | Size |
|---|---|---|---|---|---|---|
| 1 | `story/st-210-prelude` | 2 | Shortcuts-off setting, `roving.ts`, More menu keys, runner test; **shared mechanism for the siblings: `clean.ts`, generic `FIXTURES` map, zones-wide R-65 guard** | plan batch | nothing | S |
| 2 | `story/st-210-needs-you` | 2 | Model, order, snooze, count, screen, fixture, Cockpit retired | PR 1 merged | nothing (labelled fixtures) | M |
| 3 | `story/st-210-wire-a` | 3 | A's conditions, served verbs | PR 2 merged | **S-A3** (T-11, T-13) | S |
| 4 | `story/st-210-wire-b` | 3 | B's `review_summary`, `diff.version` | PR 2 merged | **B.3** (T-14, T-15) | S |
| 5 | `story/st-210-wire-a-delivery` | 3 | `unrouted`, `request_open`, `delivery_failed`; close-out (fixture entry removed, S4 demonstration) | PR 3 and PR 4 merged | **S-A6** (T-12); all (T-16) | S |

PR 1 and PR 2 contain everything that needs neither A nor B. PRs 3, 4 are independent of each other (disjoint adapters; both touch `needsSource.tsx`'s status flips, one line each, so they merge in order of readiness and the second rebases); PR 5 is the last and closes the story. Splitting S-A6 out of PR 3 (I-9) lets the pilot's S4 value (banded conditions, served verbs) land on S-A3 and releases ST-211's wait on `pilotWrites.ts`. Each PR flips its own tasks to `done` in `state.json` inside that PR; `state.json` phases close in PR 5.

## Test-first split (AGENTS.md, `docs/decisions/tests-first-coder.md`)

- **Story session** (Sonnet) writes, per PR: the red tests (`*.test.ts`), the skeleton (signatures, frozen tables with their fail-safe rows, stub components that render nothing), the fixture data (`needsFixture.ts` is data, written with the tests), and the render rules and their thresholds in `render/rules.mjs` (named constants).
- **Fresh coder** (Haiku for mechanical tasks; Sonnet for T-9, which carries layout judgment) makes them green **without touching a test file or `rules.mjs`**; a test it finds wrong is reported, not edited.
- **Guard on return:** the dispatching session runs `git diff --name-only <start>..HEAD` and rejects any coder diff in `*.test.ts`, `render/rules.mjs`, or a file outside the task's list.
- **Wrong case tried:** per task, one deliberate break (inverted condition, wrong literal, dropped role), watched red, noted in the PR body.
- Logic stays in pure `.ts` (`node --test` strips types but cannot load `.tsx`); components look a value up. Chrome is on the same machine: a coder of a screen task runs `npm run render` (`CHROME_BIN` or the macOS path) and fixes until its `[R]` rules are green (never a rule), instead of writing blind; the lead re-runs them in T-10 (amended by I-11).
- **Owners of tests and fixtures (I-9).** In every task below, `*.test.ts`, `rules.mjs`, `needsFixture.ts` and golden-sample literals are written by the **story session** (red first); the coder never edits them. Where a wiring task lists a test or fixture file, the story session regenerates it from the golden sample and the coder greens the code (as ST-211 T-15 does).

## Tasks

`state.json` mirrors status (`todo|in_progress|done|blocked`, `note`, `at`, `started`, `pr`). All start `todo`. **Waits** names the engine unit a task needs merged; **Start after** names plan or task prerequisites. Sizes: S about 1 session, M about 2.

### PR 1: prelude (wave 2, S)

**T-1 Red tests, PR 1** — `pr: 1`, wave 2, size S, owner story session. Start after: plan batch validated. Waits: none.
- Rules: N-38, N-41..N-44 (`[U]`), N-45 (`[R]`, `[F]`), N-64 (`[R]`), N-65, N-66 (`[U]`); plus the shared mechanism (I-8, I-10): `clean.ts` cases of Am-4 and N-87 (`src/clean.test.ts`), the `FIXTURES` map cases (`route.test.ts`: `cockpit` honours `needs`, `fx=other`, `fx=` and `NEEDS` are dropped, a map entry for another page is honoured only there), and the R-65 hex guard over every `.ctdd/stories/*/zones.toml` with its "shown to catch a bad fixture" case (`guards.test.ts`).
- Files: `src/roving.test.ts`, `src/shortcuts.test.ts`, `src/clean.test.ts`, `src/renderServer.test.ts`, rules `N-45`, `N-64` in `render/rules.mjs`, `src/guards.test.ts` (pins the new rule ids and the call-site guard).
- Reuse: `moveCur` (`inbox.ts`) is imported, not copied; the `Storage` fake style of `theme.test.ts`; `findChrome`-free: `renderServer.test.ts` imports `serveDist` from `render/check.mjs`; `inbox.test.ts`'s key-event literals for `captureKey`/`inboxKey` (same `KeyEvent` shape).

**T-2 Skeleton, PR 1** — `pr: 1`, wave 2, S, story session. Start after: T-1.
- Files: `src/roving.ts`, `src/shortcuts.ts` (typed stubs; `captureKey`/`inboxKey` throw), `src/clean.ts` (stubs), `src/route.ts` (the `FIXTURES` table and the generic `fx` type, stub parsing), `render/check.mjs` (only the `export` and the entry guard, so the import in T-1's test resolves).

**T-3 Green, PR 1** — `pr: 1`, wave 2, S, fresh coder (Haiku). Start after: T-2.
- Rules: N-38, N-41..N-45, N-64..N-66, `clean`/`titleLine` and the `FIXTURES` parsing.
- Files: `src/roving.ts`, `src/shortcuts.ts`, `src/clean.ts`, `src/route.ts` (`parseRoute`/`hashOf` read the `FIXTURES` map; `StatusLine fixture={r.fx !== undefined}` in `shell.tsx`), `screens/Settings.tsx` (the control beside Theme, `aria-pressed`, the sentence of N-45), `App.tsx` `TopBar` and `screens/Inbox.tsx` (call `captureKey`/`inboxKey`; the React hook `useShortcuts()` lives in `shell.tsx`, because `shortcuts.ts` stays pure), `shell.tsx` (More menu keys through `stepFocus`, `useShortcuts`), `render/check.mjs` (hardening: `normalize(distDir) + sep` prefix, try/catch on the decode, `statSync(file).isFile()`).
- Reuse: `pref`/`setPref` shape of `theme.ts`; `typingIn`/`plain` stay inside `inbox.ts` (not exported again); `MoreMenu` in `ui.tsx` is the existing arrow-key pattern (do not copy it, use `stepFocus`).
- Not touched: `inbox.ts` logic, `isCaptureKey`, `inboxStep`, `WorkTabs` (C.5).

**T-4 PR 1 checks, review, evidence** — `pr: 1`, wave 2, S, lead. Start after: T-3.
- Hand-offs written in the PR body for the sibling plans: see "Hand-offs to sibling plans" below. Local checks (below); phase 8 review (reviewer and ponytail-review, `07_review.md` "PR 1"); the PR body names the minors it closes (More menu `role=menu` arrows, served-headers test, M-1 hardening) and says **C.5 owns the Work tabs at 44 px**.

### PR 2: Needs you on fixtures (wave 2, M)

**T-5 Red tests, PR 2 (pure)** — `pr: 2`, wave 2, S, story session. Start after: PR 1 merged (T-4). Waits: none.
- Rules: N-01..N-29, N-46, N-49, N-50, N-57, N-59, N-61, N-62, N-63, N-80, N-82, N-86, N-87, N-89 (`[U]`; N-89: ids are opaque, a pilot decision of 2026-12-21), with the amendments Am-2, Am-3, Am-4, Am-4b, Am-8, Am-9, Am-12..Am-15; the `[F]` guard of N-30. Pure only: this session stops after the pure tests (I-11: T-5, T-5b and T-6 are three commits in **two** story sessions, pure + skeleton in the first, render rules in the second).
- Files: `src/needs.test.ts`, `src/needsAdapters.test.ts`, `src/snooze.test.ts`, `src/counters.test.ts` (extended), `src/route.test.ts` (title, `closeTo`; the `FIXTURES` cases are PR 1's), `src/cockpit.test.ts` (reduced), `src/guards.test.ts` (rule ids pinned; the R-65 file list is derived from every story's `zones.toml`, PR 1).
- Reuse: `age`/`stillOf` literals of `motion.test.ts` (do not re-test them); `Card` and `Question` builders of `cards.test`-style fixtures (`card.test.ts`); `toCard`'s sample documents; the `Storage` fake; the R-05/R-52/R-62 render helpers (`txt`, live-region reader, request log).
- Hostile and boundary cases are the ones written in the specs (N-03, N-07, N-10, N-26, N-37, N-63, Am-4). Guard on `needsFixture.ts`: the order literals `[k3, k1, k5, k2, k4]`, `[k3, k7, ...]`, `[k8, k3, ...]` are asserted against the fixture, so editing the fixture breaks a test.

**T-5b Red render rules, PR 2** — `pr: 2`, wave 2, M, story session (second session, I-11). Start after: T-5.
- Rules: N-27, N-30..N-37, N-35b, N-39, N-40, N-47, N-48, N-51..N-56, N-58, N-60, N-81, N-83 (five variants, `main` scroll), N-84, N-85, N-88 (`[R]`), Am-1, Am-5, Am-7 (`[R]` side). Also: `nearMainScroll` helper; check that R-45/R-49/R-50 and the `replace(/[\s\d]+$/, '')` helpers still read the word `Needs you` with the digits-only visible badge (N-88) and amend them here if not.
- Files: `render/rules.mjs` (new rules, named constants, new `HELPERS` for row ids, band texts, live-region text and the request log; `PAGE_CASES.cockpit.title` and R-67's screenshot name amended), `src/guards.test.ts` (rule ids pinned).
- Reuse: the R-05/R-52/R-62 helpers and `page.press`; `FIXTURE`-style constants (`NEEDS = '#/cockpit?fx=needs'`).

**T-6 Skeleton, PR 2** — `pr: 2`, wave 2, S, story session. Start after: T-5b.
- Files: `src/needs.ts`, `src/needsAdapters.ts`, `src/snooze.ts` (types, frozen tables with fallback rows, throwing bodies), `src/needsFixture.ts` (the data, complete, **including** `k10`, `k11`, `Simulate: sources read late` with `FIXTURE_LATE_MS` 600 and the `window.__needsFx.bump` accessor: the story session owns them, I-11), `src/counters.ts` (stubs), `src/route.ts` (`closeTo` stub; the `FIXTURES` map is PR 1's), `src/needsSource.tsx` and `screens/NeedsYou.tsx` (stubs that render nothing), probe: every old page still loads with the stubs (the ST-203 T-12 probe).
- Reuse: archi section 3 types verbatim; the own-key lookup pattern of `registers.ts` (`Object.hasOwn` on a frozen table).

**T-7a Pure logic green, model and snooze** — `pr: 2`, wave 2, S, fresh coder (Haiku). Start after: T-6.
- Rules: N-01..N-12, N-21..N-26 (`snooze.ts` moves here from T-8, I-11), N-28, N-29, N-87 (`titleLine` consumer), counters.
- Files: `src/needs.ts` (kinds, owner, bands, order), `src/snooze.ts`, `src/counters.ts`.

**T-7b Pure logic green, composition and adapters** — `pr: 2`, wave 2, M, fresh coder (Haiku). Start after: T-7a.
- Rules: N-13..N-20 (ids with the repo, Am-14), N-46, N-49, N-50, N-57, N-59, N-80 (all of Am-12/Am-13: `summaryReading`, `emptyView`), N-82 (`returnPlan` with `scroll`), N-86 (both pure, no clock, no storage, no `history`), N-89 (ids are opaque: kind, repo, number and story from fields, never from the id).
- Files: `src/needs.ts`, `src/needsAdapters.ts`.
- Reuse: `registerOf` for statement marks (not needed in the pure layer; gist is data), `isDeferred`/`deferredLine` (`card.ts`) for `fromCard`, `age` (`frame.ts`), `inScope` (`scope.ts`) for the scope filter (applied in the provider, not in `composeAsks`), `needsEntries` output shape for `fromPlan`.
- Do not: read the clock, storage or the network in any of these files (T-7a and T-7b).

**T-8 Snooze, provider, route, count wiring, retirement of helpers** — `pr: 2`, wave 2, M, fresh coder (Sonnet: hooks, announcement diff and prune-per-source need judgment, DA O-23). Start after: T-7b.
- Rules: N-60 (partly), N-61..N-63; the provider side of the UX fold-in: saving `{id, source, version, verb, scroll}` into `history.state` in one `replaceState` before a verb navigates away and applying `returnPlan` once (restore effect: after the rows mount, `main.scrollTop`, never after a touch; N-82..N-84, Am-16). The fixture controls and `k10`/`k11` are data written by the story session in T-6 (not here, I-11); this task wires them.
- Guard on return (I-17): the lead checks `git diff -U0 -- crates/web/ui/src/screens/Panel.tsx` holds only the `close` line (the gesture `Bar` is untouched).
- Files: `src/needsSource.tsx` (reads the old Cockpit did, source status, announcements through `newAsks` and `useAnnounce`, snooze state, `fx` switch), `src/route.ts` (`closeTo`, title; no `fx` change: PR 1), `src/cockpit.ts` (reduced), `shell.tsx` (`NeedsBadge` in `Places`: visible text digits only, label in `aria-label`, N-88; the `StatusLine` flag is PR 1's), `App.tsx` (`NeedsProvider`, `needs: <NeedsYou />`, fixture flag), `screens/Panel.tsx` (`close = go(closeTo(route))`).
- Reuse: the `useStories`, `useProjects`, `useRead`, `toQuestions`, `QLIST` code of `Cockpit.tsx` (moved, not rewritten); `useAnnounce`; the `LevelCount` visual (reuse `levelSplit` for the pill split inside `NeedsBadge`).

**T-9 The screen** — `pr: 2`, wave 2, M, fresh coder (Sonnet: layout and focus judgment). Start after: T-8.
- Rules: N-27, N-30..N-37, N-39, N-40, N-47, N-48, N-51..N-56, N-58, N-60 (render side), N-45 untouched; N-81, N-83, N-84 (`data-presentation` values `unavailable`, `analysis-unavailable`, `unexplained-remainder`, `unknown-rationale`, `open-elsewhere`, and `[data-residue-count]` in the expansion of `k11`; `data-focus-key` on row title and verbs; the restore effect applies `returnPlan` once when its source reads and never after a touch). N-85 (arrow handler guarded by `matches('[data-toggle]')`, `aria-label="Open: <title>"`, collapse by `replace`), N-87 in the row. Runs `npm run render` and fixes until its rules are green, never a rule (I-11). N-85 (arrow handler guarded by `matches('[data-toggle]')`, `aria-label="Open: <title>"`, collapse by `replace`), N-87 in the row. Runs `npm run render` and fixes until its rules are green, never a rule (I-11). Does **not** edit `Frame.tsx` (ST-205 owns the keyed-focus and settle-gate fix there; see N-82).
- Files: `screens/NeedsYou.tsx`, `index.css`, delete `screens/Cockpit.tsx`.
- Reuse: `Statement`, `Rune`, `Moment` (`marks.tsx`), `stepFocus` (`roving.ts`, from PR 1), `Empty`, `Loading`, `Button`, `Panel`, `useAnnounce`, the band and row rules of `index.css` roles (`--rule`, hairlines; no card edge on lists), `min-h-11`, 13 px floor.
- Brief: the DOM contract of the specs ("Conventions") is exact; each of the five verbs is a link or a button with `data-verb`; no `post`, `pilot`, `read`, `fetch` import (N-71 guard applies from PR 3 but holds now).

**T-10 PR 2 render rules green, evidence, review** — `pr: 2`, wave 2, M, lead. Start after: T-9.
- If T-9's coder left failures it could not fix without editing a rule, a **T-9b fix round** (one Sonnet coder, brief = the failing rule ids) precedes this task; then run `npm run render` (all N rules and ST-203's; **N-83 in its four variants** at 1440 and 390, recorded in the PR body, and the five presentations of N-81 screenshotted), screenshots at 1440 and 390 in g3, g1, g2 (default, one expanded, one snoozed); **measure** the engine calls of one page load on `#/review` and `#/cockpit` before and after the provider with the `observe` hook of `api.ts` and put both in the PR body (Am-10; PR 4 repeats it with 1, 10 and 30 open PRs, I-16); phase 8 review (`07_review.md` "PR 2"), hand-off list for C.3 to C.6 (route and `App.tsx` rules, `useNeeds()` is the one count source, the fixture is deleted in PR 4), `state.json`.

### PR 3: wiring to A, conditions and served verbs (wave 3, S; PR 5 holds A's delivery facts)

**T-11 Bind A's conditions** — `pr: 3`, wave 3, S. **Waits: S-A3** (blocking view merged). Start after: PR 2 merged; S-A3 merged and its golden sample captured from its own tests.
- Rules: N-67 (`[W]`), N-04..N-06 re-run on the sample.
- Files: `src/needsAdapters.ts` (`fromCondition` field names checked against the sample), `src/needsSource.tsx` (read `agents.chantier.list` for the scope's repos, flip `conditions` to `read`/`failed`). Owner of `src/needsAdapters.test.ts` (the sample as a literal) and `src/needsFixture.ts` (regenerated from the sample's shapes): the story session, red first (I-9).
- Reuse: `useLastRead`/`useRead` of `store.tsx`, `list`/`str` of `api.ts`, `catalogueOf`/`can` to grey the source when the action is absent.
- **First step:** diff the sample against `04-architecture.md` §6 and `08-contracts.md`; any difference is reported to the orchestrator (stop 3), not fixed. The output of this step is a report file the lead reads, never a code change (I-9). The sample must hold one case per condition of §6 (`ended`, `prerequisite_abandoned`, `prerequisite_not_started`, `launch_refused` included, I-5). The output of this step is a report file the lead reads, never a code change (I-9). The sample must hold one case per condition of §6 (`ended`, `prerequisite_abandoned`, `prerequisite_not_started`, `launch_refused` included, I-5). In particular: the row carries `pr` (integer or null; **ANSWERED by A 2026-12-21, S-A3 confirms**), which with `review` or the project's repository keys the dedupe of N-18 (DA O-5); a merged S-A3 sample without `pr` is a stop 3 and a request to A, not a new ask.

**T-12 Bind unrouted and delivery facts** — `pr: 5`, wave 3, S. **Waits: S-A6** (delivery of B's requests, `unrouted`, `request_open`, `delivery_failed`). Start after: PR 3 merged (shared provider lines).
- Rules: N-68 (`[W]`), N-57, N-58 re-run on the sample.
- Files: `src/needsAdapters.ts` (`fromUnrouted`), `src/needsSource.tsx`; tests and fixture owned by the story session as T-11.

**T-13 Served verbs and the one write path** — `pr: 3`, wave 3, S. **Waits: S-A3** (the `actions [{action, label, expects}]` of A-X1 are S-A1 to S-A3; the cited-correction delivery of A-X5 is S-A6 and is not used here, A-15). Start after: T-11.
- Rules: N-69, N-70 (`[U]`, red first, story session), N-71 (`[F]` plus its behavioural twin: a `[U]` that renders `NeedsYou` with a throwing transport and asserts no call happens, I-10), N-72 (`[W]`, border review). First step: a served descriptor that requires `cites` is a stop 3 report (A-15), not code. **A answered the session verbs (2026-12-21):** `ServedVerb` gains `enabled` and `reason` and `expects` is an object (`id`, `confirm`, `chantier`, `rev`): N-69 refuses a disabled descriptor with zero calls and asks a second act for `confirm: true`; fixtures carry the five `other_actions` of the session of a `session_lost` or `observation_unavailable` row.
- Files: `src/pilotWrites.ts` (`.test.ts` by the story session), `screens/NeedsYou.tsx` (render served verbs, a note field only for a descriptor that offers one, arrow keys left to the caret, N-85), `src/needsSource.tsx` (`sendVerb` through `store.runInWindow`).
- Reuse: `store.runInWindow` and its presence-window flow (`presence.ts` untouched), `isPresenceLost` and `setOnPresenceLost` (`api.ts`), `outcomeLine` (`card.ts`) for the refusal sentence style.
- Not touched: `Panel.tsx`'s `Bar`, `api.ts`, `presence.ts`, any Rust. **Independent review** (execution.md): the reviewer reads `04-architecture.md` §6 and S4 steps 1, 4, 7, not the summary.

### PR 4: wiring to B (wave 3, S); PR 5 closes the story

**T-14 Bind B's review summary** — `pr: 4`, wave 3, S. **Waits: B.3** (`review_summary`, `outstanding_rejections`). Start after: PR 2 merged; B.3 merged with its golden sample.
- Rules: N-73, N-74, N-75 (`[W]`), N-17, N-18, N-59 re-run on the sample.
- Files: `src/needsAdapters.ts` (`fromSummary` against the sample, with A's conditions as context; the PR matched on `(repo, number)`), `src/needsSource.tsx` (one summary read per open PR of `prs.list` **in scope**, `summaries` status per N-74); tests and fixture by the story session. Brief (I-16): poll `prs.version` first, re-read only a PR whose head or `diff.version` changed, pause while the tab is hidden; the PR body records the calls of one page load at 1, 10 and 30 open PRs.
- Reuse: `usePrLists` (`store.tsx`) for the open PRs, `reviewRows` filtering, `list`/`str` of `api.ts`.

**T-15 The PR wake and polling** — `pr: 4`, wave 3, S. **Waits: B.3** (`diff.version`). Start after: T-14.
- Rules: N-76 (`[U]`, red first), N-77 (`[W]`).
- Files: `src/needsAdapters.ts` (`version` of a PR ask), `src/needsSource.tsx` (poll `diff.version` at the store's pace like `prs.version`; re-read one PR's summary on change), tests.
- Reuse: the `prs.version` polling in `snapshot.ts`/`store.tsx` (same cadence constant `POLL_MS`).

**T-16 S4 walk-through on the fixture and close-out** (was "restart demonstration": the real restart is A's, ST-216 T-18, paid on the pilot's go; removed from C) — `pr: 5`, wave 3, **XS** (was S), lead with the pilot. **Waits: S-A3, S-A6, B.3, and PR 3 and PR 4 merged.** Start after: T-12, T-13, T-15.
- Rules: N-78 (journey, now with steps 7 and 8: the source round trip and the head moved while away, on real engines), N-79 (evidence); N-45's call-site check with real keys (setting off: `f` and `j` do nothing).
- Files: delete `src/needsFixture.ts`, **only the `cockpit: 'needs'` entry of the `FIXTURES` map** (never the `fx` key or its parsing: ST-204, ST-205 and ST-211 build on it, I-8), the fixture controls and their rules (this story's labelled fixture is gone: every row is real); `state.json` phases closed in this PR; hand-off notes. Wrong case: delete the `fx` mechanism and watch ST-204/205/211's route cases fail.
- The pilot runs the S4 acceptance 1 checklist (specs N-78) on the fixture, **before** the entry is deleted, reading A's T-18 evidence JSON for the restart states (no scratch repository, no real engine, no cost, none run by C); the report records what they understood and what they had to reopen (RC-M spirit, not scored).

**UX review fold-in (no new task, no new PR).** "Residue" is B's unexplained remainder (RB-R3), read from B-X5 `lines` only; F-05 of the specs holds the open question for B. T-5/T-5b/T-7b cover `summaryReading` and `emptyView` (kind `openElsewhere`; N-80 now closes `partial`, stale and unknown-lines, I-1), T-6 the fixture controls for `k10`, `k11`, T-9 the five `data-presentation` values, T-10 five screenshots. AC-18 and AC-19 ride on T-5, T-5b, T-6, T-7a, T-7b, T-8, T-9, T-10 and T-16 as listed above. `Open` still goes to existing screens in PR 2, so N-83 proves the Needs you side of the trip; the document side (a document reopened at its old revision) is ST-204's KN-79..KN-81. `Frame.tsx` stays ST-205's (T-21).

## Dependencies and order

```
PR 1: T-1 -> T-2 -> T-3 -> T-4 -> merge
PR 2: [PR 1 merged] T-5 -> T-5b -> T-6 -> T-7a -> T-7b -> T-8 -> T-9 (-> T-9b) -> T-10 -> merge
PR 3: [PR 2] + [S-A3] T-11 -> T-13 -> merge
PR 4: [PR 2] + [B.3] T-14 -> T-15 -> merge
PR 5: [PR 3, PR 4] + [S-A6] T-12 ; then T-16 -> merge
```

T-5 can start while PR 1 is in review (it needs only `roving.ts`'s signature, which T-2 fixed); it cannot merge before it. T-7a/T-7b and the fixture-based `[R]` rules need no engine; T-11 to T-16 are the only tasks that do.

Merge order: PR 1, PR 2, then PR 3 and PR 4 in the order their engine units land, PR 5 last (A's `agents_chantier.rs` order S-A1 → ... → S-A6 does not affect C files, but the C wiring merges after the engine unit it reads). Merge commit, never squash; `main` merged into the branch first; `anvil diff summarize` before push; the orchestrator merges. Downstream: C.3, C.5, C.6 start their routes after PR 2 merges (the shared-file rule).

## Local checks (each PR, on `crates/web/ui`)

`npm test`, `npx tsc --noEmit`, `npm run build`, `npm run render` (Chrome via `CHROME_BIN` or the macOS path), and `make ui` and `make ui-render` (the Makefile targets that run the same). No Rust crate is touched, so no `cargo` run. No `scripts/build-ui.sh` (its `npm ci` and served-copy side effects are not needed; ST-203 O-12). `git diff --name-only origin/main..HEAD` is checked against `zones.toml` before each push (no Full-zone file, no dependency file).

## Pilot stops

None of the five mandatory stops is expected (see `01_story.md`). One batch of **fifteen arbitrations** (A-1 to A-15 in `05_da_review.md`) is asked with the plan batch so that no task waits mid-story; A-1 to A-4, A-6, A-7 and A-12 gate PR 2's tasks T-5 to T-9, A-15 gates T-13, A-14 only the wording of one band, the others gate only the wiring, the age of PR asks or the wording. If a wiring task finds a contract mismatch it stops (stop 3) and asks.

## Effort and delivery (for `state.json` `plan`)

About 13.5 agent-sessions (I-11, I-9; the demonstration is now a fixture walk-through): PR 1 about 3 (T-1/T-2 one story session, T-3 one coder with the shared mechanism, T-4 short), PR 2 about 8 (T-5 + T-6 one story session, T-5b a second story session, T-7a and T-7b two Haiku coders, T-8 one Sonnet coder, T-9 one Sonnet coder with render, T-9b if needed, T-10 lead), PR 3 about 2, PR 4 about 2, PR 5 about 1 (plus a short fixture walk-through with the pilot, no real engine). Human estimate 2 to 3 days, divided by 3 (`feedback_estimations_agents`): about a day to a day and a half for PR 1 and PR 2, then the time the engine units take to land. **Bottleneck:** the wiring dependencies (S-A3, S-A6, B.3 sit on the critical path), then the render rules (Chrome), then the arbitrations. Code volume is not the limit.

## Hand-offs to sibling plans (read-only here; the leads of ST-204, ST-205, ST-211 apply them)

1. **Start line moves from PR 2 to PR 1.** ST-204 (T-3), ST-205 (T-12, T-13) and ST-211 (T-1) wait for "ST-210 PR 2 merged" only to get `clean` and the `fx` widening: both now land in **ST-210 PR 1** (`clean.ts`, generic `FIXTURES` map, S). Each may start once PR 1 is merged.
2. **`fx` is a map entry, not a type edit.** Each sibling adds one entry to `FIXTURES` in `route.ts` (`knowledge: 'knowledge'`, `laws: 'law'`, the Work-item page's) and its own `route.test.ts` case; none edits `parseRoute`/`hashOf` lines. **T-16 deletes only the `cockpit` entry and `needsFixture.ts`; the `fx` key and mechanism stay.**
3. **`StatusLine fixture` and the `Places` `count` map are one-line hot spots.** PR 1 makes the flag `r.fx !== undefined`; ST-205's `laws` count entry and ST-210's `NeedsBadge` row are separate lines of the same map (ST-205 rebases on PR 2).
4. **`serveDist` is hardened in PR 1** (N-65, N-66: prefix check, decode try/catch, `isFile`). ST-205's `serveDist(dist, {delay})` and `page.type` change in `render/check.mjs` start after PR 1 is merged and keep those three checks and their test.
5. **R-65 guard reads every story's `zones.toml`** from PR 1 (one glob); siblings need no edit to `guards.test.ts` for the hex half, and each lists its new `.tsx`/`.ts` files in its own `zones.toml`.
6. **`pilotWrites.ts` lands in PR 3 at S-A3**, not S-A6: ST-211 T-15/T-16 may wait on "ST-210 PR 3 merged" as written; its start no longer depends on S-A6. The cited-correction verbs (A-X5) are not in `pilotWrites.ts` until arbitration A-15 is answered.
7. **Third consumer of `Changed since you left`** (ST-205, ST-210, ST-204): unchanged; the constant is imported from `frame.ts` once ST-205 PR 4 is on `main`, else a local constant with a `ponytail:` comment.
8. **Number scheme.** Sibling plans that quote "ST-210 PR 3" (wire A: conditions, verbs) and "PR 4" (wire B) keep their meaning; "PR 5" is new and closes the story.
