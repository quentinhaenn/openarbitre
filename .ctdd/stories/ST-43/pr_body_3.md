ST-43 part 3: limit hit events read from the Claude Code transcript (T-6 to T-8). Closes the story's phases.

## What changes
- A session whose conversation ends on a usage-limit rejection gets one `agents/limit/<key>` event, one alert `limit hit until <UTC>` (only if the lift is ahead), a `limit` column on `session list`, and counts in `blocked`. It closes when the conversation moves on, never on an unreadable transcript.
- `agents.limits.show` now fills `events` (last 10) and `blocked`; the overview `Sessions running` card shows "n blocked by the usage limit" (RG-ST43-4.4); `crates/web/dist` rebuilt.
- Two ignored live cases (A-1), `docs/decisions/ST-43-usage.md`, CONTRIBUTING records. `Capability::UsageReport` stays undeclared (one marked line in the adapter turns it on).

## Trade-offs and where
- Pure rules: `crates/agents/src/limit.rs` (`parse_limit`, `limit_in_tail`, `event_key`, `iso_ms`, `utc_text`). Port: `Launcher::limit_event` returning `Read::Seen | Unread`. Adapter reuses ST-38b's tail read (`transcript_tail` split out of `effective_model_in`).
- Event key is FNV-1a 64 via `key::id`, not SHA-256 (specs): no `sha2` in `arbitre-agents`, a new dependency is a foundation amendment.
- Scan: `limit_scan` in `agents_limit.rs`, called by `session_refresh` after the poll, under `sessions.lock`. Only live sessions are read; an ended session's open event is left as is.
- A non-JSON line met before any conversation line (cut or half written) is `Unread`.
- Timestamp parsed by hand (one ISO shape), no date crate.
- No `zones.toml` change: no existing core file was lowered.

## Wrong cases tried
Thirty-odd single mutations of the above (list in `07_review.md`), each failing a named test; two survivors (lift bounds, hour 24) fixed with sharper tests.

## Mutation catch-up files
`crates/agents/src/limit.rs`, `crates/cli/src/wiring/agents_limit.rs`, `crates/cli/src/status_line.rs`.

## Checks run
`cargo fmt --check`, `cargo clippy --all-features --all-targets --locked -- -D warnings`, `cargo test -p arbitre-agents -p arbitre --all-features --locked`, `tsc --noEmit`, `vite build`, `node --test src/`. Not run: `scripts/ci.sh`, the A-1 live run.
