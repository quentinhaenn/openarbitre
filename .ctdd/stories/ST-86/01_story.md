# ST-86: What's left, milestones and Gantt (story sheet, phase 1)

Pilot need (Quentin, 2026-12-07): "what makes a project is the milestones AND the end date", and above all **"what is left"**, "the question I asked 45 times today". Phase 1 only: need, user stories, acceptance criteria (AC), open questions (A-n) with defaults, PR split, zones guess. No code. Full cycle (it touches the roadmap record of ST-63 and adds a pure forecast; PR 1 alone could run light, see section 6).
Sources: `.ctdd/stories/ST-63/01_story.md` and `docs/decisions/ST-63-epics.md` (epic record, `agents.epic.*`, free-text milestone); `crates/cli/src/wiring/agents_progress.rs` (ST-52: `agents.progress.list`, phases, `tasks` with `at`, `plan`); `crates/web/ui/src/screens/Progress.tsx`, `roadmap.ts`; `plan.capacity.show` / `.set` (`crates/plan`); `.ctdd/cadre/04_plan.md` "Plan v4.3: by epics" (sizes, hours, dependency columns); `.ctdd/stories/ST-45/wireframe/README.md` journey 9; `CADRAGE.md` (modules depend on the foundation only).

## 1. Need

Today the roadmap answers "where is each epic" but not "what is left". The pilot (and the main session) re-derives it by hand from `04_plan.md`, state files and PRs, dozens of times a day. A project is also a set of dated goals: milestones with a target date, and an end date. Nothing in the tool holds a date, a forecast or a dependency.

Gives the pilot, in this order:
1. **What's left**: one screen, and the same data as a read for an orchestrating session.
2. **Dates**: a target per milestone, an end date, a forecast (ahead / on time / late, with slack), the critical path, an alert naming the blocking story.
3. **Gantt**: a picture of 1 and 2.

Out of scope: editing stories or epics from the interface (ST-63 rule: no manual roadmap entry, except the dates below); levelling across several people (one pilot); burn-down charts; time tracking; notifications outside the existing alerts; dependency-editing screens.

## 2. User stories

**US-1 (first, ships alone): What's left.** As the pilot, I want one screen, and a CLI/MCP read, listing for each milestone, each epic and each unfinished story what remains: the phases not closed, the tasks not done, and the gestures waiting for me, in plain words, so that I stop asking.
**US-2: Dates.** As the pilot, I set a target date per milestone and a project end date, and see for each a forecast (ahead, on time, late) with its slack in days, so that I know early when a date will not hold.
**US-3: Critical path and alert.** As the pilot, I see which stories decide the date, and when a milestone forecast passes its target I am told which story blocks it, so that I arbitrate that story first.
**US-4: Gantt.** As the pilot, I see milestones as diamonds, epics as rows, stories as bars (done solid, forecast hatched, critical path coloured), so that the whole plan reads at a glance.

## 3. Acceptance criteria

IDs `RG-86-n`. Literal examples; each becomes a test with the expected value written in it.

### What's left (PR 1)

**RG-86-1 Remaining view, a pure function.** `remaining(epics, stories, gestures)` returns, per milestone, then epic, then story, only what is not finished.
- A story is left unless all its steps are `validated` or `skipped` (the ST-63 `finished` rule). Within it: each step not `validated`/`skipped`, each task not `done`, each waiting gesture.
- Gestures come from: steps `to_validate` (the pilot validates), a plan review waiting (ST-52), and pilot requests in the inbox that name that story (Needs you). Each carries a plain-words label. PR 1 has two sources: a step `to_validate` and an open decision (`answer the open decision`); inbox requests and plan-review gestures are deferred to a later ST-86 PR.
- AC: epic `epic-2` (milestone "Cockpit") with ST-52 `[sheet validated, code in_progress, review todo]`, tasks `T-1 done`, `T-2 in_progress`, `T-3 todo`, and ST-63 finished: the view for "Cockpit" has one story, ST-52, with steps `code (in progress)`, `review (not started)`, tasks `T-2`, `T-3`, and no ST-63. A story with a step `to_validate` lists the gesture `validate the sheet` first. A milestone whose stories are all finished is listed `done` with no children. A declared story with no progress reads `not started, no progress yet` and stays (never hidden).

**RG-86-2 Counts and order.** Each level carries `stories_left`, `tasks_left`, `gestures_waiting`. Order: milestones by target date (those without, last) then declaration order; epics and stories in declared order.
- AC: the fixture above gives `stories_left 1, tasks_left 2, gestures_waiting 0` for "Cockpit"; one `to_validate` step makes `gestures_waiting 1`.

**RG-86-3 One read, three doors.** Action `agents.roadmap.left` (read, open to any caller; CLI `arbitre agents roadmap left`; MCP tool; interface). Input: optional `repo` (not `project`: a module cannot read the foundation's projects; the interface maps repo to project), optional `milestone`. Output: the structure of RG-86-1 plus a `text` field, a plain-words digest an orchestrating session can paste.
- AC: `arbitre agents roadmap left --milestone Cockpit` prints `Cockpit: 1 story left (ST-52): code in progress, review not started; 2 tasks left; 0 gestures waiting for you.`; an unknown milestone is refused `milestone_unknown`, an unknown repo `repo_unknown`; with no epic the digest says `No epic declared.`.

**RG-86-4 Screen.** The Progress page gets a "What's left" tab, the default, above the existing epic view (sketch in `01b_ux.md`). Pilot gestures are buttons opening the same panel as Needs you (no new gesture, no new route).
- AC (UI test): the fixture renders `Cockpit` with `1 story left`, a `Validate` link on a `to_validate` step, and no row for ST-63; greyed when the service lacks the action.

### Dates and forecast (PRs 2 and 3)

**RG-86-5 Dates.** Add-only: a `target` date (optional) per milestone and an `end` date (optional) for the project. Set by the pilot only (`pilot_only` action `agents.roadmap.dates.set`, an `<input type="date">` in the interface); readable by all. A past target on a milestone with open stories is allowed (the forecast says late).
- AC: setting `Cockpit` target `2026-12-20` then reading returns that date; from a session: refused `not_pilot_action`; `2026-13-40`: refused `date_invalid` naming `target`; a milestone target after the project end: stored, flagged `after_end` in the read.

**RG-86-6 Forecast, a pure function.** `forecast(stories, durations, deps, capacity, today)` returns per story a start and finish, per milestone a finish and a verdict. Inputs are plain numbers; it reads no other module (CADRAGE: the wiring passes `plan` capacity in as numbers).
- Duration of a remaining story = median of measured durations of finished stories of the same size and zone (from the `at` timestamps of phases and tasks, or the work item); with fewer than 3 samples, the size value of `04_plan.md` (S 1.25, M 2.75, L 4 pilot hours). Done work counts zero; a story in progress counts its remaining steps only.
- Dependencies: an optional `after` list of story ids on the story declaration (add-only on `agents.epic.open`). A cycle is refused `deps_cycle` naming the ids.
- Verdict per milestone: `slack = target - forecast finish`; `ahead` if slack >= 2 days, `on_time` if 0 or 1, `late` if < 0. No target: no verdict, forecast shown alone.
- AC: one S story left (1.25 h), capacity 2.5 h/day, today 2026-12-08, target 2026-12-10: finish 2026-12-08, `ahead`, slack 2; same story with target 2026-12-07: `late`, slack -1; chain A (M, 2.75 h) then B (S, 1.25 h), capacity 2 h/day: B finishes on day 2 and the milestone is `late` against a target of day 1; a cycle A to B to A: `deps_cycle`; fewer than 3 samples: the plan value is used and the read says `estimate: plan`.

**RG-86-7 Critical path.** The chain of remaining stories whose dependencies and capacity set the milestone's forecast finish; stories off it carry slack.
- AC: A (3 h) and B (1 h) both feed C (1 h): A and C are critical, B has 2 h of slack; ties keep declared order.

**RG-86-8 Alert.** When a milestone verdict is `late` the read carries `alert: milestone_late`, `blocking_story` (the first critical story not finished) and `slack_days`; the interface shows it in Needs you and on the milestone row, the digest says it. A last-milestone forecast past the project end gives `end_late` the same way.
- AC: `Cockpit` late by 3 days with ST-52 first critical and unfinished: `alert: milestone_late, blocking_story: ST-52, slack_days: -3` and the digest `Cockpit is 3 days late; ST-52 blocks it.`; the alert clears when the forecast recovers (recomputed, never a stored flag).

**RG-86-9 Unreachable date (default A-3).** Alert only, with the numbers. No automatic proposal of cuts.
- AC: a late milestone returns no `cut` field; the digest contains `needs 7.5 h more than your capacity before 2026-12-20`.

### Gantt (PR 4)

**RG-86-10 Gantt view.** Same data as RG-86-6. Rows: one per epic; milestone diamonds at their target (hollow) and forecast (filled); story bars from start to finish: finished solid, forecast hatched, critical path coloured and also labelled by text; a today line; a project end line. Each element has a text equivalent (a table under the chart, keyboard focus).
- AC (UI test): a fixture with one finished and one forecast story renders one `solid` and one `hatched` bar at the expected start and end columns; a critical story carries the `critical` class and an `aria-label` ending `on the critical path`; a milestone without target renders no diamond and is listed `no target`.

### Scopes: project and global (PRs 1 and 4; pilot addition 2026-12-07)

**RG-86-11 Two scopes.** Project scope: "What's left" and the Gantt of one project (epics matched to a project by repository, as ST-63 does). Global scope: all projects on one screen. "What's left" groups by project, then milestone, epic, story (RG-86-1 per project); the Gantt becomes a **meta-Gantt**: one time axis, project bands, epic rows inside each band. `agents.roadmap.left` without `project` answers the global scope (each project block carries its own counts, plus global totals); an epic of no project sits in "No project". Epics of one project may run in parallel: they are separate rows on the same band.
- AC: two projects, `openarbitre` (epics `epic-2`, `epic-3`) and `bulq` (epic `b-1`): the global read has blocks `[openarbitre, bulq]` in project order, totals equal the sum of the blocks; `project: bulq` returns only that block; the meta-Gantt has 3 epic rows under 2 project bands on one axis from the earliest start to the latest finish.

**RG-86-12 Stable colours, readable in the four themes (ST-77).** A project's colour comes from a fixed categorical palette indexed by the project's position in the project list (`arbitre.project.list` order, stable because the list is append-ordered), never by sort order of the view; deleting a project does not renumber the others (index kept until the project is removed, then reused last). Epic shades are lightness steps of the project hue, by epic declaration order inside the project (step 0 darkest, up to 4 steps, then repeats with a hatch pattern offset). Palette and steps are defined as theme tokens (one set per theme: light, dark and the two others of ST-77), each checked at design time for contrast against the theme background (3:1 for bar edges, 4.5:1 for text on a bar). Hatching still means forecast and the critical path keeps its own outline (thick edge plus the word), so shades never carry state.
- Colour is never the only cue: each band and each row carries the project name and epic title as text, the legend lists project name with its swatch, and the table fallback under the chart names project and epic.
- AC (UI test): the colour token of a project is the same for the same project index in two renders with the projects in another view order; epic 0 and epic 1 of a project resolve to two different lightness tokens; in each of the 4 themes every token pair passes the contrast check of the test (computed ratio asserted against the literal threshold 3.0); a project row without a visible name fails the accessibility test.

**RG-86-13 One capacity pool per environment (default A-8).** The pilot's hours are split by environment (`employer`, `personal`), each with its own daily capacity (example: 8 h employer and 4 h personal on the same day). Projects of one environment share that environment's pool; projects of different environments never compete. `forecast` takes one capacity series per environment (the wiring passes them in) and schedules each environment's stories against its own series. Every project belongs to exactly one environment; a project with none is read as `employer` (default) and flagged `environment unset`. In project scope the forecast uses its environment's pool alone, flagged `ignores other projects` when the environment holds other projects (optimistic).
- AC: environment `employer` capacity 2.5 h/day holds project X (2.5 h left) and Y (2.5 h left), both targets day 1: the second project finishes on day 2, one milestone `late` (slack -1); project Z of environment `personal` with 2.5 h left and capacity 2.5 h/day, target day 1: `on_time`, whatever X and Y do; X alone in project scope: `on_time` with `ignores other projects`; a project with no environment: read as `employer`, flag `environment unset`.

## 4. Open questions, with defaults

Defaults hold unless the pilot answers otherwise at the review.

**A-1 Forecast unit (asked by the pilot): calendar time or pilot hours?** Default **pilot hours, mapped to dates through the pilot's capacity**. Why: the measured bottleneck is arbitration, not machine time (agent estimates divide by 3, the pilot's gestures do not shrink); `04_plan.md` already counts hours of active session; the plan module already knows capacity per day (`plan.capacity.*`). Pure calendar time would say "on time" for a week the pilot is away. Cost: agent wall time in the background is ignored (a `ponytail:` comment in the code names that ceiling). Upgrade path: a wall-clock term per story if agents become the bottleneck.

**A-2 Milestones: a date on the ST-63 milestone text, or a separate entity?** Default **a small separate record `agents/milestone/<name>` holding `target` only, linked by the milestone name epics already carry**. Why: ST-63 deliberately has no milestone entity, and putting a date on each epic would let two epics of the same milestone disagree; a one-field record keyed by the existing text leaves `agents.epic.open` untouched and costs about 20 lines. It is not a full entity with its own stories list: the epics already say what belongs to it. A milestone with epics and no record reads `no target`. The project end is a record of the same kind (or a field on ST-49's `project` record if that is add-only; decided at specs).

**A-3 An unreachable date: alert only, or propose what to cut?** Default **alert only, with the blocking story and the gap in hours**. Why: cutting is a product arbitration; proposing cuts needs a value per story, which nothing records, so the tool would guess. The pilot already arbitrates from Needs you. Upgrade path: once stories carry a priority, list the lowest-priority critical stories as candidates.

**A-4 Where durations come from.** Default **measured medians by size and zone, the plan's values below 3 samples**. Why: honest and cheap; the data (`at` on phases and tasks) exists since ST-52. Size and zone come from the story sheet when present, else the plan table.

**A-5 Dependencies source.** Default **the `Depends on` text of `04_plan.md` is not parsed**; the orchestrating session declares `after` on each story when it opens its epic. Why: parsing prose is fragile; sessions already declare the stories, so one optional field is free.

**A-6 Granularity of a date.** Default **whole days, no time of day**; capacity per day from `plan.capacity.show` (weekends and holidays as that module knows them).

**A-7 Colour assignment.** Default **fixed categorical palette (8 hues) by project index, epic shades by lightness steps, tokens per theme**. Why: a project must keep its colour from one visit to the next and across the 4 themes; deriving from the name hash can collide, deriving from view order moves colours around. 8 hues is far above the number of projects today; beyond 8 the hue repeats with a pattern and the name cue still holds. Lightness (not hue) separates epics so project identity stays readable.

**A-8 Cross-project capacity (asked by the pilot; corrected 2026-12-07: per environment, not global).** Default **one pool of pilot hours per environment (`employer`, `personal`), each with its own daily capacity; projects of the same environment share its pool in a fixed priority order (milestone target date first, then project order); different environments never compete**. Why: arbitration time is the bottleneck (A-1) and it is really split (8 h employer, 4 h personal the same day); one global pool would make a personal slip look like a work slip. Project scope shows the optimistic single-project forecast with `ignores other projects`. Ceiling: the priority order is a heuristic (`ponytail:` in code); upgrade path: a per-project weight set by the pilot.
- **What `plan.capacity.*` supports today (read in `crates/plan/src/dayplan.rs`, ST-75):** one capacity only: `plan.capacity.set` takes `minutes` and an optional `weekday` (default Monday to Friday plus a per-weekday override, 0 closes a day); `plan.capacity.show` returns that single set. There is no environment dimension. Default for this story, no change to `plan`: **two capacities set by the pilot on the roadmap side** (`agents.roadmap.dates.set` family, record `agents/capacity/<environment>` with `minutes` per weekday, PR 3), each defaulting to the plan module's capacity for `employer` and to 0 (so: unset, flagged) for `personal`. Minimal add-only change if the pilot prefers one source of truth: an optional `environment` input on `plan.capacity.set` and `.show` (absent = today's single capacity, read as `employer`), at the price of touching `crates/plan` (frozen contract, add-only) and of the environment of a project (field on ST-49's `project` record, add-only). To decide at specs; the default above avoids both.

## 5. Architecture constraints

- Modules depend on the foundation only. The pure functions `remaining`, `forecast`, `critical_path` live in `crates/agents` (the roadmap is its record); the wiring in `crates/cli` reads `plan.capacity.show` through the module registry and passes numbers in. `crates/agents` never imports `crates/plan`.
- Reuse, do not re-implement: `agents.epic.list` (epics, stories), `agents.progress.list` (steps, tasks, `at`), the inbox for waiting gestures, the Progress page components. No new dependency. Add-only contract: actions `agents.roadmap.left` and `agents.roadmap.dates.set`, record `agents/milestone/<name>`, optional `after` on stories; written into `CONTRIBUTING.md` and `docs/glossary.md`.
- The Gantt is plain SVG or CSS grid in the existing UI; no charting library.

## 6. PR split (What's left first and alone)

| PR | Content | Zone guess |
|---|---|---|
| 1 | RG-86-1 to 4: `remaining`, `agents.roadmap.left` (CLI, MCP, interface), "What's left" tab. No date, no forecast. Light cycle possible (size M, `Std`/`Gen`; one add-only read action; in doubt, full). | `crates/agents/src/roadmap.rs` Std; `crates/cli/src/wiring/agents_roadmap.rs` Std; `Progress.tsx`, `roadmap.ts` Gen |
| 2 | RG-86-5: dates, record `agents/milestone`, pilot-only action, date inputs. | Std (frozen-contract addition) |
| 3 | RG-86-6 to 9: `forecast`, `critical_path`, durations from `at`, capacity input, verdicts and alert, `after` on stories. | `forecast.rs` Std (value logic, mutation-tested); wiring Std |
| 4 | RG-86-10: Gantt, then RG-86-11 and 12: project scope, meta-Gantt, colour tokens per theme. (The global grouping of "What's left" in RG-86-11 ships in PR 1, it is only grouping.) RG-86-13 ships with PR 3 (the forecast). | Gen (tokens in the theme files: check ST-77 zones) |

PR 1 is useful alone and answers the daily question; PRs 2 to 4 each ship a visible gain. Sizes: PR 1 M (about 2.5 h), PR 2 S, PR 3 M to L, PR 4 M.

## 7. Risks

- Forecast credibility: few samples at first; the read always says `estimate: plan` or `measured, n=<k>` so the pilot sees how firm a date is.
- Sessions must declare `after` for the critical path to mean anything; without it every story is independent and the path is the longest chain by capacity (stated in the read).
- A forecast is not a promise: the wording says "forecast", never "will".

## 8. Arbitrations (pilot, Quentin, 2026-12-07)

A-1 to A-8 accepted with their defaults, with this change to the capacity (A-8):

- **Capacity is per environment, in the plan module.** `plan.capacity.set` and `plan.capacity.show` get an add-only `environment` input/field (`employer` default, `personal`); absent = today's single capacity read as `employer`. One source of truth: the day planner uses it too, and ST-86 (PR 3) reads it. The `agents/capacity/<environment>` record of A-8 is dropped.
- **Settings > Environments (delivered by ST-84).** One page groups the GitHub account, the calendars and the capacity per environment. ST-86 does not build any capacity input.
- Folded phases: story validated; specs, architecture and devil's advocate are folded into this sheet for PR 1 only (light cycle, `docs/decisions/light-cycle.md`: size M, zones `Std`/`Gen`, add-only read action, no authorization, presence or executor). PRs 2 to 4 decide their own cycle.
- PR 1 deviation, noted: the epic store and the progress reader live in the `agents` wiring (`crates/cli/src/wiring/`), not in `crates/agents`, so `remaining` sits in `agents_roadmap.rs` there. A module cannot read the foundation's projects, so `agents.roadmap.left` groups by repository (input `repo`); the interface maps repositories to projects (`roadmap.ts`). The `project` input of RG-86-3 and RG-86-11 becomes `repo` for the read; project totals are a follow-up.
- Pilot decision (2026-12-07): the server groups by repo, the interface maps repo to project; per-project totals computed server-side are deferred to a later ST-86 PR.
