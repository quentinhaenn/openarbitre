## ST-37b: follow-up closing three ST-34/36/37 gaps

Cycle: `.ctdd/stories/ST-37b/` (story, plan, review).

### Trade-offs and where
- `serve` start recovers cut runs once, in the existing `refresh` thread (`crates/cli/src/serve/refresh.rs` `recover`), as `System`. No new thread (the idle test lists them). Runs cut while `serve` is already up are still closed by the next take or `recover`.
- `d_exec_secs` gets its own pilot-only action `agents.settings.exec-limit` (`crates/cli/src/wiring/agents_pilot.rs`), not a second field of `agents.settings.set`: the catalog refuses an optional list input, and making `critical_targets` required-with-d_exec would wipe the list on each save (the screen cannot read it). Bound 1 to 86400 s (`D_EXEC_MAX_SECS`, `crates/agents/src/exec.rs`). The settings screen has one more block (`crates/web/src/browser.rs` `settings_view`), same `set` closure as the other fields. Glossary line updated in `CONTRIBUTING.md`.
- `pending_source_read` contract: `agents_exec.rs` `any_pending_source_read_other_than_closed...` (`open`, `Closed`, `done` clear and close nothing); the `closed` side was already tested.

### Skipped
- Go-screen hook for `recover`: no load hook exists, and `recover` is not pilot-only so it has no PWA route; adding one is more than a one-liner. Serve start covers the restart case.
- ST-34 still has no writer of `pending_source_read`; the test simulates it.
- `crates/web/dist` not rebuilt.

### Wrong case tried
`recover` call removed; `closed` comparison inverted; wrong settings field name. Each turned its test red (see `07_review.md`). Reviewer and ponytail-review skills returned instructions only; applied by hand.

Mutation testing suspended (sprint v4.1).
