# Decision ST-43: usage gauges, the 80 % alert and limit hit events

- Date: 2026-12-07 · Story: ST-43 · Sources: `.ctdd/stories/ST-43/` (specs v4, archi v3, plan v4, `arbitrations.md`, `05_da_review.md`).
- Status: adopted. Code comments point here; this file holds the *why*.

## Shape

- `arbitre_agents::limit` (pure): `parse_usage`, `should_store`, `gauge`, `high_usage`, `alert_key`; `parse_limit`, `limit_in_tail`, `event_key`, `utc_text`.
- Port: `Launcher::limit_event` (`Read::Seen | Unread`), `Capability::UsageReport`; adapter reads the transcript tail ST-38b already reads.
- Wiring `wiring/agents_limit.rs`: `agents.usage.ingest`, `agents.limits.show`, the scan (`limit_scan`) called at the end of `agents.session.refresh`. Entry point `status-line` (`crates/cli/src/status_line.rs`). Interface: `usage.ts`, `UsageChips.tsx` in the top bar, banners, the overview sub-line.

## Claude Code facts (2.1.337, checked 2026-12-07)

| Fact | Source |
|---|---|
| A status line command receives `rate_limits.five_hour` and `seven_day` (`used_percentage` 0 to 100, `resets_at` epoch s) on stdin; either window may be absent; a window past its reset is dropped | status line documentation |
| It runs at session start, on each assistant message, on `/compact`, on a timer if `refreshInterval` is set; an update cancels a run in flight | same |
| A `--bg` session (no terminal) runs it: **unknown**, goes to the live run A-1 | not measured |
| A limit hit is a transcript line: `error: rate_limit`, `apiErrorStatus: 429`, `quotaLimits {status: rejected, resetsAt (epoch s), rateLimitType}` and the line's `timestamp` (ISO, UTC) | 12 local lines, structure and numbers only |
| This machine's account is `team`; the documentation names Pro, Max, Ultra or a gateway for `rate_limits`; Quentin's own status line shows the 5-hour percentage on it (A-2) | `claude auth status`, A-2 answer |

## Why it is built this way

- **The tool's own status line is the gauge source.** Documented, both windows, reset times, no estimate by the module. A user script or a transcript scan was refused: the first is the user's, the second only sees hits.
- **OpenArbitre owns the command**, declared in the settings it already writes per launched session (`statusLine`, quoted exe and store). The user's configuration is never read or changed.
- **"Unavailable" is a state, not zero.** The `--bg` behaviour is unknown, so absence is normal and said in words; `Capability::UsageReport` stays off until A-1.
- **Newest report wins per window**, except that an earlier `resets_at` never overwrites a later one (a late report from a session still on the previous window). A max rule would assume usage never falls inside a window; the documentation does not say so.
- **One alert per window by record creation** (`agents/usage-alert/<provider>-five_hour-<resets_at s>`): "once" is a property of the store, not of a poll's memory. 5-hour window only, by Quentin's decision.
- **A hit is read, never inferred.** The five fields must be strict (status code, `rejected`, a lift within an hour behind and 8 days ahead of the line, a kind of `[a-z0-9_]{1,32}`); the message text is never parsed.
- **A failed read is not "no event"** (`Read::Unread`). A cut or half-written last line, a missing transcript or an unreadable home leaves an open event open. Only a conversation line that is not a rejection closes it.
- **Event key**: FNV-1a 64 of session, window and lift (`key::id`, as every other deterministic id of the module), not SHA-256 as the specs first wrote: `arbitre-agents` has no `sha2` dependency and a new one is a foundation amendment. A collision needs two events of one session to share 64 bits.
- **The scan runs under the launch lock** (`sessions.lock`), after the poll's write: two refreshes at once would otherwise both see "unknown key" and raise the alert twice. It reads the transcripts of live sessions only; an ended session's open event stays as it was.
- **No `State` variant.** The tool never reports a limit state; the hit is shown beside the state (`limit` column, `blocked` count).
- **The timestamp is parsed by 12 lines of civil-date arithmetic** (`limit::iso_ms`), not a date crate: one shape (`YYYY-MM-DDTHH:MM:SS[.fff]Z`) is accepted, anything else gives no fact.

## Stated ceilings

- A launched session can report any numbers: validation (range, plausibility, size) and the proof of identity are the only guards; the worst case is a wrong gauge the pilot can compare with the tool's own display.
- A lagging session may overwrite a fresher reading by seconds (newest wins; `ponytail:` a max-per-window rule if it is seen).
- Sessions launched before ST-43 have no `statusLine` and report nothing; a session started from the pilot's terminal runs the pilot's own status line.
- The transcript tail is 64 KB: a rejection older than 64 KB of later non-conversation lines is not seen.
- One transcript read per live session per poll (`ponytail:` in the adapter; read on a state change only if it ever shows in a profile).

## Live run A-1 (not run)

`cargo test -p arbitre --all-features --test agents_session_live -- --ignored --nocapture a_background_session_reports` starts two `haiku`, low-effort sessions (sandbox on, then off), one message each, and prints the gauges, the writes to `agents/usage/*` (with the `session` field: is the identity delivered to the command) and the watched rules. Answers wanted:

1. Does a `--bg` session run the command (any write to `agents/usage/*`)? If yes, add `UsageReport` to `ClaudeCode::capabilities` (one line, marked in the adapter).
2. Is `session` set on the reading (the `env` of the settings reaches the command)?
3. Does the write succeed with the sandbox on?
4. Does the `team` account get `rate_limits`?

If 1 is no, the next source to check is the hook payloads (S7 Q5 shows `session_id`, `cwd`, `transcript_path`, `permission_mode`; `rate_limits` there is not verified). Limit hits cannot be provoked on demand: the event path has fixtures and a real-binary test on a written transcript, not a live case.

## Mutation catch-up (suspended this sprint)

`crates/agents/src/limit.rs`, `crates/cli/src/wiring/agents_limit.rs`, `crates/cli/src/status_line.rs`.
