# ST-86 PR 4: plan (Gantt)

Cycle: full. ONE PR (pilot rule), tasks T-15 to T-21, mutation suspended (sprint v4.1): each behaviour's wrong case is tried once and listed in the PR. Quiet outputs: `cargo test -q -p <crate>`. Order: T-15 first; T-16 and T-18 independent; T-17 needs T-15 and T-16; T-19 needs T-18 and the T-17 shape; T-20 needs T-19; T-21 last. Fast checks per task only; the full suite once at the end.

### T-15 Pure schedule, dependencies, critical chain (Std)
- Rules: D-4 to D-6, RG-86-7, spans ACs. Files: `crates/agents/src/forecast.rs` (+ tests). Reuse: `finish_days`, `Pool::cap`, the style of its tests. Surface: `spans`, `place(order, deps)`, `find_cycle`, `critical_chain`.
- Wrong cases: critical walk earliest-instead-of-latest; priority order without topological placement; `finish_days` and `spans` disagreeing.

### T-16 `after` and `epic_after` stored and validated (Std)
- Rules: D-1 to D-3. Files: `crates/cli/src/wiring/agents_epic.rs` (Story `after`, Epic `after`, `parse_stories` accepts dependency lines, inputs, `fields`/`decode`, refusals, list rows). Reuse: `parse_stories`, `valid_name`, `Invalid`. Existing tests keep passing (old records decode).
- Wrong cases: cycle check `<` vs `<=`; unknown id accepted; old two-element record refused.

### T-17 The forecast read carries the Gantt data (Std)
- Rules: D-4 to D-7. Files: `crates/cli/src/wiring/arbitre_forecast.rs`, `arbitre_forecast_tests.rs`. Reuse: `schedule`, `Open`, `span`, the day-index and `jiff` date helpers, `rows`/`txt`. Done rows from `started` and `at`.
- Check: tests on the real `Agents` and `Plan` for the specs ACs (critical chain, epic dependency, cross-environment flag, done rows, `no dates`); output conforms to the descriptor schema.
- Wrong cases: epic dependency not applied; a finished dependency counted; start = finish for a multi-day story.

### T-18 Palette, theme hook, calendar migration (Gen)
- Rules: D-8, D-9, RG-86-12. Files: `palette.ts`, `theme.ts`, `timeline.ts`, `Timeline.tsx`, `CalendarSync.tsx` (+ `palette.test.ts`, `theme.test.ts`, `timeline.test.ts`). Reuse: `THEMES` ids, the backgrounds of `index.css` per theme as the contrast reference.
- Check: contrast ratios computed in the test against the literals 3.0 and 4.5 for the 4 themes x hues x steps; same index same colour in two view orders; override works; calendar tests keep asserting what they did.
- Wrong cases: hue by view order; swapped theme token.

### T-19 Pure Gantt layout and the SVG (Gen)
- Rules: D-10, D-12, RG-86-10. Files: `gantt.ts`, `screens/Gantt.tsx` (+ `gantt.test.ts`, a render test). Reuse: `dayWords`, `Card`, `cx`, `useRead`, `toForecast`.
- Check: columns of solid/hatched bars, `critical` class and `aria-label`, diamonds, `no target`, table rows.
- Wrong cases: bar column off by one; hatched on done; critical by colour only.

### T-20 Scopes and Progress tab (Gen)
- Rules: D-11, RG-86-11. Files: `screens/Progress.tsx`, `left.ts` (new fields), tests. Reuse: `leftByProject`, `projectOf`, `byProject`, `NO_PROJECT`, `useProjects`.
- Check: 3 rows under 2 bands on one axis; project scope narrows rows and axis; a failed read leaves the screen as before.

### T-21 Contract text, state, local checks, PR (Gen)
- Files: `docs/contract/ST-86.md`, `docs/glossary.md`, `state.json` (tasks with `started`, `at`), `05_devil_pr4.md` (stage 2). `crates/cli/tests/pilot_only/ST-86.txt` unchanged: no new pilot-only action (checked).
- Full checks ONCE before the push: `cargo fmt --check`, `cargo clippy -p arbitre-agents -p arbitre --all-targets --all-features -- -D warnings`, `cargo test -q -p arbitre-agents -p arbitre --all-features`, `npm test`, `npm run build` in `crates/web/ui`; `arbitre diff summarize`; PR ready, body lists the trade-offs and the wrong cases, "code review deferred to a grouped review".
