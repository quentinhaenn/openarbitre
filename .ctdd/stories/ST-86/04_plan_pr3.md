# ST-86 PR 3: plan (forecast)

Cycle: full (frozen-contract addition, per the story). One PR, tasks T-9 to T-13, one fresh agent per task, Sonnet (Std/Gen). Mutation suspended (sprint v4.1); wrong cases tried are listed in the PR. Quiet outputs: `cargo test -q -p <crate>`. Order: T-9 and T-10 are independent, T-11 needs both, T-12 needs T-11's output shape, T-13 last. Phase 8 is replaced by CI green (pilot decision 2026-12-08).

### T-9 Pure forecast (Std)
- Rules: RG-86-6, 7, 9, 13 (pool scheduling), D-2 (hours), D-5, D-7, D-9.
- Files: new `crates/agents/src/forecast.rs`, `pub mod forecast;` in `lib.rs`, tests in a sibling `forecast_tests.rs` or an inline `tests` module as neighbours do.
- Reuse: nothing to import; `crates/agents/src/cycle.rs` is the style reference for a small pure value module. No new dependency.
- Surface: `hours(size, samples, open_steps, all_steps)`, `median`, `schedule(stories, week, weekday0, horizon)`, `critical(...)`, `short_hours(...)`. `ponytail:` lines: pool priority heuristic, weekday-only capacity.
- Tests: the literal ACs of the specs (finish 2026-12-08 ahead slack 2, -1 late, A then B on day 2, weekend skip, 2 of 4 steps = 1.375 h, 2 samples = plan value, 3 samples = median, cycle input, beyond horizon).

### T-10 `size` and `after` on epics (Std)
- Rules: D-3, `deps_cycle`.
- Files: `crates/cli/src/wiring/agents_epic.rs` (inputs, a companion of `parse_stories`, `fields` and `decode`, `epic_row`), `agents_epic_tests.rs`; `crates/cli/tests/agents_epic.rs` only if a descriptor check needs it.
- Reuse: `parse_stories` (`ID=Title` lines) as the model of `ID=value` lines, `Invalid` and `bad`, `encode` and `decode`, the keep-on-redeclare rule of `end`.
- Check: without the new inputs the `stories` field and PR 1 and 2 outputs are byte-identical (test); `A after B` plus `B after A` is `deps_cycle` naming `A, B`; unknown id or bad size is `epic_invalid`.

### T-11 The foundation read (Std)
- Rules: RG-86-6 to 9 and 13, specs "The read".
- Files: new `crates/cli/src/wiring/arbitre_forecast.rs` and `arbitre_forecast_tests.rs`; `arbitre.rs` (`#[path]` mod, descriptor chain, `execute` arm, names list).
- Reuse: `project_facts` and `item_project.rs` pattern with `same_dir` (`arbitre_memory.rs`) for repository to project; `ops::projects`; `modules::get` and `enabled` (as the agents branch of `arbitre_item.rs`) to call `agents.epic.list` and `plan.capacity.show`; `arbitre_plan::today`; filters and refusals of `agents_roadmap.rs`; the T-9 core; the digest wording style of `agents_roadmap.rs`.
- Check: the CLI line (`arbitre arbitre roadmap forecast`) and the MCP tool come from the descriptor, no hand-written door; the output conforms to its schema; agents disabled gives an empty answer with `reason`; fixed clock on a Tuesday; the RG-86-13 fixtures (employer X and Y, personal Z, no-project flag, project-scope flag).
- Wrong cases to try: pools merged; `late` with `<=`; slack from the wrong end.

### T-12 Interface (Gen)
- Rules: specs "Interface".
- Files: `crates/web/ui/src/left.ts` (`FORECAST`, `toForecast`, `forecastLine`), `screens/Progress.tsx` (`WhatsLeft`: second `useRead`, milestone and epic rows), tests next to PR 2's.
- Reuse: `useRead`, `can([...]).real`, `dayWords`, `Card`; the amber wording tone of PR 2's `after the milestone target`. No colour table (PR 4 owns it).
- Check: `npm test` in `crates/web/ui`; a failed forecast read leaves the screen as before.

### T-13 Contract text, state and local checks (Gen)
- Files: `docs/glossary.md` (forecast, pool, estimate, critical chain), `docs/contract/ST-86.md` (PR 3 lines), `.ctdd/stories/ST-86/state.json` (task status as work goes).
- Checks before the push: `cargo fmt --check`, `cargo clippy -p arbitre-agents -p arbitre-cli --all-targets --all-features -- -D warnings`, `cargo test -q -p arbitre-agents -p arbitre-cli --all-features`, `npm test`; `arbitre diff summarize`; draft PR with the trade-offs (D-2, D-7, answers to Q-1 to Q-5) and the wrong cases tried.
