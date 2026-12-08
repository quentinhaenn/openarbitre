# ST-86: plan (PR 2 detailed; PRs 3 and 4 one line each)

Cycle: full for PR 2 (frozen-contract addition, per the story). Order: T-4 to T-8 in one PR, one fresh agent per task, Sonnet (Std/Gen). Quiet outputs, `cargo test -q -p arbitre-cli` on the touched module, `npm test` in `crates/web/ui`. PR 1 closed: tasks T-1 to T-3 are done (PR #312 merged; state.json updated here).

## PR 2: dates (RG-86-5, specs `02_specs.md`)

### T-4 Date parsing and records (Std)
- Rules: RG-86-5.1 (date check, idempotence, clear), D-1.
- Files: new `crates/cli/src/wiring/agents_dates.rs` and `agents_dates_tests.rs`; declare in `agents.rs` (`#[path]` like `agents_roadmap.rs`).
- Reuse: `record`, `present`, `map_store`, `map_apply`, `Change::Delete` pattern of `epic_drop` (`agents_epic.rs`); `lock` from `session`; `jiff::civil::Date`.
- Keys are the texts themselves (the store accepts any non-empty id, `crates/core/src/write.rs`); one test with a spaced key and a path key.
- Input presence via `input_text` (an `Option`), not `s()`.
- `ponytail:` one line: end per repository, upgrade to a project end once totals per project exist.
- Tests: `2026-12-20` ok; `2026-13-40`, `2026-02-30`, `2026-1-5`, `2026-12-20T10:00` refused; set twice = one record; clear removes it; clear absent ok.

### T-5 The `agents.roadmap.dates.set` action (Std logic, Full glue)
- Rules: RG-86-5.1 (pair check, `dates_invalid`, `date_invalid`, unknown milestone/repo, pilot only).
- Files: `agents_dates.rs` (descriptor, body), `agents.rs` (chain descriptor, dispatch next to `roadmap::LEFT`), `crates/cli/tests/pilot_only/ST-86.txt` (`agents.roadmap.dates.set`).
- Reuse: `ActionDescriptor { pilot_only: true, ..mutating(action(..)) }` as `DROP`; `records("epic")` for the existence check (not `epic_list`), skipped on clear; refusal texts of `roadmap_left`.
- Check: the action appears in the CLI (`arbitre agents roadmap dates set`) and MCP catalogue with no hand-written door; a test next to `the_five_pilot_actions_are_pilot_only...` (`agents_pilot.rs`) asserting `(pilot_only, mutating) == (true, true)` for it; from a session `not_pilot_action`.

### T-6 The read carries the dates (Full file, small glue)
- Rules: RG-86-5.2 (fields, order, digest, bad stored value).
- Files: `agents_roadmap.rs` (descriptor fields add-only, `remaining` post-step: merge, `after_end`, stable sort, digest), `agents_roadmap_tests.rs`.
- Reuse: the existing block/milestone loop; `agents_dates.rs` readers; keep PR 1 output identical when no record exists (a test comparing with the PR 1 fixture).
- Wrong cases to try: `>=` for `after_end`; no-target first; sort not stable.

### T-7 Interface (Gen)
- Rules: RG-86-5.3.
- Files: `crates/web/ui/src/left.ts` (`target`, `end`, `afterEnd` in `toLeft`), `screens/Progress.tsx` (`WhatsLeft`: date inputs on the milestone row and the repository block), their tests next to PR 1's.
- Reuse: `post`, `useStore().can`, `Card`/`Badge`, the `LEFT` constant; native `<input type="date">` (no picker); refresh the read after a post like the other `Progress` gestures.
- Dates: pure formatter from Y/M/D parts, fixed locale, tested with a negative-offset case; post on blur/Enter only for a full ISO date or empty.
- Colours: none added (the date row uses existing zinc tones). Do not introduce a colour table here: PR 4 owns it (note below).

### T-8 Contract text and local checks (Gen)
- Files: `docs/glossary.md` (what's left entry + dates; milestone match is case-sensitive), new `docs/contract/ST-86.md` in the style of `docs/contract/ST-95.md`. `CONTRIBUTING.md` is not touched (ST-89).
- Checks before the push: `cargo fmt --check`, `cargo clippy -p arbitre-cli --all-targets --all-features -- -D warnings`, `cargo test -q -p arbitre-cli --all-features`, `npm test`; `arbitre diff summarize`; phase 8 review is replaced by CI green (pilot decision 2026-12-08), wrong cases tried are listed in the PR.

## Later PRs (their own sheets)
- **PR 3** (RG-86-6 to 9, 13): "today" is the local calendar day (A-6); `end_late` uses the per-repository ends; `forecast` and `critical_path` pure (Std), durations from `at`, capacity read from `plan.capacity.show` per environment (ST-95) by the wiring, `after` on stories, verdicts and alert.
- **PR 4** (RG-86-10 to 12): Gantt (no "project end" wording in the UI until the end moves to a project) and meta-Gantt in plain SVG/CSS grid. **Colours must come from the single source**: `KIND` in `crates/web/ui/src/timeline.ts` (ST-98) and `TONES` / `toneOf` in `settings.ts`, so the calendar and the Gantt share them and the future colour setting plugs in once; the per-theme palette of RG-86-12 extends that source, it does not fork it.
