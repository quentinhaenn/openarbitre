# Refonte, chantier 6: the interface on the v2 engine (`crates/web/ui`)

Merge of two inputs, arbitrated with the pilot on 2026-12-12:
- A: the 2026-12-09 plan (`history/refonte-6-epics-2026-12-09.md`): audit findings checked in the code, the pilot's UX inbox notes, contracts. A says **what** to fix.
- B: the pilot's brief and its prototype (`ui-v2/brief-2026-12-12.md`, `ui-v2/wireframe.tsx`, read only). B says **what it looks like**: layout, hierarchy, interactions.

Ids ST-165 to ST-178. The ST-150 to ST-159 folders of plan A are superseded (kept for their evidence). Rules: `docs/decisions/engine-first-refonte.md`, `docs/decisions/tests-first-coder.md`, `docs/decisions/light-cycle.md`.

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
A drawer openable from every screen. Its target follows the scope: global → my agent (`agents.orchestrator.say/thread` on `MY_AGENT`, reads all, writes none); project → the project's orchestrator; story → the story's live session (`agents.session.send`). The panel attaches a **reference** to what is on screen (KG node id; PR locator, head, decision id; story and phase), never its content: the agent reads with its own tools. A chip shows the target; a scope change switches the thread. Talking authorizes nothing: gestures stay the pilot's, under Touch ID; `say`/`thread` are pilot-only, so the panel needs the window open. A story with no live session: the thread opens on the story with a call to action in the chat: "Launch the story" (offered only when no blocking story is unfinished, else it names the blocker), or just write to discuss the story or its DoD (sent to the project's orchestrator with the story as context).

## Epics and stories
### E6-A Contracts (first)
- ST-165 UI-input guard and pilot writes (M). A ST-150 T-1..T-4 (every UI call conforms to the catalogue, Rust `conforms` test on the fixture) + `pilotWrites.ts` (R-UI-7).
- ST-166 Transport (M). `X-Arbitre-Presence` on every `/api/` and `/api/pilot/` call while the window is open; `seen.version` as a canonical decimal string (`u64::MAX` test); no `?? ''` fingerprint; `SetupPanel` asks Touch ID before writing and survives a rejection (`try/finally`); xterm styles cleaned at unmount; Google OAuth return refreshes `arbitre.environment.show`; terminal `out` with `wait: 25000` (the long-poll keeps running when the dock is hidden: a silent shell ends after 120 s server side).

### E6-B Sandbox (early, light)
- ST-167 Sandbox preview (L, Rust + docs). A ST-159 T-1..T-4: `arbitre sandbox init --store D [--copy-from S]` marks a store at creation only; `presence/open-simulated` only on a marked store (`sandbox_only` elsewhere, the real route unchanged); calendar and GitHub writes refused `sandbox_no_write` with no network; journeys `docs/journeys/*.toml` and the runner brief. Journey screens follow the new view names. The pilot approves the simulated-presence rule before code.

### E6-C Shell
- ST-168 Navigation (M). 6 views + Projects, Terminals, Agents, Settings; global environment/project filter; `⌘K` palette (views, projects, PRs, KG nodes); quota widget (`agents.limits.show`: 5h, 7d, `Normal <75 / Economy <90 / Reserve`); old screens deleted as mapped.
- ST-169 Notifications and Cockpit (M). `notifications.ts` (open critical gestures, `cap_reached`, open KG questions, `DRIFT`/`VACUOUS` rules, quota mode; severity order; unread); Cockpit "Needs you" (gestures, open questions, phase validations, inline actions under Touch ID) + today's capacity (`plan.capacity.show {date}`, `-30m/+30m` via `plan.capacity.set {date}`, never the base) + next 3 agenda slots + PR KPI.
- ST-170 Inbox (S). Keyboard `j/k/a/d`, `F` capture scoped to the active environment; one Accept per proposal and Accept all (A); background tasks shown while the triager runs (A); `inbox.accept` already applies `proposal_to` (ST-145): display only.
- ST-178 Agent panel (M). As above.

### E6-D Agenda
- ST-171 Day and week (M). Day timeline 08–20 with now line, meetings and focus blocks by environment, `<net> / <base>` with an `override` badge; week of 7 columns, load vs capacity per environment; event contrast (A); task add scoped to the project (A).
- ST-172 Recurring blocks and sync (S). `plan.block.list/set` with `environment`; sync drawer on `plan.blocks.preview` grouped by environment with the scoped keys; an item without a slot is said, never "matches the plan" (A); Apply via `plan.blocks.apply` under Touch ID.

### E6-E Review
- ST-173 PR list and KPI (M). Filtered by environment and project; state icon (draft, open, queued, merged, closed) and distinct "no checks" (A); last known list at once, refresh in the background (A); decision and rejected counts; KPI wired into the Cockpit.
- ST-174 Decision-Diff (M, Sonnet). Impact (`untouched_callers`, tests), decision cards (`id`, category, summary, risk, coverage, digest 8 hex, files), `stale_reviews` banner; Accept/Reject inline via `/api/pilot/diff.review` (reason one line, ≤ 200 characters, no control character); Merge now blocked live with the server's line `decision <id>: <reason>`, else `/api/pilot/prs.merge`; memory notes on touched symbols and the story's rule coverage (audit, A).

### E6-F Roadmap, Knowledge, Settings
- ST-175 Roadmap & C-TDD (M). Tabs What's left (8 phases, active tier, verdicts `PASS/VACUOUS/DRIFT/MISSING`), Gantt (milestones by `(repo, milestone)`, readable scale and labels, full width: A), Laws & Specs (domain, rigor, `law_hash`, rule status); phase documents as markdown data (R-UI-8); Tokyo Night contrast (A).
- ST-176 Knowledge v2 (M, Sonnet). Scope (all in environment, environment only, project + inherited), class pills with polarity, `arbitre.kg.search`; ego-graph in pure SVG (`kgGraph.ts`: deterministic rings 0/1/2, symmetric edges deduplicated, edge styles by relation), click recentres; inspector (provenance, scope, freshness, code anchors) and actions (`node.add`, `link/unlink`, `supersede`, `withdraw/restore`, `question.answer`); promotion `project ↔ global:<env>` (A).
- ST-177 Settings and project page (M). Difficulty tiers (`agents.settings.get` / `agents.settings.tier`), role pins (`agents.role.list` / `unset`); environments repaired (base capacity, GitHub and Google accounts shown, Connect only when unbound: A); Get started unblocked; project page: visible remove, readable and replayable setup (A).

## Order
ST-165, ST-166 → ST-167 → ST-168 → (ST-169, ST-170, ST-178) → (ST-171, ST-172) → (ST-173, ST-174) → (ST-175, ST-176, ST-177). About 7 coder runs.

## To check before the red tests (devil's advocate)
`arbitre.kg.search` pagination (`next`); where the active tier of a story is exposed; where the last `law verify` verdicts are stored; a "blocking story" notion for the panel's Launch; field names of `diff.summary` (`risk`, `coverage`) on main.

## Done when
`npm test` and `npm run build` pass; R-UI-5 grep empty; no `NotYet` on delivered features; the sandbox journeys pass in Light and Tokyo Night; the pilot's epic validations are given.
