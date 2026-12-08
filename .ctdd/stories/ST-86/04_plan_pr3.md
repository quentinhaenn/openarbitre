# ST-86 PR 3: plan (forecast)

Cycle: full (a new foundation word, per the story). ONE PR for the whole story (pilot rule 2026-12-08), tasks T-9, T-11, T-12, T-13 and the `started` recording (T-14); T-10 is cut (dependencies move to PR 4). Mutation suspended (sprint v4.1); wrong cases tried are listed in the PR. Quiet outputs: `cargo test -q -p <crate>`. Order: T-14 and T-9 are independent, T-11 needs both, T-12 needs T-11's output shape, T-13 last. Phase 8 is replaced by CI green (pilot decision 2026-12-08).

### T-9 Pure forecast (Std)
- Rules: RG-86-6, 8, 9, 13 (pool scheduling), D-1, D-2, D-5, D-6, D-9.
- Files: new `crates/agents/src/forecast.rs`, `pub mod forecast;` in `lib.rs`, an inline `tests` module.
- Reuse: `cycle::Size`; `cycle.rs` is the style reference. No new dependency.
- Surface: `plan_minutes`, `estimate`, `remaining`, `Pool`, `finish_days`, `working_slack`, `verdict`, `short_minutes`, wording helpers. `ponytail:` lines: pool priority heuristic, weekday-only capacity.
- Tests: the literal ACs of the specs.

### T-14 `started` and `size` (Std)
- Rules: D-2, D-3. Files: `agents_progress.rs` (task `started`, schema), `agents_chantier.rs` (`decide` stores `size`), `agents_epic.rs` (story `size`), `AGENTS.md`, their tests.
- Check: `started` read add-only; `decide` with `size S` stores `S`, without it stores nothing; `epic.list` shows it.

### T-11 The foundation read (Std)
- Rules: RG-86-6, 8, 9, 13, specs "The read".
- Files: new `arbitre_forecast.rs` and `arbitre_forecast_tests.rs`; `arbitre.rs` (`#[path]` mod, descriptor chain, `execute` arm); `modules.rs` (test-only export of `Agents` for the tests).
- Reuse: `item_project::resolve` with `same_dir`; `modules::get`, `enabled`, `with_declared`; `arbitre_plan::today`; the T-9 core.
- Check: the CLI line (`arbitre roadmap forecast`) and the MCP tool come from the descriptor; output conforms to its schema; agents or plan off gives an empty answer with `reason`; fixed clock; the RG-86-13 fixtures; DST test across 2027-03-28; Friday to Monday slack.
- Wrong cases to try: see specs.

### T-12 Interface (Gen)
- Files: `crates/web/ui/src/left.ts` (`FORECAST`, `toForecast`, `forecastLine`), `screens/Progress.tsx` (`WhatsLeft`: second `useRead`, rows), tests next to PR 2's.
- Reuse: `useRead`, `can([...]).real`, `dayWords`, `Card`. No colour table (PR 4).
- Check: `npm test` and `npm run build` in `crates/web/ui`; a failed forecast read leaves the screen as before.

### T-13 Contract text, state and local checks (Gen)
- Files: `docs/glossary.md`, `docs/contract/ST-86.md`, `state.json` (task status as work goes, with `started`).
- Checks before the push: `cargo fmt --check`, `cargo clippy -p arbitre-agents -p arbitre --all-targets --all-features -- -D warnings`, `cargo test -q -p arbitre-agents -p arbitre --all-features`, `npm test`, `npm run build`; `arbitre diff summarize`; PR #366 ready with the trade-offs and the wrong cases tried.

## PR 4 scope (Gantt), recorded here
Dependencies between stories (`after` on `agents.epic.open`, `deps_cycle` refusal, a cycle read as no dependency), the critical chain of a milestone (the chain that set the finish) and D-7 of the first draft, the Gantt and its colours. The pilot wants them; they need the Gantt to be seen.
