## What changed

The server half of ST-70, "Session states as the wireframe lists them" (PR 2, the interface, is #223). `agents.session.list` rows gain two add-only fields: `shown` (one of eight words) and, only when `shown` is `silent`, `silent_secs`. `State` and every stored record are untouched; nothing is written.

- `crates/cli/src/wiring/agents_shown.rs` (new): `shown(state, ask, age_ms)`, `asks(&[RequestFact])`, `SILENT_MS` = 1 800 000.
- `crates/agents/src/launcher.rs`: `Launcher::last_sign` (default `None`), `SimLauncher::set_last_sign`.
- `crates/agents/src/adapters/claude_code.rs`: `last_sign_in` (latest mtime over the transcript and `<id>/subagents/*.jsonl`); the id guard and file lookup are now one `transcript_file`, shared with `effective_model_in`.
- `crates/cli/src/wiring/agents.rs`: `RequestFact` gains `form` and `authorized` (one reader of the gesture records).
- `crates/cli/src/wiring/agents_session.rs`: `session_list` computes the words.
- `CONTRIBUTING.md` (two glossary rows, one bullet), `docs/decisions/ST-70-session-states.md` (the why).

## Trade-offs and where they live

- Derived at list time, not stored; no new `State` variant: `docs/decisions/ST-70-session-states.md`, "Shape".
- Last sign from the transcript file times behind a port method (A-1, A-6): ceiling (undocumented format, `claude` only, long command shown silent) in the decision record, "The last sign"; cost note as `ponytail:` in `claude_code.rs`.
- Asks: `agents_shown.rs` `asks`; a failed critical run asks for permission again (decision record, "Asks").
- 30 minutes is a constant (A-3); the orchestrator line keeps server words (A-5); no notification.
- `transcript_file` did not exist on main (ST-43 had not defined one): defined here; ST-43 PR 3 reuses it. Whoever merges second rebases (launcher.rs, claude_code.rs).

## Wrong cases tried

Each broken once, the test named fails, then restored (details in `.ctdd/stories/ST-70/07_review.md`):
id guard removed; sub-agent folder ignored; `>=` for `>`; rows 4 and 5 swapped; rows 1 to 3 after row 5; authorized requests counted; `verified` ignored; `waiting()` ignoring the recipient. One equivalent survivor: the `active`-only guard on the sign read (same words without it, only a cost).

## Mutation catch-up (suspended)

`crates/cli/src/wiring/agents_shown.rs`, `agents_session.rs` (`session_list`), `agents.rs` (`waiting`), `crates/agents/src/adapters/claude_code.rs` (`transcript_file`, `last_sign_in`), `crates/agents/src/launcher.rs`.

## Checks

`cargo fmt --check`, `cargo clippy -p arbitre-agents -p arbitre --all-targets --all-features -- -D warnings`, `cargo test -p arbitre-agents -p arbitre --all-features`. `scripts/ci.sh` not run in full.

Closes #197

🤖 Generated with [Claude Code](https://claude.com/claude-code)
