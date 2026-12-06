# External roast of the v8 wireframe (another AI, 2026-12-06), and its triage

Verdict given: not ready (sound base, targeted fixes). Triage by the main session; fixes go to prototype v9.

| # | Finding | Triage |
|---|---|---|
| 1 | Critical targets: re-validation not visible before the go; PR merge paths not exclusive on screen; presence proof must be server-side | Keep: "Touch ID on every go" badge on row and panel, Touch ID before the order; exclusive PR state ("Direct merge" vs "Agent merge requested #id"). Server-side proof already exists (ST-36 pilot route); stated in the rebuild specs. |
| 2 | Outcome unknown: the list row still shows Review, truncated | Keep: locked state in the list ("Outcome unknown, do not retry", primary action "Check live state"), cause and time in the row. |
| 3 | Stale request: panel still shows the obsolete command; PR #205 vs `gh pr merge 285` | Keep: grey out the obsolete command; fix the fixture. Authorize was already absent (v6). |
| 4 | Stub actions look applied; concurrent edits of CLAUDE.md / skills / sub-steps | Requirement for the rebuild: every action shows pending / applied / error from the server; file edits carry a version check. Prototype: mark stub actions as "simulated". |
| 5 | Scale: 10 projects, 30 sessions, 200 requests | Keep: Overview shows projects needing you first + "Show all"; Needs you gets "See all N" with filters; Today gets quick filters and "Push overflow to tomorrow". |
| 6 | Decision panel: actions below 5 sections | Keep: two-line impact summary and a sticky action bar at the top; knowledge folded to 2 bullets; decision options in the body. |
| 7 | By-hand buttons inconsistent; closing an unfinished checklist in one click; "Approve the plan" unclear | Keep: one behaviour for by-hand requests; confirmation when closing with unticked steps; Approve says "lets the orchestrator move to the next step, runs no command". |
| 8 | Fixture inconsistencies (Friday demo on a Sunday, ST-87 vs ST-07, step bar, Idle vs Silent in notifications) | Keep: fix fixtures and the 8-step bar; split "Session silent" from idle in the notification list. |
| 9 | Truncated titles and buttons with the panel open | Keep: short stable button labels, collapsible sidebar when a panel is open. |
| 10 | F shortcut and screenshot attachment | Already ignored in text fields (v5); add a note that the screenshot stays local. |
| Cuts | Week view and advanced notifications out of the first real version | Agreed; both were already marked later. |
