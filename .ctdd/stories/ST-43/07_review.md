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
