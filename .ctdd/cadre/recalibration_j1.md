# G-5 — Recalibration at milestone J1 (2026-12-06)

Plan v4.1 (`04_plan.md`) placed J1 at evening 10 (16/12). J1 was merged on 2026-12-06 at 04:04 UTC, before the date planned for evening 1.

## Measures

No story wrote its `debut` / `fin` timestamps (G-4 was not kept, except in ST-22). Durations below come from git and PR times (`gh pr list`), which is reliable enough for a recalibration and costs nothing.

| Measure | Planned (v4.1) | Measured |
|---|---|---|
| Start | Verdict VALIDATED on v4.1 | PR #20 merged, 2026-12-05 16:42 UTC |
| J1 complete | ST-36 / ST-37 end at lane minute 1,395 (evening 10) | PR #108 merged, 2026-12-06 04:04 UTC: **682 min wall clock** |
| Of which, usage-limit pause | not modelled | about 2 to 3 h, not timestamped |
| Speed vs plan, J1 critical path | 1 | **≈ 2.0** with the pause, **≈ 2.6** without |
| Arbitration | 6.0 points per evening, J1 = 26 points over 10 evenings | all J1 arbitration in one session; never the constraint |

Reading the numbers honestly:
- **Part of the gain is debt.** Plan sizes include mutation testing, which was suspended for the sprint. The catch-up session pays part of it back.
- **The evening is no longer the right unit.** Work ran as one long session, not one evening a day. The binding constraints were the **account usage limits** (hit twice) and the moments where Quentin tested by hand.
- **Contention (`c`) was not a problem**: five lanes ran on one Mac without build or mutation failures caused by the machine.

## Decisions taken in this recalibration

1. **Unit.** Estimates are now in hours of active session, not evenings. Conversion from the v4.1 tables: planned lane minutes / 2.0 (conservative factor, pause included).
2. **Measure source.** PR `createdAt` / `mergedAt` replace the G-4 timestamps in `state.json`; nobody has to write anything. Once ST-38a ships, openarbitre's own log (decisions, presence windows) becomes the source (see `docs/positioning.md`, preprint).
3. **G-6, the band switch.** No duration criterion any more. The current band makes Quentin very efficient in his terminal; it is retired only when **Quentin says "good"**, meaning he finds his use of `arbitre` fluid. Amended in `04_plan.md`.
4. **Stale state files.** ST-02 and ST-03 had phases 7–8 left `in_progress` / `pending` although both were reviewed and merged; set to `done`.

## Remaining V1, projected

| Lane | Stories | v4.1 lane minutes | Projected (÷ 2.0) |
|---|---|---|---|
| A (critical) | ST-38a → ST-39 → ST-38b | 1,061 | ≈ 9 h |
| F | ST-41 → ST-42 | 838 | ≈ 7 h, in parallel |

**V1 ≈ 9 h of active session, so one or two working days.** The real limit is the usage budget, not the calendar. Add the mutation catch-up (≈ half a day) and the new items below, which are not sized yet.

## New items from Quentin's first real use (to place: open questions)

- **Interface redesign.** The PWA works but is ugly (acceptable for a prototype). A design story (`ux-designer`) before more screens are added.
- **Chat interface in `arbitre`.** Talking to agent sessions from `arbitre`. Overlaps ST-38a / ST-38b (launch, state, `send_reply`).
- **Embedded terminal** to play some gestures from the interface.

## Open questions for Quentin

- **Q-G5-1 — Placement of the three new items.** Recommendation: the design story now, in lane U, in parallel with ST-38a (which is mostly backend), so new screens are built once; chat as a new story right after ST-38b, reusing `send_reply`; the terminal after chat, since it may turn out to be part of it.
- **Q-G5-2 — ST-43 (see limits coming) earlier?** Usage limits were today's real bottleneck. Recommendation: keep it right after ST-38b (it depends on it), but treat it as part of V1.
- **Q-G5-3 — Required status check on `main`.** Branch protection does not require the `ci` check: PRs #109 and #110 were merged before their CI ran (both turned out green). Recommendation: make `ci` a required check (a repository setting, Quentin's gesture).

## Quentin's answers (2026-12-06)

- **Q-G5-1**: design story (ST-45) starts when Quentin is back. Usual framing, plus one iteration on a throwaway local interface (Vite, faster to set up than Leptos/wasm) calling the real `serve` API, never merged; only the wireframe is kept. Chat and terminal are framed in it as screens to come.
- **Q-G5-2**: accepted. ST-43 is part of V1.
- **Q-G5-3**: declined. No required check while the project is solo and sprinting, and CI also runs locally. Whoever merges waits for the `ci` check to exist and pass.
