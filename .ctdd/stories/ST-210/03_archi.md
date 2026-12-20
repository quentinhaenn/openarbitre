# ST-210 — Architecture (phase 3): C.2 Needs you

Inputs: `01_story.md`, `02_specs.md` (N-01 to N-79), `03-requirements.md` RC-W, `04-information-architecture.md` "Needs you", `08-contracts.md`, `cycle/04-architecture.md` §6, the UI as it stands on `main` after ST-203 (`crates/web/ui/src`, `render/`). This file decides **how**, never **what**: anything that is a scope, navigation, contract or dependency decision is an arbitration in `05_da_review.md` and the design assumes its recommendation until answered.

No Rust, no new npm dependency, no `docs/contract/`, no authorization, presence or executor code. Everything is `Gen` (`zones.toml`).

## 1. Reality check (what exists today, verified in the code)

- **Needs you = Cockpit.** `PLACE_OF.cockpit = 'needs'`, `PLACE_ENTRY.needs = 'cockpit'`, `App.tsx` renders `<Cockpit />` for page `cockpit`. `PAGE_TITLE.cockpit = 'Cockpit'`.
- **Cockpit** (`screens/Cockpit.tsx`, 136 lines) composes the queue in the component from three real reads: `store.cards` (`agents.gesture.list` + one `show` each, `loadCards`), `anvil.kg.question.list` (state `open`), and plan reviews (`needsEntries` over `useStories`), through `cockpit.ts` `needsQueue` (critical gestures, other gestures, plans, questions; scope-filtered by `inScope`). It also renders four cards: open PRs (`useReviewCounts`), Agents running (`sessionsRunning`), Today's capacity (`plan.capacity.*`) and Next 3 slots (`plan.day.timeline`), and the gesture request panel `<Panel id={route.g} />`.
- **The request panel** (`screens/Panel.tsx`, a `Sheet`) is the only surface of the gesture writes (`Bar`: go, send back, done, choose, withdraw, defer through `store.act`, with the Touch ID window, critical-target confirmation and the fingerprint seen). Its `close` is `go({ page: 'cockpit' })`, which drops project and selection.
- **The count in the rail** is `LevelCount critical={cards.filter(c => c.critical).length} total={cards.length}` in `shell.tsx` `Places`: requests only, not plans or questions. The heading says `Needs you · queue.length`: a different number (the "one count" gap, RC-W6).
- **Not merged, so fixture only:** A's blocking view (`agents.chantier.list`/`show` with `blocking`, `unrouted`: S-A3, S-A6), B's `review_summary`, `outstanding_rejections`, `diff.version`, `merge_verdict` (B.3). `pilotWrites.ts` does not exist. `Agenda.tsx` imports `toCapacity`, `capacitySetInput`, `todayIso` from `cockpit.ts`, so `cockpit.ts` cannot be deleted. Capacity is already editable in Agenda.
- **Single-key shortcuts that exist:** `isCaptureKey` (F, `App.tsx` `TopBar`) and `inboxStep` (`screens/Inbox.tsx`: j k x space s b d a). `theme.ts` shows the local-preference pattern (`pref`/`setPref` over an injected `Storage`).
- **Existing helpers to reuse (not re-implement):** `age` (`motion.ts`, via `frame.ts`), `stillOf('new-ask')` (the `new` word under 600 s), `Statement`, `Rune`, `Moment` (`marks.tsx`), `registerOf`, `useAnnounce` and the single live region (`shell.tsx`), `moveCur` (`inbox.ts`), `isDeferred` and `deferredLine` (`card.ts`), `toCard`, `toQuestions`, `needsEntries`, `inScope`, `levelSplit` (`levels.ts`), `store.run` / `store.runInWindow` (`store.tsx`), `Empty`, `Loading`, `Button` (`ui.tsx`), the `Fixture data` status-line word (`shell.tsx` `StatusLine`), `render/rules.mjs` helpers (`open`, `fail`, `eq`, `shoot`, `HELPERS`).

## 2. Module map

Legend: **A** created, **M** modified, **D** deleted. P = pure (`.ts`, no DOM; `node --test` imports it; `.tsx` cannot be loaded by `node --test`). I = impure. PR = which PR owns it (section 11).

### Pure modules (P), under `crates/web/ui/src/`

| File | | PR | Content |
|---|---|---|---|
| `roving.ts` | A | 1 | `stepFocus(key, cur, n, wrap)` (N-38). Imports `moveCur` from `inbox.ts`. |
| `shortcuts.ts` | A | 1 | `shortcutsOn`, `setShortcuts` (over an injected `Storage`, the `theme.ts` pattern), `captureKey`, `inboxKey` (N-41 to N-44). Imports `isCaptureKey`, `inboxStep`. |
| `needs.ts` | A | 2 | Types `Ask`, `Verb`, `Owner`, `Band`, `Source`, `Status`, `Composed`; `KINDS`, `kindMark`, `parseOwner`, `bandOf`, `reasonLine`, `ageLine`, `orderAsks`, `composeAsks`, `newAsks`, `emptyState`, `statusNote` (N-01 to N-20, N-46 to N-50). The only place that knows the bands and the order. |
| `needsAdapters.ts` | A | 2 | `fromCard`, `fromQuestion`, `fromPlan` (real, PR 2); `fromCondition`, `fromUnrouted`, `fromSummary` (typed from `08-contracts.md`, run on the fixture in PR 2, bound to reads in PR 3 and PR 4). Each is `(source row, context) -> Ask[]`. `blocksOf` (N-20). |
| `snooze.ts` | A | 2 | `isSnoozed`, `snooze`, `unsnooze`, `pruneSnooze`, `wakesOn`, `loadSnooze`, `saveSnooze` (N-21 to N-26). Storage injected. |
| `needsFixture.ts` | A | 2 | `F-NEEDS` data and its "simulate" patches (specs "The fixture"). Written by the story session with the tests (it is data, not logic); deleted in PR 4's last task. |
| `counters.ts` | M | 2 | `needsCount`, `needsBadge` (N-28, N-29). One more section in the existing "every count" module. |
| `route.ts` | M | 2 | `fx` key; `closeTo(route)`; `PAGE_TITLE.cockpit = 'Needs you'` (N-62, N-63). Integrator-owned: edited by the story's own lead. |
| `cockpit.ts` | M | 2 | Reduced to `toCapacity`, `capacitySetInput`, `todayIso` (N-61). |
| `pilotWrites.ts` | A | 3 | `sendVerb(transport, ask, name, note?)`, `noteOk` (N-69, N-70). Pure with an injected transport (`(action, body) => Promise<Result | null>`). The one module that turns a served verb into a call. |

### Impure modules (I)

| File | | PR | Content |
|---|---|---|---|
| `needsSource.tsx` | A | 2 | `NeedsProvider` (mounted once in `App.tsx` `Shell`) and `useNeeds()`: reads, adapters, snooze state, composition, announcements; returns `{ composed, counts, partial, ready, fixture, snoozeAsk, wakeAsk }`. Switches to `needsFixture.ts` when `route.fx === 'needs'`. |
| `screens/NeedsYou.tsx` | A | 2 | The page: heading, bands, rows, expansion, Snoozed, Not yet read, fixture controls, `<Panel id={route.g} />`. Looks values up; holds no rule. |
| `screens/Cockpit.tsx` | D | 2 | Replaced. |
| `shell.tsx` | M | 1, 2 | PR 1: More menu uses `stepFocus`. PR 2: `Places` shows `NeedsBadge` (from `useNeeds()` and `needsBadge`) in place of the `LevelCount`-on-cards; `StatusLine` gets `fixture` true on `fx`. |
| `App.tsx` | M | 1, 2 | PR 1: `TopBar` uses `captureKey`. PR 2: `<NeedsProvider>` around the shell, `needs: <NeedsYou />`, `StatusLine fixture` condition. |
| `screens/Inbox.tsx` | M | 1 | Calls `inboxKey`. |
| `screens/Settings.tsx` | M | 1 | The `Single-key shortcuts` control next to Theme. |
| `screens/Panel.tsx` | M | 2 | `close` becomes `go(closeTo(route))`. One line. |
| `index.css` | M | 2 | A few role-based rules: bands, row, expansion, fixture group. No hex, no palette name (R-65). |
| `render/check.mjs` | M | 1 | Exports `serveDist`; `main` only as entry; hardening of the static server (N-65, N-66). |
| `render/rules.mjs` | M | 1, 2 | Rules `N-27`, `N-30`..`N-37`, `N-39`, `N-40`, `N-45`, `N-47`, `N-48`, `N-51`..`N-56`, `N-58`, `N-60`, `N-64`; the `PAGE_CASES` title for `cockpit` becomes `Needs you`. Story session only; thresholds as named constants. |

## 3. The model

```
Ask = {
  id, source: 'gesture' | 'question' | 'plan' | 'condition' | 'summary' | 'unrouted',
  kind: 'decide' | 'review' | 'recheck' | 'unblock' | 'plan' | 'other', condition?: string,
  title, reason?: string, owner: Owner, ownerUnknown?: boolean,
  raisedBy?: string, sinceMs?: number,
  blocks: string[], critical: boolean, mergeBlocked: boolean, mandatory: boolean,
  version?: string, deferredUntilMs?: number,
  detail: string[],                       // lower conditions A lists, in A's words
  gist: { basis: string, text: string, by?: string }[],
  consequences?: [label: string, text: string, by: string][],
  verbs: Verb[], route?: Route,
}
Verb = { name: 'open' | 'snooze' | 'unsnooze' | string, label, input?, expects?, takesNote? }   // `string` names are A's served descriptors (PR 3)
Owner = { type: 'pilot' | 'session' | 'provider' | 'system' | 'story' | 'unknown', label }
Status = 'read' | 'unread' | 'failed' | 'not_wired'
Composed = { yours, snoozed, waiting, underway, settled, partial: string[], counts }
```

- **Adapters never decide a band.** They fill `owner` and `condition`; `bandOf` decides (N-04, N-05). A band can therefore be tested without a source, and an adapter without a band.
- **`composeAsks` order of work:** collapse equal ids; drop the legacy plan duplicate when A's view is `read` (N-19); drop B's refusal part when A serves it (N-18, done inside `fromSummary` given the conditions as context, so the rule has one home: `needsAdapters.ts`); band; snooze; order `yours`; counts. It never reads the clock or storage: `now` and the snooze map are arguments.
- **Order is one comparator**, tier 1, blocks, age, id (N-09), over a precomputed key tuple (the sort never calls `bandOf`).
- **Counts are separate from composition** (`counters.ts`), so a count shown in two places is one function (RC-W6, N-30).

## 4. Data flow

```
store (cards, recent, gen) ─┐
anvil.kg.question.list ─────┤                                   needsFixture.ts  (route.fx === 'needs')
useStories → needsEntries ──┼─► adapters ─► composeAsks ─► Composed ─► needsCount ─► rail badge, heading, bar
[PR 3] chantier view, unrouted ┤        ▲   snooze map (localStorage)            └─► NeedsYou rows, bands
[PR 4] review_summary per PR ──┘        └ status per source
```

- **One provider, mounted once, above `Places`.** The rail needs the same count as the page on every route, so the composition cannot live in the screen. `NeedsProvider` performs the reads the old Cockpit did on its own page (requests are already in the store; one `question.list` read; the stories read behind `needsEntries`), keyed by `store.gen`. Cost: those two reads now happen on every page instead of one. Unmeasured; they are local reads at the store's pace. `ponytail:` if it shows, read plans and questions lazily on the rail only after the first visit to the place; the count would then say `not read`, which N-29 already words.
- **`useCalendar()` and the four right-hand cards leave with the Cockpit** (the capacity reads, `plan.day.timeline`, `useReviewCounts` on this page). `useReviewCounts` stays for the Work badge.
- **Source status** is set by the provider, not by the adapters: `gestures` is `read` when `store.loaded` and `conn === 'live'`, `unread` before, `failed` when down; `questions` from the read's result; `plans` `read` when `stories !== null`; the three A and B sources are `not_wired` until their wiring task flips them (each flip is a one-line change in the provider plus its adapter binding).
- **Pruning:** after each composition the provider calls `pruneSnooze(map, asks, status)` and writes the map back only when it changed and only for ids of sources that are `read` (a failed read must not erase a source's snoozes, N-23).
- **Frozen clock for the fixture:** the fixture composes at `FIXTURE_NOW`, a constant of `needsFixture.ts`; the live path uses `Date.now()` at each composition (ages do not tick between store changes: `ponytail:` add a minute tick if the pilot wants live ages).
- **Announcements:** the provider keeps the previous `yours` id set in a ref (`null` before the first composition), calls `newAsks`, and feeds each line to `useAnnounce()`. It never touches focus. The `Moment id="new-ask"` still word comes from `stillOf` (existing).
- **The fixture** is a pure replacement of the inputs: `useNeeds()` returns the composition of `needsFixture.ts` (plus the simulate patches held in component state). Its status is all `read`, so N-30 and N-48 are testable with the engine down. `fx` is honoured only on page `cockpit` (`parseRoute` drops it elsewhere), is never written by a place link, and the status line and a banner in the page say `Fixture data`.

## 5. The screen

`NeedsYou.tsx` renders, from `useNeeds()`:

1. `h1[data-needs-count]` (`Needs you · N`); when `fixture`, a `Fixture data: nothing here is real` line and the `Fixture controls` group.
2. Down or unreadable: the N-47 line and the `not read` lines (`statusNote`), never an empty claim (`emptyState`).
3. Bands in the order Yours, Snoozed (only when non-empty), Waiting on others, Under way, Settled today (`<details>`, closed). Rows are `li` in a `ul`.
4. A row: title button (`data-toggle`, `aria-expanded`, `aria-controls`), kind word with `Rune`, reason, meta line, `Critical` word, blocks, verbs. The title is the only toggle; arrow keys move between title buttons through `stepFocus` (a `keydown` handler on the list that acts only when `e.target.matches('[data-toggle]')`, so a caret in an input of an expansion keeps its keys, `data-toggle` elements as the roving set; no `tabindex` games: each title stays tabbable, arrows are a convenience; amended by I-12, N-85). `Open` and `Snooze` carry `aria-label="<Verb>: <title>"`; collapse uses `replace`, expand `push`.
5. The expansion: the gist through `Statement` (unknown first), consequences if present, the full reason, the `detail` lines of A, the provenance (`raisedBy`, source and revision) as plain text. It is rendered in the row's `li`, never in a dialog; `Escape` collapses.
6. `<Panel id={route.g} />` (the request panel, unchanged).

Verbs in PR 2: `open` (a link, `href` from `ask.route`, never a write), `snooze` and `unsnooze` (local), disabled with a reason when the ask has no version. Everything the pilot can do to a request (grant, send back, done, choose, defer) stays in the request panel: the row's `Open` goes to `#/cockpit?g=<id>` (arbitration A-2). In PR 3 the served descriptors add verbs for conditions, sent only through `pilotWrites.sendVerb`.

Styling uses role tokens through `index.css` (G's hairlines between rows, no card edges on lists, C-AR-1), text at or above 13 px, 44 px touch targets at 390 (`min-h-11`), no hex and no palette name in any `.tsx` (R-65 reads `zones.toml`, so the new `.tsx` files are listed there).

## 6. Route

`Route` gains `fx?: string`, driven by one generic table `FIXTURES: Partial<Record<Page, string>> = { cockpit: 'needs' }` in `route.ts` (PR 1, amended by I-8): `parseRoute` accepts `fx` only when it equals the page's entry in the table, `hashOf` writes it only then, `StatusLine fixture={r.fx !== undefined}`. ST-204, ST-205 and ST-211 each add one map entry and never touch the parsing lines; this story deletes only its own entry in the last wiring PR. `clean.ts` (pure `clean()` and `titleLine()`, N-87) also lands in PR 1 so the siblings import it without waiting for PR 2. `closeTo(r)` returns `{ ...r, g: undefined }`. `WITH_PROJECT` is unchanged (`cockpit` already keeps the project). The `sel` key (already in the grammar) holds the expanded ask; `layer` and `at` are unused on this page and ignored.

## 7. Writes (PR 3 only)

- **Why a module at all.** The breakdown names `pilotWrites.ts` as the single owner of Needs you's engine verbs. It is pure so the one rule that matters (a verb not served is not callable; a stale refusal is shown, never retried) is a unit test, not a click.
- **Transport** is `store.runInWindow(action, input, why)` (opens the Touch ID window first) for verbs that change a work item, `store.run` for none. C never reads `X-Anvil-Presence`, never calls `api.ts` `pilot()` itself, never builds an action name: the served descriptor carries `name`, `input` and `expects`; C adds `note` only when `takesNote`.
- **Refusals:** `rev_stale` and the head/revision refusals come back as `{ ok: false, changed, retry: false }`; the row shows the engine's message and the verbs are re-read from the refreshed view; nothing is sent again by the page (XR-14).
- **No other write.** Snooze is `localStorage`; the `Open` verbs navigate; the request panel owns the gesture writes. `[F]` N-71 keeps the screen from importing `post`, `pilot`, `read` or `fetch`.

## 8. The shortcut gate (PR 1)

`App.tsx` `TopBar` and `screens/Inbox.tsx` read the preference once per render with a small `useShortcuts()` hook (a `useState` over `shortcutsOn(localStorage)` re-read on a `storage` event and when Settings changes it through one `CustomEvent('anvil:shortcuts')`), and call `captureKey(e, on)` and `inboxKey(e, rows, sel, cur, on)`. `Settings.tsx` renders the toggle with `aria-pressed`. The hook mirrors its state to `document.documentElement.dataset.shortcuts` (`on`/`off`), which is what N-45 observes with the engine down. The pure functions are the tested unit; the hook is eight lines. The setting does not touch `typingIn`: typing in a field never triggers a key, on or off.

## 9. Render rules

All `[R]` rules run on `#/cockpit?fx=needs` with the engine down, in the style of ST-203's `rules.mjs` (named constants for every threshold, polled waits, `page.press` for keys). They assume the runner's no-engine mode (documented in the file header, as ST-203 M-3 asked). New helpers go in the `HELPERS` block injected as `window.__t` (row ids, band texts, the live-region text). The story session writes the rules and pins the id list in `guards.test.ts`; a coder never edits them.

## 10. Retirement (PR 2)

`screens/Cockpit.tsx` deleted; `cockpit.ts` and `cockpit.test.ts` reduced; `needsQueue`, `nextSlots`, `slotsEmpty` and their tests removed (boy-scout: nothing else imports them: verified by `grep`, and `tsc` enforces it); `ST-203`'s render rules that name the Cockpit (`PAGE_CASES.cockpit.title`, R-67's `cockpit` screenshot name) are amended in the story session's red-tests commit, not by a coder. The `PR counts` card's information lives in the Work badge (`ReviewBadge`), the Agents card's in Work › Agents, capacity in Agenda; "Next 3 slots" has no home until C.7 (arbitration A-1).

## 11. PRs, order and merge

| PR | Branch | Unit | Wave | Starts after | Merges after | Size |
|---|---|---|---|---|---|---|
| 1 | `story/st-210-prelude` | shortcuts-off setting, `roving.ts`, More menu keys, runner served-headers test and hardening | 2 | plan batch | — | S |
| 2 | `story/st-210-needs-you` | the model, snooze, count, screen, fixture, retirement of the Cockpit | 2 | PR 1 merged | PR 1 | M |
| 3 | `story/st-210-wire-a` | A's conditions (reads), served verbs (`pilotWrites.ts`) | 3 | PR 2 merged; **S-A3** (T-11, T-13) | S-A3 | S |
| 5 | `story/st-210-wire-a-delivery` | `unrouted`, `request_open`, `delivery_failed` (T-12) and the close-out (T-16) | 3 | PR 3, PR 4 merged; **S-A6** (T-12) | S-A6, B.3 | S |
| 4 | `story/st-210-wire-b` | B's `review_summary`, `diff.version` wake | 3 | PR 2 merged; **B.3** (T-14, T-15) | B.3 | S |

Every PR is a draft until its local checks pass; merge commit, `main` merged into the branch first, `anvil diff summarize` before push. The orchestrator merges. A PR that finds itself over twice its size stops (stop 5).

## 11b. Amendments from the independent DA pass (2026-12-20, I-n in `05_da_review.md`)

- **PR split (I-9).** Conditions and served verbs need S-A3 (A-X1 rows are S-A1 to S-A3), so PR 3 is T-11 and T-13 and ST-211's wait on `pilotWrites.ts` ends at S-A3. `unrouted`, `request_open` and `delivery_failed` need S-A6 and go to PR 5 with the close-out (fixture removal, S4 demonstration); the PR numbers 3 and 4 that sibling plans quote keep their meaning.
- **Prelude carries the shared mechanism (I-8, I-10).** PR 1 adds `clean.ts` (+ test), the generic `FIXTURES` map, and widens the R-65 hex guard of `guards.test.ts` to every `.ctdd/stories/*/zones.toml` (one glob, shared by four stories, with a "shown to catch a bad fixture" case). PR 1's body names the `serveDist` hardening for ST-205, whose `serveDist(dist, {delay})` rebases on it.
- **Return trip owner (I-7).** The provider-side effect saves `{ id, source, version, verb, scroll }` in one `replaceState` and restores once; `nearMainScroll` reads `main.scrollTop`.
- **Reads on every page (I-16).** One provider reads summaries only for the PRs of the scope, polls `prs.version` first, re-reads only a changed PR, pauses while the tab is hidden; PR 4 measures it at 1, 10, 30 PRs.
- **Guards stated as limits (I-10).** N-71 (imports), N-45 (call sites) and N-30 (`counters.ts` only) assert on source text, which `AGENTS.md` rejects except where the text is the subject; they stay as backstops. Behavioural twins: N-30 `[R]`; for N-71 a `[U]` from PR 3 that renders `NeedsYou` with a throwing transport and asserts no call happens.
- **Panel guard (I-17).** `Panel.tsx` holds the gesture `Bar`: the lead checks on return that `git diff -U0 -- crates/web/ui/src/screens/Panel.tsx` contains only the `close` line.
- **Types after the contract (I-6).** The verb descriptor follows A-X1; the PR version is `<head>:<diff.version>:<fresh|stale>`.

## 12. Risks

1. **Contract drift in wave 3** (S-A3, S-A6, B.3 are unmerged): field names and the descriptor shape are assumed. Mitigation: adapters typed from the contract text, N-67 verifies against the merged engine's golden sample, a mismatch is a stop 3, the fixture is regenerated from the sample.
2. **The count on every page.** The provider moves two reads from one page to all pages. Mitigation above; the first measurable symptom is the rail count lagging after a store change.
3. **`App.tsx`/`route.ts` merge hazard** with C.3 to C.6: PR 2 edits both. Mitigation: PR 2 is small in them (a provider, a map row, one route key), lands before C.3 to C.6 start their routes, and says so in its body (the ST-203 hand-off rule).
4. **Render rules assume no engine** (R-46's constraint): they cannot catch a bug that only appears with real data. The rehearsal (T-16) is that check.
5. **The fixture teaches a shape that the engine then contradicts.** Mitigation: fixture derived from `08-contracts.md` text now, regenerated from golden JSON at wiring; labelled; deleted at the end.
6. **A single-key gate tested at the pure level only.** N-45's call-site guard is a text check; the rehearsal proves it with real keys (N-78 step 6).

## 13. Flags carried (decisions for the pilot, see `05_da_review.md`)

F-ARCH-1 the Cockpit cards leave (A-1). F-ARCH-2 no inline grant, send-back or choose (A-2). F-ARCH-3 the band of a working correction (A-3). F-ARCH-4 the meaning of critical for B-derived asks (A-4). F-ARCH-5 plans and memory questions cannot be snoozed in PR 2 (A-5). F-ARCH-6 `fx` in the route (A-6). F-ARCH-7 arrow keys only, the IA's letters dropped (A-7). F-ARCH-8 the note limits (A-8). F-ARCH-9 the wiring split (A-9). F-ARCH-10 Settled today is this visit only until A serves ended-today items (A-10). F-ARCH-11 the age of B-derived asks (A-11). F-ARCH-12 a project filter keeps asks whose project is unknown (A-12). F-ARCH-13 this devil's-advocate pass was run by the planning session (A-13). F-ARCH-14 `observation_unavailable` stays the engine's band (A-14). F-ARCH-15 no cited resume from Needs you (A-15).
