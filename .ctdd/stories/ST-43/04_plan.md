# Implementation plan: ST-43, Seeing usage limits coming (v3, reduced scope)

v4 folds DA iteration 1 (`05_da_review.md`): F-1 (no identity is the pilot's call; delivery of `env` to the command unverified), F-2 (a report never overwrites a newer window; a past window is ignored), F-3 (sandboxed sessions), F-4 (256 KiB bound), F-5 (no write for an unchanged reading under 60 s), F-6 (banner dismissal in the page).

v3 replaces v2 (commit `a3f58ba`, the wake and fallback design, now `backlog.md` BL-6). Phase 4 applied by hand: the `planner` skill returned instructions only; its format and rules were followed.

## Traceability
- Inputs: `01_story.md` (v2), `02_specs.md` (v3: RG-ST43-*, INV-ST43-*, PROP-ST43-*), `03_archi.md` (v3); frame `.ctdd/cadre/04_plan.md` § ST-43 (M, 296 min) and v4.2 (lane A; part of V1 by Q-G5-2).
- **Start condition**: PRs 1 and 2 (the gauge source, the alert, the interface) need only `main` (ST-38a merged). **PR 3 (limit hit events) needs ST-38b merged** (`tool_session`, transcript tail); its tasks re-read ST-38b's merged code first. Rebase on `main` before T-1.
- **Arbitrations that change the work**: A-1 (the live run: gates the `UsageReport` capability and PR 3's live cases, not their writing). Quentin's decisions of 2026-12-07 are in `arbitrations.md` ("Decisions") and already applied.
- Mutation testing is **suspended this sprint** (`AGENTS.md`): no task runs it; the catch-up covers `crates/agents/src/limit.rs`. Every test asserts literal values and boundaries; each is tried against one broken variant and the PR says so ("wrong case tried").
- Estimates are human-scale. Sum of tasks: 520 min against 296 in the frame (+76%: the frame had no status line source, no interface block, no entry point and no hit events as a fallback). Divided as agents work (at least 3) about 3 h against the 2.5 h of v4.2. If short, **PR 3 is the cut**: the gauges and the 80 % alert are the V1 value; a hit still shows in the tool's own message.
- **Task status**: `state.json` holds the `tasks` map; the implementing agent updates it at the start and end of each task (`AGENTS.md`).
- **Interface build**: `crates/web/dist` is committed and CI fails if it differs from the build (`CONTRIBUTING.md`, `63-st46-web-build.sh`): after T-5, `(cd crates/web/ui && npm ci && npm run build)` and commit `dist`.
- Three PRs, each green by itself: **PR 1** (T-1 to T-3: source, store, alert, `show`, entry point, settings), **PR 2** (T-4, T-5: the interface), **PR 3** (T-6 to T-8: hit events, live cases, documents).

## Technical context
- **Codebase**: `arbitre-agents` (new `limit.rs`; edits to `launcher.rs`, `session.rs`, `adapters/claude_code.rs`), `arbitre` CLI (new `status_line.rs`, `wiring/agents_limit.rs`; edits to `main.rs`, `agents.rs`, `agents_session.rs`), React interface (`usage.ts`, `UsageBlock.tsx`, edits to `App.tsx`, `greyed.ts`, `screens/Overview.tsx`).
- **Stack**: Rust 2024, `proptest`, `SimLauncher`, a fake claude home with fixtures; TypeScript with `node --test`. **No new dependency, no new crate.**
- **Patterns**: pure rules plus thin wiring; first-word entry like `mcp`; record per fact with create-if-absent for "once"; the interface reads through `useRead` and the catalogue decides real or greyed (`03_archi.md`).

## Pre-plan analysis

### Over-engineering detected
- An estimator, a percentage computed by the module, a budget, an alert for the 7-day window: not built (shown as given; asked for 5 hours only).
- A timer or poller for the usage: not built; the tool's own runs deliver it.
- A cache or history of readings (a chart): not built; the latest reading per window.
- A new hook-based source: not built (named as the next source to check if the status line does not run in `--bg`).
- A `State::LimitHit` variant, an acknowledge action for alerts, a notification bell: not built.
- Wake at lift, fallback, several providers: not built (BL-6).

### Under-engineering detected
- The status line in a `--bg` session is an unknown: the whole gauge feature may stay "unavailable". The plan makes absence a first-class, honest display and puts the question in the live run (R-1).
- The documentation lists Pro, Max, Ultra; this account is `team` (R-2).
- The tool cancels a status line run on a new update: the ingest must be atomic and quick (T-2, T-3 tests).
- A path with a space or a quote in the command line (T-3 test).
- A page open past a reset must not keep showing a value (T-4 recomputes from `nowMs`).
- Old sessions launched before the change never report (stated).
- A forged report from a launched session: validation only (stated ceiling).

### Risks
| # | Risk | Probability | Impact | Mitigation |
|---|------|-------------|--------|------------|
| R-1 | A `--bg` session does not run the status line command | Medium | gauges always "unavailable" | honest display; transcript hits (PR 3) still work; hook input as next candidate; A-1 live run before the capability is declared |
| R-2 | The account (team) gets no `rate_limits` | Medium | same | A-2: Quentin checks whether his own status line shows the 5 h gauge; the display says why when absent |
| R-3 | The status line JSON shape changes | Low | windows ignored | strict per-window parse; fixtures from the documented example; unknown fields ignored |
| R-4 | The command line is mis-quoted | Medium | the tool runs nothing | quote function with a round-trip test (T-3 row 19) |
| R-5 | A session's run is cancelled mid-write | Low | half a reading | one transaction per report (T-2) |
| R-6 | A lagging session overwrites a fresher reading | Low | a wrong gauge for seconds | newest wins, stated (CONFLIT-2) |
| R-7 | The transcript line changes shape (PR 3) | Medium | no event | strict parse, fail-soft, fixtures from the 12 real lines |
| R-8 | `dist` out of date | Medium | CI red | T-5 builds and commits it |
| R-9 | ST-38b renames what PR 3 uses | Medium | rework | start condition; re-read first |

## Tasks

### T-1 : Usage rules (pure) and the port
- **Zone**: Core / Full. **Refs**: RG-ST43-1.1, 1.3, 1.6, 2.1 (`high_usage`, `alert_key`); INV-ST43-1, 2, 3; matrix rows 1 to 12, 22, 23, 24, 30.
- **Dependencies**: none.
- **Deliverable**: `crates/agents/src/limit.rs`: `Reading`, `Report`, `parse_usage` (256 KiB bound, per-window validation, plausibility `(now, now+8 d]`), `Gauge`, `gauge` (`old` strict at 15 min, `Reset`, `Unavailable`), `high_usage` (80.0 inclusive), `alert_key`; `Capability::UsageReport` and the watched row "usage readings" in `session.rs`; `refusal.rs` `usage_invalid`.
- **Completion**: literal tests at the boundaries of rows 3, 5, 12, 23 (79.9 / 80.0), the real-shaped fixtures `status_line_both.json` (23.5 / 1738425600 style values moved to the test clock) and `status_line_bad_values.json`; `proptest`: `parse_usage` never yields a window with pct outside `[0,100]` or a reset outside the bounds, for arbitrary JSON numbers and strings; the existing watched-rules tests (`crates/agents/tests/session.rs`, `crates/cli/tests/agents_session.rs`) are updated for the new row (every launcher lacking `UsageReport` lists one more).
- **Effort**: M (60).

### T-2 : Report, store, alert, `show` (wiring) · PR 1
- **Zone**: Core / Full. **Refs**: RG-ST43-1.2, 1.4, 2.1, 2.2, 4.1; INV-ST43-2; PROP-ST43-1, 2, 3, 5; rows 13 to 17, 23 to 29, 42 (gauge side).
- **Dependencies**: T-1.
- **Deliverable**: `crates/cli/src/wiring/agents_limit.rs`: `agents.usage.ingest` (proven session or pilot; one transaction: replace the windows the report gives, keep the others, write the alert record by create-if-absent), `agents.limits.show` (gauges with `read_at` and `resets_at` in ms, alerts of live windows, empty `events` and `blocked = 0` until PR 3, watched rules); two descriptors in `agents.rs`; CONTRIBUTING ids, records and glossary for these.
- **Completion**: store-level tests with literal outputs for the matrix rows above; restart row (process rebuilt on the same store); a test lists every record written by a report and asserts only `agents/usage/*` and `agents/usage-alert/*` appear (PROP-ST43-3); an identity test with no environment (accepted, `session` empty) and with a wrong token (`identity_mismatch`); rows 16b and 16c (older window ignored, unchanged reading not rewritten under 60 s); a repeated report 100 times leaves one alert record.
- **Effort**: L (90).

### T-3 : OpenArbitre's own status line command (entry point and settings) · PR 1
- **Zone**: Supporting. **Refs**: RG-ST43-1.5; INV-ST43-4, 5; rows 18 to 21.
- **Dependencies**: T-2.
- **Deliverable**: `crates/cli/src/status_line.rs` (reads at most 256 KiB of stdin, calls the ingest as the environment's session, prints one empty line, always exit 0, one stderr line on failure) and the `status-line` first-word branch in `main.rs`; `write_files` adds `statusLine` with a shell-quote function for exe and store; nothing else in the settings changes.
- **Completion**: tests run the real binary against a temp store with stdin fixtures (good report, garbage, unreachable store): stdout is exactly `"\n"`, exit 0, readings stored for the good one; a round-trip test parses the generated command line with a shell-words splitter in the test (`sh -c 'printf %s\\n "$@"' _ …` style, no new dependency) for a path with a space and a single quote (row 19); a snapshot of the settings JSON: `env` unchanged, `sandbox` unchanged, `statusLine` added.
- **Effort**: M (70).

### T-4 : The view logic (pure TypeScript) · PR 2
- **Zone**: Supporting. **Refs**: RG-ST43-4.2; INV-ST43-8; rows 45 to 50, 54.
- **Dependencies**: T-2 (the action's output shape).
- **Deliverable**: `crates/web/ui/src/usage.ts` with `usageView(data, nowMs)` and the reset-time formatter (local `HH:MM`, weekday when not today), `usage.test.ts`.
- **Completion**: `node --test` on literal inputs: 79.9 vs 80 (`high`), age 14 vs 16 minutes, `nowMs` past `resets_at` turns a value into `reset`, `unavailable` and `reset` carry no pct and no bar, tomorrow shows a weekday, malformed data degrades to `unavailable` rather than throwing.
- **Effort**: S (40).

### T-5 : The block in the shell, banners, greyed entry, overview line · PR 2
- **Zone**: Supporting. **Refs**: RG-ST43-4.3, 4.4; rows 51 to 54.
- **Dependencies**: T-4.
- **Deliverable**: `UsageBlock.tsx` (two gauges, text always carries the value or the reason; a 30 s tick re-renders so ages and resets stay true), mounted in the sidebar above Settings in `App.tsx`; one `role="alert"` banner per alert next to the enrolment banner; `GREYED.usage` (`story: 'ST-43'`) used when the catalogue lacks `agents.limits.show`; the `Sessions running` card of `screens/Overview.tsx` gains the "n blocked by the usage limit" sub-line; `greyed.test.ts` still passes; `dist` rebuilt and committed.
- **Completion**: `npm run build` and `npm test` green; one check in the real page against a store with a stored report (screenshot noted in the PR) shows the block on two different screens and a banner for an 80 % alert; the catalogue-missing case shows the greyed block.
- **Effort**: M (60).

### T-6 : Limit hit events (pure, port, adapter) · PR 3
- **Zone**: Core / Full (rules), Gen (adapter). **Refs**: RG-ST43-3.1, 3.2 (key), 3.3; INV-ST43-6; rows 31 to 41.
- **Dependencies**: T-1; ST-38b merged.
- **Deliverable**: `limit.rs` `LimitFact`, `parse_limit`, `event_key`; `Launcher::limit_event` and the `SimLauncher` scripted facts; `adapters/claude_code.rs` `limit_event` over ST-38b's tail helper; `Alert::LimitHit`; fixtures from the real lines (structure and numbers only, no conversation text, ids replaced).
- **Completion**: the real `quotaLimits` shape returns `kind = five_hour`, `resets_at_s` as in the fixture; each of the five fields removed or mistyped one by one gives `None`; kinds `Five Hour`, a newline, 33 characters give `None`; a truncated last line is `Unread`/`None`, not a panic.
- **Effort**: M (70).

### T-7 : Hit events in the poll, list column, blocked count (wiring) · PR 3
- **Zone**: Core / Full. **Refs**: RG-ST43-3.2 to 3.5, 4.1 (`events`, `blocked`), 4.4; INV-ST43-7; PROP-ST43-4, 5; rows 31 to 44.
- **Dependencies**: T-2, T-6.
- **Deliverable**: in `agents_limit.rs`, `scan` called from `agents.session.refresh` after the poll's write (reads `limit_event`, writes the event under the launch lock, closes, alerts once); `limit` column on `session list`; `events` and `blocked` filled in `show`.
- **Completion**: store-level tests with `SimLauncher` for rows 31 to 44; an `Unread` poll leaves an open event open; restart row; a gauge-unavailable-with-event row (independence).
- **Effort**: L (80).

### T-8 : Live cases and documents · PR 3
- **Zone**: Supporting. **Refs**: A-1; PROP-ST43-2 (restart end to end).
- **Dependencies**: T-7, T-5.
- **Deliverable**: `#[ignore = "ST-43 A-1 live run"]` cases in `agents_session_live.rs` (does a `--bg` session run OpenArbitre's status line command: are readings stored after one message; is the session's `env` present for the command; does it still write the store with the sandbox on; what the stored percentages look like on this `team` account); `docs/decisions/ST-43-usage.md` (facts table, why each decision, the stated ceilings: forged report, newest wins, old sessions); the declaration of `Capability::UsageReport` in the adapter written but **off** until the live run says yes (one line to turn on); `CONTRIBUTING.md` for the hit-event ids and record.
- **Completion**: `scripts/ci.sh` green; the live cases compile and are ignored with their reason and story id; the PR body states the A-1 outcome or that it is unrun.
- **Effort**: M (50).

## Order of execution

```
T-1 → T-2 → T-3   [PR 1]
        ↓
       T-4 → T-5  [PR 2]
        ↓
 (ST-38b merged) T-6 → T-7 → T-8  [PR 3, the cut]
```
T-4 and T-5 can start as soon as T-2 fixes the shape of `show`; PR 2 merges after PR 1.

## C-TDD invariants and properties to check after implementation

| Invariant / Property | Task(s) | Verification |
|---|---|---|
| INV-ST43-1 | T-1 | per-window boundary tests and `proptest` over arbitrary JSON |
| INV-ST43-2, 3 | T-1 | `gauge` literal cases; no pct field outside `Value` |
| INV-ST43-4 | T-3 | settings snapshot, command round-trip |
| INV-ST43-5 | T-3 | binary run: stdout `"\n"`, exit 0, on good and bad stdin |
| INV-ST43-6 | T-6 | one field removed or mistyped at a time on real-shaped fixtures |
| INV-ST43-7 | T-7 | `State` unchanged; list row carries `limit` |
| INV-ST43-8 | T-4 | `usage.test.ts` |
| PROP-ST43-1 | T-2 | many reports in any order, one alert per window |
| PROP-ST43-2 | T-2, T-8 | restart on the same store; absent window kept |
| PROP-ST43-3 | T-2 | store diff after random reports |
| PROP-ST43-4 | T-7 | N polls one alert; `Unread` leaves open |
| PROP-ST43-5 | T-7 | gauges and events independent |
