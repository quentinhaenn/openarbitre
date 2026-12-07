## ST-43: usage gauges and 80 % alert (PR 1 of 3: T-1 to T-3)

Stacked on `st-38b/pr3`; carries phases 1 to 5 of ST-43. Plan: `.ctdd/stories/ST-43/04_plan.md`.

### What changes
- **T-1** `crates/agents/src/limit.rs` (pure): `parse_usage` (256 KiB bound, per-window validation, reset in `(now, now + 8 d]`), `should_store` (never over a later window, no rewrite of an unchanged reading under 60 s), `gauge`, `high_usage` (80, inclusive), `alert_key`. `Capability::UsageReport` and the watched row "usage readings"; refusal `usage_invalid`.
- **T-2** `crates/cli/src/wiring/agents_limit.rs`: `agents.usage.ingest` (proven session or pilot; one apply per report; alert record created if absent) and `agents.limits.show` (gauges, live alerts, watched; `events` empty and `blocked` 0 until PR 3). CONTRIBUTING: ids, records, glossary.
- **T-3** `crates/cli/src/status_line.rs` and the `status-line` first word in `main.rs`; `write_files` adds `statusLine` (shell-quoted exe and store), nothing else changes in the settings.

### Trade-offs and where to find them
- `UsageReport` is declared by `SimLauncher` only; `ClaudeCode` does not declare it until the live run (A-1), so the gauge reads "unavailable" with its reason on a real session for now (`adapters/claude_code.rs` untouched).
- The ingest input is `report`, not `json` (a flag named `json` would clash with `--json`).
- Percentages are stored and shown as text (`Value` has no float): `"23.5"`.
- Create-if-absent for the alert is a read then a write inside one apply, not a store primitive (`agents_limit.rs` `ingest_as`); two truly concurrent reports could write the same record twice with the same content.
- The proven-session id mapping is the one untested line in-process (token cannot be presented); the live run covers it.

### Wrong cases tried
`limit.rs`: threshold, age, 8-day and reset boundaries, earlier-window guard, rewrite window, size bound, `-0`, float reset. `agents_limit.rs`: alert at `resets == now`, no create-if-absent, past alerts listed, alert order, `session` not stored, `should_store` bypassed, no 80 % check. `status_line.rs`: quotes dropped, no empty line, exit 1. Each named test failed (list in `07_review.md`).

### Mutation catch-up (suspended this sprint)
`crates/agents/src/limit.rs`, `crates/cli/src/wiring/agents_limit.rs`, `crates/cli/src/status_line.rs`.

### Checks
Locally (rule of 2026-12-07, no full `scripts/ci.sh`): `cargo fmt --check`, `cargo clippy --all-features --all-targets -- -D warnings`, tests of `arbitre-agents` and `arbitre`. GitHub CI runs the full gate.
