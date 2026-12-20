# ST-210 — Devil's advocate (phase 5): C.2 Needs you

Read after phase 4: `01_story.md`, `02_specs.md` (N-01..N-79), `03_archi.md`, `04_plan.md`, `zones.toml`, checked against `crates/web/ui/src` (`Cockpit.tsx`, `cockpit.ts`, `shell.tsx`, `App.tsx`, `route.ts`, `store.tsx`, `card.ts`, `inbox.ts`, `Panel.tsx`, `marks.tsx`, `motion.ts`, `frame.ts`), `render/{check,rules}.mjs`, and the sources (`03-requirements.md` RC-W, `04-information-architecture.md`, `08-contracts.md`, `cycle/04-architecture.md` §6, scenarios S1 to S4, the prototype fixtures).

**Independence caveat (arbitration A-13).** This pass was run by the planning session, not by a fresh agent. `execution.md` requires an Opus/medium pass only on a Full zone or the merge gate; this story has none. The findings below were nevertheless looked for against the code, not the documents.

Severity: **major** = a green result would mean less than it claims, or a pilot-visible lie; **minor** = a cost or a wording.

## Findings

| Id | Sev | Finding | Evidence |
|---|---|---|---|
| O-1 | major | The count in the rail needs the composition on every page, so the stories read (`useStories`), the question read and the projects read move from "only on Cockpit" to "on every page". Nothing measures what that costs. | `Cockpit.tsx` does the reads inside the screen today; `shell.tsx` `Places` has only `store.cards`. |
| O-2 | major | `pruneSnooze` on a composition whose source failed (no asks returned) would erase every snooze of that source; on recovery the asks come back un-snoozed and look "woken". | N-23 as first written prunes against the asks it is given. |
| O-3 | major | N-21 wakes on `ask.version`, but nothing defined the version of a request, the only snoozable real source. | `card.ts` has `fingerprint` and `mainVersion`; the specs never named them. |
| O-4 | major | The shortcuts-off gate is proven only by a text guard and a rehearsal; the engine-down runner cannot press `f` meaningfully (`ready` is false), and `TopBar` is always mounted, so a stale preference is a real failure mode that no rule sees. | `App.tsx` `TopBar` effect has `[ready]` deps; `Inbox.tsx` registers its listener without deps. |
| O-5 | major | The no-double-count rule (N-18) keys on the work item's PR. Neither `08-contracts.md` A-C1 nor `04-architecture.md` §6 says the blocking view row carries the PR; A has "one PR per work item" (AR-A14) but serves it on `show`, perhaps not on `list`. | A-C1 lists `blocking`, `last_transition`, `attempt`; no `pr`. |
| O-6 | major | B's `review_summary` carries no time. RC-W1 wants an age and RC-W3 sorts on it; every PR ask would be `age unknown` and sort last in its tier. The prototype's "35 min" has no source. | B-X5 field list. |
| O-7 | minor | Closing the request panel returns to `#/cockpit`; focus return was unspecified. | `Panel.tsx` `Sheet` uses `dialog.showModal()`. |
| O-8 | minor | Expansion pushes a history entry per toggle, so Back walks through every expansion. | RC-F2 says selection is in the URL; C.1 says every place or layer is one entry. |
| O-9 | minor | `fx` could leak: a place link carrying it, or `#/review?fx=needs` flipping the rail to fixture counts. | `Places` builds `href({page, project})` from the route. |
| O-10 | major | Rules that assert absence (N-47 "no `Nothing waits for you`", N-60 "cards gone") pass on a blank page. | The class of failure AGENTS.md "tests must be able to fail" names. |
| O-11 | major | N-47 races the store: with the engine down it goes `loading`, may read `live` for a tick, then `down` (ST-203 review M-3). | `R-46` needed a polled wait for `not answering`. |
| O-12 | minor | The heading count and the fixture banner share the page head: the banner must not be inside the `h1`. | N-30 reads `h1[data-needs-count]` text exactly. |
| O-13 | major | RC-W5 says acting from the expansion uses "the same verbs and presence rules as the object frame". For requests the frame is the request panel; offering only `Open` is a narrower reading than the requirement. | RC-W5; `Panel.tsx` `Bar` carries the critical-target confirmation and Touch ID. |
| O-14 | minor | The fixture names an invented project (Atlas, AT-xx). | `fixtures.js` header. |
| O-15 | minor | `Settled today` from `store.recent` is "this visit", not today. | `store.tsx` `recent`. |
| O-16 | major | "Open" targets were unspecified: five sources, three screens that will be replaced by C.3 and C.5. | `Cockpit.tsx` `open_` knows three (request, memory question, plan), none for a condition or a PR. |
| O-17 | minor | The snooze wakes on A's `rev` (C-O1), which moves on any transition of the work item, so a snooze can wake for an unrelated change. | `contracts.md` C-O1. |
| O-18 | major | T-5 (red tests for 60 rules plus about 15 render rules) is the largest task of the plan and would be reviewed in one commit. | `04_plan.md` first draft. |
| O-19 | major | PR 3 and PR 4 both flip statuses in `needsSource.tsx`; whichever merges second conflicts. | archi 4: one line each. |
| O-20 | major | Titles, reasons, questions and notes are written by agents (and by memory questions from sessions). Rendering them is an injection surface (markup, control and bidirectional characters, ids with quotes in a CSS selector). ST-203 already crashed on `sel` with a quote (B-2). | `card.ts` `title`, `why`; `Scenarios.tsx` B-2. |
| O-21 | minor | `useShortcuts()` in `shell.tsx` grows an integrator file by one hook. | `shell.tsx` header. |
| O-22 | major | Cycle: PR 1 and PR 2 add no engine write; why not the light cycle for them. | `light-cycle.md`. |
| O-23 | major | T-8 (provider with hooks, announcement diff, prune, route) was assigned to Haiku. | `04_plan.md` first draft. |
| O-24 | minor | Waiting rows may carry verbs A serves (`observation_unavailable`: declare lost). | `cycle/04-architecture.md` §6 table. |
| O-25 | minor | Id tie-break by `localeCompare` would make the order depend on the browser locale. | N-09. |
| O-26 | major | `newAsks` compares to the previous composition; switching the global scope filter changes the list, and every ask newly in view would be announced as `New ask`. | `useScope` filters in the old Cockpit; the provider is global. |
| O-27 | major | Fixture ages come from the real clock: "25 min ago" is exact only at load, and `new` on a 9-minute ask expires 60 s into a run. | `stillOf('new-ask')`: under 600 s. |
| O-28 | minor | Ages do not tick between store changes. | No clock in the store. |
| O-29 | minor | The rail label carries `not read: ...` for the three unwired sources for the whole period between PR 2 and PR 4. | N-29, N-46. |
| O-30 | major | Wiring tasks must not self-certify against a summary. | `execution.md` "Independent reviews at the borders". |
| O-31 | major | PR 1 (shortcuts, More menu, runner test) has nothing to do with Needs you; bundling it in PR 2 would hide it, but a separate PR needs to be justified. | `AGENTS.md`: "A PR too complex to review is split". |
| O-32 | major | A project filter hides an ask whose project is unknown (`inScope` compares `item.project === s.project`), which contradicts "defers, never hides" and the one-count rule for asks the engine cannot place. | `scope.ts` `inScope`. |
| O-33 | major | The `new-ask` moment must animate the arriving row; `Moment` is a span around children and the row is a list item. | `marks.tsx` `Moment`; R-43/R-44. |
| O-34 | minor | Single fixture, three untested sources: the three real adapters are exercised by unit tests only. | N-02 vs `[R]` on the fixture. |
| O-35 | minor | The gist of the three real sources was unspecified, so the expansion would be empty for most real asks. | `card.ts` fields `why`, `session`. |

## Disposition

Each finding was re-checked against the repository. Accepted amendments are numbered **Am-n** and live in `02_specs.md` "Amendments", which wins over the text below it; plan and architecture were edited to match. Scope, navigation, contract rows and the cycle stay with the pilot.

- **O-1 accepted.** T-10 measures the engine calls of one page load before and after the provider with the `observe` hook of `api.ts` (Am-10); archi 4 states the `ponytail:` fallback (a lazy read, the count then says `not read`).
- **O-2 accepted.** `pruneSnooze(map, asks, status)` prunes per source and keeps the entries of any source that is not `read`; literal added to N-23; archi 4 "Pruning".
- **O-3 accepted.** Am-2: `version = <fingerprint>:<mainVersion>`, `undefined` without a fingerprint, with literals. Memory questions and plans stay without a version (N-24, A-5).
- **O-4 accepted in part.** Am-6: the hook mirrors its state to `html[data-shortcuts]`, observable with the engine down, so N-45 proves the always-mounted `TopBar` re-reads at once. The call-site behaviour itself stays a text guard plus the rehearsal (N-78 step 6): stated as a weaker check, not hidden.
- **O-5 accepted as a first step of T-11.** The row must carry the PR; if the merged view does not, it is a stop 3 and a request to A (plan T-11). Until then the dedupe is specified on the assumption F-04 records.
- **O-6 accepted.** Am-9: no invented clock; `age unknown`, sorted after known ages. A request to B for a `since` per part is arbitration A-11 (recommended: ask B, it is one field).
- **O-7 rejected as a change, kept as a check.** `dialog.close()` after `showModal()` returns focus to the element that had it, here the row's `Open` link, if still in the DOM; T-10 verifies by hand and notes it. No rule (it needs a real card).
- **O-8 accepted as specified.** One history entry per expansion is C.1's rule (RC-F2); Back collapsing is the intended behaviour (N-37). No change; named in the PR body.
- **O-9 already covered.** N-63 asserts `fx` is dropped on other pages and never written by a place link; no change.
- **O-10, O-11 accepted.** Am-5: absence rules carry a positive control; N-47 polls for `Local service: not answering` first.
- **O-12 accepted as a DOM note.** The banner is a sibling `p`, not inside the `h1` (archi 5, item 1); N-30 reads the `h1` text exactly.
- **O-13 flagged, not decided.** A-2: the request panel stays the single surface for grant, send back, done, choose and defer; the expansion offers `Open`. Recommended because those gestures carry the critical-target confirmation and the Touch ID window, and a second inline copy would be a second authorization surface (Full-cycle territory, the opposite of what this story set out to avoid).
- **O-14 rejected.** The fixture is labelled and modelled on the pilot-approved prototype; inventing neutral names would make S1 to S4 unreadable against their scenarios.
- **O-15 flagged.** A-10; F-05 in the specs.
- **O-16 accepted.** Am-4b: `routeOf(ask)` table.
- **O-17 accepted as a known limit.** The wake key is C-O1's; it can wake early, never late, so it never hides. Recorded in the risks of the wiring tasks; no change.
- **O-18 accepted.** T-5 split into T-5 (pure, S) and T-5b (render rules, S); plan, state and trace updated.
- **O-19 accepted.** Stated in the plan: PR 3 and PR 4 merge in order of readiness, the second rebases; the conflicting lines are one status flip each.
- **O-20 accepted.** Am-4: `clean()`, text nodes only, no `href` from text, N-35b hostile ask with a live check that nothing executes and `sel` round-trips.
- **O-21 accepted as a cost.** One hook in `shell.tsx`; PR 1 says so (integrator rule).
- **O-22 rejected, reasoning kept.** The story is one intent (the model, the order, the band rules and the write path are decided together) and the breakdown rates it full; splitting the process level across PRs would leave the decisions of PR 2 without a devil's advocate. PR 1 is small and low-risk but is the shortcut gate of the pilot's own keys: kept in the same cycle.
- **O-23 accepted.** T-8 goes to a Sonnet coder.
- **O-24 covered.** N-04 states `observation_unavailable` stays `waiting` with A's verb shown; PR 3 renders served verbs on waiting rows.
- **O-25 accepted.** N-09: code-unit comparison, literal `[B, a, é]`.
- **O-26 accepted.** Am-11: scope change and source status change re-baseline silently; literal in N-50.
- **O-27 accepted.** Am-1: frozen `FIXTURE_NOW`; ages exact; `k4` is 8 minutes.
- **O-28 recorded.** `ponytail:` in archi 4.
- **O-29 accepted as temporary.** Visible honesty until PR 4; removed when the sources are wired.
- **O-30 already in the plan.** Each wiring task has the border review; T-13 and T-14 name the documents the reviewer reads.
- **O-31 accepted.** PR 1 is its own PR (S, merged first), its body explains why it is in this story: the pilot asked C.2 to carry F-13 and the two #515 minors.
- **O-32 accepted and flagged.** Am-8 keeps unknown-project asks under a project filter; it changes today's behaviour, so it is arbitration A-12.
- **O-33 accepted.** Am-7: the row title is wrapped in `Moment id="new-ask"`; N-51 asserts the running animation and its end.
- **O-34 accepted.** The real adapters get literal `[U]` cases built from real `toCard`/`toQuestions` documents; the rehearsal (T-16) is the live check.
- **O-35 accepted.** Am-3: gist of the three real sources specified.

**Verdict: go with the amendments above** (all applied to the files of this directory). No blocker. The three pilot-visible changes (A-1, A-2, A-3) and A-4 must be answered before T-5; the rest are defaults the plan already assumes.

## Pilot arbitrations needed (with recommendations)

Asked in one batch with the wave 2 plan batch. None is a mandatory stop on its own, but A-1, A-3, A-4 change what a contract or a scenario says, and a wiring mismatch with any of them is a stop 3.

1. **A-1 The Cockpit's four right-hand cards leave the home.** Open PRs (the Work badge already shows it), Agents running (Work › Agents), Today's capacity (already editable in Agenda, same helpers), Next 3 slots (no home before C.7). The IA says Needs you has no KPI cards, calendar or PR counts. **Recommend: yes, remove**; accept that "Next 3 slots" is not shown until Agenda and load (C.7), or say now if it must move to Agenda in this story (one small task, not planned).
2. **A-2 No inline grant, send back, done, choose or defer on a request.** The expansion offers `Open` (the existing request panel) and `Snooze`. RC-W5 reads as "same verbs as the frame", and the frame is that panel. **Recommend: accept** (the panel holds the critical-target confirmation and Touch ID; no second authorization surface); the IA's wording is amended in the PR.
3. **A-3 The band of an agent working on a correction.** S4 step 4 and XR-19 say *Waiting on others*; the IA says autonomous work is *Under way*. **Recommend: N-04 as written**: `working` with a merge-blocking fact in `detail` is *Waiting on others*; `working` with none is *Under way*; the owner decides everything else.
4. **A-4 What "critical" and "blocks a merge" mean for B-derived asks.** C's reading until `merge_verdict` is wired (C.3): a full-zone unexplained or partial part is critical; outstanding refusals (known non-empty or unknown) and full-zone lines block the merge. **Recommend: accept as C's labelled reading** and revisit when `merge_verdict` rows are readable; or ask B to serve `blocks_merge` per part in B.3 (cheap if done now).
5. **A-5 Plans and memory questions cannot be snoozed in PR 2** (no engine serves a version for either; the Snooze button is disabled with the reason `no version to wake on`). **Recommend: accept**; A's `waiting_pilot` (PR 3) gives plans a `rev`.
6. **A-6 The fixture is opened by `#/cockpit?fx=needs`, a new `fx` key in `route.ts`** (honoured only on that page, never written by place links), so the rail, the heading and the 390 px bar can be proven equal with the engine down. Alternative: a second row in More › Scenarios, which cannot test the rail. **Recommend: `fx`.**
7. **A-7 Arrow keys only; the IA's `j k Enter o` and verb letters are dropped** (consistent with your decision). Rows are native buttons; arrows, Home and End move between them. **Recommend: accept** and amend the IA line.
8. **A-8 Note limits for a verb that takes a note: 1 to 200 characters, no control character** (RC-R7's reason limits) until A's schema states its own. **Recommend: accept as an assumption**; PR 3 uses A's if it differs.
9. **A-9 Wiring split in two PRs** (A in PR 3, B in PR 4, independent, merged as their engine units land). Alternative: one wiring PR waiting for all three units. **Recommend: two PRs**; the story can then close PR 3 even if B.3 is late.
10. **A-10 `Settled today` is, until A serves ended-today items, the requests that left the list since the page opened** (`store.recent`), with that said under the heading. **Recommend: accept.**
11. **A-11 The age of a PR ask.** B's `review_summary` has no time: PR asks read `age unknown` and sort last in their tier until B serves one. **Recommend: ask B (a `since` per part, one field in B.3)**; a local "first seen" clock is rejected (it would present C's observation as the engine's age).
12. **A-12 A project filter keeps an ask whose project is unknown, marked `project unknown`** (today it is hidden, which contradicts "defers, never hides"). **Recommend: accept** (a visible oddity beats a lost obligation).
13. **A-13 This devil's-advocate pass is the planning session's own.** No Full zone, so none is mandated. **Recommend: accept, unless you want one fresh Sonnet or Opus-medium pass on the plan before the batch** (about one session).

## Risks (carried from the plan)

1. Wave 3 contract drift (field names, descriptor shape, the PR on A's row): stop 3 at each wiring task's first step.
2. The count needs the composition on every page: measured in T-10.
3. `App.tsx`/`route.ts`/`shell.tsx` are integrator files shared with C.3 to C.6: PR 2 is small in them and lands first; the hand-off says so.
4. Render rules run with the engine down: real data is only exercised by `[U]` adapters on real documents and by the rehearsal.
5. The wiring PRs wait on S-A3, S-A6 and B.3, the critical path: PR 1 and PR 2 are useful alone (a better Needs you on today's three sources) if the wave slips.

## Open questions

- **Q-1** Does A's `agents.chantier.list` row carry the work item's PR (repo and number), or only `show`? (T-11 first step.)
- **Q-2** Does B serve `blocks_merge` or `since` per part of `review_summary`? (A-4, A-11; ask B before B.3's plan is final.)
- **Q-3** Is the S4 restart demonstration run by the pilot on a scratch repository, and when? (T-16.)

## UX review fold-in (2026-12-20)

The pilot's independent UX and extensibility review asks for no contract change, no new story, no new field and no priority change; fixtures stay labelled. Three checks land here, as rules on existing tasks:

- **Check 1 (analysis unavailable, complete with no decision and non-empty residue, unknown rationale; RC-R9, RB-R3):** "residue" is B's unexplained remainder, read from B-X5 `lines`. `N-80` (`summaryReading` gives three B-derived readings; `emptyView` keeps `loading`, `empty`, `unavailable` and `openElsewhere`, the last being snoozed and waiting asks, not B's residue) and `N-81` (five `data-presentation` values; the unexplained remainder stays an ask in `Yours`, counted and openable, never styled as empty). N-29's rail label is deliberately unchanged. Open question for B: F-05 of the specs.
- **Checks 2 and 3 (round trip, head moved):** `N-82` (`returnPlan`, by id, never by index), `N-83` (twice, 1440 and 390, four variants including late sources and a reordered list) and `N-84` (`Changed since you left`, verb dropped, wake kept). Needs you is not a `Frame`, so it does not depend on ST-205's `Frame.tsx` fix; it uses the same attribute name (`data-focus-key`) and the same stale phrase. Third consumer rule: ST-205, ST-210 and ST-204 each need `Changed since you left`; the constant lives in `frame.ts` once ST-205 PR 4 merges, the later PR imports it.
- **Not in C.2:** check 4 (old proof's lines against the head) is ST-204's; translation, technical help and prior-decision links stay exploratory. Open risk carried: `history.state` is front-end only, so a reload drops `{verb, version}` and the page falls back to `sel` alone (stated in N-82's `touched`/`wait` boundaries, no engine field added).
