# ST-211 — Specs (phase 2): C.5 Work

Input: [`01_story.md`](01_story.md). Sources: `03-requirements.md` (RC-W7, RC-F1 to F6, RC-V3 to V5, RC-C2, RC-T1), `04-information-architecture.md` ("Work item"), `07-breakdown.md` C.5, `08-contracts.md` (A-C1, A-C2, A-C3, A-X1, A-X5), `contracts.md`, `cycle/03-requirements.md` §4 to §7 (RA-S1..S5, RA-W2, RA-C1, RA-C2), `cycle/04-architecture.md` §6 (the condition table), scenario S4 (steps 3 to 5, V9, V13, acceptance 1), the prototype `06-prototypes/fixtures.js` (`work`, `lifecycle`, `x05`), and the UI as it stands on `main` after ST-203 (`crates/web/ui/src`). This file states **what must be true**; it decides no scope, navigation or contract change (see "Flags" and the arbitrations at the end of `05_da_review.md`).

## Amendments (devil's advocate, applied before the tests; they win over the text below where they differ)

- **Am-1 A page that gates on the catalogue never renders with the engine down (D-1).** `Roadmap()` returns `Loading` while `catalogue` is null and `StoryPage` does the same, so with the engine down the pages show `Loading` for ever and the fixture could never render in the runner. `Roadmap`, `WorkItem` and `SessionsScreen` gate on `catalogue || fixture`, and without a fixture and without a read say what was not read (new **WK-57**).
- **Am-2 Authority never comes from `fenced: false` (D-7).** A holder needs all three: `attempt` equal to the item's current attempt, lifecycle `reserved` or `running`, and `fenced !== true`. A served `fenced: false` on a lower-attempt session does not make it a holder (RA-S4: fenced iff the attempt is not current). WK-14 case 7 is read that way, with the literal: attempt 3, `s-7` a2 `running` `fenced: false` is not a holder.
- **Am-3 The join key keeps the project (D-9).** `agents.chantier.list` rows carry `project` and work-item names are scoped per project, so two projects may each have `AT-10`. `joinWork` keys on `(project, lowercased name)` when both sides know the project, else on the lowercased name; when a bare name matches work items of two projects, the sessions with that name are **not attached to either**: they go to `unattached` with the reason `ambiguous: at-10 exists in two projects`. Literal (WK-30 boundary): stories `AT-10` of repos `/a` and `/b`, one session `chantier: 'AT-10'` with no project → two items, the session unattached with that reason.
- **Am-4 Orchestrators are not an anomaly (D-11).** A session with `orchestrates` set and no chantier is the project's orchestrator or the pilot's agent: it is listed in its own group `Orchestrators`, first on the page, never under `Not attached to a work item`. `unattached` keeps only a session with neither work item nor `orchestrates`. The fixture gains `s-1` (orchestrator of `atlas`, `running`, `active`, 1 min); WK-40's order is `Orchestrators`, then the seven items, then `Not attached to a work item`; WK-43 is read with `s-1` in `Orchestrators`.
- **Am-5 Fixture facts the moved code needs (D-2, D-15).** `AT-13`'s story has `store: 2` (integer level, S-A4 RG-197-24; replaces `source: 'store'`; it only means documents read from the store, waits on S-A4 PR 2; until then a fixture field only); `canReview` does not read it: the plan card of a work item at level 0 or 1 with `waiting 'plan'` and a `decision` draws the buttons too (one fixture row, level 1, asserted), `waiting: 'plan'`, `decision: 'dec-13'` (otherwise `canReview` hides the buttons and WK-55 passes on nothing); every fixture session that should show Terminal has `tool: 'claude'`, a `copy` path and an id of `[a-z0-9-]` (`attachCommand`); WK-81 first asserts at least one `Terminal` and one `[data-verb]` exist at 390 (positive control).
- **Am-6 A future time is not "just now" (D-23).** `blockingSentence` and `lastSign` given a time after `now` omit the age: `since 12:50`, not `since 12:50 (just now)`; `lastSign(-1)` stays `undefined`.
- **Am-7 Mixed time formats and a no-view item (D-10, D-13).** `at` and `since` as ISO strings and epoch seconds compare by instant (`orderItems`); an unparseable time sorts after the parseable ones. When an item has **no view** (today's engine, before S-A3) and its story is `waiting` by the engine's own word (`stateOf(s) === 'waiting'`: a plan or a phase to validate), it sits in group 1 with the sentence `Waiting for your decision` taken from the story, not from a blocking object that was not served; an item with no view and no waiting is group 3.
- **Am-8 Leaving the frame, and the header budget (D-3, D-27).** WK-54 gains a desktop leg: at 1440 with the frame open, the `Roadmap` tab has `aria-current="page"` and `href` `#/roadmap` (the tab leaves the item; it does not carry `fx`, A-7). WK-50 gains: the frame header at 390 is at most `HEADER_MAX_PX` (R-64's constant, not loosened) in `s4-v9` and `s4-3`. **Fallback superseded by Am-11 (I-1): the verbs are never in the header.**
- **Am-9 One gesture, one control (D-28).** From PR 4, the plan card's `Approve: next step` and `Request changes` and the verdict controls of `PhaseReview` are the **same gestures** as the served `validate`, `resume`, `back-<q>` verbs. The frame does not draw a served verb twice: while a plan card is shown for the item, a served `validate` or `resume` enables the matching card button (its own note field and call stay, A-11) and is not drawn in the verb bar; a card button whose verb is not served is disabled with `not offered for this state` (A-X1: no client-side action list). Before S-A3 the card behaves as today. New **WK-58 [U]**: `cardVerbs(served)` returns `{approve: boolean, changes: boolean}` and `verbBarOf(served, planShown)` removes `validate` and `resume` from the bar only when `planShown`.
- **Am-10 Observation time of the reads (O-1 of C.2, D-26).** T-6 and T-16 record, with the `observe` hook of `api.ts`, the engine calls of one page load on `#/roadmap` and `#/agents` before and after `useWork`, in the PR body.

**Folded from the independent pass (`05_da_review.md` "Independent DA pass" and its disposition; rule ids stable, new rules appended; they win over the text below where they differ).**

- **Am-11 The header budget: verbs never sit in the frame header (I-1; supersedes the fallback of Am-8).** The frame header keeps its one action, the frame's own Talk button, at its shipped 32 px; `Frame.tsx` gets no edit beyond `toList` (WK-05). The served verbs render in layer 1's `verbs` section (`[data-section="verbs"]`), at 44 px (WK-81). Talk at 44 px is **owed** like the layer links (A-13): the PR body says so in one line and arbitration A-14 asks whether the pilot wants it as its own `Frame.tsx` PR, owned by the C.1 integrator, re-measuring `HEADER_MAX_PX` and sequenced with ST-205's focus-key edit of the same file. Measured at T-8 (a 20-line probe: header height at 390 with the longest fixture title, `AT-12 · Grace period after a link expires`, and one 32 px Talk), not at T-12.
- **Am-12 One verb shape, one sender, owned by ST-210 (I-2, I-4).** The served descriptor is what A-X1 types, `{action, label, expects: {rev, digest?}}`; `name`, `input`, `takes_note`, `disabled` are **optional and unverified** (F-03, Q-2, A-10). The type `ServedVerb` and `sendVerb(transport, verbs: ServedVerb[], action: string, note?)` live in ST-210's `pilotWrites.ts` and are keyed by the verb id `action`, taking a descriptor list and not an `Ask` (ST-210 applies this to its N-69; hand-off in its plan). ST-211 builds its `ServedVerb[]` with `toServed` and passes `item.verbs`; it adds no second sender. The call is `name` when served; for the served ids that are W events (`validate`, `resume`) `toServed` completes the descriptor from the existing `OPTION` and `decideInput` of `progress.ts` (an adapter for ids A served, never an action list: C adds no verb, WK-23). Any other served id without `name` is shown with its label, disabled, with the reason `the server did not say how to send this` (never dropped). The ask to A to serve `name`, `input`, `takes_note`, `disabled`, `confirm` (and `fenced` per session, Q-1) goes to S-A3's plan through the orchestrator.
- **Am-13 Two sender classes (I-5).** A served verb goes through `store.runInWindow`, which opens the Touch ID window itself and sends nothing when the pilot declines or a call is already in flight (`null`). So **`verbState` has no window clause** for served verbs (WK-60 amended); the moved plan-card and phase-verdict buttons keep today's disabled-until-open pattern through `decide`/`run`, unchanged code. A `null` answer reads `Nothing was sent.`, `retry: false` (WK-65).
- **Am-14 Moved pieces are pieces, with props (I-6).** Cutting `PlanReview` into pieces changes props and hooks (state shared across pieces: `note`, `project`, `hasOrchestrator`, `msg`, `counts`, `filter`, the `setSelection` effect); the move is therefore reviewed with `git diff --color-moved=dimmed-zebra` and a table of every hoisted prop in the PR body, and the **calls are proved by pure builders** (WK-59), not by a disabled-button render. The drafts of the note fields live in `WorkItem`, above the layers (WK-76).
- **Am-15 Verdicts in the Gist (I-7; amends the content of arbitration A-3).** `PhaseReview` is cut into `PhaseDocuments` (layer 4, `documents`) and `PhaseVerdict` (layer 1, new section `verdict`, beside the plan card): the pilot's main action for a repository story is one tap, not three. One read hook (`usePhaseReview`) is called by `WorkItem` and its result passed to both, so the documents are read once.
- **Am-16 A final item fences every session (I-8).** `authority(attempt, sessions, final)`: RA-S4 says fenced iff the attempt is not current **or the work item is final** (WK-14 case 9).
- **Am-17 The scenario's first gesture is rendered (I-9).** S4 step 3 has two states: the tool list unreadable (`observation_unavailable`, session still `running`, `declare_lost` offered after 5 min, RA-S5) and then `lost`. The fixture gains snapshot `s4-2` (seven snapshots); WK-75.
- **Am-18 Where verbs live on the Agents tab (I-13).** Served verbs are the work item's, drawn in the group head (WK-48); a session row keeps `Terminal` and, only when its item does not serve `stop_session`, today's `Stop` (A-10). The group `h2` is a link to the work item.
- **Am-19 Refusal words for the S-A1 ids and a destructive confirmation (I-14).** WK-61 gains rows for `phase_changed`, `phase_waiting`, `pr_patch_changed`, `patch_unchanged`, `confirmation_required`; WK-66 states the confirmation rule (arbitration A-15 decides what C adds when A serves no `confirm`).
- **Am-20 One clock per snapshot (I-16).** Each snapshot carries its own `now` (WK-71 and WK-73 below); `useWork` passes it. `FIXTURE_NOW` stays the clock of the Agents page and of `s4-1`.
- **Am-21 Hostile and boundary literals (I-18, I-19).** Added to WK-22 and WK-30; the tier badge of the What's-left cards (`tierLabel`) is kept as today (WK-56); the Epics/Gantt tab choice of the Roadmap is local state and is reset on return from an item, said in the PR (no rule); every new action string is a named constant, as `Story.tsx` does, because `inputs.test.ts` scans literals.

## Conventions

- **Test layers.** `[U]` pure `node --test` on a `.ts` module, no DOM. `[F]` `node --test` that reads files (a guard). `[R]` render check: scripted headless Chrome over DevTools (C-AR-17) against the built UI served by the runner **with the engine down** (the store reads `down`; ST-203 review M-3), viewports 1440x900 and 390x844, three treatments. `[X]` wiring check against the merged engine's real JSON (PR 3, PR 4, T-16 only; a golden sample captured from the engine's own tests is the offline form).
- **Literal values.** Expected values are written out. A rule's "boundary" and "hostile" lines are cases the test must contain. Ages are `age(secs)` words (`motion.ts`: `just now` under 120 s, `18 min ago`, `2 h ago`, `1 d ago`).
- **Frozen clock.** The fixture composes at `FIXTURE_NOW` = 18 December 2026, 12:36 local (each snapshot may carry its own later `now`, Am-20); every `since`, `at` and `last sign` is relative to it, and the page passes that `now` to every function that formats an age (so `[R]` rules read exact strings, never patterns).
- **C presents, A decides.** No function here computes a state, an owner, a band or an action: it looks a served word up, formats a served time, or compares two served numbers where the rule says so. A value that A does not serve is **absent on screen**, never defaulted to a plausible one (RC-W7, XR-13, A-X1).
- **Text from an engine or an agent is data.** Every served string passes `clean` (ST-210 Am-4: removes C0 and C1 controls, DEL and the bidirectional overrides and isolates) and is rendered as a text node only (no `dangerouslySetInnerHTML`, no `href` built from text).
- **DOM contract for render checks** (names fixed here so skeleton and tests agree): Work tab strip `nav[aria-label="Work"]`; Agents page root `[data-agents]`; groups `section[data-item="<id>"]` with `h2`; session rows `li[data-session="<id>"]` with `[data-lifecycle]`, `[data-observed]`, `[data-lastsign]`, `[data-attempt]`, `[data-authority]`; the unattached group `section[data-unattached]`; the not-read line `[data-not-read]`; served verbs `[data-verb="<action>"]`; the work-item frame is C.1b's `[data-frame][data-layer]`; sections `[data-section="<id>"]`; the blocking line `[data-blocking]` (children `[data-lead]`, `[data-owner]`, `[data-since]`, `[data-also]`); the fixture group `[role=group][aria-label="Fixture snapshots"]` with `button[data-snap="s4-1|s4-3|s4-4|s4-v9|s4-v13|s4-late"]`.
- **Rule ids** `WK-nn` are unique across the story; the trace table at the end gives layer, RC id, scenario step and task.

## Assumptions about A's merged shapes (F-01..F-06; checked at the first step of each wiring task, a difference is stop 3)

- **F-01 session row** (S-A2): `agents.session.list` rows gain `lifecycle` (`reserved|running|ended|lost|released`), `attempt` (integer ≥ 1), `observation` (`active|waiting_permission|inactive|unknown`), `observation_unavailable_since`, optionally `end_reason` (`stopped|not_found`), `fenced` (boolean) and `last_sign_secs`. Rows keep `state`, `shown`, `silent_secs` unless Q-5 says otherwise.
- **F-02 work-item view** (S-A3): `agents.chantier.list` and `show` carry per work item `attempt`, `blocking {condition, owner, since, detail}`, `last_transition {rev, kind, phase, by, at}`, `actions`, `other_actions`, and the PR locator in `review` (as today). `condition` is one of A's RA-W2 ids; `ended` variants may arrive as `outside_cycle` and `abandoned`. `detail` is a list of condition ids (a string or `{condition}`).
- **F-03 verb descriptor** (amended by I-2, I-4): each entry of `actions` and `other_actions` is what A-X1 types, `{action, label, expects: {rev, digest?}}`. `name` (the engine action), `input`, `takes_note`, `disabled` and `confirm` are **not promised by A** (open questions Q-2, A-10); `toServed` reads them when present, and completes only the W events `validate` and `resume` from `progress.ts` (Am-12). A descriptor with neither a served `name` nor that completion cannot be sent.
- **F-04 time**: `since`, `at` are ISO-8601 strings or epoch seconds; anything else is "unknown".
- **F-05 refused events** (S4 step 5): `show.history` lists a refused late answer as an entry `{kind: 'refused', note: 'session_fenced', by: 's-7', at}` (an invented kind: nothing in S4 says A's history holds it; B's log does not, S4 acceptance 2); if A does not serve it, step 5 reads "not shown" (Q-6).
- **F-06 owner strings**: `pilot`, `session <id>`, `system`, `provider`, `story <id>` (A 04 §6); anything else is shown verbatim.

## The fixture `F-WORK` (labelled, kept as a test fixture, A-7)

Pre-baked **A-shaped documents** per snapshot; the page switches between them and computes nothing (no C-side state machine: "nobody bends the state machine"). Synthetic project `atlas`; ids as S4. Session times are `last sign` ages before `FIXTURE_NOW`.

**Default snapshot `s4-1`** (S4 after step 1; seven work items, one unattached session):

| Item | Title | Phase, attempt | PR (`review`) | Blocking: condition, owner, since | Sessions | Served verbs | Last transition (at) |
|---|---|---|---|---|---|---|---|
| `AT-10` | Share access for admins | Code, a2 | `atlas#33` | `rejection_outstanding`, `pilot`, 12:10, detail `[]` | `s-7` coder a2 `running`, observed `active`, last sign 3 min | other: `stop_session` "Stop the session" | `resumed` 11:40 |
| `AT-11` | Download receipts | Code, a1 | `atlas#34` | `working`, `session s-4`, 12:20 | `s-4` coder a1 `running`, `active`, 6 min | other: `stop_session` | `submitted` 11:58 |
| `AT-12` | Grace period after a link expires | Specs, a1 | none | `working`, `session s-9`, 12:15 | `s-9` spec-writer a1 `running`, `waiting_permission`, 11 min | other: `stop_session` | `created` 11:45 |
| `AT-13` | Bulk download of a share | Plan, a1, plan waiting | none | `waiting_pilot`, `pilot`, 12:11 | none | `validate` "Approve the plan", `resume` "Send it back", `abandon` "Abandon" | `submitted` 12:11 |
| `AT-8` | Upload limit for large documents | Code, a1 | `atlas#29` | `limit_until`, `provider`, 09:30 | `s-3` coder a1 `running`, `inactive`, 40 min | none | `submitted` 09:30 |
| `AT-14` | Staging uploads | Code, a9 | none | `launch_refused`, `pilot`, 12:00, detail `[]` | none | `resume` "Resume with a higher cap", `abandon` | `resumed` 12:00 |
| `AT-7` | Rename share to link in the UI | Review, a1, `ended` | `atlas#27` | `ended`, none, 10:12 | none | none | `ended` 10:12 |

Unattached in `s4-1`: `s-12` inbox-triager, `running`, `active`, 1 min, chantier `''`; `s-13` coder, `running`, `active`, 2 min, chantier `at-77` (no such work item). Stories (`agents.progress.list` shape, with `store` 0/1/2 and no `source`; `AT-8` is a hand-run story: a row with no `store` key (no level, no `repo`), read through `repo_rows` under P-7 (a); level 0 is reserved for a legacy work item in flight at the cutover) exist for `AT-10`, `AT-11`, `AT-12`, `AT-13` (plan waiting, 4 planned tasks), `AT-8`, `AT-14`, `AT-7`; `AT-10` has tasks `T-1..T-3` done and a history of three entries (`created` 10:02, `submitted` 11:20, `resumed` 11:40).

**Snapshots of AT-10** (the others are unchanged from `s4-1`); every one is the document A's view would serve at that step of S4:

| Snapshot | S4 | AT-10 attempt | Sessions of AT-10 | Blocking (condition, owner, detail) | Served verbs |
|---|---|---|---|---|---|
| `s4-1` | step 1 | a2 | `s-7` a2 `running`, `active` | `rejection_outstanding`, `pilot`, `[]` | other: `stop_session` |
| `s4-2` | step 3 first state: `serve` restarted 12:31, the tool list unreadable since 12:31, `now` 12:36 (5 min: RA-S5) | a2 | `s-7` a2 `running`, observation unavailable since 12:31 | `rejection_outstanding`, `pilot`, `[observation_unavailable]` | `abandon`; other: `declare_lost` "Declare it lost" |
| `s4-3` | step 3, `serve` restarted 12:31, `s-7` declared lost | a2 | `s-7` a2 `lost`, observation unavailable since 12:31 | `rejection_outstanding`, `pilot`, `[session_lost, observation_unavailable]` | `abandon`; other: `declare_ended` "Declare it ended" (no `resume`: not served while a lost record holds the attempt) |
| `s4-4` | step 4, ended and resumed | a3 | `s-7` a2 `ended` (`stopped`); `s-11` a3 `running`, `active`, last sign 40 s | `working`, `session s-11`, 12:37, `[rejection_outstanding]` | other: `stop_session` |
| `s4-v9` | V9, tool list readable, `s-7` not in it | a2 | `s-7` a2 `ended` (`not_found`) | `rejection_outstanding`, `pilot`, `[no_live_session]` | `resume` "Resume" (takes a note, `expects.rev` 14), `abandon` |
| `s4-v13` | V13, `s-11` lost during step 4 | a3 | `s-7` a2 `ended` (`stopped`); `s-11` a3 `lost`, observation unavailable since 12:40 | `rejection_outstanding`, `pilot`, `[session_lost]` | other: `declare_ended` |
| `s4-late` | step 5, `s-7` answers late | a3 | as `s4-4` | as `s4-4` | as `s4-4`, **same `now` (12:38)**; the history gains `{refused, session_fenced, s-7, 12:38}` (F-05) |

Fixture controls (each sends nothing and says `Fixture: nothing was sent` through the live region when it is a verb): the seven snapshot buttons above, in the group `Fixture snapshots`. Per-snapshot `now` (Am-20): `s4-1`, `s4-2`, `s4-3`, `s4-v9` 12:36; `s4-4` and `s4-late` 12:38 (`s-11` last sign 40 s, `since 12:37`); `s4-v13` 12:41 (`since 12:40`). No snapshot holds a time after its own `now`. A served verb in fixture mode is enabled (it is data) and announces; the plan-review and phase-verdict controls moved from `Story.tsx` stay the real ones (disabled without the window).

## A. Tabs and route (AC-1; `shell.tsx`, `route.ts`, `frame.ts`)

**WK-01 [R] Work tabs reach 44 px.** On `#/review`, `#/agents` and `#/roadmap`, at 1440 and 390, in g3, g1, g2: `nav[aria-label="Work"]` holds exactly three links, texts `Review`, `Agents`, `Roadmap`, hrefs `#/review`, `#/agents`, `#/roadmap`; each link's rect is at least 44 px high (tolerance `LAYOUT_TOL_PX`) and at least 44 px wide; the strip fits its container (`scrollWidth <= clientWidth + 1`) so nothing scrolls sideways at 390; the link of the current page has `aria-current="page"`. Boundary: 43 px fails. Wrong case: remove `min-h-11` from `WorkTabs` and watch it fail (today the tabs are 32 px, 14 px text with `py-1.5`). R-48's "three tabs, no duplicate" stays green; R-62 (places bar) is untouched.

**WK-02 [R] The strip stays a navigation, not a page.** At 390 the strip's horizontal padding does not exceed `PAGE_PAD_MAX_PX` (R-63's constant, so the strip stays aligned with the page below; amended by I-19, the 16 px bound appeared nowhere) and the first link's left edge is at least 0, the last link's right edge at most the viewport width. Positive control: the links of WK-01 exist.

**WK-03 [U] `fx` for Work.** `parseRoute('#/agents?fx=work').fx === 'work'`; `parseRoute('#/roadmap?fx=work&sel=AT-10&l=2')` is `{ page: 'roadmap', fx: 'work', sel: 'AT-10', layer: 2 }`; `fx=work` on `cockpit`, `review`, `laws` gives `fx` undefined; `fx=needs` on `agents` gives `fx` undefined (ST-210 keeps `needs` for `cockpit` only); `fx=WORK`, `fx=work2`, `fx=` and `fx=__proto__` give undefined. `hashOf` writes `fx=work` only for `agents` and `roadmap`; `parseRoute(hashOf(r))` is the identity for both valid routes (project kept: `#/agents/atlas?fx=work`). The old `#/roadmap?g=AT-10` parses `g` `'AT-10'`.

**WK-04 [U] The work item of a route.** `itemIdOf({sel: 'AT-10'}) === 'AT-10'`; `itemIdOf({g: 'AT-10'}) === 'AT-10'`; both present: `sel` wins (`{sel: 'AT-11', g: 'AT-10'}` gives `'AT-11'`); neither, `''` or `'   '` gives `undefined`. `findItem(items, 'at-10')` finds `AT-10` (case-insensitive, as the store names a work item after its story lowercased); `findItem(items, '__proto__')`, `'constructor'`, `'toString'`, `''` give `undefined` and never throw.

**WK-05 [U] Back to list leaves the item.** `listRoute(r)` clears `sel`, `layer`, `at` **and `g`** and keeps `page`, `project`, `fx`, `m`: `listRoute({page:'roadmap', project:'atlas', sel:'AT-10', layer:2, g:'AT-10', fx:'work'})` is `{ page: 'roadmap', project: 'atlas', fx: 'work' }`. `Frame.tsx`'s `toList` goes through it (today it clears `sel`, `layer`, `at` only, so an item opened by `g` could not be left).

## B. Lifecycle, observation, age, attempt, authority (AC-2; `work.ts`)

**WK-10 [U] Lifecycle words.** `lifecycleMark(word)` is an own-key lookup on a frozen table:

| served word | word shown | rune id | note |
|---|---|---|---|
| `reserved` | `Reserved` | `hourglass` | `starting: no tool reference yet` |
| `running` | `Running` | `raido` | |
| `ended` | `Ended` | `capped-stave` | |
| `lost` | `Lost` | `thurisaz` | `may still be running` |
| `released` | `Released` | `isa` | |
| anything else | `Unknown lifecycle` | `perthro` | |

Boundary and hostile: `'RUNNING'`, `' running'`, `'constructor'`, `'__proto__'`, `'toString'`, `''`, `null`, `undefined`, `42` all return the `Unknown lifecycle` row without throwing. All six rune ids exist in `GLYPHS` and are pairwise distinct; each word is non-empty (a lifecycle is never a glyph alone, RC-F3 spirit). `endedWords('ended', 'stopped')` is `Ended (stopped)`, `('ended', 'not_found')` is `Ended (not found)`, `('ended', undefined)` and `('ended', 'x')` are `Ended`, `('running', 'stopped')` is `Running` (a reason only qualifies `ended`).

**WK-11 [U] Observation, kept apart.** `observationLine(row)` returns one string or `undefined`: `observation_unavailable_since` set (12:31) wins and reads `Cannot observe since 12:31`; else `active` gives `Observed: working`, `waiting_permission` gives `Observed: waiting for your permission`, `inactive` gives `Observed: idle`, `unknown` gives `Observed: unknown: no recent report`; today's server `state` words are read through the same table (`STATE` of `model.ts`, DRY): `stopped` gives `Observed: stopped`, `not_found` gives `Observed: not found`; any other word gives `Observed: unknown: no recent report` (never echoed); no observation field at all gives `undefined` (no line). The lifecycle and the observation are two fields rendered as two lines (`[data-lifecycle]`, `[data-observed]`); no function returns one word for both (DA-C09).

**WK-12 [U] Silence is an age.** `lastSign(secs)`: `undefined` gives `undefined`; `0` and `119` give `last sign just now`; `120` gives `last sign 2 min ago`; `2400` gives `last sign 40 min ago`; `3600` gives `last sign 1 h ago`; `90000` gives `last sign 1 d ago`; `-1`, `NaN`, `'5'`, `Infinity` give `undefined`. `rowFacts({lifecycle: 'running', silent_secs: 2400, shown: 'silent'})` has lifecycle word `Running` and last-sign line `last sign 40 min ago`, and **no field, word or class named silent**: an age never changes a state (INV-A5).

**WK-13 [U] Attempt.** `attemptLabel(3)` is `a3`, `attemptLabel(1)` is `a1`; `0`, `-1`, `1.5`, `NaN`, `'2'`, `null`, `undefined` give `undefined` (no label, no `a0`).

**WK-14 [U] Authority is named only when the facts say it (amended by I-8).** `authority(item.attempt, sessions, final)` (`final`: the item has `end` or a condition `ended`/`outside_cycle`/`abandoned`) returns `{ kind, text, ids }` (a session is `{id, attempt, lifecycle, fenced?}`):
1. attempt 3; `s-11` a3 `running`; `s-7` a2 `ended`: `holder`, `Session s-11 holds authority: attempt a3 is current and the session is running`.
2. attempt 3; `s-11` a3 `reserved`: `holder`, `Session s-11 holds authority: attempt a3 is current and the session is starting`.
3. attempt 2; `s-7` a2 `lost`: `none`, `No session holds authority. Session s-7 (attempt a2) may still be running.`
4. attempt 2; `s-7` a2 `ended`, no other: `none`, `No session holds authority: no session of attempt a2 is live.`
5. attempt 3; `s-11` and `s-12`, both a3 `running`: `ambiguous`, `Two sessions claim attempt a3: s-11, s-12. Anvil does not pick one.` (ids sorted).
6. attempt `undefined` (not served): `unknown`, `Authority is not reported yet.`, even with one `running` session; sessions with no `attempt` never hold.
7. attempt 3; `s-7` a2 `running` (a stale live session): not a holder; its row reads `Attempt a2: superseded by a3`; `fenced: true` served on any session removes it from the holders whatever its attempt; a served `fenced` is used when present, the comparison of attempts only when it is absent.
8. attempt 3; `s-11` a3 `released` or `ended`: `none`.
9. (I-8) `final` true; attempt 3; `s-11` a3 `running`: `none`, `No session holds authority: the work item is final.` (RA-S4: fenced iff the attempt is not current or the item is final); the row reads `Fenced: the work item is final`.
No case ever returns two holders as one or a holder from a lower attempt.

**WK-15 [U] Order of the sessions of one item.** `orderSessions(sessions, attempt)`: current attempt first, then attempt descending, then id ascending, sessions with no attempt last (ids ascending). Literal: attempt 3; `[s-7 a2, s-11 a3, s-3 (none), s-1 a3]` gives `[s-1, s-11, s-7, s-3]`.

## C. Conditions, owner, blocking sentence, served verbs (AC-3)

**WK-20 [U] Condition words.** `conditionWords(id)` is an own-key lookup returning `{ words, known }`:

| id | words |
|---|---|
| `ended` | `Ended` |
| `outside_cycle` | `Merged outside the cycle` |
| `abandoned` | `Abandoned` |
| `merged_outside` | `Merged outside Anvil` |
| `rejection_outstanding` | `Rejected decision outstanding` |
| `rejection_unknown` | `Cannot read the rejections: merge blocked` |
| `pr_patch_changed` | `The pull request changed since you validated it` |
| `waiting_pilot` | `Waiting for your decision` |
| `session_lost` | `Session lost: it may still be running` |
| `launch_refused` | `Launch refused` |
| `launch_pending` | `Starting the next agent` |
| `no_live_session` | `No agent is working on this phase` |
| `observation_unavailable` | `Cannot see the agents` |
| `limit_until` | `Paused by the provider` |
| `request_open` | `A question has no agent to answer` |
| `delivery_failed` | `Could not reach the agent with a question` |
| `prerequisite_open` | `Waits for a reopened story` |
| `prerequisite_abandoned` | `Waits for an abandoned story` |
| `prerequisite_not_started` | `Waits for a story that has not started` |
| `law_changed_since_plan` | `A law changed after you validated the plan` |
| `working` | `An agent is working` |

The 21 words are non-empty and pairwise distinct. An id outside the table gives `{ words: <the id, cleaned>, known: false }` (`'mystery_state'` gives `mystery_state`); `''`, `null`, `undefined` give `{ words: 'no reason given', known: false }`; `'constructor'`, `'__proto__'`, `'toString'` give themselves, unknown, without throwing. C invents no condition and maps no unknown id to a known one (A-C1).

**WK-21 [U] Owner label (display only, never a band).** `ownerLabel(owner)` reads A's string through `parseOwner` (ST-210 N-03, exact strings only): `pilot` gives `You`; `session s-11` gives `Session s-11`; `system` gives `Anvil`; `provider` gives `The provider`; `story st-12` gives `Story st-12`; `undefined` and `''` give `owner not stated`; `PILOT`, `session` (no id), `someone` give themselves verbatim, cleaned. `isPilotOwned(blocking)` is true when the owner parses as `pilot` or `unknown` (an unknown owner is the pilot's: an obligation is never lost to a parsing doubt, ST-210 N-04) **or** the condition is in ST-210's `ALWAYS_YOURS` (`rejection_unknown`, `delivery_failed`, served with owner `system` or not); false for the four other recognised owners. `ownerLabel` is display; `isPilotOwned` feeds only the order of WK-32, so the Work order and the Needs you bands never disagree on who owes what (RC-W9).

**WK-22 [U] The blocking sentence.** `blockingSentence(blocking, now)` returns `{ lead, owner, since, also }` or `undefined` when `blocking` is missing (no line: never "unblocked"):
- `{condition: 'rejection_outstanding', owner: 'pilot', since: <12:10>, detail: ['session_lost', 'observation_unavailable']}` at 12:36: `lead` `Rejected decision outstanding`, `owner` `You`, `since` `since 12:10 (26 min ago)`, `also` `['Session lost: it may still be running', 'Cannot see the agents']`.
- `{condition: 'working', owner: 'session s-11', since: <12:37 - 0>, detail: ['rejection_outstanding']}` at 12:37:30: `An agent is working`, `Session s-11`, `since 12:37 (just now)`, also `['Rejected decision outstanding']`.
- `{condition: 'limit_until', owner: 'provider', since: <09:30>}` at 12:36: `Paused by the provider`, `The provider`, `since 09:30 (3 h ago)`, `also` `[]`.
- `detail` entries may be a string or `{condition: string}`; other shapes (numbers, nested arrays, `null`) are ignored; an entry equal to the lead id is skipped; duplicates are dropped; order kept; an unknown id is shown verbatim (WK-20).
- `{owner: 'pilot'}` with no `condition` gives lead `no reason given`; `since` absent or unparseable (`'yesterday-ish'`, `NaN`) gives `since unknown`; owner absent gives `owner not stated`.
- Hostile: a condition or detail id `<img src=x onerror=window.__pwned=1>` is data (WK-R-text in WK-53 covers the DOM).
- Times (amended by I-18): epoch **seconds** only; `1.7e12` (milliseconds) is unparseable, `since unknown`, not year 55000; a `since` after `now` omits the age (Am-6) and a far-future one (`+10 years`) is `since unknown`.

**WK-23 [U] The verbs shown are the verbs served.** `verbsOf(view)` returns `view.actions` then `view.other_actions` (group `transition` then `other`), each as served and in served order; C adds, removes, reorders and renames nothing:
- an entry whose `action` is not a non-empty string is dropped; a missing `label` falls back to the action id, cleaned (never an invented word);
- `{condition: 'no_live_session'}` with `actions: []` and `other_actions: []` gives `[]`: no `Resume` is added (A-X1: "C keeps no client-side action list"); the page then says `No action is offered for this state.`;
- the same action id twice is kept once (first wins); an action named `__proto__` or `constructor` is kept as data and is never used as an object key (a `Map`);
- the literal of every snapshot in "The fixture" gives exactly the verbs of its "Served verbs" column, in that order (`s4-3` gives `['abandon', 'declare_ended']`, no `resume`).

**WK-24 [U] A served descriptor, adapted.** `toServed(raw)` maps one raw entry of F-03 to `{action, label, group, name, input, expects, takesNote, enabled, reason}`:
- `{action:'resume', label:'Resume', name:'agents.chantier.decide', input:{chantier:'at-10', option:'resume'}, expects:{rev:14}, takes_note:true}` gives `enabled: true`, `takesNote: true`, `expects: {rev: 14}`;
- the same without `name`, for an id that is not a W event of `progress.ts`, gives `enabled: false`, `reason: 'the server did not say how to send this'`; `validate` and `resume` without `name` are completed from `OPTION`/`decideInput` (WK-67) and are enabled (amended by I-4: C.5 must not die if A serves only A-X1's three fields);
- `{action:'abandon', label:'Abandon', name:'...', disabled:'quota_reserved: wait'}` gives `enabled: false`, `reason: 'quota_reserved: wait'`; `disabled: ''` or `true` gives `reason: 'no reason given'`;
- `expects.rev` is kept as served (an integer or a string, never coerced); an `expects` with a non-object value is dropped (`expects: undefined`) and the verb disabled with `reason: 'the server gave no revision to send'` **when the verb is a transition** (`group: 'transition'`), since a transition without `expects` cannot be bound (RA-C2);
- the revision to send is `expects.rev` only: a test with `last_transition.rev` 15 and `expects.rev` 14 sends 14.
The call itself is made by `pilotWrites.sendVerb` (ST-210 N-69, N-70, keyed by `action`, Am-12); C.5 adds no second sender. A served verb with no call is shown with its label and its reason, never dropped.

## D. The join by work item (AC-4)

**WK-30 [U] One join, nothing lost.** `joinWork({stories, views, sessions})` keys on the lowercased story id or chantier name:
- Inputs: stories `AT-10`, `AT-11`; views `at-10`, `at-11`, `at-99` (no story); sessions `s-7` (chantier `AT-10`, case differs), `s-4` (`at-11`), `s-12` (chantier `''`), `s-13` (chantier `at-77`, no story, no view).
- Output items, in input order of first appearance: `AT-10` (story and view and `s-7`), `AT-11` (story and view and `s-4`), `at-99` (view only: id and title are the name as given, no story fields, no session); `unattached`: `s-12` with reason `no work item`, `s-13` with reason `work item at-77 not found`.
- Property: every input session appears exactly once, in an item or in `unattached`; every story and every view appears in an item; the join invents no work item from a session.
- Hostile and boundary (amended by I-18): `joinWork` keys through a `Map` (or `Object.hasOwn`), so a session `chantier: '__proto__'` or `'constructor'` and a story named likewise yield an unattached session (`work item __proto__ not found`) and an item, without throwing or polluting; two rows with the same session id are kept once (first wins) and the property "exactly once" holds on the deduped list; the project of a session is known only when it is served (sessions carry none today), so the bare-name join of Am-3 is the common case and `ambiguous` arises only when two work items share a lowercased name.
- A story with no view gives an item with no `attempt`, `blocking`, `actions` (absent, not defaulted); a view with `unreadable` story data keeps the item and shows `unreadable` as ST-52 does.

**WK-31 [U] Item fields.** From the story: title through `titleOf` (the `ST-52 — ` prefix removed), phase = `current`, steps, tasks, plan, `waiting`; from the view: `attempt`, `blocking`, `lastTransition`, verbs, `end` (the view's wins), `alert`, PR locator = `review` (shown as text; link `#/review`, A-1). `AT-10` in `s4-1`: phase word `Code`, attempt label `a2`, PR text `atlas#33`.

**WK-32 [U] Order of the items.** `orderItems(items)`: group 1 blocking owned by the pilot (`isPilotOwned`, including an unknown owner); group 2 blocking owned by another; group 3 no blocking reported; group 4 ended (`end` non-empty or condition `ended`/`outside_cycle`/`abandoned`) last; inside a group by `lastTransition.at` descending, items with none after those with one, then id ascending. Literal on `s4-1`: `['AT-13', 'AT-14', 'AT-10', 'AT-11', 'AT-12', 'AT-8', 'AT-7']` (group 1 by `at` descending: AT-13 12:11, AT-14 12:00, AT-10 11:40; group 2: AT-11 11:58, AT-12 11:45, AT-8 09:30; group 4: AT-7). Boundary: two items with the same `at` order by id compared as plain strings (`['AT-10', 'AT-9']`, not natural order: pinned so the order is the same everywhere).

**WK-33 [U] Scope never hides an item.** `inScope`: with scope `{env: 'all', project: 'atlas'}`, items with project `atlas`, `other` and none give `atlas` and none (the latter marked `project unknown`); the count equals the visible list. Unattached sessions follow `sessionsInScope` as today.

## E. The Agents tab (AC-5; `screens/Sessions.tsx`)

**WK-40 [R] The groups on `F-WORK`.** `#/agents?fx=work`: `h1` text `Agents`; the status line says `Fixture data`; `[data-agents]` holds one `section[data-orchestrators]` first (heading `Orchestrators`, row `s-1`; Am-4), then exactly seven `section[data-item]` in the order `AT-13, AT-14, AT-10, AT-11, AT-12, AT-8, AT-7` (WK-32), then one `section[data-unattached]`; each `h2` reads `<id> · <title>` (`AT-10 · Share access for admins`); the first line of each group is its phase and attempt (`Code · a2`, `Plan · a1`).

**WK-41 [R] Blocking in the group head.** Under `AT-10`'s heading `[data-blocking]` has `[data-lead]` `Rejected decision outstanding`, `[data-owner]` `You`, `[data-since]` `since 12:10 (26 min ago)`, no `[data-also]`; under `AT-8` `Paused by the provider`, `The provider`, `since 09:30 (3 h ago)`; under `AT-11` `An agent is working`, `Session s-4`, `since 12:20 (16 min ago)`; `AT-7` has no `[data-blocking]` sentence beyond `Ended`. Nothing is coloured to carry the owner: the owner is a word.

**WK-42 [R] Rows: lifecycle and observation apart.** `li[data-session="s-7"]` contains, as separate elements: `[data-lifecycle]` `Running` (with its rune), `[data-observed]` `Observed: working`, `[data-lastsign]` `last sign 3 min ago`, `[data-attempt]` `a2`, `[data-authority]` `Holds authority`, and the role `coder`; `li[data-session="s-9"]` has `Observed: waiting for your permission`; `li[data-session="s-3"]` has `Running`, `Observed: idle`, `last sign 40 min ago`. **No element of the page has the exact text `Silent`** (the age is shown, the state is not): the rule first asserts `s-3`'s row exists (positive control, O-10 of C.2).

**WK-43 [R] Unattached sessions are listed.** `section[data-unattached]` has the heading `Not attached to a work item` and rows `s-12` (`no work item`) and `s-13` (`work item at-77 not found`); each has its lifecycle line only if served (in the fixture: `Running`). `s-1` is in `Orchestrators`, never here (Am-4).

**WK-44 [R] A service that does not answer.** `#/agents` with no `fx` and the engine down: `h1` `Agents` (positive control), then a polled wait for `Local service: not answering` in the status line (R-46's race), then `[data-not-read]` reads `Sessions: not read. The local service is not answering.`; none of the texts `No session here`, `Loading`, `Nothing is running`; the `Start a session` button is disabled and carries `title` `Not available: the local service is not answering.`.

**WK-45 [U] Liveness of what is shown.** `liveness(conn, hasRead)`: `('live', true)` is `live`; `('live', false)` is `loading`; `('loading', false)` is `loading`; `('loading', true)` and `('down', true)` are `last known`; `('down', false)` is `not read`; any other `conn` string is `not read`. `livenessLine('last known')` is `Last known state, not live: the local service is not answering.`; `livenessLine('not read')` is `Sessions: not read. The local service is not answering.`; `live` and `loading` have no line.

**WK-46 [U] The "Silent" word leaves the filters (A-5).** `SESSION_FILTERS` labels are `['All', 'Waiting for you', 'Working', 'Idle or finished']`; a session with `shown: 'silent'` is in `All` and `Working` and nowhere else. The amended literal of `model.test.ts` line 87 is `['All 5', 'Waiting for you 3', 'Working 2', 'Idle or finished 0']` (the old test pinned a threshold the engine of A does not have; AGENTS.md: an old test is not an authority).

**WK-47 [R] 390 px.** The Agents page at 390 in g3, g1, g2: one column (all `section[data-item]` share one left edge), no horizontal scroll outside code, every `[data-verb]`, the Terminal and Stop buttons and the filter buttons at least 44 px high.

## F. The work-item frame (AC-6; `screens/WorkItem.tsx`, `Story.tsx`, `Roadmap.tsx`)

**WK-50 [R] Opens in the frame.** `#/roadmap?fx=work&sel=AT-10`: `[data-frame]` with `data-layer="1"`; `h1` `AT-10 · Share access for admins`; the status text `Code · a2 · Rejected decision outstanding`; the depth bar `Gist, Behaviour, Grounds, Source` with `aria-current` on the open layer; the header actions hold the frame's Talk button only (Am-11); layer 1 shows `[data-blocking]` (WK-22), the verbs of the snapshot in `[data-section="verbs"]` (`Stop the session` in `s4-1`), `[data-authority]` `Session s-7 holds authority: attempt a2 is current and the session is running`, the PR line `Pull request atlas#33` as a link with `href` `#/review`, and `No action is offered for this state.` only when no verb is served. The frame header at 390 is at most `HEADER_MAX_PX` (Am-8) in `s4-v9`, `s4-3` and on `AT-12` (the longest title). At each layer the URL holds `sel` and `l`; Back returns to the previous layer (C.1b's frame behaviour, not re-tested here beyond one step).

**WK-51 [U] The section map.** `LAYER_OF` is a literal table: layer 1 `['head', 'alert', 'blocking', 'authority', 'verbs', 'pr', 'plan', 'verdict']` (amended by I-7); layer 2 `['steps', 'tasks']`; layer 3 `['sessions', 'warnings', 'rules']`; layer 4 `['history', 'documents']`. Test: every section id of `ALL_SECTIONS` is in exactly one layer; the union is `ALL_SECTIONS` (a section moved out of the page would fail here, not silently); `layerOfSection('nope')` is `undefined`.

**WK-52 [R] The layers on `AT-10`.** `l=2`: the eight steps `Story, Specs, Architecture, Plan, Challenge, Test scaffold, Build, Review` each with its state words (as ST-52's cell strings) and the tasks table rows `T-1`, `T-2`, `T-3` each `Done`; `l=3`: the sessions section lists `s-7` first with the WK-42 facts and, in `s4-4`, `s-11` before `s-7` (WK-15) with `s-7` reading `Ended (stopped)` and `Attempt a2: superseded by a3`; `l=4`: the history rows `created`, `submitted`, `resumed` with their times (`10:02`, `11:20`, `11:40`) in that order and `No phase documents read.` for a store story.

**WK-53 [R] An unknown or hostile id.** `#/roadmap?fx=work&sel=nope`: the text `No such work item: nope` and a link `All work items` to `#/roadmap?fx=work` (positive control), no frame. `sel` `%22%5D%5B` and `sel` `<img src=x onerror="window.__pwned=1">` (URL-encoded) render their text literally, throw no error (`window.__errs` empty) and leave `window.__pwned` undefined.

**WK-54 [R] The old link and Back.** `#/roadmap?fx=work&g=AT-10` renders the same frame as `sel=AT-10` (same `h1`); at 390 `Back to list` goes to `#/roadmap?fx=work` (neither `g` nor `sel` remains), where the `What's left` list shows the cards (WK-56). At 1440 with the frame open the `Roadmap` tab has `aria-current="page"` and `href` `#/roadmap` (Am-8).

**WK-55 [R] The moved controls still render.** `#/roadmap?fx=work&sel=AT-13` (plan waiting): layer 1 contains `Plan waiting for your review`, the `Tasks` count `4`, the buttons `Approve: next step` and `Request changes`, **both disabled**, and the status line `Open the Touch ID window to answer: approving or asking for changes needs it.` (`WINDOW_CLOSED`, engine down, no window). Wrong case: a move that drops the `disabled` fails this. **Amended by I-6:** this rule proves only that the controls render and are disabled; it does **not** prove the calls. The calls are WK-59.

**WK-59 [U] The moved buttons call what they said (I-6).** Pure builders extracted with the move: `planButtons(story, {hasOrchestrator, windowMessage})` returns `[{label: 'Approve: next step', option: 'validate', disabled}, {label: 'Request changes', option: 'resume', disabled}]` (literal options; swapping them fails), disabled with the window sentence when `windowMessage` is set or the story is not reviewable; `planCall(story, option, note, project)` returns `{action: 'agents.chantier.decide', input: decideInput(...)}` with the literals `{chantier: 'at-13', option: 'validate'}`, `{chantier: 'at-13', option: 'resume', note: 'tighten T-2', project: 'atlas'}` (note trimmed, project kept, `' \n '` dropped); `verdictButtons(phase, note, windowMessage)` and `verdictCall` likewise for `PhaseVerdict` (`Request changes` disabled while the note is blank). The components map over these builders; a wrong option, a lost `project` or a lost note reset fails here.

**WK-56 [R] The Roadmap list gains the condition.** `#/roadmap?fx=work`: the `What's left` card of `AT-10` reads `Code · a2` and `Rejected decision outstanding · You`; of `AT-8` `Paused by the provider · The provider`; a card whose story has no view shows neither line (absent, not "unblocked"). Epics and Gantt tabs render as before (R-49 green).

**WK-57 [R] The Roadmap says what it did not read (Am-1).** `#/roadmap` with no `fx` and the engine down: `h1` `Roadmap` (positive control), a polled wait for `Local service: not answering`, then `[data-not-read]` reads `Stories: not read. The local service is not answering.`; the text `Loading` is absent after the wait; the tabs `What's left`, `Epics`, `Gantt` still exist. A server whose catalogue lacks `agents.progress.list` keeps today's sentence `This server does not offer agents.progress.list.`

**WK-58 [U] One gesture, one control (Am-9).** `cardVerbs(served)`: served `validate` and `resume` give `{approve: true, changes: true}`; served `validate` only gives `{approve: true, changes: false}`; none gives both `false` with the reason `not offered for this state`; before S-A3 (`served` undefined) both stay as today (`true` when the story is reviewable). `verbBarOf(served, planShown)` removes `validate` and `resume` from the bar only when `planShown` is true; `abandon` and the other verbs stay.

**WK-48 [R] Verbs and links in the group head (I-13).** On `#/agents?fx=work` the head of `section[data-item="AT-13"]` holds `[data-verb]` `validate`, `resume`, `abandon` in that order, `AT-10`'s `stop_session`, `AT-7` none; the `h2` of each group is a link whose `href` is `#/roadmap?fx=work&sel=<id>` (it carries `fx` only because the current route has it, A-7) and following it opens the frame (WK-50); a session row of an item that serves `stop_session` has no `Stop` of its own, a row of an unattached session keeps today's `Stop`; positive control: the `AT-10` head and its `[data-verb]` exist. The PR line of a work item links to `#/review`, the Review **list**, until C.3 defines a key to a pull request (A-1, said in the PR).

## G. Verbs, refusals, the one sender (AC-7)

**WK-60 [U] Verb state (amended by I-5).** `verbState(verb, {conn})` returns `{ enabled, reason }`, first match wins: served disabled (or no call, WK-24) → `{false, <reason>}`; `conn !== 'live'` → `{false, 'The local service is not answering.'}`; else `{true}`. **No window clause**: a served verb goes through `store.runInWindow`, which opens the Touch ID window first (Am-13); gating on `windowOpen` would make that branch unreachable. Table: enabled verb, live → enabled (window closed or open alike); `conn 'down'` → the service sentence; served `disabled: 'quota_reserved: wait'`, live → `quota_reserved: wait`. The moved plan-card and verdict buttons keep today's `windowMessage` gate (WK-55, WK-59).

**WK-61 [U] Refusal words.** `refusalWords({ok: false, id, message})` returns `{ text, reread, retry }` with `retry` always `false`: `rev_stale` → `The work item moved since you looked. Its current state is shown; nothing was sent again.`, `reread: true`; `session_fenced` → `That session is no longer the current attempt: its action was refused and nothing changed.`, `reread: false`; `presence_required` and `presence_secret` → `Open the Touch ID window first: this needs it.`; `input_invalid` → `The server refused the input: <message cleaned>`; any other id → the cleaned message, or `Refused: <id cleaned>` when the message is empty; `phase_changed` → `The phase moved since you looked. Its current state is shown; nothing was sent again.`, `reread: true`; `phase_waiting` → `The phase is already waiting for a decision. Nothing was sent.`, `reread: true`; `pr_patch_changed` → `The pull request changed since you validated it. Nothing was sent.`, `reread: true`; `patch_unchanged` → `The pull request has not changed: there is nothing to rebind. Nothing was sent.`, `reread: true`; `confirmation_required` → `Confirmation needed: <message cleaned>. Nothing was sent.`, `reread: false` (Am-19, I-14); `null` (nothing sent: window declined or a call in flight) → `Nothing was sent.` (WK-65); `{ok: true}` → `undefined`. Hostile: a message with `\u202E` and control characters comes back cleaned.

**WK-62 [F] No second write path.** `screens/WorkItem.tsx` and `workSource.tsx` import none of `post`, `pilot`, `read`, `send` from `api.ts` and contain no `fetch(`; `screens/Sessions.tsx` passes to `post(` exactly the two literals `agents.session.stop` and `agents.session.launch` (the existing Stop, Clean up and Start, A-10) and no other. Each guard is shown to catch a negative fixture (R-66 style).

**WK-63 [R] In the fixture a verb sends nothing.** On `#/roadmap?fx=work&sel=AT-10`, clicking `[data-verb="stop_session"]` makes no non-GET `fetch` and no non-`/api` request (the R-52 counters), and the live region says `Fixture: nothing was sent` within `LIVE_REGION_MS`. Positive control: the click target exists and is enabled.

**WK-64 [R] The note box of a verb that takes one.** In snapshot `s4-v9` the `Resume` verb opens a note field with `maxlength` `200` and the label `Note for the session`; the note is optional for `Resume` as served (`takes_note`), and the field is absent for a verb that does not take one (`Abandon`).

**WK-65 [U] Nothing sent is said (I-5).** `sendVerb` with a transport that answers `null` (window declined, call in flight) returns `{ok: false, text: 'Nothing was sent.', retry: false}` and the transport is called once; `refusalWords(null)` is the same sentence. A click while a call is pending is the same row (`runInWindow` returns `null` when busy).

**WK-66 [U] A destructive verb is not one stray tap (I-14, A-15).** `needsConfirm(verb)` is true for a verb served with `confirm`; the page then shows `Confirm: <label>` and sends only after a second act. Default until A serves `confirm`: no client-side destructive list (A-X1); a refusal `confirmation_required` shows the WK-61 words and sends nothing; if the pilot answers A-15 "yes", the fixed set `abandon`, `declare_lost`, `declare_ended` asks first (a literal list in `work.ts`, one test per member, a verb outside it sends on the first act).

**WK-67 [U] Completing a W event (I-4).** `toServed({action: 'validate', label, expects: {rev: 14}}, {chantier: 'at-13', project: 'atlas'})` has `name` `agents.chantier.decide`, `input` `{chantier: 'at-13', option: 'validate', project: 'atlas'}`, `enabled: true`; `resume` has `option` `resume` and `takesNote: true`; `abandon`, `stop_session`, `declare_lost`, `declare_ended` without `name` stay disabled (WK-24); a served `name` always wins over the completion; the completion uses `OPTION` and never an action string of its own.

## H. Restart and recovery (AC-8)

**WK-70 [R] S4 step 3 reads as the scenario says.** Click `[data-snap="s4-3"]`. On the work item `AT-10` layer 1: `[data-lead]` `Rejected decision outstanding`, `[data-also]` the two words `Session lost: it may still be running` and `Cannot see the agents`; `[data-authority]` `No session holds authority. Session s-7 (attempt a2) may still be running.`; the verbs are exactly `Abandon` and `Declare it ended`, and **no `[data-verb="resume"]`**. In layer 3 the `s-7` row reads `Lost`, `Cannot observe since 12:31`, `a2`. On the Agents page `AT-10`'s group says the same and no row of `AT-10` carries `[data-authority]`.

**WK-71 [R] S4 step 4: the new attempt has authority.** Click `[data-snap="s4-4"]`: lead `An agent is working`, owner `Session s-11`, also `Rejected decision outstanding`; authority `Session s-11 holds authority: attempt a3 is current and the session is running`; layer 3: `s-11` first (`Running`, `a3`, `last sign just now`), then `s-7` (`Ended (stopped)`, `Attempt a2: superseded by a3`); the verb is `Stop the session`; header status `Code · a3 · An agent is working`.

**WK-72 [R] The variants.** `s4-v9`: lead `Rejected decision outstanding`, also `No agent is working on this phase`, `s-7` `Ended (not found)`, authority `No session holds authority: no session of attempt a2 is live.`, verbs `Resume` and `Abandon` (resume offered directly). `s4-v13`: lead `Rejected decision outstanding`, also `Session lost: it may still be running`, `s-11` `Lost`, authority `No session holds authority. Session s-11 (attempt a3) may still be running.`, the verb `Declare it ended`. Each assertion first checks the control and the frame exist.

**WK-73 [R] A late answer changes nothing the pilot reads (S4 step 5).** From `s4-4`, click `[data-snap="s4-late"]`: the text of layers 1, 2 and 3 is byte-identical to `s4-4`'s (captured before the click); layer 4 gains exactly one row containing `session_fenced` and `s-7`. The rule **assumes F-05** (an invented history kind): a green is not engine evidence; if F-05 does not hold (Q-6) the rule is replaced by `step 5 not shown` and listed in the PR. `s4-late` has the same `now` as `s4-4` so layers 1 to 3 can be byte-identical (Am-20).

**WK-74 [U] A restart is a re-read, not a merge.** `viewOf(prev, next)` returns `next` as a whole when `next` is present (no field of `prev` survives: `prev.actions` never leak into a `next` without `actions`), and `prev` marked `lastKnown: true` when `next` is absent (the service is down). Literal: prev with `actions: [resume]`, next without `actions` → `actions` is absent.

**WK-75 [R] S4 step 3, first state (I-9).** Click `[data-snap="s4-2"]`: lead `Rejected decision outstanding`, `[data-also]` `Cannot see the agents`; the `s-7` row reads `Running` and `Cannot observe since 12:31` (the session is not `Lost`); authority `Session s-7 holds authority: attempt a2 is current and the session is running` (RA-S1: a running session of the current attempt, whatever the observation says); the verbs are exactly `Abandon` and `Declare it lost`; no `[data-verb="resume"]`. Positive control first: the snapshot button and the frame exist.

**WK-76 [R] A draft survives a layer change (I-7).** On `#/roadmap?fx=work&sel=AT-13` type `tighten T-2` in the plan note (the `Note for the session` field), go to layer 2 and back to layer 1: the field still holds the text. Positive control: the field exists at layer 1.

## I. Look, size, files (AC-9)

**WK-80 [R] No horizontal scroll, type floor.** `#/agents?fx=work` and `#/roadmap?fx=work&sel=AT-10` in g3, g1, g2 at 1440 and 390: `document.documentElement.scrollWidth <= innerWidth`; every text node at least `FONT_FLOOR_PX` (R-39b's helper).

**WK-81 [R] 44 px at 390.** Every `[data-verb]`, `Terminal`, `Stop` and the filter buttons of the Agents page at 390 are at least 44 px high. The frame's **layer links** are `min-h-9` (36 px) in C.1b's `Frame.tsx`; changing them touches R-64's header budget and every frame consumer, so they are **not** asserted here (arbitration A-13). **The frame's Talk button is not asserted either** (amended by I-1, arbitration A-14): it stays at its shipped 32 px, the same budget reason as the layer links; the PR body names it as an owed minor.

**WK-82 [R] Screenshots.** 12 images (3 treatments x 2 widths x the Agents page and the work-item frame), none blank (R-67b's sampler: more than `MIN_DISTINCT_COLOURS` colours); saved to the runner's temp directory, attached to the PR.

**WK-83 [F] Files and guards.** The new files are in `zones.toml` `Gen` and R-65 reads them (no hex, `rgb()`, arbitrary-colour class or palette name in any `.ts`/`.tsx`; no `style=`). **Amended by I-3:** the hex half of the guard reads the Gen lists of **every** story's `zones.toml` (ST-210 PR 1 widens it; ST-211 makes no guard edit and starts after it), and this rule asserts that the guard's file list includes `work.ts`, `workSource.tsx`, `WorkItem.tsx` and `Sessions.tsx` and catches a negative fixture (R-66 style);  `work.ts` has at least two importers (`workSource.tsx`, `Sessions.tsx`, `WorkItem.tsx`), `workFixture.ts` exactly one (`workSource.tsx`), `WorkItem.tsx` exactly one (`Roadmap.tsx`); the runner's rule ids of this story are pinned as a per-story subset (`ids.filter((i) => i.startsWith('WK-'))` equals the literal list; the shared one-line pin is not edited, I-10) so a dropped rule fails `npm test`; the thresholds `WORK_TAB_MIN_PX = 44` and the per-snapshot `now` values are pinned by literal (a loosened constant fails).

**WK-84 [F] Work reads no pull-request state (I-12).** `work.ts`, `workSource.tsx`, `workFixture.ts` and `screens/WorkItem.tsx` import neither `prs.ts` nor `review.ts` and read no `prs.list` (negative fixture, R-66 style); `Sessions.tsx` and `Roadmap.tsx` add no such import. The claim of AC-13 is this guard plus WK-99.

## J. Wiring (waits for S-A2, S-A3; AC-10 to AC-12)

**WK-90 [X] Session rows from S-A2.** From a golden `agents.session.list` sample captured from S-A2's own wiring tests: `fromSession` reads `lifecycle`, `attempt`, `observation`, `observation_unavailable_since`, `end_reason`, `fenced`, `last_sign_secs` (F-01) and the Agents tab shows WK-42's lines for them; a lifecycle word outside the five reads `Unknown lifecycle`; a row **without** `lifecycle` shows **no lifecycle line** (no word is derived from `state`). Any difference between the sample and F-01 is stop 3.

**WK-91 [X] `shown` after S-A2 (Q-5).** If S-A2 drops `shown` or `silent_secs`, `shownOf` falls back to `state` (`FROM_STATE`, already there) and the filters of WK-46 still partition the sessions; if it keeps them, they are read as today. One test per case on the golden sample.

**WK-92 [X] Authority on the real sample.** For each session row of the S-A2 sample set (running, lost, ended `stopped`, ended `not_found`, reserved), `authority` and the row mark agree with A's own derivation of `fenced` where the sample carries it (RA-S4); a disagreement is a stop 3, not a patch.

**WK-93 [X] The view from S-A3.** From a golden `agents.chantier.list` and `show` sample: `fromView` reads `attempt`, `blocking`, `last_transition`, `actions`, `other_actions`, `review` (F-02, F-03); the join of WK-30 uses them; a view without them leaves the fields absent.

**WK-94 [X] One test per row of A's table.** The 20 situations of `04-architecture.md` §6 that carry a `blocking.condition` (its 21 rows less the global `unrouted` list, which is C.2's; copied into the test as a literal list of `blocking.condition` + owner + expected lead words): each golden `blocking` gives the `lead` of WK-20 for its condition and the owner label of WK-21. A condition of RA-W2 with no row in WK-20 fails the test (the table is complete at wiring time).

**WK-95 [X] Served = rendered.** For each of those 20 samples the set and order of rendered `[data-verb]` equal `actions` ++ `other_actions` as served (WK-23).

**WK-96 [X] `rev_stale` is shown, not retried.** Send a served verb whose `expects.rev` the engine test has made stale: the page shows the WK-61 sentence, re-reads the view (the next `show` carries the new `rev` and the new verbs), and the request count of the verb is exactly 1.

**WK-97 [X] The PR locator on the list (Q-3).** If `list` carries `review`, the What's-left cards show the locator; if only `show` does, the cards show none and no per-card read is added (no N+1 reads); the call counts of one page load on `#/roadmap` and `#/agents` are measured with the `observe` hook of `api.ts` before and after and recorded in the PR body.

**WK-98 [X, journey] S4 acceptance 1 on the real launcher.** In a scratch repository, with the pilot: a session of a work item is killed and `serve` restarted; the Agents tab and the work item show the session `Lost` (or its observation unavailable), `No session holds authority...`, the verb `Declare it ended` as served; after the pilot's gesture and a `Resume`, the page names the new session as holding authority. Recorded: the screens, `chantier.show` output, screenshots at 1440 and 390 in g3, g1, g2. The cite step of S4 step 4 is rehearsed with C.3 (A-8).

**WK-99 [R] Work does not carry the review journey (UX review fold-in, check 5; AC-13; restated by I-12 as components and data, not as prose).** On `#/agents?fx=work`, `#/roadmap?fx=work&sel=AT-10` (snapshot `s4-1`) and `#/roadmap?fx=work&sel=AT-12` (a work item with no PR), at 1440 and 390 in g3, g1, g2. Positive control first: the `AT-10` frame shows the locator text `atlas#33` and one link whose `href` is exactly `#/review` (no `g`, no `sel`, no `l`); the Work strip still holds `Review`, `Agents`, `Roadmap` (WK-01). Then: the text of `[data-frame]` and of the Agents and Roadmap pages matches none of `/mergeable|merge verdict|ready to merge|checks? (passed|failed|pending)/i` after the **allowed condition words** of WK-20 are removed from the text (`Cannot read the rejections: merge blocked`, `Merged outside Anvil`, `The pull request changed since you validated it`, `Rejected decision outstanding`: A's words for a blocking condition, which Work does show); none of `[data-merge]`, `[data-checks]`, `[data-decision]` exists; the word `verdict` appears only in the `PhaseVerdict` card of a repository story (WK-59), never on these three pages; the `AT-12` frame holds no `atlas#` text and **no** link to `#/review` (a missing locator is absent, never an empty link or `#none`). Boundary: a locator with a hostile repository name (`atlas"><b>`, fixture `HOSTILE` list) is text, the link `href` stays `#/review`. Wrong case: render `Checks passed` beside the locator and watch the rule fail. This rule is the only claim about the review journey in this story: it says what Work does not show; whether the journey works is C.3's acceptance, not asserted here.

## Trace

| Rules | Layer | RC / contract | Scenario | Task |
|---|---|---|---|---|
| WK-01, WK-02 | R | carried minor (ST-203 m-2), RC-V4 | n/a | T-2, T-5 |
| WK-03 | U | RC-F2 | n/a | T-1, T-4 |
| WK-04, WK-05 | U | RC-F2 | n/a | T-7, T-9 |
| WK-10..15, WK-20..24, WK-30..33, WK-45, WK-46, WK-60 | U | RC-W7, A-C1, A-C2, A-X1, RA-S1, RA-S4, RA-W2 | S4 s3, s4, V9, V13, AC1 | T-1, T-4 |
| WK-40..44, WK-47 | R | RC-W7, DA-C09, RC-F3 | S4 s3 | T-2, T-5 |
| WK-50, WK-52..56 | R | RC-F1, RC-F2, A-C1 | S4 | T-7, T-10 |
| WK-51, WK-61, WK-74 | U | RC-F1, A-C3, XR-14 | S4 | T-7, T-9 |
| WK-57 | R | RC-W7 (honest absence) | n/a | T-7, T-10 |
| WK-58 | U | A-X1 | S4 | T-7, T-16 |
| WK-62 | F | A-X1, RC-C2 | n/a | T-7, T-10 |
| WK-63, WK-64, WK-70..73 | R | A-C2, A-X1, XR-19, V9, V13 | S4 s3 to s5 | T-7, T-11 |
| WK-80..83 | R/F | RC-V4, RC-V5 | n/a | T-7, T-10, T-12 |
| WK-90..92 | X | A-C2 (S-A2) | S4 | T-13, T-14 |
| WK-93..97 | X | A-C1, A-X1 (S-A3) | S4 | T-15, T-16 |
| WK-98 | X | S4 acceptance 1 | S4 | T-17 |
| WK-99, WK-84 | R, F | RC-PR1..PR4 moved to C.3 (A-1), UX review check 5 | none (S2, S3 are C.3's) | T-7, T-10 |
| WK-48 | R | RC-W7, A-X1 | S4 | T-2, T-5 |
| WK-59, WK-65, WK-66, WK-67 | U | A-X1, RA-C2, RA-S5, XR-14 | S4 | T-7, T-9 (WK-67 and WK-65 with PR 1's `work.ts`: T-1, T-4b) |
| WK-75, WK-76 | R | RA-S5, RC-F1 | S4 s3 | T-7, T-11 |
