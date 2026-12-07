# Review: ST-43 (PR 1 section, T-1 to T-3)

Phase 8: the `reviewer` and `ponytail:ponytail-review` skills were invoked on the diff `st-38b/pr3..st-43-1`. Both returned instructions only; their axes and formats were applied by hand. PR 2 and PR 3 sections are added by their PRs.

## Verdict: APPROVED, with the gaps below named.

## Conformity
| Rule | Status | Notes |
|---|---|---|
| RG-ST43-1.1, INV-ST43-1 | covered | rows 1 to 9 literal at every boundary (`crates/agents/tests/limit.rs`); proptest over arbitrary numbers and strings |
| RG-ST43-1.2, PROP-ST43-2 | covered | rows 2, 13 to 16c store level (`agents_limit_tests.rs`); restart through a second store handle |
| RG-ST43-1.3, INV-ST43-2, 3 | covered | rows 10 to 12; the show carries `pct` only in `value` |
| RG-ST43-1.4 | covered with a gap | rows 16, 17 (no identity, wrong token); the proven-session path is `ingest_as(.., session)` with a literal id, the one line that maps a proven record to its id is not exercised in-process (a token cannot be presented there) |
| RG-ST43-1.5, INV-ST43-4, 5 | covered | rows 18 to 21: settings snapshot, quoting round trip through a real `sh`, real binary with good, garbage and unreachable input |
| RG-ST43-1.6 | covered | row 22; `UsageReport` declared by `SimLauncher` only, not by `ClaudeCode` (A-1) |
| RG-ST43-2.1, 2.2, PROP-ST43-1, 3 | covered | rows 23 to 30; every sequence of three readings from three values gives one alert or none; categories written are exactly `usage` and `usage-alert` |
| RG-ST43-4.1 | covered (PR 1 part) | `events` empty and `blocked` 0 until PR 3 |

## Gaps (not hidden)
- The watched reason says limit hits are read from the transcript: true only once PR 3 merges (text is the spec's).
- A-1 not run: that `--bg` runs the command, that `env` reaches it and that the sandbox allows the write are unknown.
- A stdin over 256 KiB is refused at store level (row 8), not through the binary.

## Findings applied
- Reviewer: two mutations survived the first test set (alert condition at `resets_at == now` for a kept reading; order of live alerts); one test now covers both.
- Ponytail: no new dependency, crate or trait; the shell quote is 1 line of `replace`; `event_rows`/`blocked` stubs are the spec's output shape, kept so PR 3 adds no schema change. Nothing to cut.

## Wrong cases tried
`limit.rs`: threshold `>` for `>=`; age `>=` for `>`; 8-day bound `<`; reset `>= 0` ahead; earlier-window guard `<=`; rewrite window `>`; size bound `>=`; `-0` not normalised; reset `<` for `<=` in `gauge`; reset read as float. `agents_limit.rs`: alert at `resets == now`; alert without create-if-absent; listing past alerts; alerts reversed; `session` not stored; `should_store` bypassed; no `high_usage` check. `status_line.rs`: quotes dropped; empty line not printed; exit 1 instead of stderr line. Each named test failed.

## Mutation catch-up (suspended this sprint)
`crates/agents/src/limit.rs`, `crates/cli/src/wiring/agents_limit.rs`, `crates/cli/src/status_line.rs`.

# PR 2 section (T-4, T-5: the interface)

Phase 8: `ponytail:ponytail-review` invoked on `origin/st-43-pr1..st-43-2`, applied by hand; the `reviewer` axes (conformity to RG-ST43-4.x as amended by A-3, mutation by hand) applied by hand.

## Verdict: APPROVED, with the gaps below named.

## Conformity
| Rule | Status | Notes |
|---|---|---|
| RG-ST43-4.2, INV-ST43-8 | covered | `usage.test.ts`: 79.9 / 80, age 14 / 15 / 16 min, reset at `nowMs == resets_at`, unavailable, weekday, malformed |
| RG-ST43-4.3 (amended by A-3: top bar, not sidebar) | covered, page not unit-tested | chips next to the Touch ID chip, one `role="alert"` banner per alert with Hide (memory only), `GREYED.usage` when the catalogue lacks the action, "cannot read the usage" on a failed read; looked at in the real page (see PR body) |
| RG-ST43-4.4 | deferred | the "n blocked" sub-line needs `blocked` from PR 3 |

## Gaps
- No React test harness in the repo: the component and the banner are checked by eye in the real page, not by a test.
- Greyed and failed-read chips were not looked at in a browser.

## Findings applied
- Ponytail: nothing to cut; one read shared by the chips and the banners (a hook called once in `Shell`).

## Wrong cases tried
`usage.ts`: `>` for `>=` at 80; age `>=` for `>`; reset `>` for `>=`; alert `<` for `<=` at the reset; percentage upper bound dropped; weekday never shown (always `HH:MM`); unavailable short text showing `0 %`. Each made `usage.test.ts` fail.

# PR 3 section (T-6 to T-8: limit hit events, live cases, documents)

Phase 8: the `reviewer` and `ponytail:ponytail-review` skills were invoked on `origin/main..st-43-3`; both returned instructions only, their axes and formats applied by hand.

## Verdict: APPROVED, with the gaps below named.

## Conformity
| Rule | Status | Notes |
|---|---|---|
| RG-ST43-3.1, INV-ST43-6 | covered | `crates/agents/tests/limit_event.rs`: real-shaped fixtures, each of the five fields removed or mistyped, kind bounds, both lift bounds on a whole-second line, timestamp shapes, 64 KB tail, cut line is `Unread` |
| RG-ST43-3.2, PROP-ST43-4 | covered | `agents_limit_events_tests.rs`: one record and one alert over five polls, no alert for a passed lift, restart, alert cap; real binary and a written transcript in `agents_session.rs` |
| RG-ST43-3.3 | covered | `Unread` never closes, a later line closes, same key after close ignored, new lift is a new event |
| RG-ST43-3.4, 4.1, INV-ST43-7 | covered | `limit` column, `blocked` (live sessions only), last 10 newest first; `State` unchanged |
| RG-ST43-3.5, PROP-ST43-5 | covered | gauges unavailable with an event, a report leaves events untouched |
| RG-ST43-4.4 | covered | `blockedText` (`usage.test.ts`), sub-line on `Sessions running`, `dist` rebuilt |
| A-1 live cases | written, not run | two `#[ignore = "ST-43 A-1 live run"]`; `UsageReport` stays off |

## Gaps
- Event key is FNV-1a 64 (`key::id`), not SHA-256 as RG-ST43-3.2 says: `arbitre-agents` has no `sha2` and a new dependency is a foundation amendment (decision record).
- The sub-line is not tested in a rendered page (no React harness); `blockedText` is.
- Open events of a session that ended stay open (listed, but not counted in `blocked`).
- No live case can provoke a limit hit.

## Findings applied
- Reviewer: the 8-day and 1-hour bounds survived the first test set (the fixture line's 87 ms hid the equality); a whole-second line now pins them. `24:00:00` was accepted by a mutant; the leap-day lines now carry a lift that fits.
- Ponytail: no new dependency, crate or trait; `Read<T>` and `parse_limit` are the specs' names (kept). `iso_ms` and `utc_text` are 12 lines of arithmetic each instead of a date crate. Nothing to cut.

## Wrong cases tried
`limit.rs`: `error` not checked; status code not checked; `rejected` not checked; lift bound `<` for `<=` (ahead) and `>` for `>=` (behind); kind length 0 allowed, 32 refused; uppercase allowed; non-JSON line skipped instead of `Unread`; sidechain not skipped; date month shift, year shift, leap-year term, hour 24; key without the session. `claude_code.rs`: missing transcript read as "no fact". `launcher.rs`: unscripted conversation `Unread`. `agents_limit.rs`: `Unread` closes; known key not checked; alert for a passed lift; `blocked` counts ended sessions; no close on another key; stopped sessions read; list of 11; oldest first. `agents_session.rs`: scan not called; `limit` column always empty. `usage.ts`: `blocked` 0 shown. Each made a named test fail (two equality survivors found and fixed above; `resetsAt >= 0` is equivalent, the lower bound already refuses 0).

## Mutation catch-up (suspended this sprint)
`crates/agents/src/limit.rs`, `crates/cli/src/wiring/agents_limit.rs`, `crates/cli/src/status_line.rs` (unchanged since PR 1).
