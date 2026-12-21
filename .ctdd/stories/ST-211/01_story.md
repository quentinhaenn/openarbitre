# ST-211 — MVP C.5: Work (full cycle)

Phase 1 (story). Unit C.5 of stream C ([breakdown](../../cadre/mvp/workshop/07-breakdown.md), [execution graph](../../cadre/mvp/execution.md)). Size M, zone `Gen` (UI only). **Full cycle** (decision below). Wave 2 for the fixture part (PR 1, PR 2), wave 3 for the wiring (PR 3, PR 4, demonstration). Branches: `story/st-211-agents`, `story/st-211-work-item`, `story/st-211-wire-a2`, `story/st-211-wire-a3`. Foundation: ST-203 is merged (C.1a tokens, C.1b shell and frame, #515). Sibling plan read, not edited: ST-210 (C.2 Needs you).

## Need

The Work place has three tabs since #515 (the pilot's decision, not reopened): **Review** (entry), **Agents**, **Roadmap**. Today:

- **Agents** is the old `SessionsScreen`: a flat list of sessions with the server's `shown` word (Working, Waiting for your permission, Silent, Idle...), Stop, Terminal, Start, Clean up. It has no attempt, no A lifecycle (reserved, running, ended, lost, released), no observation kept apart from it, no work item, no authority, and when the service is down it says "Loading" for ever or "No session here". `agents.session.list` serves none of A's lifecycle yet.
- **Roadmap** is "What's left" cards, Epics, Gantt, and a story page (`?g=<story>`, `PlanReview` in `Story.tsx`) that shows the eight steps, the plan waiting for review, phase documents and a tasks table. It says nothing about **what blocks the work item, who owns the wait, which attempt is current, which session holds authority, what the pilot may do now**, and it is not drawn in the frame of C.1b.
- **Work tabs** are 32 px high (`py-1.5` on 14 px text); the 44 px touch target is owed since ST-203's review (m-2). This story owns it.

C.5 gives the Work place its Agents and Roadmap tabs: **the agent view and the phase view on real states and the allowed transitions**, and shows **restart and recovery** (scenario S4, steps 3 to 5): a session is lost, `serve` restarts, the pilot declares it ended and resumes, and the screen says at each point which session has authority and why, what is observed (apart from what is stored), and what A lets the pilot do. C presents; it never decides: every state word is A's, every verb is one A serves, and a refusal is shown and never retried (XR-14).

It does this **without waiting for A**: the model, the join, the words, the screens and the recovery rendering are built and proven on the sources that exist today (`agents.session.list`, `agents.chantier.list`/`show`, `agents.progress.list`) and on a **labelled fixture** `F-WORK` made of pre-baked A-shaped documents (S4 snapshots). The wiring to A's recovery (S-A2) and blocking view (S-A3) is four small tasks, isolated, that start only when their unit has merged.

Scenarios served: **S4** steps 3 to 5, acceptance 1 (the pilot names which session has authority and why), variants V9 (`ended (not_found)`, resume offered directly) and V13 (`s-11` lost again); S2 and S3 only through the link to Review (C.3). S1, S5: none.

## Boundary with C.3 (Review by decision), stated once

| | C.3 owns | C.5 owns |
|---|---|---|
| Tab | **Review**: `screens/Review.tsx`, `review.ts`, `prs.ts`, the PR list and its triage, the review frame, decisions, excerpts, verdicts, checks with their head, the merge line, a PR opened outside Anvil, B's requests | **Work tabs** (the strip and its 44 px), **Agents**, **Roadmap**, the work-item frame |
| Object | A pull request and its decisions | A work item (story), its phases and tasks, its sessions and attempts, its blocking condition and A's allowed transitions |
| PR | all PR state, checks, merge verdict | one link from the work item to its PR (`#/review`), and the PR locator as text; **no PR state, no check row, no merge line in Work** (arbitration A-1: RC-PR1 to PR4 move to C.3) |
| Cites | the chooser of a decision to cite and the Review verbs (`resume` with `cites`, T-5 of C.3) | `resume` with a note only (arbitration A-8) |
| Files | none of C.5's | none of C.3's: C.5 never edits `Review.tsx`, `review.ts`, `prs.ts`, `reviewSort` |

## Cycle decision: full

[`light-cycle.md`](../../../docs/decisions/light-cycle.md) allows the light cycle when the story is S or M, every file is `Gen` or `Std`, and it touches neither the frozen contract nor **authorization, the presence window or the executor**. By the letter, C.5 meets those: size M (breakdown), every file `Gen` (UI TypeScript, no Rust, no `docs/contract/`, none on `scripts/full-paths.toml`), and it modifies no authorization, presence or executor code.

It is **full** all the same, for three reasons: (1) the breakdown row says "a pilot write: full cycle" and the planning brief of the pilot puts every pilot-write story in the full cycle; C.5 adds the surface through which the pilot resumes, abandons, declares ended or lost, and stops a session, all pilot-owned and presence-gated; (2) the sibling C.2 took the same decision on the same ground, and one stream should not run two process levels for the same kind of surface; (3) the decisions that matter here (what counts as authority, what a word means, what the page does when the engine is down or the view is stale) are made in the specs, where an unreviewed plan would hide them. In doubt, full.

**Full-zone files: none.** `zones.toml` declares every touched file `Gen`; nothing on `scripts/full-paths.toml`. The presence and authorization code (`serve/presence.rs`, `serve/gate.rs`, `presence.ts`, the gesture `Bar` in `Panel.tsx`) is **not modified**: C.5 calls it through `store.tsx` (`run`, `runInWindow`) and through ST-210's `pilotWrites.sendVerb`.

**Mandatory stops that apply** ([execution.md §2](../../cadre/mvp/execution.md)):
1. Full zone, merge gate, authorization, presence, `docs/contract/`: none touched; re-checked at each PR by `git diff --name-only` against `zones.toml`; a hit stops the unit.
2. New dependency or vendored asset: none (React and existing helpers only). A hit stops the unit.
3. Change of scope, of a contract row or of a scenario's expected outcome: **four possible hits, all carried as arbitrations before PR 1 starts**: A-1 (RC-PR1..4 to C.3), A-2 (no Terminal/Thread/Asks tabs in the work item), A-5 (the word "Silent" leaves), A-8 (resume without cites). At wiring, any difference between a merged engine's JSON and `contracts.md` / `08-contracts.md` is a stop 3, not a fix (the field names are assumptions F-01..F-04 of the specs).
4. Push refused, or checks red after two fix rounds: as written.
5. Unit over twice its size, or a dependency late enough to move the critical path: PR 3 and PR 4 wait on S-A2 and S-A3 (the critical path). If they are late the story still closes PR 1 and PR 2 and reports; both are useful alone.
- **Independent review at the border**: each wiring task (T-14, T-16) and the demonstration (T-17) is reviewed by a reviewer that reads the contract row (`08-contracts.md` A-C2, A-X1; `04-architecture.md` §6) and S4, not the implementer's summary.
- No `ci-change` label: no `scripts/`, `.github/` or CI file is touched (`render/**` and `Makefile` are `Gen` and not on the judge's list, as in ST-203).

## Scope in

1. **Work tabs at 44 px** (WK-01..02): height and width at 1440 and 390, one row, no horizontal scroll; the carried minor of ST-203 review m-2.
2. **The work-item model** (pure `work.ts`): A's lifecycle words and the observation kept apart, attempt, authority, the join of sessions, stories and A's view by work item, A's conditions in words, owner label, served actions shown as served, refusal words, liveness of the data (live, last known, not read).
3. **One source** (`workSource.tsx`, `useWork()`): the reads and the join for the three screens, switched to the labelled fixture by `fx=work`.
4. **Agents tab** (`screens/Sessions.tsx` reworked, `SessionRow` kept for `Project.tsx`): sessions grouped by work item, blocked items first, rows with role, attempt, lifecycle and observation apart, last sign as an age, authority, served verbs, Terminal; unattached sessions listed, never dropped; "not read" when the service is down.
5. **Work-item frame** (`screens/WorkItem.tsx`, in the C.1b `Frame`): the story page of the Roadmap tab re-laid in four layers, the existing plan-review and phase-verdict controls moved unchanged into Gist; `#/roadmap?sel=<story>`; `?g=` kept as an alias.
6. **Roadmap list**: the "What's left" cards gain A's condition line and attempt; Epics and Gantt untouched.
7. **Restart and recovery rendering**: the S4 snapshots on `F-WORK`, the "last known, not live" state, the refusal display; a walk-through with the pilot on the fixture snapshots at the end (T-17); the real `serve` restart on a scratch repository is stream A's (ST-216 T-18), not C's.
8. **Labelled fixture** `workFixture.ts` opened by `fx=work` (agents and roadmap only), status line `Fixture data`, kept as a test fixture (arbitration A-7).

Files (all `Gen`): `crates/web/ui/src/{work.ts, workFixture.ts, workSource.tsx, route.ts, frame.ts, model.ts, shell.tsx (WorkTabs only), index.css, guards.test.ts}`, `screens/{Sessions.tsx, WorkItem.tsx, Story.tsx, Roadmap.tsx, Frame.tsx (one line)}`, `render/rules.mjs`, the matching `*.test.ts`; `.ctdd/stories/ST-211/**`. See `zones.toml`.

## Acceptance criteria

Each is a unit test (`node --test`) unless marked *render* (scripted headless Chrome over DevTools, no npm dependency, engine down, C-AR-17) or *wiring* (run against the merged engine). Rule ids `WK-nn` are in `02_specs.md`.

1. **AC-1 (carried minor; WK-01..02)** *render* The three Work tabs are at least 44 px high at 1440 and 390, fit on one row with no horizontal scroll, and are still exactly three links.
2. **AC-2 (RC-W7; WK-10..15)** A's lifecycle word and the observation are two fields, two lines; five lifecycle words, each a word and a distinct rune; an unknown word is shown as unknown, never as one of the five; silence is an age and never a state; the attempt reads `a3`; authority is named only for the current attempt's live session, a lost current session is "may still be running", and two holders are listed, never one picked.
3. **AC-3 (RC-W7, A-C1; WK-20..24)** Every condition of A's priority table has words; an unknown id is shown verbatim; the owner is a label and never a band; the blocking line, the `detail` conditions and the served actions are shown as served: no action is added, removed or renamed by C.
4. **AC-4 (RC-W7; WK-30..33)** One join by work item: a session, a story or a view without the others still appears; a session with no work item is listed apart; blocked-on-the-pilot items come first; an unknown owner counts as the pilot's.
5. **AC-5 (DA-C09; WK-40..46)** *render* The Agents tab on `F-WORK`: groups, rows, lifecycle and observation apart, ages, authority, verbs; "Silent" is not a state anywhere; with the service down and no read the page says so and never "No session here".
6. **AC-6 (RC-F1, RC-F2; WK-50..58)** *render* A work item opens in the frame (`sel`, layer in the URL), four layers with a fixed section map, an unknown id says "No such work item", the old `?g=` link still opens it, Back to list clears the item, and the moved plan-review and phase-verdict controls still render, disabled without the window, and the Roadmap says what it did not read when the service is down.
7. **AC-7 (A-C2, A-X1, XR-14; WK-60..65)** A verb is sent only if served, only through the one sender, with the `expects` it was served; a refusal is shown with the current state and never retried; no verb is sent without the Touch ID window: a served verb goes through `runInWindow`, which opens it first and sends nothing if the pilot declines (amended by I-5); a destructive verb is not one stray tap (WK-66, arbitration A-15); in the fixture nothing is sent and the page says so.
8. **AC-8 (S4 steps 3 to 5, V9, V13; WK-70..74)** *render* The seven S4 snapshots (`s4-1`, `s4-2` the unreadable tool list and its `declare_lost`, `s4-3`, `s4-4`, `s4-v9`, `s4-v13`, `s4-late`) read as the scenario says: who has authority and why, what is observed, what the pilot may do; a fenced session's late answer changes nothing on screen.
9. **AC-9 (RC-V4, RC-V5; WK-80..83)** *render* 390 px: one column, no horizontal scroll, 44 px targets on the Agents-tab verbs, Terminal and Stop and the verbs of the work item's layer 1 (the frame's Talk button stays 32 px: owed minor, arbitration A-14), three treatments, screenshots; no hex and no palette name in a component; the new modules are imported.
10. **AC-10 (wiring S-A2; WK-90..92)** *wiring* The session list rows carry A's lifecycle, `observation` (with `observation_since`), `attempt`, the derived `fenced` and the five `other_actions` (shape ANSWERED by A 2026-12-21); the Agents tab reads them from the merged shape; a row without a lifecycle shows no lifecycle line (nothing is derived from `state`, before or after).
11. **AC-11 (wiring S-A3; WK-93..97)** *wiring* The work-item view (`blocking`, `attempt`, `last_transition`, `actions`, `other_actions`) is read from the merged `show` and `list`; the verbs are the served ones; `rev_stale` is shown and never retried.
12. **AC-12 (exit; WK-98)** *wiring + journey* S4 acceptance 1 on the fixture snapshots and A's golden samples: after a lost session and a restart of `serve` (as the snapshots show it), the pilot names which session has authority and why from the screen alone. The real restart is A's ignored live test (ST-216 T-18, paid, on the pilot's go): C runs none. Screenshots at 1440 and 390 px, three treatments, in the PRs.
13. **AC-13 (UX review fold-in; WK-99)** *render* Delivering Agents and Roadmap in Work does **not** validate the pull-request review journey: (restated by I-12 as components and data) no Work page draws a PR row, a check row or a merge line, and Work reads no pull-request state (`prs.*`, `review.ts`; guard WK-84); the only PR text is the locator and one link to `#/review` (the Review **list** until C.3 defines a key to a pull request); a work item with no PR shows neither. A's own condition words (`Cannot read the rejections: merge blocked`, `Merged outside Anvil`, `The pull request changed since you validated it`, `Rejected decision outstanding`) are shown in the blocking line: that is a blocking condition, not a merge verdict. AC-12 claims S4 acceptance 1 and nothing else.

## What this story does not validate (UX review fold-in, no scope change)

The pilot's independent UX review asks that the Work screens never stand in for the review journey. C.5 closes on S4 steps 3 to 5, acceptance 1, V9 and V13 only. The journey that takes the pilot from a pull request to its decisions, checks, merge line and back (S2, S3) is **C.3's acceptance**, run on C.3's own rehearsal after it merges; nothing in this story's exit criteria (AC-12, WK-98, T-17) or its rehearsal counts toward it. The cite step of S4 step 4 stays rehearsed with C.3 and is not an exit criterion here. No contract change, no new story, no priority change.

## Not in C.5

- Anything on the Review tab (C.3): PR rows, states, checks, merge line, decisions. RC-PR1..PR4 move there (A-1).
- Asks, Pull request, Terminal and Thread **tabs** of the work item (A-2): the pilot fixed the Work tabs; the Talk button of the frame already opens the anchored agent panel (C.1b); Terminal stays a verb of a live session row (existing attach) and the dock under More.
- Any engine change, any new engine action, any Rust, any dependency.
- Needs you (C.2): which asks a condition raises, snooze, the count. C.5 shows the same A fields in words; it composes nothing.
- A chooser of decisions to cite (C.3, A-8). Agenda and load (C.7). Redesign of the plan-review and phase-verdict controls (moved, not changed, A-11). Epics and Gantt.
- Accessibility work beyond the basics ST-203 set (backlog #506).

## Dependencies

- **Done:** ST-203 (C.1) merged; `Frame`, shell, `marks.tsx`, `registers.ts`, `motion.ts` (`age`), `frame.ts`, the render runner.
- **Sibling C.2 (ST-210), same lead, one story at a time:** C.5 starts after ST-210 PR 2 merged, to reuse its `clean`, `parseOwner` and the `fx` key rather than copy them (A-9); wiring PR 4 also needs ST-210 PR 3 (`pilotWrites.ts`).
- **Wave 2 (PR 1, PR 2):** none from A or B.
- **Wave 3:** PR 3 waits for **S-A2** (recovery: lifecycle, `lost`, declare ended, observation); PR 4 waits for **S-A3** (blocking view) and, for `agents_chantier.rs` order, S-A2; the walk-through (T-17) waits for both (golden samples), and runs no real launcher. Merge order of A's files is A's (S-A1 → S-A2 → S-A3).
- **Integrator note:** `App.tsx`, `route.ts` and `pilotWrites.ts` belong to the stream C lead. C.5 edits `route.ts` (one widening, below), `shell.tsx` (`WorkTabs` only) and `Frame.tsx` (one line) in the lead's own story; `App.tsx` is not edited unless ST-210's `fixture` flag does not already cover `fx` (then one line, handed to the integrator). A's S-A1 change to `Story.tsx`/`progress.ts` (`rev`) goes through the same integrator: C.5 rebases on it before PR 2 touches `Story.tsx`.

## Flags (arbitrations for the pilot; none decided here)

Thirteen numbered arbitrations with recommendations end `05_da_review.md`. The four that change a framed scope or word: **A-1** PR state and checks go to C.3; **A-2** no Terminal/Thread/Asks tabs in the work item; **A-5** the word "Silent" leaves the Agents tab (it is a server threshold, A has none, INV-A5); **A-8** `resume` from Work carries a note, not citations.
