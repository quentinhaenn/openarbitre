# Second external roast, of the v9 wireframe (2026-12-06), and its triage

Verdict given: ready with fixes. The ten fixes from the first roast were checked and hold. Triage; fixes go to prototype v10, then the wireframe is frozen.

| # | Finding | Triage |
|---|---|---|
| 1 | Presence and critical targets must be enforced by the server, not the page; label the critical button | Requirement for the rebuild (already true for pilot actions, ST-36 route; critical re-prompt to verify server-side). Prototype: button reads "Authorize (Touch ID)" on critical targets; the window chip says which actions still ask again. |
| 2 | Two active requests on the same object (PR, branch, deploy, migration); pilot merge while an agent merge request is open | New backend requirement: the server flags another active request on the same object; a pilot merge marks the agent's merge request stale, and the reverse. Prototype: "Also requested by …" warning on the row and panel. |
| 3 | 03b frame does not show the choice buttons | Re-shoot with the options visible under the question. |
| 4 | Today: no visible "Slipped" mark; "Push overflow" moves N items blindly; blocks on a weekend | "Slipped" badge on rows; preview and confirm before pushing, untimed items first; calendar says its blocks are planned work, not calendar events. |
| 5 | Plan review: tasks not grouped by PR; does the orchestrator continue right away | Task table grouped by PR; Approve says the orchestrator starts the next step right away. |
| 6 | Sub-steps: does the last tick close the request; are added steps seen by the session | Last tick enables "Complete and close" (no auto-close); note that ticks and added steps are shared with the session that asked. |
| 7 | Truncations; SIMULATED tag unexplained | nowrap on main buttons and the window chip; legend for SIMULATED. |
| Cuts | Week view, browser notifications and fine muting later | Agreed (already later). |
