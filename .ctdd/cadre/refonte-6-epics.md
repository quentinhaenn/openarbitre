# Refonte, chantier 6: the interface on the v2 engine (`crates/web/ui`)

Merge of two inputs, arbitrated with the pilot on 2026-12-12:
- A: the 2026-12-09 plan (`history/refonte-6-epics-2026-12-09.md`): audit findings checked in the code, the pilot's UX inbox notes, contracts. A says **what** to fix.
- B: the pilot's brief and its prototype (`ui-v2/brief-2026-12-12.md`, `ui-v2/wireframe.tsx`, read only). B says **what it looks like**: layout, hierarchy, interactions.

Ids ST-165 to ST-177. The ST-150 to ST-159 folders of plan A are superseded (kept for their evidence). Rules: `docs/decisions/engine-first-refonte.md`, `docs/decisions/tests-first-coder.md`, `docs/decisions/light-cycle.md`.

## Method (pilot, 2026-12-12: "berzerk allégé", token-thrifty)
- Light cycle for every story, the sandbox included: one sheet `01_story.md` + `04_plan.md`, red Vitest (or Rust) tests by the owner, one fresh coder, `git diff --name-only` guard. One Sonnet devil's advocate on this file, not per story.
- Pure logic in `src/*.ts` with red tests first; `.tsx` stays a thin display on `store.tsx`.
- Coders: Haiku for plumbing and display, Sonnet for the KG graph layout and the Decision-Diff.
- The prototype is a layout oracle only: its hard-coded hex colours and light/dark pair are not copied. Every colour goes through the tokens of the 4 themes (Light, Tokyo Night, Dracula, Solarized). The global palette is redone after the chantier (pilot).
- Visual check: after ST-167, the agent runs the sandbox journeys in a browser it drives (two themes, screenshots); the pilot validates once per epic.
- Checks per story: `cd crates/web/ui && npm test && npm run build`; Rust stories add fmt, clippy, `cargo test -p arbitre --all-features` on their test file.

## Rules across the chantier
| Rule | Requirement |
|---|---|
| R-UI-1 themes | Tokens only; no hex in components. |
| R-UI-2 environment | Blue `employer`, emerald `personal`; the global `All / Employer / Personal` + project filter scopes every view. |
| R-UI-3 colour discipline | Red and amber only for what needs the pilot: critical target, rejected decision, `DRIFT`/`VACUOUS`, `to_recheck`/`unresolved`, quota `Economy`/`Reserve`, `cap_reached`. Pilot state is indigo. |
| R-UI-4 no stale `NotYet` | None left on features delivered by chantiers 1 to 5. |
| R-UI-5 no v1 call | `git grep -E "arbitre\.memory\.(assert\|classify\|search\|read\|withdraw\|restore\|answer\|vocabulary\|question)" crates/web/ui` is empty. |
| R-UI-6 keyboard | `F` capture, `⌘K`/`Ctrl+K` palette, `Esc` closes, `j/k/a/d` in the Inbox. |
| R-UI-7 pilot identity | Since ST-140 a write without the window secret is `LocalCli` (author `cli`), and `pilot_only` actions are refused. The writes that need the pilot are listed once in `src/pilotWrites.ts` and pinned by a test (ST-165). |
| R-UI-8 markdown | Phase documents render as data, never HTML: no `dangerouslySetInnerHTML`. |

## Screens (old → new)
| New view | Replaces |
|---|---|
| Cockpit | Overview, Needs, Questions (+ PR KPI) |
| Agenda | Today, Day, Week, Timeline, CalendarSync |
| Review | Prs (list on the left, Decision-Diff of the selected PR on the right) |
| Roadmap & C-TDD | Progress, Gantt |
| Knowledge v2 | Knowledge |
| Inbox | Inbox |
| Projects (list), Terminals, Agents (supervision list), Settings | Project, NewProject, GetStarted, Settings, Environments, Sessions |
| Agent panel (any screen) | MyAgent, Orchestrator, Sessions (conversation) |
Old screens are deleted when their new view lands.

## Agent panel (pilot, 2026-12-12)
A drawer openable from every screen; its target follows the scope (global: my agent; project: the project's orchestrator; story: its live session). It attaches a reference to what is on screen, never the content. A chip shows the target. Talking authorizes nothing. Details in ST-177.

## Stories (pilot, 2026-12-12: 13 stories; devil's advocate applied)
Two tracks run in parallel: **R** (Rust, main checkout) and **U** (UI, a worktree, npm only). A UI story codes against the contract its Rust story pins (fixtures), and is wired for real once both are on `main`.

| Id | Track | Story | Content |
|---|---|---|---|
| ST-165 | R | Engine reads for the UI | `law.status {repo}` read-only per domain: `.law` source, `.spec`, check-mode compile with structured diagnostics (line, col, code, kind: syntax, sort, resolve, model_check), `skeleton_lock` state, last verdict per rule (date, head) that `law.verify` now stores per repository; `law.compile`/`law.verify` take the project's repository, not the server's cwd. `agents.session.launch` refuses a story whose `after` stories are not done (`story_blocked`, naming them). `agents.limits.show` gains `mode` (Normal <75, Economy <90, Reserve; one source with `router.rs:125`). `prs.list` gains `review_requested`. The UI-input guard's Rust `conforms` test on the fixture (A ST-150 T-4). |
| ST-166 | U | Contracts and transport | UI-input guard (A ST-150 T-1..T-3, fixture); `pilotWrites.ts` lists every pilot-only call, reads included (`agents.settings.get`, `agents.orchestrator.thread`, `agents.session.send`, `agents.settings.tier`, `agents.role.unset`, `diff.review`, `prs.merge`, `plan.blocks.apply`), each sent through `/api/pilot/` with the window; `X-Arbitre-Presence` on every call while the window is open; `seen.version` canonical decimal string; no `?? ''` fingerprint; `SetupPanel` Touch ID before writing + `try/finally`; xterm styles cleaned; Google return refresh; terminal long-poll `wait: 25000` kept when the dock is hidden. |
| ST-167 | R | Sandbox | Full cycle (presence; `AGENTS.md`), one Sonnet devil's advocate on its plan. A ST-159 T-1..T-4; journeys include `triage`, `review-reject-blocks-merge`, `agenda-override`, `laws`. |
| ST-168 | U | Shell and Cockpit | Navigation (6 views + Projects, Terminals, Agents list, Settings), global environment/project filter, quota widget from `mode`; Cockpit "Needs you" (gestures, open KG questions, phase validations), today's capacity (`plan.capacity.show/set {date}`, never the base), next 3 slots, PR KPIs (open non-draft with drafts as subtitle; waiting for your review); old screens deleted as mapped; double scrollbar gone. |
| ST-169 | U | Inbox | `j/k/a/d`, `F` capture scoped to the environment, one Accept per proposal and Accept all, background tasks shown. |
| ST-170 | U | Agenda | Day (timeline 08–20, now line, events and blocks by environment, `<net>/<base>` + override), week, event contrast, task add scoped to the project; recurring blocks with `environment`; sync drawer on `plan.blocks.preview` grouped by environment, an item without a slot is said; Apply under Touch ID. |
| ST-171 | U | Review: PR list | Environment/project filter, state icon (draft, open, merged, closed; no "queued"), distinct "no checks", last known list at once then background refresh, decision counts for the selected PR only. |
| ST-172 | U | Review: Decision-Diff | Impact, decision cards (`risk` high/medium/low/unrated, `coverage` respects/violates/uncovered, digest 8 hex, files), stale reviews banner, Accept/Reject via `diff.review` (one line ≤ 200, no control char), Merge blocked live with `decision <id>: <reason>`, else `prs.merge`; memory notes on touched symbols and the story's rule coverage. Sonnet. |
| ST-173 | U | Roadmap | What's left (8 phases, active tier from the story's live session in `agents.session.list`, none without one), Gantt by `(repo, milestone)` with readable scale and labels, phase documents as markdown data (R-UI-8), Tokyo Night contrast. |
| ST-174 | U | Laws (C-TDD) | Per domain from `law.status`: `.law` with inline diagnostics, name resolution table, model-check result, `skeleton_lock`, last verdicts (date, head), Compile (check) and Verify buttons (Verify as a background task); in a story, its rules and verdicts. |
| ST-175 | U | Knowledge v2: data and list | Scope modes (client-side over node scope; `arbitre.kg.search` with `page`/`next`), class pills, navigable list (inspector, clickable neighbours that recentre, cross links `hops`), actions, `question.answer`, `propose_promotion`. The SVG ego-graph is defined with the pilot afterwards. |
| ST-176 | U | Settings and project page | Tiers (`agents.settings.get/tier`, pilot window), role pins (`agents.role.list/unset`), environments repaired (base capacity, GitHub and Google accounts, Connect only when unbound), Get started, project page (remove visible, setup readable and replayable), compiler status. |
| ST-177 | U | Agent panel | As above; reads with `agents.orchestrator.thread {project}`, writes with `agents.session.send` to the orchestrator's (or my agent's) session from `agents.orchestrator.list`, or the story's live session; reference chips from Review, Knowledge, Roadmap; a story without session offers Launch (`agents.session.launch`, shows `story_blocked`) or discussion with the project's orchestrator. |

Order: R: ST-165 → ST-167. U: ST-166 → ST-168 → ST-169 → ST-170 → ST-171 → ST-172 → ST-173 → ST-174 → ST-175 → ST-176 → ST-177. Deferred to a comfort pass after v1: `⌘K` palette, notification bell, SVG ego-graph, global colour palette.

## Done when
`npm test` and `npm run build` pass; R-UI-5 grep empty; no `NotYet` on delivered features; the sandbox journeys pass in Light and Tokyo Night; the pilot's epic validations are given.
