# ST-210 — MVP C.2: Needs you (full cycle)

Phase 1 (story). Unit C.2 of stream C ([breakdown](../../cadre/mvp/workshop/07-breakdown.md), [execution graph](../../cadre/mvp/execution.md)). Size M, zone `Gen` (UI only). **Full cycle** (decision below). Wave 2 for the fixture part (PR 1, PR 2), wave 3 for the wiring (PR 3, PR 4). Branches: `story/st-210-prelude`, `story/st-210-needs-you`, `story/st-210-wire-a`, `story/st-210-wire-b`. Foundation: ST-203 is merged (C.1a tokens, C.1b shell and frame, #515).

## Need

Today the first place, "Needs you", is the old Cockpit (`screens/Cockpit.tsx`, `cockpit.ts`): a flat list of three kinds of rows (a request from an agent, a plan to review, a memory question) with a title and a badge, next to four cards the pilot did not ask for (open PRs, agents running, today's capacity, next three slots). A row says neither why it asks, nor what it blocks, nor who owns the wait, nor how old it is. There is no "waiting on others", no snooze, no count that is the same on the rail and in the heading (the rail counts only requests; the list also holds plans and questions), no clarification that nobody owns, and nothing about the pull requests the pilot has to review or the work items an agent cannot move.

C.2 replaces it with the page the framing calls *la relève*: the asks the pilot owes, ordered by consequence, each saying **what it is, why, what it blocks, who owns the wait and what the pilot may do**; the waits that are not the pilot's, kept apart; a snooze that defers and never hides; one count everywhere; a clarification no session owns; an arriving ask announced without taking the focus. It does this **without waiting for A or B**: the model, the order, the snooze, the count and the screen are built and proven on the three sources that exist today (requests, plan reviews, memory questions) and on labelled fixtures for A's conditions and B's review summary. The wiring to the real engines is four small tasks, isolated, that start only when their unit has merged.

C.2 also pays three debts C.1 left for it (ST-203 `07_review.md`, `05_da_review.md`): the **shortcuts-off setting** (RC-V3, F-13: C.1 added no single-key shortcut, but the F capture key and the Inbox `j k x space s b d a` triage keys exist and stay), the **real announce path** for a new ask (C.1 only had fixture buttons), and two minors (More menu arrow keys, the runner's served-headers test).

Scenarios served: S1 step 1 and 6 (open Needs you, `k1` first, "sheet resubmitted" arrives), S2 step 1 (`k3` critical first), S3 step 1 and S3-V4 (an unrouted clarification), S4 steps 1, 4, 7, 8 and acceptance 1 (a refusal outstanding stays under *Yours*; under correction it is *Waiting on others*), S5 none. The integrated rehearsal needs A and B and is the last task; everything before it runs on fixtures.

## Cycle decision: full

[`light-cycle.md`](../../../docs/decisions/light-cycle.md) allows the light cycle when the story is S or M, every file is `Gen` or `Std`, and it touches neither the frozen contract nor **authorization, the presence window or the executor**; `AGENTS.md` and the planning brief add that a write path by the pilot sends a story to the full cycle.

- Size: M (breakdown). Zone: every file is `Gen` (all UI TypeScript, no Rust, no `docs/contract/`, none on `scripts/full-paths.toml`). Those two conditions hold.
- **Write path by the pilot: yes, in PR 3.** Wiring adds `pilotWrites.ts`, the one module through which Needs you sends an engine verb (resume, abandon, declare ended, stop a session) built from A's served descriptor, with the presence window and the refusal handling of the existing store. Even though the engine side is not touched, a new surface that lets the pilot authorise engine changes is exactly the case the rule names. PR 2 adds no engine write (snooze is local; every other verb opens an object); PR 1 adds none.
- The breakdown already says "pilot writes in `pilotWrites.ts`: full cycle". Doing the light cycle for PR 1 and PR 2 and the full one for PR 3 would split one story's intent across two process levels and leave the plan unreviewed where the model, order and band rules (the decisions of this story) are made. **Decision: one full cycle, one plan, one devil's advocate, four PRs.** In doubt, full.

**Full-zone files: none.** `zones.toml` declares every touched file `Gen`; nothing on `scripts/full-paths.toml`. The presence and authorization code (`serve/presence.rs`, `serve/gate.rs`, `presence.ts`, the gesture `Bar` in `Panel.tsx`) is **not modified**: C.2 calls it through `store.tsx` (`run`, `runInWindow`, `act`).

**Mandatory stops that apply** ([execution.md §2](../../cadre/mvp/execution.md)):
1. Full zone / merge gate / authorization / presence / `docs/contract/`: none touched (re-checked at each PR by `git diff --name-only` against `zones.toml`; a hit stops the unit).
2. New dependency or vendored asset: none (React and the existing helpers only). A hit stops the unit.
3. Change of scope, of a contract row or of a scenario's expected outcome: **three possible hits, all carried as arbitrations to the pilot before PR 2 starts** (A-1 the Cockpit cards leave the home, A-3 the band of an agent working on a correction, A-4 what "critical" means for B-derived parts). At wiring, any difference between a merged engine's JSON and `contracts.md`/`08-contracts.md` is a stop 3, not a fix.
4. Push refused, or checks red after two rounds: as written.
5. Unit over twice its size, or a dependency late enough to move the critical path: PR 3 and PR 4 wait on S-A3, S-A6 and B.3; if they are late the story still closes PR 1 and PR 2 and reports.
- **Independent review at the border**: each wiring task (T-11 to T-15) is reviewed by a reviewer that reads the contract row and the scenario, not the implementer's summary (execution.md).
- No `ci-change` label needed: no `scripts/`, `.github/` or CI file is touched; `render/**` and `Makefile` are `Gen` and not on the judge's list (as in ST-203).

## Scope in

1. **The ask model** (pure `needs.ts`): five kinds with word and rune (decide, review, recheck, unblock, plan review), the owner parsed from A's strings, the band (Yours, Waiting on others, Under way, Settled today), the total order of RC-W3, the composition `composeAsks`, deduplication between sources, the count.
2. **Adapters** (`needsAdapters.ts`, pure): requests (`Card`), memory questions (`Question`), plan reviews (`PlanEntry`) from what exists; A's blocking view (`blocking`, `unrouted`) and B's `review_summary` from the shapes of `08-contracts.md` (A-C1, A-C6, B-X5), on labelled fixtures until wiring.
3. **Snooze** (`snooze.ts`, pure with an injected store): defers, never hides, wakes on a new version, survives a reload, never blocks on corrupt storage.
4. **One count**: `counters.ts` gains `needsCount`/`needsBadge`; rail, heading and the 390 px bar read the same value.
5. **The screen** `screens/NeedsYou.tsx` and the provider `needsSource.tsx`: bands, row anatomy, in-place expansion (layers 1 and 2 where data exists), verbs, "Snoozed", "Not yet read", unrouted asks, announce on arrival, loading, down and empty states; `Cockpit.tsx` deleted, `cockpit.ts` reduced to the helpers Agenda still imports.
6. **The labelled fixture** `needsFixture.ts`, opened by `#/cockpit?fx=needs` (a new `fx` key in `route.ts`, honoured only on that page), with a `Fixture controls` group; the status line says `Fixture data`.
7. **Shortcuts-off setting** (`shortcuts.ts`, a Settings control, call-site wrappers for the F capture key and the Inbox keys). C.2 adds **no** new single-key shortcut (pilot decision): rows move with the arrow keys, which are not character keys.
8. **Minors from #515**: More menu arrow keys (this story, PR 1); the served-headers test of the runner (this story, PR 1); Work tabs at 44 px (**C.5 owns it**: it is the Work place's navigation; C.2 does not touch `WorkTabs`).
9. **Wiring (PR 3, PR 4)**: A's blocking view and `unrouted` (S-A3, S-A6), `pilotWrites.ts` from served descriptors, B's `review_summary` and `outstanding_rejections` (B.3), `diff.version` for the snooze wake, then the S4 walk-through on the fixture (the real restart demonstration is stream A's, ST-216 T-18).

Files (all `Gen`): `crates/web/ui/src/{needs.ts, needsAdapters.ts, snooze.ts, shortcuts.ts, pilotWrites.ts, needsFixture.ts, needsSource.tsx, counters.ts, cockpit.ts, route.ts, shell.tsx, App.tsx}`, `screens/{NeedsYou.tsx, Cockpit.tsx (deleted), Settings.tsx, Inbox.tsx, Panel.tsx}`, `index.css`, `render/{rules.mjs, check.mjs}`, `Makefile` (no change expected) and the matching `*.test.ts`; `.ctdd/stories/ST-210/**`. See `zones.toml`.

## Acceptance criteria

Each is a unit test (`node --test`) unless marked *render* (scripted headless Chrome over DevTools, no npm dependency, engine down, C-AR-17) or *wiring* (run against the merged engine). Rule ids `N-nn` are in `02_specs.md`.

1. **AC-1 (RC-W1, RC-W2; N-01..N-08)** Five kinds, each a word and a rune, no kind invented for an unknown condition; owner parsed exactly; the band follows the owner served by the engine and an unknown or missing owner is *Yours*.
2. **AC-2 (RC-W3; N-09..N-12)** The order inside *Yours* is total and deterministic: critical, then blocked count, then age (oldest first), then id; boundary values and ties fixed by literals.
3. **AC-3 (RC-W9, XR-06, XR-19; N-13..N-20)** Needs you is composed, never computed: the union of the sources, one ask per object, the band from A's owner only; the four RC-W9 cases (every verdict given and a refusal outstanding; the same while a correction works; a refusal cleared by a later acceptance; an `unknown` part) and the double-count case (a PR with a work item) pass.
4. **AC-4 (RC-W4; N-21..N-27)** A snooze defers and never hides: the ask stays in the count and in "Snoozed" with what wakes it; a new version wakes it; an ask with no version cannot be snoozed; corrupt storage, `__proto__` keys and a full disk are survived; a snooze sends nothing.
5. **AC-5 (RC-W6; N-28..N-30)** One count: "to handle now" plus "snoozed", the same number on the rail, in the heading and on the 390 px bar, critical asks counted even when snoozed; waiting, under way and settled are not counted.
6. **AC-6 (RC-W1, RC-F3, RC-F4; N-31..N-35)** *render* Row anatomy: kind word and rune, verb and object, one-line reason or "no reason given", owner, age, blocked count, the verbs the engine serves; unknowns shown at the top of the expansion; nothing by colour alone.
7. **AC-7 (RC-W5, RC-F2, RC-V3; N-36..N-40)** *render* Expansion in place keyed by `sel` in the URL; Back collapses, a reload restores; arrow keys, Home and End move between rows; Escape collapses and returns the focus; no single-key shortcut is added.
8. **AC-8 (RC-V3, F-13; N-41..N-45)** The shortcuts-off setting: default on; off disables the F capture key and every Inbox letter key; stored locally; operable by keyboard; typing in a field is unchanged.
9. **AC-9 (RC-W9 honesty; N-46..N-49)** *render* A source that is not read is named ("Not yet read", "could not be read"), never counted as zero; with the service down the page does not say "Nothing waits for you".
10. **AC-10 (RC-V2, RC-V3, S1 step 6; N-50..N-53)** *render* A new ask is announced politely, never takes the focus, shows the word `new` for ten minutes, and the first load announces nothing.
11. **AC-11 (RC-V4; N-54..N-56)** *render* At 390 px: one column, no horizontal scroll, touch targets of 44 px on the row toggle and the verbs, the bottom bar badge equals the heading.
12. **AC-12 (RC-W8, DA-C20; N-57..N-59)** An unrouted clarification is an ask with the PR and the action A offers; a PR with no work item is *Yours* and reachable from Work.
13. **AC-13 (retirement; N-60..N-63)** Cockpit's right-hand cards are gone; capacity and the agenda helpers still work in Agenda; old links `#/cockpit?g=<id>` still open the request panel; the page title is "Needs you".
14. **AC-14 (minors; N-64..N-66)** The More menu answers Arrow, Home, End; the served headers of the runner are tested without launching Chrome.
15. **AC-15 (wiring A; N-67..N-72)** *wiring* A's conditions and `unrouted` come from the merged S-A3 and S-A6 views; verbs are the served descriptors and nothing else; a `rev_stale` refusal is shown and never retried.
16. **AC-16 (wiring B; N-73..N-77)** *wiring* B's `review_summary` for every open PR composes with A's conditions without double counting; the snooze of a PR ask wakes on `diff.version`.
17. **AC-17 (exit; N-78..N-79)** *wiring + journey* S4 acceptance 1 walked on the fixture and on A's T-18 evidence (no restart run by C; amended 2026-12-21): the pilot names what needs them and why, tells a condition they own from one owned by someone else, and one count shows the same number everywhere, snoozed included. Screenshots at 1440 and 390 px, three treatments, in the PRs.
18. **AC-18 (UX review check 1, RC-R9, RB-R3; N-80, N-81)** Three presentations of a B-derived ask stay apart, in words and in the DOM, at 1440 and 390 px: (1) analysis unavailable, `Analysis unavailable: nothing was read.`; (2) complete analysis, no decision to review, non-empty residue (B's unexplained remainder), `No decision to review, 12 changed lines unexplained. Still needs review.`, which is an ask in `Yours`, never an empty list, never styled as empty, with its count and an `Open` to the unexplained lines; (3) an ask whose rationale is unknown, `no reason given`, not dimmed. Separately, `Nothing to handle now. 2 snoozed · 3 waiting on others. These are still open.` says only that snoozed and waiting asks remain; it is not `Nothing waits for you` and it says nothing about B's residue.
19. **AC-19 (UX review checks 2 and 3; N-82..N-84)** The return from an ask's source (Open, then Back), twice at 1440 and 390 px, also with sources read late and with a reordered list, lands on the same ask, expansion, scroll and verb by id, never by position; when the head moved meanwhile the row says `Changed since you left`, drops the old verb and carries no earlier choice over.

*UX review fold-in (2026-12-20):* AC-18 and AC-19 add checks only. "Residue" is B's notion (the changed fragments no decision explains, RB-R3), read from B-X5's `lines` only. No contract change, no new field, no new story, no priority change; the fixtures stay labelled; the four reading levels and the pilot's choice of depth are untouched, and no explanation unlocks a merge gate. Translation, technical help and prior-decision links stay exploratory and are not in C.2.

## Not in C.2

- The review frame (C.3), the work-item frame, sessions and terminal (C.5), the law editor (C.4), Knowledge (C.6): an ask's "Open" verb goes to the existing screen until the frame exists; no new frame is built here.
- Any engine change, any new engine action, any Rust.
- Agenda and the load line (C.7); "Next 3 slots" leaves the home with the Cockpit (arbitration A-1).
- Measurement events (RC-M, C.3) and Ask Anvil.
- Inline grant, send-back or choose on a request: the existing request panel stays the only surface of those gestures (arbitration A-2, authorization surface).
- Rewriting the Inbox, its keys or the F capture: only their gate.

## Dependencies

- **Done:** ST-203 (C.1) merged; the frame, shell, `marks.tsx`, `registers.ts`, `motion.ts` (`new-ask` moment), `frame.ts` (`age`), the render runner.
- **Wave 2 (PR 1, PR 2):** none from A or B. Start after: the plan batch validation (wave 2 row of the graph).
- **Wave 3:** PR 3 waits for **S-A3** (blocking view, served verbs); PR 5 waits for **S-A6** (delivery, `unrouted`) and closes the story; PR 4 waits for **B.3** (`review_summary`, `outstanding_rejections`, `diff.version`); the S4 walk-through (fixture) waits for all. Merge order for `agents_chantier.rs`-dependent contracts is A's (S-A1 → ... → S-A6).
- **Integrator note:** `App.tsx`, `route.ts` and `pilotWrites.ts` belong to the stream C lead. C.2 is that lead's own story, so it edits them directly in PR 1 and PR 2; C.3 to C.6 hand route changes to it.

## Flags (arbitrations for the pilot; none decided here)

Fifteen numbered arbitrations with recommendations end `05_da_review.md`. The three that change what the pilot sees: **A-1** the Cockpit cards leave (capacity stays in Agenda, "Next 3 slots" has no home before C.7); **A-2** no inline grant, send-back or choose: the request panel stays the one write surface for requests; **A-14** the band of an unavailable observation and **A-15** a cited resume from Needs you (both added by the independent pass); **A-3** the band of an agent working on a correction (S4 says *Waiting on others*, IA says *Under way* for autonomous work).
