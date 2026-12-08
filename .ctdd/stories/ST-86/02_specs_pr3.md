# ST-86 PR 3: specs (forecast)

Scope: RG-86-6 to 9 and 13 of `01_story.md` (section 3), as amended by ST-102 (end per epic, no repository end), ST-95 (`plan.capacity.*` with `environment`) and ST-101 (project and environment of a repository). PR 4 (Gantt, colours) is untouched. Sources read: `crates/cli/src/wiring/agents_roadmap.rs`, `agents_dates.rs`, `agents_epic.rs`, `agents_progress.rs`, `arbitre_item.rs`, `item_project.rs`, `crates/plan/src/dayplan.rs`, `crates/web/ui/src/left.ts`, `screens/Progress.tsx`, `docs/contract/ST-102.md`.

## What is known today, and what is not
| Known (readable now) | Not known (no field, no parse) |
|---|---|
| epics, stories, milestone text, epic `end`, milestone `target` | a size or an estimate per story |
| steps with state, tasks with `status` and `at` (ST-52) | dependencies between stories |
| zone of a story (`kind` of `agents.progress.list`: strongest zone of its `zones.toml`) | story points (none exist; not introduced) |
| project and environment of a repository (`ops::projects`, ST-101 join rule), capacity minutes per weekday per environment (`plan.capacity.show`, ST-95) | holidays, absences, agenda blocks (`plan.day` knows them for one day; not read here) |

## Decisions taken here
- **D-1 Unit: pilot hours** (A-1, accepted). A remaining story costs `duration x open steps / all steps` hours; a finished story costs 0. No story points, no calendar time.
- **D-2 Duration of a story.** Size `S`, `M` or `L`, from a new optional declaration (D-3); absent = `M`, and the read says `size assumed M`. Plan values S 1.25 h, M 2.75 h, L 4 h. When at least 3 finished stories of the same zone (`kind`) and size have a measured span, the median span replaces the plan value. Span = first to last task `at` of a finished story, in hours, capped at 7.5 h (one pilot day, `CADRAGE.md`); a story with fewer than 2 timestamped tasks gives no sample. The read says `estimate: plan` or `estimate: measured, n=<k>`, per milestone (the weakest of its stories).
- **D-3 Declaration, add-only on `agents.epic.open`.** Two optional list inputs of `ID=value` lines like `story`: `size` (`ID=S|M|L`) and `after` (`ID=ID,ID`, ids of stories of the **same epic**). Stored as two extra fields of the epic record (`size`, `after`, encoded lists); the `stories` field is not touched, so older readers see no change. Unknown id, bad size, self-loop: `epic_invalid` naming the field; a cycle: `deps_cycle` naming the ids. Cross-epic dependencies are out of scope (YAGNI). `agents.epic.list` rows gain optional `size` and `after` per story.
- **D-4 Where the join lives.** The agents module cannot read the plan module or the projects (`CADRAGE.md`). A new foundation read, `arbitre.roadmap.forecast` (open, no write), runs in the cli wiring like `arbitre.item.project` (ST-101): it calls the public actions `agents.epic.list` and `plan.capacity.show` through the module registry, reads the projects with `ops::projects`, joins repository to project to environment with `same_dir` and the ST-49 rule, and passes plain numbers to the pure `forecast`. `agents.roadmap.left` is unchanged.
- **D-5 "Today"** is the local calendar day (`arbitre_plan::today`, A-6); day 0 is today. Capacity of day *d* = the environment's minutes for that weekday (`plan.capacity.show`; `personal` unset = 0). Whole days; a story may span days; no holidays or agenda blocks (`ponytail:` ceiling; upgrade path: per-day capacities from `plan.day`).
- **D-6 One pilot, one pool per environment (RG-86-13).** Stories of the projects of one environment are scheduled one after the other against that environment's capacity; environments never compete. Order inside a pool: milestone target ascending (none last), then project order (`ops::projects` order), then declaration order, bent only by dependencies (a story starts after its `after` finishes). `ponytail:` priority heuristic; upgrade path: a per-project weight.
- **D-7 Critical path is the chain that set the finish.** From the last-finishing story of a milestone, walk back: the story that set its start (its latest-finishing `after`, else the previous story of the pool); stop at a story starting on day 0 with no predecessor. The first unfinished story of that chain is `blocking_story`. This replaces the "B has 2 h of slack" example of RG-86-7, which assumes unbounded capacity; no per-story slack in hours (Q-3).
- **D-8 Milestones are global** (pilot decision 2026-12-08): a milestone spanning two environments finishes at the later of the two; the read lists its environments.
- **D-9 Horizon.** 366 days from today. A story not finished by then has no `finish` and the flag `beyond_horizon` (its milestone is `late`). Capacity 0 over the whole horizon in an environment: same flag, and `no capacity` in the digest.

## RG-86-6 Forecast `@Invariant`
Pure `forecast` per environment pool, no I/O, no date library: input stories as `{id, hours, after, rank}` in pool order, `week` = minutes per weekday (Monday first), `weekday0` = weekday of day 0 (0 = Monday), `horizon`; output per story `start_day`, `finish_day` (indexes from day 0) and the story that set its start. The wiring maps indexes to `YYYY-MM-DD` with `jiff` and computes the verdicts.
- Verdict per milestone: `slack = target - finish` in days; `ahead` if >= 2, `on_time` if 0 or 1, `late` if < 0; no target: `none`, forecast shown alone. A milestone with nothing left: no forecast.
- A cycle that reaches `forecast` (hand-edited record): that epic's stories are scheduled without dependencies and the read says `reason: dependencies ignored for <epic>`; never a failure of the whole read.
- AC (literal): one S story left (1.25 h), 150 min a day Monday to Friday, day 0 = Tue 2026-12-08, target 2026-12-10: finish 2026-12-08, `ahead`, `slack_days 2`; target 2026-12-07: `late`, `slack_days -1`; A (M, 2.75 h) then B (S, 1.25 h, `after A`), 120 min a day: A ends day 1, B day 2, milestone `late` against a target on day 1; a story in progress with 2 of 4 steps open, size M: 1.375 h; fewer than 3 samples: `estimate: plan`; 3 samples: the median.

## RG-86-7 Critical path `@Invariant`
Per milestone `critical` = the ids of D-7, in order, ties in declared order. AC: A (3 h) then B (1 h), one pool, 4 h a day, no dependency: B starts after A on day 0 and ends day 0; last story B, set by A: `critical [A, B]`. With C (1 h, `after A, B`) added: `critical [A, B, C]`. With an independent D declared first and 1 h: D is scheduled before A and the chain still starts at D.

## RG-86-8 Alert `@Invariant`
A `late` milestone carries `alert: milestone_late`, `blocking_story`, `slack_days` (negative). An epic whose forecast finish is after its `end` carries `alert: end_late`, `slack_days` (an end is per epic since ST-102; no repository end). Recomputed on every read, never stored. Digest: `Cockpit is 3 days late; ST-52 blocks it.` and `Epic <title>: forecast 2026-12-22, after its end 2026-12-20.`
- AC: `Cockpit` target 2026-12-20, forecast 2026-12-23, ST-52 first unfinished critical: `alert milestone_late, blocking_story ST-52, slack_days -3`; once the work is done (or the forecast recovers) no `alert` key.

## RG-86-9 Unreachable date `@Invariant`
No `cut` field. `short_hours` and the digest `needs 7.5 h more than your capacity before 2026-12-20` = remaining hours of the milestone minus the capacity (hours) of its pools between day 0 and the target, never below 0; a past target counts 0 capacity.
- AC: 10 h left, 150 min a day Monday to Friday, day 0 Tue 2026-12-08, target Fri 2026-12-11 (4 days, 10 h): `short_hours 0`; target Thu 2026-12-10 (3 days, 7.5 h): `short_hours 2.5`.

## RG-86-13 One pool per environment `@Invariant`
- AC: `employer` 150 min a day holds X (2.5 h left) and Y (2.5 h left), both targets day 0: X ends day 0 (`on_time`), Y day 1 (`late`, slack -1); Z of `personal`, 150 min a day, 2.5 h, target day 0: `on_time` whatever X and Y do; a repository of no project: pool `employer` and flag `environment unset`; with the `repo` input: that repository's pool alone and the flag `ignores other projects` when the environment holds other projects.

## The read `arbitre.roadmap.forecast` `@Behavior`
Optional inputs `milestone` and `repo`, same refusals as `agents.roadmap.left` (`milestone_unknown`, `repo_unknown`). Agents module disabled: empty answer plus `reason`. Output: `milestones[{milestone, target, finish, verdict, slack_days, alert, blocking_story, critical[], short_hours, estimate, environments[], flags[]}]`, `epics[{name, finish, end, alert, slack_days}]`, `stories[{id, epic, hours, start, finish, critical}]`, `text`, `reason`; optional fields absent when none. Order as `agents.roadmap.left`.

## Interface `@Behavior` (What's left)
A milestone row gains a forecast line under the target: `Forecast 22 Dec 2026 · 2 days late · ST-52 blocks it · estimate: plan`, in words (never colour alone), plus the flags as words; an epic row gains `forecast after its end` on `end_late`. Read with `useRead(FORECAST)` next to `LEFT`; a service without the action gets one grey line; a failed read leaves What's left as PR 2 shipped it. No Needs-you entry in this PR (Q-4).
- AC (UI tests): the fixture renders `2 days late` and `ST-52 blocks it`; an answer with no forecast renders nothing; the pure `forecastLine` is tested on ahead, on time, late, none.

## Contract additions (add-only): `docs/contract/ST-86.md` (not `CONTRIBUTING.md`, ST-89) and `docs/glossary.md`
Action `arbitre.roadmap.forecast` (foundation, read, open); optional inputs `size` and `after` of `agents.epic.open`; optional `size` and `after` per story of `agents.epic.list`; fields `size`, `after` of the record `agents/epic/<name>`; refusal id `deps_cycle`. No existing field, type, port or error id changes; `crates/plan` untouched.

## Out of scope
Needs-you entry, cross-epic dependencies, per-story slack hours, calendar or holiday capacity, agent wall time, cut proposals, Gantt, project end.

## Wrong cases to try (AGENTS.md)
`<=` for `late`; slack from the wrong end; off by one over a weekend (Friday to Monday); pools merged (a personal slip makes employer late); a done story counted; an in-progress story counted whole; median on 2 samples; a cycle accepted at `open`.

## Open questions for the pilot (each with its default)
- **Q-1 Unit of remaining work.** Default: pilot hours from a size S, M or L declared per story, `M` when absent. Story count and story points rejected: no data exists for either. Alternative: derive the size from the story sheet.
- **Q-2 Measured durations.** Default: median first-to-last task `at` span, capped at 7.5 h, from 3 samples of the same zone and size, else plan values. Alternative: ship plan values only if the span looks untrustworthy.
- **Q-3 Critical path.** Default: D-7 (the chain that set the finish under capacity, no slack hours). Alternative: classic CPM on dependencies only (gives slack hours, ignores capacity).
- **Q-4 Needs you.** Default: the alert shows on What's left only; the Needs-you entry of RG-86-8 follows in PR 4.
- **Q-5 Capacity source.** Default: weekday minutes of `plan.capacity.show` only, no holidays, no agenda blocks.
