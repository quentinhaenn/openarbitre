# ST-86 PR 3: specs (forecast)

Scope: RG-86-6, 8, 9 and 13 of `01_story.md` (section 3), as amended by ST-102 (end per epic), ST-95 (`plan.capacity.*` with `environment`), ST-101 (project and environment of a repository) and the devil's advocate `05_devil_pr3.md`. Dependencies between stories, the critical chain (RG-86-7) and the Gantt are PR 4. Amended 2026-12-08 after the devil's advocate and the pilot's decisions.

## What is known today, and what is not
| Known (readable now) | Added by this PR |
|---|---|
| epics, stories, milestone target, epic `end`, steps, tasks with `status` and `at`, zone (`kind`) of a story | `started` on a task; `size` of a story (stored by the chantier decision) |
| project and environment of a repository (`ops::projects`, ST-101), weekday minutes per environment (`plan.capacity.show`), recurring blocks (`plan.block.list`) | |

Not known and not used: dependencies, holidays, absences, calendar meetings (`plan.day` knows one day; not read here).

## Decisions
- **D-1 Unit: pilot minutes.** A remaining story costs `estimate x open steps / all steps`; a finished story costs 0 and is not scheduled. No story points.
- **D-2 Estimate.** Size `S`, `M` or `L` read from the chantier named after the story (lowercase id): the pilot's `size` of `agents.chantier.decide`, now stored as the field `size` of `agents/chantier/<name>` (only when given). No size: `M`, and the read says `size assumed M`. Plan values S 75, M 165, L 240 minutes. With at least 3 finished stories of the same zone (`kind`) and the same stored size, each with a `started` and a `done` `at`, the estimate is the median of their spans, capped at 450 minutes; recomputed on every read. A story's span = latest `at` of its `done` tasks minus earliest `started` of its tasks; no `started` or a span <= 0: no sample. The read says `estimate: plan` or `estimate: learned (n samples)`; a milestone says `learned` only when all its stories do, with the smallest n.
- **D-3 `started`.** A task going `in_progress` gets a `started` ISO time in `state.json` next to `at`, never overwritten (AGENTS.md "Task status as you go"); `agents.progress.list` tasks gain the text `started` (empty when absent). Add-only.
- **D-4 Where the join lives.** The agents module cannot read the plan module or the projects (`CADRAGE.md`). A new foundation read, `arbitre.roadmap.forecast` (open), runs in the cli wiring: it checks `enabled` for `agents` and `plan`, calls `agents.roadmap.left` (targets and refusals), `agents.epic.list`, `plan.capacity.show` and `plan.block.list` through `modules::get`, reads the projects with `ops::projects`, and passes plain numbers to the pure `forecast` (the library holds the schedule, verdicts, slack, alerts and wording).
- **D-5 Today and day 0.** Today is the local calendar day. Day 0 offers the capacity pro-rated to the minutes left in the working day (09:00 to 18:00, as `plan`); day *d* offers its environment's minutes for that weekday, net of the recurring blocks (`block::taken`, as `dayplan.rs`), never below 0. Whole days; a story may span days. `personal` unset counts 0. Calendar meetings and holidays are not counted: the read always says so. Day indexes become dates with `jiff::civil::Date` plus days (no instant arithmetic, so a DST change moves nothing).
- **D-6 One pilot, one pool per environment (RG-86-13).** `employer` and `personal` stories are scheduled one after the other against their environment's capacity; pools never compete. Capacity per environment is its own weekday minutes (ST-95); that employer is the working hours and personal the time outside them is the separate placement follow-up. Order in a pool: milestone target ascending (none last), then the project's order, then epic and story declaration order. `ponytail:` priority heuristic; upgrade path: a per-project weight. The read always says "assumes all your <environment> capacity goes to stories" (no share setting).
- **D-7 `unassigned`.** A repository whose project is unknown, or whose project has no environment, is its own pool: no forecast, flag `environment unset`. Never mixed into `employer`.
- **D-8 Milestones are global** (pilot decision 2026-12-08): the finish of a milestone is the latest of its pools' finishes; the read lists its environments.
- **D-9 Horizon.** 366 days from today. A story not finished by then has no finish and the flag `beyond horizon` (its milestone is `late`). Capacity 0 over the whole horizon in a pool: the flag `no capacity` and, for `personal`, the digest `no personal capacity set; set it in Settings > Environments`.
- **D-10 Filters.** `repo` and `milestone` narrow the output only; the pools always hold every unfinished story. Refusals `milestone_unknown`, `repo_unknown` come from `agents.roadmap.left`.

## RG-86-6 Forecast `@Invariant`
Pure `forecast::finish_days(minutes, pool, horizon)` per pool, day indexes from day 0, no date library.
- Verdict per milestone: `slack` = working days (Monday to Friday) in (finish, target]; negative = working days in (target, finish]. `ahead` if >= 2, `on_time` if 0 or 1, `late` if < 0; no target: `none`. A milestone with nothing left: no forecast.
- AC (literal): one S story (75 min), 150 min a day Monday to Friday, day 0 = Tue 2026-12-08 at 09:00, target 2026-12-10: finish 2026-12-08, `ahead`, slack 2; target 2026-12-07: `late`, slack -1. A Friday finish against a Monday target: slack 1, `on_time` (the weekend is not counted). Two stories 165 and 120 minutes, 120 a day: they end on day 1 and day 2. A story with 2 of 4 steps open, size M: 82.5 minutes. Day 0 at 13:30 with 300 minutes offered: 150 minutes. A 60-minute daily block moves the finish of 150 minutes of work, on 150 min a day, from Tue 2026-12-08 to Wed 2026-12-09. Fewer than 3 samples: `estimate: plan`; 3: the median; 2 samples are ignored.

## RG-86-8 Alert `@Invariant`
A `late` milestone carries `alert: milestone_late`, `blocking_story` (the first unfinished story strictly ahead of the milestone's last story in its pool; absent when none) and `slack_days` (negative). An epic whose forecast finish is after its `end` carries `alert: end_late`. Recomputed on every read, never stored. Digest: `Cockpit is likely late by 3 days; ST-52 blocks it.`; `Epic <title>: forecast 2026-12-22, after its end 2026-12-20.` An `ahead` verdict is never worded as safe.

## RG-86-9 Unreachable date `@Invariant`
`short_minutes` of a `late` milestone = work ahead of its last story in each pool, minus that pool's capacity from day 0 to the target, never below 0, summed, in minutes; a past target counts 0 capacity. Digest `needs 7.5 h more than your capacity before 2026-12-20`.
- AC: 10 h left, 150 min a day Monday to Friday, day 0 Tue 2026-12-08 (start of day), target Fri 2026-12-11 (4 days, 10 h): `short_minutes 0`; target Thu 2026-12-10 (3 days, 7.5 h): `short_minutes 150`.

## RG-86-13 One pool per environment `@Invariant`
- AC: `employer` 150 min a day holds X (150 min left) and Y (150 min left), both targets day 0: X ends day 0 (`on_time`), Y day 1 (`late`); Z of `personal`, 150 min a day, 150 min, target day 0: `on_time` whatever X and Y do; `personal` with no capacity: no finish, `no capacity`; a repository of no project: no forecast, `environment unset`, and employer's dates are the same with or without it.

## The read `arbitre.roadmap.forecast` `@Behavior`
Optional inputs `milestone` and `repo`. Agents or plan off: empty answer plus `reason`. Output: `milestones[{milestone, target, finish, verdict, slack_days, alert, blocking_story, short_minutes, estimate, environments[], flags[], line}]` (optional fields absent when none), `epics[{name, finish, end, alert, slack_days}]`, `stories[{id, epic, size, minutes, finish}]`, `assumptions[]`, `text`, `reason`. Order: by target, undated last (the digest says "ordered by target"). `line`: `At this pace: around 22 Dec (plan sizes, weekday capacity, meetings not counted)`.

## Interface `@Behavior` (What's left)
A milestone row gains a forecast line under the target: `At this pace: around 22 Dec 2026 · likely late by 2 days · ST-52 blocks it · estimate: plan`, in words (never colour alone), plus the flags as words and the assumptions once under the list; an epic row gains `forecast after its end` on `end_late`. `ahead` is shown in plain text, not green. Read with `useRead(FORECAST)` next to `LEFT`; a failed read leaves What's left as PR 2 shipped it.
- AC (UI tests): the fixture renders `likely late by 2 days` and `ST-52 blocks it`; an answer with no forecast renders nothing; the pure `forecastLine` is tested on ahead, on time, late, none.

## Contract additions (add-only): `docs/contract/ST-86.md` and `docs/glossary.md`
Foundation command word `roadmap` and the open read `arbitre.roadmap.forecast`; the field `size` of `agents/chantier/<name>` (written by `agents.chantier.decide` when its `size` is given); optional `size` per story of `agents.epic.list`; `started` on the tasks of `agents.progress.list` (and so of the progress rows it carries). No error id, no record, type or port changes; `crates/plan` untouched.

## Out of scope (PR 4 and later)
Dependencies between stories (`after`, `deps_cycle`), the critical chain, the Gantt, a Needs-you entry, a per-story slack, holidays and meetings, a share of capacity, block placement per environment (pro on working hours, perso outside; inbox).

## Wrong cases to try (AGENTS.md)
`<` for `late`; slack counted in calendar days (Friday to Monday); day 0 not pro-rated; blocks not subtracted; pools merged; a no-project repo counted as employer; size S read as M; median on 2 samples; a done story scheduled.
