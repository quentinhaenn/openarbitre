# ST-210 — Specs (phase 2): C.2 Needs you

Input: [`01_story.md`](01_story.md) (not changed here). Sources: `03-requirements.md` (RC-W1 to W9, RC-F2 to F4, RC-V2 to V4), `04-information-architecture.md` ("Needs you"), `07-breakdown.md` C.2, `08-contracts.md` (A-C1, A-C6, B-X5, C-O1, C-O4), `contracts.md`, `cycle/04-architecture.md` §6 (blocking view, RA-W2), scenarios S1 to S4, the prototype `06-prototypes/fixtures.js`, and the UI as it stands on `main` after ST-203 (`crates/web/ui/src`). This file states **what must be true**; it decides no scope, navigation or contract change (see "Flags", and the arbitrations at the end of `05_da_review.md`).

## Amendments (devil's advocate, applied before the tests; they win over the text below where they differ)

- **Am-1 Frozen clock for the fixture.** The fixture composes at a fixed `FIXTURE_NOW` (the prototype's 12:06 of 18 December 2026, local time) and every `sinceMs` is `FIXTURE_NOW - age`; the page passes that `now` to `composeAsks`, `ageLine` and `stillOf`. Ages in `[R]` rules are therefore exact strings (`25 min ago`), never patterns, and `new` on `k4` (480 s) cannot expire during a run (O-27).
- **Am-2 Version of a request.** `fromCard` sets `version = <fingerprint>:<mainVersion>` (`mainVersion` omitted with its colon when absent), `undefined` when the card has no `fingerprint` (the same condition under which `pilotCall` refuses). Memory questions and plans have none (N-24). Literal: fingerprint `f9a`, `mainVersion` `7` → `f9a:7`; fingerprint `f9a` alone → `f9a`; none → `undefined` (O-3).
- **Am-3 Gist of the three real sources.** `fromCard`: `why` → `{ basis: 'declared', text: why, by: 'declared by session <id>' }` (`by: 'declared by the agent'` when `card.session` is empty); no `why` → `{ basis: 'unknown', text: 'The agent gave no reason.' }`. `fromQuestion`: `{ basis: 'declared', text: key }`, plus `{ basis: 'inferred', text: proposal(q) }` for a promotion. `fromPlan`: no gist. (O-35)
- **Am-4 Text from an engine or an agent is data.** `clean(text)` (used for titles, reasons, gist texts, notes) removes C0 and C1 control characters, DEL and the bidirectional overrides and isolates (U+202A to U+202E, U+2066 to U+2069); literals: `'a\u0007b'` → `ab`, `'x\u202Ey'` → `xy`, `'ok'` → `ok`. Components render text nodes only (no `dangerouslySetInnerHTML`, no `href` built from text). **N-35b [R]** `Simulate: a hostile ask` adds an ask with id `x"]<b>`, title `<img src=x onerror="window.__pwned=1">` and reason `<script>window.__pwned=1</script>`: the row shows both strings literally, `window.__pwned` stays undefined, the row toggles and `sel` round-trips (`CSS.escape`) (O-20).
- **Am-4b Open targets, `[U]`.** `routeOf(ask)`: source `gesture` → `{ page: 'cockpit', g: <card id> }`; `question` → `{ page: 'knowledge' }`; `plan` → `{ page: 'roadmap', g: <story> }` (as the old `open_`); `condition` → `{ page: 'agents' }` (Work › Agents until C.5 gives the work item a frame); `summary` and `unrouted` → `{ page: 'review' }` (until C.3). The project of the route rides along (`WITH_PROJECT`). Another source value (never produced) gives no `Open` verb (O-16).
- **Am-5 A negative render rule carries a positive control.** A rule that asserts absence (N-47, N-60) first asserts something that would vanish if the page were blank (`[data-needs]`, the band headings). N-47 first waits (polled deadline) for the status line to read `Local service: not answering` (R-46's race) (O-10, O-11).
- **Am-6 The shortcut hook is observable.** `useShortcuts()` mirrors its state to `document.documentElement.dataset.shortcuts` (`on` or `off`). **N-45 [R]** also asserts that activating the Settings control flips that attribute at once, with no reload: the one thing observable with the engine down that proves the always-mounted `TopBar` re-reads the preference (O-4).
- **Am-7 Arrival animates once.** N-51 also asserts, with motion on, a running animation on the new row within `ANIM_START_MS` and none after `ANIM_END_MS` (the `new-ask` moment, R-43 class), by wrapping the row's title in `<Moment id="new-ask" data={{ ageSecs }}>` for asks under 600 s (O-33).
- **Am-8 Scope never hides an ask.** `composeAsks` is given the already scope-filtered asks, and the provider's filter keeps an ask whose `project` is unknown (the row says `project unknown`); today's `inScope` would hide it under a project filter. Literal: scope `{ env: 'all', project: 'atlas' }`; asks with project `atlas`, `other`, and none → `atlas` and none stay, `other` goes; the count equals the visible list (RC-W6). Pilot arbitration A-12 (O-32).
- **Am-9 Age of B-derived asks.** `review_summary` carries no time (B-X5). Until B serves one (arbitration A-11), a summary ask has `sinceMs: undefined`, its meta line says `age unknown` (N-08), it sorts after known ages at equal `blocks` (N-10). No local first-seen clock is invented (O-6).
- **Am-11 A change of scope is not an arrival.** The provider re-baselines `prevIds` silently when the global scope (`useScope`) changes or a source flips its status from not-read to `read`: `newAsks` is called with the new ids as both previous and current, so switching project reveals no `New ask:` announcement. **N-50** gains the literal case: previous ids `{k1}` under scope `atlas`, now `[k1, k2]` under scope `all` after a scope change → `[]`; the same list without a scope change → `['New ask: <k2 title>']` (O-26).
- **Am-10 Reads per page are measured.** T-10 records, with the `observe` hook of `api.ts`, the engine calls of one page load on `#/review` and `#/cockpit` before and after the provider, in the PR body (O-1).

## Conventions

- **Test layers.** `[U]` pure `node --test` on a `.ts` module, no DOM. `[F]` `node --test` that reads files (a guard, a mirrored constant). `[R]` render check: scripted headless Chrome over DevTools (C-AR-17), run against the built UI served by the runner **with the engine down** (the store reads `down`; R-46's constraint, ST-203 review M-3), viewports 1440x900 and 390x844. `[W]` wiring check against the merged engine's real JSON (PR 3, PR 4 only; a golden sample captured from the engine's own tests is the offline form).
- **Literal values.** Expected values are written out. A rule's "boundary" lines are part of the rule: each is a case the test must contain. Ages are written as `age(secs)` words (`motion.ts`: `just now` under 120 s, `18 min ago`, `2 h ago`).
- **Fixture.** Every `[R]` rule runs on the labelled fixture `F-NEEDS` (below) through `#/cockpit?fx=needs`, because with the engine down no real ask exists. The real sources are exercised by `[U]` adapter tests and by the rehearsal (T-16).
- **DOM contract for render checks** (names fixed here so skeleton and tests agree): the page root `[data-needs]`; bands `section[data-band="yours|snoozed|waiting|underway|settled"]` with a heading `h2`; a row `li[data-ask="<id>"][data-kind="<kind>"]`; inside it `button[data-toggle][aria-expanded]` (the title), `[data-kind-word]`, `[data-reason]`, `[data-meta]`, `[data-blocks]`, verbs `[data-verb="open|snooze|unsnooze|<served name>"]`, the expansion `[data-expansion]`; the heading count `h1[data-needs-count]`; the not-read line `[data-not-read]`; the fixture group `[role=group][aria-label="Fixture controls"]`. Landmarks as in ST-203 (`nav[aria-label="Places"]`, `[data-live-region]`, `[data-status-line]`).
- **Rule ids** `N-nn` are unique across the story; the trace table at the end gives layer, RC id, scenario step and task.

## The fixture `F-NEEDS` (labelled, deleted when the last wiring PR lands)

Shapes follow `08-contracts.md` (A-C1, A-C6, B-X5) and the prototype `fixtures.js`; nothing here is engine output. Times are relative to a fixed `now`. **Default state** (five asks, as the prototype's `asks`, so S1 and S2 read the same):

| id | kind | Critical | Title | Reason | Raised by | Age | Blocks | Version |
|---|---|---|---|---|---|---|---|---|
| `k3` | review | yes (Full zone) | `#33 Share access: admin check relaxed` | `Partial block in a Full zone: the authorization line is explained by nothing.` | `coder · AT-10` | 35 min | `merge of AT-10` | `rev-33-a` |
| `k1` | decide | no | `Grace period after a share link expires` | `REF-01 v2 proposed by spec-writer: a reader who opened before noon keeps 15 minutes.` | `spec-writer · AT-12` | 18 min | `AT-12 · T-3 code the grace`, `AT-12 · T-4 tests at 12:15` | `rev-12-b` |
| `k5` | unblock | no | `coder needs the staging bucket name` | `Blocked 25 min: the name is not in the store and the agent may not guess it.` | `coder · AT-14` | 25 min | `AT-14 · T-2` | `rev-14-c` |
| `k2` | review | no | `#476 Conformance check now tests each module alone` | `1 high decision contradicts spec rule RG-ST04-5.2; its test was not run.` | `pilot · conformance-fast` | 2 h | none | `rev-476-a` |
| `k4` | recheck | no | `#29 Upload limit changed after you accepted` | `You accepted amount ≤ 5 000. The new head says ≤ 50 000.` | `coder · AT-8` | 8 min | none | `rev-29-b` |

Waiting on others (3): `AT-15 launch pending: starting the reviewer` (owner `system`, since 3 min); `AT-8 paused by the provider until 14:00` (owner `provider`, `limit_until`); `AT-10 the coder is correcting 1 rejected decision` (owner `session s-11`, condition `working`, detail `rejection_outstanding`). Under way (3): `test-author · AT-15 · Skeleton · wrote tests/revoke.rs · 2 min ago`; `coder · AT-11 · Code · nextest: 41 passed · 6 min ago`; `reviewer · AT-9 · Review · read 07_review.md · 11 min ago`. Settled (2): `AT-7 Rename share to link in the UI · merged by you · 10:12`; `INV-01 verified · law verify · 31 activations · 11:40`. Sources (N-25): `k1`, `k5`, `k7` are `condition`; `k2`, `k3`, `k4` are `summary`; `k8` is `unrouted`; `k6` is `plan`; `k9` is `gesture`. Each ask has a `gist` of statements (`k5`: `fact` "The session asked one question and stopped." by `session s-coder-at14`; `k1`: `intent` / `fact` / `unknown` as in the prototype) and `k1`..`k4` carry the prototype's "What follows each choice" rows with their provenance.

**Fixture controls** (each sends nothing; each says `Fixture: nothing was sent` through the live region where it is a pilot gesture): `Simulate: an ask arrives` adds `k7` (unblock, critical, `test-author · AT-15 asks: may red tests touch the access check?`, blocks none, version `rev-15-a`); `Simulate: a clarification with no recipient` adds `k8` (N-57); `Simulate: a plan to review` adds `k6` (plan, `AT-13 plan: bulk download of a share`, no version); `Simulate: a request with no reason` adds `k9` (decide, `Pick the release channel`, no reason, no version); `Simulate: a new version of <title>` for the first Yours ask (changes its `version`: the snooze wake, N-27); `Simulate: plan reviews cannot be read` (N-48). Order literals on this fixture: default `[k3, k1, k5, k2, k4]`; with `k7`: `[k3, k7, k1, k5, k2, k4]`; with `k8`: `[k8, k3, k1, k5, k2, k4]` (older first inside the tier, N-09).

## A. Kinds, owners, bands (AC-1; `needs.ts`, `needsAdapters.ts`)

**N-01 [U] Kind table.** `kindMark(kind)` returns the word and rune id; an own-key lookup on a frozen table (never `table[kind]`):

| kind | word | rune id |
|---|---|---|
| `decide` | `Decide` | `naudiz` |
| `review` | `Review` | `ingwaz` |
| `recheck` | `Review again` | `bent-stave` |
| `unblock` | `Unblock` | `thurisaz` |
| `plan` | `Plan review` | `open-frame` |
| anything else (`other`) | the condition id verbatim, or `Open item` when there is none | `perthro` |

Boundary: `kindMark('constructor')`, `'__proto__'`, `'toString'`, `''`, `null`, `undefined`, `42` all return the `other` row without throwing. All six rune ids exist in `GLYPHS` and are pairwise distinct; each word is non-empty (a kind is never a glyph alone, RC-F3 spirit). C invents no kind: an unrecognised condition becomes `other`, never one of the five.

**N-02 [U] Kind of the three sources that exist.** `fromCard`, `fromQuestion`, `fromPlan` (adapters over `Card`, `Question`, `PlanEntry`): request form `authorize` → `unblock`; `by_hand` → `unblock`; `decision` → `decide`; a request in state `stale` → `recheck` whatever its form; in state `blocked` → `unblock`; a memory question (`promotion` or `contradiction`) → `decide`; a plan entry → `plan`. Owner is `pilot` for all three. Ids: `g:<card.id>`, `q:<question.id>`, `p:<entry.story>`. `critical` is `card.critical` (the server's flag), `false` for the others. Boundary: a card with `deferredUntil` in the future keeps its kind (the snooze is a separate fact, N-24).

**N-03 [U] Owner parsing.** `parseOwner(raw)` accepts A's strings exactly: `pilot` → `{type:'pilot'}`; `system` → system; `provider` → provider; `session <id>` (one space, one token) → session with that label; `story <id>` → story. Everything else, case or space included, is `{type:'unknown'}`: `Pilot`, ` pilot`, `pilot `, `pilot of the day`, `session`, `session  s-7`, `story`, `''`, `null`, `undefined`, `7`, `{}`.

**N-04 [U] Band.** `bandOf(ask)`: owner `pilot` → `yours`; owner `unknown` → `yours` with `ownerUnknown: true` (the row says `owner unknown`); owner session, provider, system or story → `waiting`, **except** condition `working` with owner session and no `BLOCKING_DETAIL` fact in `detail` (`rejection_outstanding`, `rejection_unknown`, `pr_patch_changed`) → `underway`. Literal cases, each its own assertion: (`working`, `session s-7`, detail `[]`) → `underway`; (`working`, `session s-11`, detail `['rejection_outstanding']`) → `waiting`; (`working`, `session s-11`, detail `['pr_patch_changed']`) → `waiting`; (`launch_pending`, `system`) → `waiting`; (`limit_until`, `provider`) → `waiting`; (`prerequisite_open`, `story st-12`) → `waiting`; (`observation_unavailable`, `system`) → `waiting` (A offers "declare lost"; the verb shows on the waiting row, the band stays the engine's: RC-W9); (`waiting_pilot`, `pilot`) → `yours`; (`working`, `''`) → `yours`; (`working`, `Session s-7`) → `yours`.

**N-05 [U] Fail-safe: never hidden, never demoted.** Four overrides of the owner rule, from RC-W9: a condition in `ALWAYS_YOURS = {rejection_unknown, delivery_failed}` and an `unrouted` request are `yours` whatever owner is served (`rejection_unknown` is served with owner `system`: literal case → `yours`); a part of `review_summary` that is `unknown` is `yours`; a condition id outside RA-W2's vocabulary (`frobnicated`) owned by `pilot` is `yours` kind `other` with the id as its word; the same with an unknown owner is `yours` with `ownerUnknown`. The partition is total: every ask is in exactly one band.

**N-06 [U] Condition to kind (A's vocabulary, RA-W2; only pilot-owned or ALWAYS_YOURS conditions get a kind word).**

| `blocking.condition` | kind | Note |
|---|---|---|
| `waiting_pilot` | `decide`; `plan` when the row's phase is `plan` | "Plan ready for your decision" |
| `rejection_outstanding` | `decide` | "1 decision rejected: send back?" |
| `rejection_unknown` | `unblock` | "Cannot read the rejections of this PR: merge blocked"; no verb |
| `pr_patch_changed`, `law_changed_since_plan` | `recheck` | |
| `merged_outside` | `decide` | verb `end` as served |
| `session_lost`, `no_live_session`, `launch_refused` (terminal, owner pilot), `request_open`, `delivery_failed` | `unblock` | |
| any other id | `other` | N-05 |

A non-pilot row (waiting, under way) shows no kind word: rune `ehwaz` and the word `Waiting on <owner label>`, or rune `raido` and `Under way`, then A's readable state (`detail` text) as the reason. Phase names and field names above are as `04-architecture.md` §6 writes them; `[W]` N-67 verifies them against the merged view (a mismatch is a stop 3).

**N-07 [U] Reason line.** `reasonLine(raw)`: `undefined`, `null`, `''`, `'   '`, `'\n'`, a non-string → `no reason given`. Otherwise the text trimmed, first line only, at most 140 characters: exactly 140 kept; 141 becomes the first 139 plus `…`; `'a\nb'` → `a`; leading and trailing blanks removed; a string of 141 surrogate pairs is cut on a code point, never inside a pair. The full text stays available in the expansion (N-35).

**N-08 [U] Age line.** `ageLine(sinceMs, nowMs)` is `age((nowMs - sinceMs) / 1000)` of `frame.ts`: 18 minutes → `18 min ago`; 119 s → `just now`; `sinceMs` after `nowMs` (clock skew) → `just now`; `sinceMs` undefined, `NaN` or not a number → `age unknown`.

## B. Order (AC-2; `needs.ts`)

**N-09 [U] RC-W3, literal.** `orderAsks(asks, nowMs)` sorts by: tier 1 first (`critical || mergeBlocked`), then `blocks` descending, then age descending (older first), then `id` ascending by UTF-16 code units (`a < b`, never `localeCompare`: ids `B`, `a`, `é` order `[B, a, é]`). Input ids with (tier, blocks, age): `a1` (tier 1, 0, 600 s), `a2` (tier 1, 2, 300 s), `a3` (no, 5, 60 s), `a4` (no, 5, 6000 s), `a5` (no, 5, 6000 s), `a6` (no, 5, since unknown). Expected `[a2, a1, a4, a5, a3, a6]`. Fixture literals (the table above): default `[k3, k1, k5, k2, k4]`.

**N-10 [U] Boundary values.** `blocks` that is negative, `NaN`, `Infinity`, fractional (`2.7`), a string or undefined counts as the integer part when finite and `>= 0` (`2.7` → 2), else 0. An age in the future counts 0. A missing `since` sorts after every known age at equal `blocks`. Each is its own case with ids chosen so only that rule decides.

**N-11 [U] Total and deterministic.** For the 12 asks of a literal list (with ties on every key) and six literal permutations of it, `orderAsks` returns the identical id sequence; the input array is not mutated (frozen input does not throw); two asks with the same id and the same keys keep the same relative result across permutations (the id tie-break is the last key).

**N-12 [U] Tier.** A non-critical ask with `mergeBlocked: true` sorts inside tier 1: ids `m1` (`mergeBlocked`, 0 blocks, 10 s) and `c1` (not tier 1, 9 blocks, 10 000 s) → `[m1, c1]`. `urgent` (count of tier 1) is what the rail's red pill shows (N-28). The final meaning of "critical" for B-derived parts is C's reading until C.3 reads `merge_verdict` (arbitration A-4).

## C. Composition (AC-3; `needs.ts`, `needsAdapters.ts`)

`composeAsks({ asks, settled, snooze, now, status })` is pure. `status` gives each source one of `read`, `unread` (a read is still loading), `failed` or `not_wired` (N-46). It returns `{ yours, snoozed, waiting, underway, settled, partial, counts }`.

**N-13 [U] Partition and union.** Every input ask appears in exactly one of `yours`, `snoozed`, `waiting`, `underway`; asks with the same `id` collapse to the first; ids are source-prefixed so the same id from two sources cannot happen except by an adapter bug (a test builds that bug and asserts the first wins and the list stays unique). On the fixture, `yours.length + snoozed.length + waiting.length + underway.length` equals the number of distinct ids.

**N-14 [U] RC-W9 case 1: every verdict given, a refusal outstanding.** A: work item `AT-10`, PR `#33`, `blocking = {condition: rejection_outstanding, owner: 'pilot', since: T, detail: []}`. B: `review_summary(#33)` with `decisions: {to_review: [], stale: []}`, `outstanding_rejections: known([r1])`. Result: exactly one ask for this situation, `c:at-10:rejection_outstanding`, kind `decide`, band `yours`; **no** ask from B's `outstanding_rejections` part (N-18). Count `now = 1`.

**N-15 [U] Case 2: the same while a correction attempt works.** A: `blocking = {condition: working, owner: 'session s-11', detail: ['rejection_outstanding']}`. Result: no ask in `yours`; one row in `waiting` (condition `working`, owner label `session s-11`) whose reason reads `1 decision rejected earlier; merge blocked until you re-review it` (from `detail`); B's part not emitted. `counts.now = 0`. The band is A's owner, not C's inference.

**N-16 [U] Case 3: the refusal cleared by a later acceptance.** A: no `blocking` for `AT-10`; B: `outstanding_rejections: known([])`, no decisions pending. Result: no ask for AT-10 or #33; `counts.total = 0`.

**N-17 [U] Case 4: unknown parts.** B: PR `#37` with no work item, `outstanding_rejections: unknown('store unreadable')` and `decisions.to_review: unknown`. Result: one ask for `#37`, band `yours`, reason `Cannot read your refusals: merge blocked`, never `no reason given`, never an omitted part; `mergeBlocked: true`; the expansion lists each unknown part as `unknown` (N-35). A PR whose every part is `known` and zero produces no ask. `report.status = unavailable` alone produces no ask (B says "no decision list and nothing implied", RC-R2).

**N-18 [U] One ask per PR, no double count with A.** B's summary yields one ask per PR (id `r:<pr>`), kind `review`, or `recheck` when `decisions.stale` is non-empty, reason built from its non-zero parts in a fixed order (`outstanding refusals`, `unexplained lines in a Full zone`, `decisions to review`, `stale decisions`, `open requests`: first part's words, then `+ n more`). When A serves, for the PR's work item, a condition in `{rejection_outstanding, rejection_unknown}` or `working` whose `detail` holds one of them, the **outstanding refusals part of B is dropped** (A owns it, XR-19). Literal: PR `#33` with `AT-10` as in N-14 plus `decisions.to_review: [d-lock]` → two asks, `c:at-10:rejection_outstanding` and `r:#33` (reason `1 decision to review`), count `now = 2`; the same without the A condition → one ask `r:#33` whose reason is `1 outstanding refusal, + 1 more` (the refusal part comes first).

**N-19 [U] A plan is one ask.** The legacy plan source (`p:<story>`) and A's `waiting_pilot` of the work item of the same story collapse into A's ask when A's view `status` is `read`; when A's view is `failed` or `not_wired` the legacy ask stays. The match is on the normalised story key (`trim().toUpperCase()`): `st-12` equals `ST-12`; `ST-12` does not equal `ST-120` or `ST-1`.

**N-20 [U] What an ask blocks, only what is known.** `blocks` is built by the adapters from facts the engines serve and nothing else: the merge of the ask's PR when `mergeBlocked` (`merge of #33`); the stories whose own condition is `prerequisite_open`, `prerequisite_abandoned` or `prerequisite_not_started` naming the ask's story (`AT-12 · T-3` style names are **not** derivable and are not invented). Literal: story `ST-12` reopened with a dependent `ST-13` in `prerequisite_open` → `blocks = ['ST-13']` on `ST-12`'s ask. An ask with nothing known has `blocks = []` and the screen says `blocks nothing known` where it must say something (N-26), never `blocks nothing`. The fixture states its blocks explicitly (it is the prototype's data, labelled).

## D. Snooze (AC-4; `snooze.ts`)

**N-21 [U] The wake rule.** `isSnoozed(map, ask, nowMs)` is true iff the ask is `yours`-owned (owner `pilot`) and either `ask.version` is a non-empty string equal to `map.get(ask.id)`, or `ask.deferredUntilMs > nowMs` (a request deferred through the existing "Remind me", `deferredUntil` of the card). Literal: map `{k1: 'rev-12-b'}`; `k1` at `rev-12-b` → snoozed; at `rev-12-c` → not snoozed (woken); at `undefined` → not snoozed; `k1` with a waiting owner → not snoozed; an ask whose `deferredUntilMs` is `nowMs + 1` → snoozed; `nowMs` or earlier → not.

**N-22 [U] Snoozing.** `snooze(map, ask)` returns `{ ok: true, map }` with `id → version` added (a new `Map`, the input untouched), idempotent; returns `{ ok: false, why: 'no version to wake on' }` when the ask has no version (a plan with no digest, N-24 note), `{ ok: false, why: 'only your asks can be snoozed' }` for a non-pilot ask. `unsnooze(map, id)` removes it; unknown id → same content.

**N-23 [U] Pruning.** `pruneSnooze(map, asks)` keeps an entry only for an id still present **and** at the stored version; literal: map `{k1: 'a', k2: 'b', k9: 'c'}`, asks `k1@a`, `k2@b2` → `{k1: 'a'}` (k2 woke, k9 gone). Pruning never changes a count: it runs after `composeAsks`, on its input. **Per source:** `pruneSnooze(map, asks, status)` keeps the entry of an id whose source status is not `read` (a failed read returns no asks and must not erase the snoozes of that source: literal, `status.conditions = 'failed'`, map `{c:at-10:x: 'v'}`, asks `[]` → map unchanged).

**N-24 [U] Defers, never hides.** For each of six literal (asks, map) pairs (a snoozed critical ask; a snoozed mandatory ask; a deferred card; an ask with no version in the map; a map holding ids of absent asks; an empty list): the multiset of ids in `yours ∪ snoozed` is identical with the map and with an empty map; `counts.total` is identical; every `snoozed` row carries a non-empty `wakesOn` and a `blocks` line. A critical snoozed ask is still counted in `counts.critical`. Plans and memory questions have **no version in PR 2** (no engine serves one): their `Snooze` verb is rendered disabled with the reason `no version to wake on` (arbitration A-5).

**N-25 [U] What wakes it, in words.** `wakesOn(ask)`: source `gesture` → `this request changes`; `condition` → `this work item reaches a new revision`; `summary` → `this pull request, its report or your review changes`; `unrouted` → `this clarification is routed or answered`; a card deferred by time → the existing `deferredLine`: `Reminds you at 14:02 UTC` (from `deferredUntil = 14:02 UTC`). A snoozed row also shows `Blocks: <names joined by " · ">` or `blocks nothing known` (N-20).

**N-26 [U] Storage is hostile.** `loadSnooze(store)` reads key `needs.snooze` as JSON `{ "<id>": "<version>" }` into a `Map`; invalid JSON, an array, `null`, a number, values that are not strings, and the keys `__proto__`, `constructor`, `toString` give an empty map or skip that entry without polluting any prototype (`Object.keys(Object.prototype)` unchanged; `new Map()` lookups). A `store` whose `getItem` throws gives an empty map. `saveSnooze(store, map)` returns `false` when `setItem` throws (quota, private mode) and the page keeps the map in memory for this visit. Ids and versions longer than 200 characters are dropped on load (a poisoned value cannot grow the page).

**N-27 [R] Snooze in the page.** On the fixture: activating `Snooze` on `k5` (a) sends no request (the non-GET and non-`/api/` resource log of R-52 is unchanged); (b) moves the row into `section[data-band="snoozed"]` whose heading reads `Snoozed · 1`; (c) leaves `h1[data-needs-count]` at `Needs you · 5` and the rail label unchanged; (d) the row shows `Wakes when this work item reaches a new revision` and `Blocks: AT-14 · T-2`; (e) the live region says `Snoozed: coder needs the staging bucket name. Wakes when this work item reaches a new revision.`; (f) focus is on that row's `Stop snoozing` button, never on `body`; (g) a reload keeps the snooze (`needs.snooze` in `localStorage`); (h) `Simulate: a new version of coder needs the staging bucket name` returns it to `Yours`, the live region says `Woke: coder needs the staging bucket name`, focus unchanged.

## E. One count (AC-5; `counters.ts`)

**N-28 [U] Count.** `needsCount(composed)` returns `{ now: yours.length, snoozed: snoozed.length, total: now + snoozed, urgent }` where `urgent` is the number of tier-1 asks (N-12) **among `yours` and `snoozed`**; `waiting`, `underway` and `settled` are never counted. Literal: four pilot asks (one tier-1, one of the four snoozed and not tier-1) + 2 waiting + 1 underway + 4 settled → `{ now: 3, snoozed: 1, total: 4, urgent: 1 }`; the same with the tier-1 ask snoozed → `{ now: 3, snoozed: 1, total: 4, urgent: 1 }`; no asks → `{ 0, 0, 0, 0 }`.

**N-29 [U] Words.** `needsBadge(counts, partial)` returns `{ urgent, rest: total - urgent, label }` with `label`: total 0 → `Nothing waits for you`; else `<now> to handle now`, then `, <snoozed> snoozed` when snoozed > 0, then ` (<urgent> critical)` when urgent > 0. Literals: `{5,0,5,1}` → `5 to handle now (1 critical)`; `{3,1,4,1}` → `3 to handle now, 1 snoozed (1 critical)`; `{0,2,2,0}` → `0 to handle now, 2 snoozed`; `{1,0,1,0}` → `1 to handle now`. With `partial = ['plan reviews']` the label gets ` · not read: plan reviews` (several: joined by `, `); with `partial` non-empty and `total` 0 the label is `Not read: <names>`, never `Nothing waits for you`. The heading text is `Needs you · <total>` (`Needs you` alone when total is 0); a band header is `Yours · <now>` and `Snoozed · <snoozed>`.

**N-30 [R] The same number three times.** On the fixture at 1440: the `Needs you` entry of `nav[aria-label="Places"]` has an element with `aria-label` equal to `5 to handle now (1 critical)`; `h1[data-needs-count]` reads `Needs you · 5`; the `Yours` band header reads `Yours · 5`. After snoozing `k5`: rail label `4 to handle now, 1 snoozed (1 critical)`, heading `Needs you · 5`, `Yours · 4`, `Snoozed · 1`. At 390 the bottom bar entry carries the same label as the rail (one `nav`, one component). `[F]` guard: no file other than `counters.ts` computes a Needs you total (`shell.tsx` and `NeedsYou.tsx` import `needsBadge`); the former `LevelCount critical={cards...}` call in `shell.tsx` is gone.

## F. Row anatomy and the screen (AC-6; `screens/NeedsYou.tsx`)

**N-31 [R] A row, literally (default fixture, 1440).** Row `k5`: `[data-kind-word]` reads `Unblock` and holds, before it, an `svg[aria-hidden]` (rune `thurisaz`); the title button reads `coder needs the staging bucket name`; `[data-reason]` reads `Blocked 25 min: the name is not in the store and the agent may not guess it.`; `[data-meta]` reads `you · raised by coder · AT-14 · 25 min ago`; `[data-blocks]` reads `Blocks 1: AT-14 · T-2`; the verbs present are `Open` and `Snooze` and no others. Row `k2` has no `[data-blocks]` text claiming a count (`blocks nothing known` is not drawn on an unsnoozed row, N-20). Row order within `Yours` is `[k3, k1, k5, k2, k4]` (the DOM order of `[data-ask]`).

**N-32 [R] Critical is a word.** Row `k3` contains the text `Critical` (an element with `data-critical`), and no other default row does. With all `color`, `font-style`, `font-family` and `background` neutralised by injected CSS, the kind word, the rune, `Critical`, the reason and the age are all still in the row's text.

**N-33 [R] The four bands.** Headings `Yours · 5`, `Waiting on others · 3`, `Under way · 3`, `Settled today · 2`, in that DOM order; `Settled today` is collapsed (`<details>` without `open`) and its two lines appear on opening; a waiting row reads (for the correction row) `Waiting on session s-11`, `AT-10 the coder is correcting 1 rejected decision`, and `merge blocked until you re-review it` — it has no `Snooze` (it is not the pilot's) and its verbs are exactly those the fixture serves for it (`Open`); an under-way row is one line `coder · AT-11 · Code · nextest: 41 passed · 6 min ago` and no verb. `Snoozed` is absent when empty.

**N-34 [R] No reason.** After `Simulate: a request with no reason`, the new row's `[data-reason]` reads `no reason given`.

**N-35 [R] The expansion's content.** Expanding `k5` shows, in `[data-expansion]`, the statement `The session asked one question and stopped.` with its register mark `fact`/`observed` and its source `session s-coder-at14`, using the `Statement` component (`data-register="fact"`); expanding `k1` shows its three statements with `unknown` first (`Whether the owner of the document was told links may outlive their end time.`, register `unknown`), then the others, and the rows `If you accept`, `If you refuse`, `If you wait` each with their provenance. A statement of an ask that has none is not drawn; an ask with no `gist` and no consequences expands to its full reason text only. Nothing in the expansion is invented: every line has a `by` source or the register `unknown`.

## G. Expansion and keys (AC-7)

**N-36 [R] Expand in place.** Pressing `Enter` on `k5`'s title button (`page.press`) sets `aria-expanded="true"`, shows `[data-expansion]` under that row, and the URL holds `sel=k5` (`#/cockpit?fx=needs&sel=k5`); expanding `k1` collapses `k5` (one `sel`). A second `Enter` collapses and clears `sel`.

**N-37 [R] Back, reload, hostile `sel`.** After expanding `k5`, `history.back()` collapses it and the focus is on its title button; a reload of the expanded URL expands it again; `sel=zz` (unknown id) expands nothing and raises no console error; `sel=%22%5D%5B` (a quote and a bracket) and `sel=__proto__` do not throw (selection is compared by equality and located with `CSS.escape`, ST-203 B-2); `sel` of a snoozed ask expands it inside `Snoozed`.

**N-38 [U] `stepFocus(key, cur, n, wrap)`.** Pure (`roving.ts`, reusing `moveCur` of `inbox.ts`): `ArrowDown`/`ArrowUp` move by one, `Home` → 0, `End` → `n - 1`; without `wrap` the ends hold (`ArrowUp` at 0 → 0), with `wrap` they wrap; `n = 0` → `null`; `cur` out of range is clamped first; every other key returns `null`, in particular `j`, `k`, `o`, `a`, `s`, `d`, `x`, `b`, `f`, ` ` and `Enter` (handled natively by the button).

**N-39 [R] Arrows between rows.** From the first row's title button, `ArrowDown` twice focuses the third row's title button (`k5`), `End` the last (`k4`), `Home` the first (`k3`); at the last row `ArrowDown` stays; `Tab` from a title button reaches that row's `Open` then `Snooze` then the next row's title (an ordered subsequence of the Tab walk).

**N-40 [R] No single-key shortcut is added.** With focus on `k1`'s title button, pressing each of `j k o a s d x b` and `f` leaves the URL, the focused element, the live region and the request log unchanged (`f` opens the capture only when the engine is up, which the runner is not; the unit N-43 covers the gate). `Escape` inside an expansion collapses it and returns the focus to its title button.

## H. The shortcuts-off setting (AC-8; `shortcuts.ts`)

**N-41 [U] Preference.** `shortcutsOn(store)` is `true` by default; stored `off` → `false`; stored `on` → `true`; anything else (`OFF`, `0`, `false`, `''`, `maybe`) → `true` (shortcuts stay as shipped; a corrupt value never removes a key silently); a store whose `getItem` throws → `true`.

**N-42 [U] Writing.** `setShortcuts(on, store)` stores `on` or `off` under the key `shortcuts` and returns `true`; a throwing `setItem` returns `false` and does not throw.

**N-43 [U] The capture key behind the gate.** `captureKey(e, on)` is `on && isCaptureKey(e)`: `on = false` returns `false` for `f` and `F`; `on = true` keeps today's results (`f` plain → `true`; `Ctrl+f`, `Meta+f`, `Alt+f` → `false`; `f` with target `INPUT`, `TEXTAREA`, `SELECT` or a content-editable → `false`).

**N-44 [U] The Inbox keys behind the gate.** `inboxKey(e, rows, sel, cur, on)` is `on ? inboxStep(e, rows, sel, cur) : null`. With `on = false` and non-empty `rows`, each of `j k x ' ' s b d a` returns `null`. With `on = true`, `j` on three rows at `cur = 0` returns `{ kind: 'move', cur: 1 }` (the existing result, unchanged), and typing in a field still returns `null`.

**N-45 [R] The control.** `#/settings` has a control named `Single-key shortcuts` (`button`, `aria-pressed`), with the sentence `F opens the capture. In the Inbox: j and k move, x or space select, a accepts, s b d send.` next to it; it is on by default; activating it with `Enter` stores `shortcuts=off` in `localStorage` and survives a reload; a stored `maybe` shows it on. `[F]` guard (weaker, stated): `App.tsx` and `screens/Inbox.tsx` call `captureKey` and `inboxKey` and do not import `isCaptureKey` or `inboxStep`. The behaviour at the call site is proven in the rehearsal (T-16: setting off, `f` and `j` do nothing).

## I. Honesty: sources and states (AC-9)

**N-46 [U] What is not read.** Source ids `gestures`, `questions`, `plans` (read from today's engine) and `conditions`, `summaries`, `unrouted` (A and B). `statusNote(status)` returns the words: `not_wired` → `Not yet read: work-item conditions (S-A3), unrouted clarifications (S-A6), review summaries (B.3).` listing only the `not_wired` ones, with the engine unit that will make each real; `failed` → `<source label> could not be read.`; `unread` → nothing (the loading state shows). `partial` of `composeAsks` is the list of labels whose status is not `read`, in a fixed order (`requests`, `memory questions`, `plan reviews`, `work-item conditions`, `unrouted clarifications`, `review summaries`).

**N-47 [R] Service down.** With the engine down and no `fx`: the page has `h1` `Needs you`, the existing service-down alert of `App.tsx`, the line `Cannot read what waits for you: the local service does not answer.`, **no** text `Nothing waits for you`, and no `Needs you · 0` count claim.

**N-48 [R] A source that fails.** `Simulate: plan reviews cannot be read` on the fixture: a `[data-not-read]` line reads `Plan reviews could not be read.`, the rail label gains ` · not read: plan reviews`, and the heading still counts only what was read.

**N-49 [U] Empty is claimed only when everything was read.** `emptyState(composed)` is `Nothing waits for you` + `Agents ask here when they need you.` only when `counts.total === 0` and every source status is `read`; when `total === 0` and any source is not read it returns the not-read line instead; while any status is `unread` it returns `loading`.

## J. Arrival and announcement (AC-10)

**N-50 [U] `newAsks(prevIds, asks)`.** `prevIds` is the set of ids of `yours` after the previous composition, or `null` before the first one. Returns, in display order, the announcements: `prevIds === null` → none (first load); an id in `yours` not in `prevIds` and not previously snoozed → `New ask: <title>`; an id that was in `snoozed` and is now in `yours` → `Woke: <title>`; an id that left → none; more than three → the first three then `and <n> more new asks`. Literal: prev `{k1}`, now `[k7, k1]` → `['New ask: test-author · AT-15 asks: may red tests touch the access check?']`; prev `null` → `[]`; four new → three lines then `and 1 more new ask`; five new → three lines then `and 2 more new asks`.

**N-51 [R] Arrival does not move the focus.** With focus on `k2`'s title button, `Simulate: an ask arrives` (a control outside the list, so focus is first set back to `k2`): the live region reads `New ask: test-author · AT-15 asks: may red tests touch the access check?`; `document.activeElement` is still `k2`'s title button; the new row is second in `Yours` (`[k3, k7, ...]`), has `Critical`, and contains `[data-still="new-ask"]` with text `new`.

**N-52 [R] First load is silent.** Fifteen hundred milliseconds after loading the fixture, the live region text is empty and no row has `[data-still="new-ask"]` unless its age is under 600 s (the `k4`, 8 minutes, row does show `new` — assert it, it is data, not an event).

**N-53 [R] Motion off.** Under `prefers-reduced-motion` and under `html.no-anim`, `Simulate: an ask arrives` runs no animation (`getAnimations()` is empty on the row) and the word `new` is on screen (the still equivalent of the `new-ask` moment, R-44 class).

## K. 390 px (AC-11)

**N-54 [R] One column.** At 390 the page has no horizontal overflow (`document.documentElement.scrollWidth <= 390 + LAYOUT_TOL_PX`, ignoring `[data-scroll]`), the bands stack, and the Places bar keeps its five entries.

**N-55 [R] Touch and type floors.** At 390 every row title button and every verb button of the fixture is at least 44 px high (`TOUCH_H_PX`), and no text inside `[data-needs]` is below 13 px (`FONT_FLOOR_PX`).

**N-56 [R] The bar says the same.** At 390 the `Needs you` entry of the bottom bar carries the label of N-30 (it is the same `nav`); the heading reads `Needs you · 5`.

## L. Unrouted and PR without a work item (AC-12)

**N-57 [U] Unrouted clarification.** `fromUnrouted(u)` over `{ id, pr: { number, title }, asked_at, question }` gives: id `u:<id>`, kind `decide`, title `#37 Bump the PDF library: your clarification has no recipient`, reason `You asked why the font default changed. No session owns this pull request, so nobody was asked.`, owner `pilot`, `mergeBlocked: true`, `blocks = ['merge of #37']`, `mandatory: true`, band `yours` whatever owner is served (N-05), verbs: `Open` (to the review of #37). The question text is trimmed to the reason rules (N-07).

**N-58 [R] On the fixture.** After `Simulate: a clarification with no recipient`: a row `k8` in `Yours` with that title, kind word `Decide`, the reason of N-57 and `Blocks 1: merge of #37`; `Open` navigates to `#/review`; order `[k8, k3, k1, k5, k2, k4]` (N-09).

**N-59 [U] A PR with no work item.** A `review_summary` for a PR that no work item carries (`workItem` undefined) yields an ask in `yours` even though no owner is served: RC-W9 ("a part of review_summary on a PR without a work item is the pilot's"); the same summary for a PR whose work item A serves with a non-pilot owner still yields the B ask in `yours` (B's parts are always the pilot's), and only A's own condition follows A's owner.

## M. Retirement of the Cockpit (AC-13)

**N-60 [R] The cards are gone.** On the fixture and with no `fx`, the page contains none of the texts `Pull requests`, `Next 3 slots`, `Today's capacity`, `Less capacity`, `More capacity`, `working` as an Agents KPI (`[data-kpi]`), and no `<a href="#/review">` with a bare number.

**N-61 [U] `cockpit.ts` after the cut.** It exports exactly `toCapacity`, `capacitySetInput`, `todayIso` (still imported by `screens/Agenda.tsx`); `needsQueue`, `nextSlots`, `slotsEmpty` and their tests are deleted with the screen that used them; `npx tsc --noEmit` is clean; `cockpit.test.ts` keeps the capacity and date cases.

**N-62 [U] Old links and the panel.** `hashOf({ page: 'cockpit', g: 'g1' })` is `#/cockpit?g=g1` and parses back; `closeTo(route)` (pure helper next to `route.ts`) returns the same route without `g` and keeps `project`, `sel`, `fx`: the request panel's close no longer drops the project and the expansion (today `go({ page: 'cockpit' })`). `Panel` is still rendered by `NeedsYou` with `id = route.g` and its `Bar` is unchanged.

**N-63 [U] Route and title.** `PAGE_TITLE.cockpit === 'Needs you'` (the top bar says `Needs you`); `PLACE_OF.cockpit === 'needs'` and every legacy hash unchanged (ST-203 R-11). The route gains `fx`: `parseRoute('#/cockpit?fx=needs').fx === 'needs'`; `fx=other`, `fx=`, `fx=NEEDS` and `fx` on any other page (`#/review?fx=needs`) parse to `undefined`; `hashOf({ page: 'cockpit', fx: 'needs' })` is `#/cockpit?fx=needs`; `hashOf({ page: 'review', fx: 'needs' })` has no `fx`; `hashOf` of a place link built by `Places` never carries `fx` (leaving the fixture is one click). `route.test.ts` expectations are extended for the new field.

## N. The two minors of #515 (AC-14)

**N-64 [R] More menu keys.** With the menu open and focus on `Settings`: `ArrowDown` focuses `Inbox`, `ArrowUp` from `Settings` focuses the last item (`Terminals`, wrap), `Home` the first, `End` the last; `Escape` still closes and returns the focus (R-45 unchanged). The menu uses `stepFocus(key, cur, n, true)` (N-38).

**N-65 [U] The runner's served headers.** `render/check.mjs` exports `serveDist` and runs `main` only when executed as the entry point (no top-level `await main(...)` on import). `src/renderServer.test.ts` serves a temp directory holding `a.js`, `b.wasm`, `f.woff2`, `x.css`, `n.bin`, and asserts: status 200 and `Content-Type` `text/javascript`, `application/wasm`, `font/woff2`, `text/css`, `application/octet-stream`; `X-Content-Type-Options: nosniff` and the CSP `default-src 'self'; img-src 'self' data:; frame-ancestors 'none'` on every answer, 404 included. A drift guard reads `crates/cli/src/serve/routes.rs` (`fn content_type`) and `expose.rs` (the CSP tuple) and asserts the same table and the same string as the runner (the cross-language mirror is the one case where text is the subject; stated in the PR).

**N-66 [U] The static server's three weak points (ST-203 review M-1, touched anyway).** The same test asserts: `GET /%E0%A4%A` → 404 (no throw, the server keeps answering); `GET /../package.json` and a sibling-prefix path (`<dist>-x/a.js`) → 404; a directory path → 404 (not `EISDIR`); `/` → `index.html`.

## O. Wiring to A (AC-15; PR 3, waits S-A3 and S-A6)

**N-67 [W] Conditions.** From a golden sample of the merged `agents.chantier.list`/`show` rows (one per condition of N-06 plus `working`), the adapter gives the kind, band and reason literals of N-04 to N-06; the `[R]` fixture is regenerated from the sample's shapes, not the reverse; a field or condition name that differs from `04-architecture.md` §6 is reported, and the unit stops (stop 3).

**N-68 [W] `unrouted` and request facts.** The merged `unrouted` list and `request_open`, `delivery_failed` facts become asks per N-57 and N-06; a work item's `detail` conditions carry through (N-15).

**N-69 [U] Verbs are descriptors.** `sendVerb(transport, ask, verbName, note?)` looks the verb up in `ask.verbs` (the descriptors served with the row: `{ name, input?, expects?, takesNote? }`), refuses (`{ ok: false, why: 'not offered' }`, **zero** calls) a name that is not there, and otherwise calls `transport` exactly once with a body whose `input` and `expects` are the descriptor's, plus `note` only when `takesNote`. C builds no action name, no `rev`, no `expects` of its own. A `rev_stale` answer returns `{ ok: false, changed: <the engine's message>, retry: false }`; the transport is called once; a second click is a new act with the refreshed descriptor (XR-14). Other refusals return the engine's id and message verbatim.

**N-70 [U] Notes.** A note is accepted only for a descriptor with `takesNote`; trimmed, 1 to 200 characters, no control character (the limits of RC-R7's one-line reason, assumed until A's schema states its own: arbitration A-8). Boundary: 200 accepted, 201 refused, `''` and `'   '` refused, `'a\u0007b'` refused, an emoji pair counted as one character.

**N-71 [F] One write path.** `screens/NeedsYou.tsx` does not import `post`, `pilot`, `read` or call `fetch`; it reaches the engine through `store.tsx` and `pilotWrites.ts` only.

**N-72 [W] Border review.** The reviewer reads `04-architecture.md` §6 (rows `rejection_outstanding`, `session_lost`, `no_live_session`), S4 steps 1, 4, 7 and RC-W9, then replays: the merged engine's allowed list for AT-10 in each state against the verbs the page offers (equal sets), and a `rev_stale` produced by changing the work item between render and click (shown, not retried).

## P. Wiring to B (AC-16; PR 4, waits B.3)

**N-73 [W] `review_summary`.** From a golden sample of the merged `review_summary(pr)` for every open PR (a PR with decisions to review, one with stale decisions, one with a full-zone unexplained line, one with an outstanding refusal, one `unknown`), the adapter gives the asks of N-17 and N-18 with their literals.

**N-74 [W] Open PRs.** One summary read per open PR of the scope (`prs.list`), at the store's pace; a PR closed or merged leaves the list at the next read; a failed read of one PR marks `summaries` as `failed` (N-46), never as zero asks.

**N-75 [W] Composition with A on real shapes.** The N-14 to N-16 and N-18 cases are replayed with the merged engines' JSON (PR #33's S4 states): the counts of the table in S4 steps 1, 7, 8, 9 hold.

**N-76 [U] The wake for PR asks.** A PR ask's `version` is `<head>:<review_revision>:<diff.version>`; a snooze of it wakes when any of the three moves; literal: snoozed at `9f8e7d6:r3:41`, now `9f8e7d6:r3:42` → woken; now `9f8e7d6:r3:41` → still snoozed.

**N-77 [W] Refresh.** `diff.version` is polled like `prs.version` (no faster than the store poll); a change re-reads that PR's summary only.

## Q. Exit (AC-17)

**N-78 [journey] S4 acceptance 1, on real engines (T-16).** Steps, each a checkbox in the PR: restart Anvil mid-orchestration of AT-10; open Needs you; (1) `AT-10 "1 decision rejected: send back?"` is under *Yours* with its reason and age; (2) after the pilot resumes with a note citing the rejected decision, AT-10 moves under *Waiting on others* as `working`, owner the new session, the refusal listed as a fact, the merge still blocked, and the count drops by one; (3) when the coder pushes and the decision is `stale`, AT-10 is back under *Yours* as `Review again`; (4) the pilot tells aloud which asks are theirs and which are not; (5) the rail, the heading and the 390 px bar show the same number, snoozed included; (6) with `Single-key shortcuts` off, `f` and the Inbox letters do nothing. (7) from `AT-10`'s ask open its source and return, twice, at 1440 and 390: the same row, expansion, scroll and focus (N-83); (8) change the work item's revision while the source is open: the return says `Changed since you left` and the verbs shown are the re-read ones (N-84). Both run on real engines, not on the fixture.

**N-79 [F/evidence] The PRs' evidence.** Screenshots at 1440 and 390 px of `#/cockpit?fx=needs` in g3, g1, g2 (six at least; default, one expanded, one snoozed), `npm test`, `npx tsc --noEmit`, `npm run build`, `npm run render`, and the "wrong case tried" line per task in each PR body.

## R. UX review fold-in: three B-derived presentations and the return trip (AC-18, AC-19)

The pilot's independent UX review asks for checks, not for a contract change: no new field, no new story, no change of priority, labelled fixtures only. Everything below is front-end state (`needs.ts` pure functions, `history.state` of the page, fixture controls). The four reading levels of the frame stay; the pilot picks the depth; an extra explanation never unlocks anything and merges nothing. Words below extend N-47, N-49 and N-34; they do not replace them.

**N-80 [U] Three B-derived presentations, and the empty list kept apart (check 1, RC-R9, RB-R3, RC-R2; extends N-18, N-49).** "Residue" is B's notion: the changed fragments of a PR that no decision explains (rule RB-R3; B's `residuals`, `04-architecture.md` of the decision-diff cadre). C reads it only through B-X5's `lines {full_zone {unexplained, partial}, other {…}}` (counted in changed lines, RC-R9) and `report.status`. Trap: a complete analysis with no decision to review and a non-empty residue must never read as "nothing to review" or "safe".
`summaryReading(summary)` returns `{ presentation, reason }` for one PR (the reason of N-18's single ask `r:<pr>`):
- `report.status` is not `complete` (unavailable) → `analysis-unavailable`, reason `Analysis unavailable: nothing was read.`; an ask is still raised (kind `review`, not `critical`: the raw change is unread), no digit in the reason, no decision list and no line count (a part that could not be read is never zero, B-X5, RC-R2);
- `complete`, `decisions.to_review` and `decisions.stale` both empty, `lines` unexplained plus partial (both zones) `n > 0` → `unexplained-remainder`, reason `No decision to review, <n> changed lines unexplained. Still needs review.` (`n = 1` → `1 changed line unexplained`); it counts in `now`, so the list shows and no empty view is ever built; `critical` follows F-03 (full zone only);
- `complete` with a decision to review or stale, or an outstanding refusal → N-18's reason unchanged (the unexplained part is one of its parts);
- `complete`, no decision, `n === 0` → no ask (nothing to say).
Literals: `{status:'complete', to_review:[], stale:[], lines:{full_zone:{unexplained:12, partial:0}, other:{unexplained:0, partial:0}}}` → `['unexplained-remainder', 'No decision to review, 12 changed lines unexplained. Still needs review.']`; `{status:'unavailable'}` → `['analysis-unavailable', 'Analysis unavailable: nothing was read.']`; the same complete summary with `partial:3` and `unexplained:9` → 12; all zero → none.
`emptyView(composed, status)` returns `{ kind, lines, notRead }`. Counts are `now`, `snoozed` and `waiting` (the size of the `waiting` band); `underway` and `settled` never count (N-28's rule).
- any source status `unread` → `loading`;
- `total === 0`, `waiting === 0`, every status `read` → `empty`, lines `Nothing waits for you` and `Agents ask here when they need you.` (N-49, unchanged);
- `total === 0` and any status `failed` or `not_wired` → `unavailable`, `lines` = the not-read line of N-46, never `empty`, no count (a source that could not be read never counts as zero);
- `now === 0` and (`snoozed > 0` or `waiting > 0`) → `openElsewhere` (not B's residue: the asks are snoozed or waiting on others), lines `Nothing to handle now.`, then the non-zero parts joined by ` · ` in the order `<n> snoozed`, `<n> waiting on others` followed by a full stop, then `These are still open.` Literals: snoozed 2, waiting 3 → `['Nothing to handle now.', '2 snoozed · 3 waiting on others.', 'These are still open.']`; snoozed 0, waiting 1 → `['Nothing to handle now.', '1 waiting on others.', 'These are still open.']`; snoozed 1, waiting 0 → `['Nothing to handle now.', '1 snoozed.', 'These are still open.']`; with `plans` `failed` `notRead` also holds the N-46 line (both shown).
- Boundary: `now === 1` (an unexplained-remainder ask included) → not an empty view at all; `underway` 3 and `settled` 2 with everything else zero → `empty`. N-29 is untouched: the rail label for `total === 0` stays `Nothing waits for you`.
- Walk: over `now` in `{0, 1}`, `snoozed` in `{0, 1, 2}`, `waiting` in `{0, 1, 3}` and the four statuses, no `lines` entry matches `/all clear|safe|nothing to do|done/i`, and `kind` is `empty` only on the one combination above; over the three `summaryReading` outputs the same regex never matches. Wrong cases: return `empty` when `snoozed > 0`; return no ask (or `Nothing` wording) for the complete, no-decision, 12-line summary; render `analysis-unavailable` with `0`; each makes a test fail.

**N-81 [R] Three B-derived presentations on screen, plus the two lists (check 1).** At 1440 and 390, with a positive control first (`h1[data-needs-count]` and the band headings exist, or for the engine-down case the existing `h1` `Needs you`):
(a) engine down, no `fx` (N-47): one `[data-presentation="unavailable"]` holding `Cannot read what waits for you: the local service does not answer.`, no digit in it (sources unreadable, not B's analysis);
(b) `Simulate: analysis unavailable (PR #41)` adds `k10`: `[data-reason]` carries `data-presentation="analysis-unavailable"` and reads `Analysis unavailable: nothing was read.`, no digit; the row sits in `Yours`, kind `review`, its `Open` goes to the PR review;
(c) `Simulate: complete analysis, no decision, unexplained lines (PR #42)` adds `k11`: `[data-reason]` carries `data-presentation="unexplained-remainder"` and reads `No decision to review, 12 changed lines unexplained. Still needs review.`; the row is in `Yours` (never in a list styled empty: no `[data-presentation="empty"]`, `openElsewhere` or `unavailable` exists on the page), not dimmed (computed `opacity` `1`), `h1[data-needs-count]` counts it, its expansion holds `[data-residue-count="12"]` and `12 changed lines have no decision. Open them to review.`, and its `Open` goes to the unexplained lines of the PR review (B's list, RC-R3), reachable by `Tab`;
(d) `Simulate: a request with no reason` adds `k9`: `[data-reason]` carries `data-presentation="unknown-rationale"` and reads `no reason given`, its expansion opens with `The agent gave no reason.` in register `unknown`, the row sits in `Yours` at its N-09 place, not dimmed, and its `Snooze` is disabled with `no version to wake on` (N-24);
(e) on `fx=needs` without (b)..(d), snooze `k3`, `k1`, `k5`, `k2`, `k4` in turn: `Yours` holds one `[data-presentation="open-elsewhere"]` with the three lines of N-80 (`Nothing to handle now.`, `5 snoozed · 3 waiting on others.`, `These are still open.`); `h1[data-needs-count]` still reads `Needs you · 5`; the `Snoozed · 5` band is open, each row reachable by `Tab` and expandable (N-36), it survives a reload (N-27 g), and `Simulate: plan reviews cannot be read` adds the `[data-not-read]` line beside it. With (c) added after these five snoozes the list shows `k11`, not the open-elsewhere view;
(f) the texts of (b), (c), (d) and (e) are pairwise different and none matches `/all clear|safe|nothing to do|done/i`. Wrong case: draw (c) as `Nothing waits for you` or hide `k11` from `Yours`, and watch it fail.

**N-82 [U] The return is by id, never by position (check 2 and 3, `needs.ts`).** `returnPlan(saved, asks, status, touched)` with `saved = { id, source, version, verb }` (as read from `history.state`; the shape is front-end only and no engine field) returns `{ kind, target?, stale?, say? }`:
- `saved = {id:'k1', source:'condition', version:'rev-12-b', verb:'open'}` and `k1@rev-12-b` now at index 4 (it was at index 1) → `{kind:'land', target:{id:'k1', verb:'open'}, stale:false}`; the ask now at index 1 is never the target;
- `k1@rev-12-c` → `{kind:'land', target:{id:'k1', verb:null}, stale:true, say:'Changed since you left: Grace period after a share link expires'}`: the verb is dropped (descriptors are re-read, N-69) and no earlier choice is carried over a changed version;
- `version` `undefined` on both sides → `stale:false`; `undefined` against `'rev-1'` or the reverse → `stale:true`;
- `k1` absent and its source `read` → `{kind:'heading', band:'yours', say:'That ask is no longer open.'}`, never another row; `k1` present in `snoozed` → `land` on its title button, `stale:false` (a snooze is a state, not a change);
- source `unread` → `{kind:'wait'}` (deferred loading: the plan is applied once, when the source reads, and not before); source `failed` or `not_wired` → `{kind:'heading', say:<the N-46 not-read line>}`, never "no longer open";
- `touched: true` (a `pointerdown`, `keydown`, `wheel` or `touchstart` since the return began) → `{kind:'none'}`;
- hostile: `id` `''`, `__proto__`, `constructor`, a 201-character id, a number (the legacy index) → `{kind:'heading', band:'yours'}` without a throw and without an index lookup. Wrong case: resolve `saved` by `asks[saved.index]` and watch the reorder literal fail.
The three-consumer note: ST-205 (`restorePlan`, `Frame.tsx`) and this rule are two copies of the same idea; ST-204's document reader is the third and uses ST-205's through `Frame`. `needs.ts` does not edit `Frame.tsx`; the attribute name `data-focus-key` (ST-205 Am-2) is used on the row title and each verb (`ask:<id>` and `ask:<id>:<verb>`), and `CHANGED_SINCE = 'Changed since you left'` is imported from `frame.ts` once ST-205 PR 4 is on `main`, else declared locally with a `ponytail:` comment naming ST-205 and removed by whichever PR merges second.

**N-83 [R] From an ask to its source and back, twice (check 2).** On `#/cockpit?fx=needs` at 1440 and 390, for `k1` (`Open` goes to `#/agents`, Am-4b) and for `k2` (`Open` goes to `#/review`): expand it (`sel`), scroll the page, focus its `Open` verb; activate `Open`; `history.back()`; repeat once. After each return, within `RESTORE_DEADLINE_MS` and before any input: the URL holds `sel=k<n>`, the row is expanded, `h1[data-needs-count]` is unchanged, the page scroll is within `SCROLL_TOL_PX` of the saved one, `document.activeElement` is that row's `Open` verb (`[data-focus-key="ask:<id>:open"]`). Four variants of the run, all four required: (i) plain; (ii) `Simulate: an ask arrives` fired between the two legs (the list reorders to `[k3, k7, k1, ...]`): the focus is still `k1`'s verb, never the verb of the row now at the old index; (iii) `Simulate: sources read late`, a labelled fixture control that makes the next mount report every source `unread` for `FIXTURE_LATE_MS` (600 ms) before `read`: the restore waits (N-82 `wait`), lands once, and the focus does not move if a key was pressed in between; (iv) iii and ii together. The page pushes no extra history entry while it loads or restores (`history.length` unchanged by the return). Wrong case: restore the focus by index and watch variant ii fail.

**N-84 [R] The head moves while the source is open (check 3).** On the fixture, snooze `k1` (version `rev-12-b`), activate its `Open`, then call `window.__needsFx.bump('k1')` (available on `fx=needs` only, the same effect as `Simulate: a new version of <title>`; labelled fixture, sends nothing), then `history.back()`: `k1` is back in `Yours` (N-21 wake) and its row carries `[data-stale]` with the text `Changed since you left`; the live region says `Changed since you left: Grace period after a share link expires` and `Woke: ...` (N-50) in that order; the focus is on `k1`'s title button, not on a verb; the row's verbs are those the fixture serves for the new version (re-read, N-69), none from before; the count is recomputed (N-28), not restored. A `[U]` twin is N-82. Wrong case: carry the leave-time verb over and watch the rule fail.

## Flags (assumptions stated, not decided here)

- **F-01 The IA's keys.** `04-information-architecture.md` lists `j/k`, `Enter`, `o` and letters for verbs. The pilot's decision (no single-key shortcut other than the existing ones) replaces them: rows move with arrow keys, verbs are buttons. The IA line is amended in the PR that lands the screen (a doc change, no scope change).
- **F-02 Who serves `blocks`.** No engine serves "items blocked" for an ask (RC-W3 needs it). N-20 derives only what is known; an engine addition (`blocks` per condition) is a request to A, outside the MVP.
- **F-05 Open question for B (no field invented).** B-X5's `ReviewSummary` lists `decisions.to_review` and `stale` only: C cannot tell a report with zero decisions from one whose decisions are all decided, so N-80 says `No decision to review`, not `no decision`. Also: the shape of `lines.other {…}` is elided in B-X5, and whether an `unavailable` report still yields a `review_summary` row for the PR (RB-L9 says every open PR). C reads `report.status`, `lines.full_zone` and `lines.other` as named and asks B to confirm; the golden sample of N-73 settles it.
- **F-03 `critical` for B-derived asks.** Defined as a full-zone unexplained or partial part (B-X5 `lines.full_zone`) for `critical`, and any of outstanding refusals (known non-empty or unknown), full-zone lines for `mergeBlocked`. That is C's reading (register `reading`) until `merge_verdict` is wired by C.3 (arbitration A-4).
- **F-04 Field names of A's view.** `owner`, `condition`, `detail`, `since`, `phase`, the descriptor `{name, input, expects}` and the PR of a work item are taken from `04-architecture.md` §6 and `08-contracts.md`; they are not merged. The adapters and the fixture are written to these names and PR 3 verifies them (N-67).
- **F-05 Settled today** is `store.recent` (requests that left the list during this visit) until A serves ended-today items; the band header says `Settled today` and the line under it `since this page opened` while that is the source.
- **F-06 One fixture entry.** `fx=needs` is honoured only on `#/cockpit`; it is deleted with the fixture in the last wiring PR (the route key stays removed).
- **F-07 Ceiling.** The list is not virtualised: `ponytail:` fine to about 500 rows, then a window; `composeAsks` is linear apart from the sort.

## Trace

| Rule | Layer | RC | Scenario | Task |
|---|---|---|---|---|
| N-01..N-20, Am-2..Am-4b, Am-8, Am-9 | U | RC-W1, W2, W3, W9, F3, XR-06, XR-19 | S1 s1, S2 s1, S3-V4, S4 acc. 1 | T-5, T-6, T-7 |
| N-21..N-26 | U | RC-W4, C-O1 | S4 s7 | T-5, T-6, T-8 |
| N-27 | R | RC-W4 | — | T-5b, T-9, T-10 |
| N-28, N-29 | U | RC-W6 | S4 acc. 1 | T-5, T-7 |
| N-30..N-35 | R/F | RC-W6, W1, F3, F4 | S1 s1, S2 s1 | T-5b, T-9, T-10 |
| N-36, N-37, N-39, N-40 | R | RC-W5, F2, V3 | S1 s1 | T-5b, T-9, T-10 |
| N-38 | U | RC-V3 | — | T-1, T-3 |
| N-41..N-45 | U/R/F | RC-V3 (F-13 of ST-203) | — | T-1, T-3 |
| N-46..N-49 | U/R | RC-W9 | S4 acc. 1 | T-5, T-5b, T-7, T-9, T-10 |
| N-50..N-53 | U/R | RC-V2, V3 | S1 s6 | T-5, T-5b, T-7, T-9, T-10 |
| N-54..N-56 | R | RC-V4 | — | T-5b, T-9, T-10 |
| N-57..N-59 | U/R | RC-W8, DA-C20 | S3-V4, S4-V8 | T-5, T-5b, T-7, T-9, T-10 |
| N-60..N-63, N-35b | R/U | retirement, hostile text | — | T-5b, T-8, T-9, T-10 |
| N-64..N-66 | R/U | minors of #515 | — | T-1, T-3, T-4 |
| N-67, N-68 | W | A-C1, A-C6, RC-W9 | S4 s1, s4 | T-11, T-12 |
| N-69..N-72 | U/F/W | A-C1, RC-W1 | S4 s4 | T-13 |
| N-73..N-77 | W/U | B-X5, B-C7 | S3 s1, S4 s8 | T-14, T-15 |
| N-78, N-79 | journey | RC-W9, exit | S4 acc. 1 | T-16 |
| N-80, N-81 | U/R | RC-R9, RB-R3, RC-W9 (UX review check 1) | S4 acc. 1 | T-5, T-5b, T-7, T-9, T-10 |
| N-82 | U | UX review checks 2, 3 | S1 s1 | T-5, T-7 |
| N-83, N-84 | R | UX review checks 2, 3 | S1 s1, S4 s1 | T-5b, T-8, T-9, T-10, T-16 |
