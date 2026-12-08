# ST-86 PR 3: devil's advocate (findings and how each is addressed)

All findings accepted; pilot decisions of 2026-12-08 in the last section. Amended in 02, 03, 04.

1. CADRAGE: the cli calls module actions through `modules::get` after checking `enabled` for `agents` and `plan` (as `call.rs` does); the row fields it reads are listed in 03. Tests run the real `Agents` and `Plan`, no JSON fixture. Verdicts, alerts, slack and wording live in the pure `forecast.rs`.
2. Capacity is the weekday minutes of `plan.capacity.show` NET of the recurring blocks (`plan.block.list`, `block::taken`, as `dayplan.rs` `capacities_in` does). The read prints "assumes all your <env> capacity goes to stories" (no share setting for now).
3. `personal` capacity 0: digest "no personal capacity set; set it in Settings > Environments". Test.
4. A repository with no project (or no known environment) is its own `unassigned` pool: no forecast, flag `environment unset`, never mixed into `employer`. Replaces the old "pool employer" rule.
5. Size comes from the chantier (`agents.chantier.decide` input `size`, pilot only). It was not stored: the decision now writes the field `size` of `agents/chantier/<name>` (only when given), and `agents.epic.list` rows carry it. Absent: M and "size assumed M". The `size` input of `agents.epic.open` is dropped.
6. CUT from PR 3: `after`, `deps_cycle`, critical chain, D-7, T-10. They move to PR 4 with the Gantt (04). `blocking_story` is the first unfinished story strictly ahead of the milestone's last story, in pool order.
7. Contract: `roadmap` is a new foundation command word (ST-49 counted those, `CONTRIBUTING.md`); `arbitre.roadmap.forecast` is an open read; entered in `docs/contract/ST-86.md`. CADRAGE cited as "7 h 30 minus meetings".
8. Dates: day 0 is pro-rated to the minutes left in the working day (09:00 to 18:00, as the `plan` draw); day indexes become dates with `jiff::civil::Date` plus days (test across 2027-03-28); slack counts working days (Friday to Monday test).
9. Wrong cases, each with a literal date: a 60-minute block moves the finish; personal capacity 0 gives "no capacity"; day 0 pro-rated; a no-project repo apart from employer; size S read as S.
10. Wording: "At this pace: around 22 Dec (plan sizes, weekday capacity, meetings not counted)"; assumptions always shown; "likely late by 2 days"; no green and no "safe" for `ahead`.
11. The digest says "ordered by target".

## Pilot decisions (2026-12-08)

- Durations (Q-2 kept): a real START time. A task going `in_progress` gets a `started` ISO time in `state.json`, next to `at`, never overwritten (AGENTS.md line; `agents.progress.list` reads it, add-only). Plan values (S 1.25 h, M 2.75 h, L 4 h) until 3 samples of the same zone and size have `started` and `done` `at`; then the median of (done `at` - `started`), capped at 7.5 h, recomputed on every read; the read says `estimate: plan` or `estimate: learned (n samples)`.
- Capacity per environment: employer = working hours, personal = outside them. The forecast keeps each environment's own minutes per weekday (ST-95). Block placement (pro on working hours, perso outside) is a separate follow-up, already in the inbox.
- Decision taken while implementing: `repo` and `milestone` narrow the OUTPUT only; the pools always hold every unfinished story (a milestone's finish depends on the work ahead of it). This drops the "ignores other projects" flag.
