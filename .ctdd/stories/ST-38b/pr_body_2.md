## ST-38b: resume, attach and the pushed reply (PR 2 of 3: T-2 and T-3 remainder, T-5, T-6)

Branch `st-38b/pr2`, stacked on `st-38b/story` (PR 1). Plan: `.ctdd/stories/ST-38b/04_plan.md`. **Do not merge before the live run (A-6) below.**

### What changes
- **Port and adapter**: `Launcher::resume`, `Resumed`, `Capability::ReplyToBusy`; the Claude Code adapter resumes with `--bg --resume <ref> [message]` (no other flag) and parses S7's two wordings (`resume_args`, `parse_resumed`); it now declares `SendReply` and `Resume`. `SimLauncher` resumes in place or starts a copy, can force a copy, records calls and reads, and flips a session after a given read.
- **`crates/agents/src/wake.rs`** (pure): `check_resume`, `clean_text`, `push_text`, `plan_delivery`, retry and alert rules, the `resuming` stamp. `session.rs`: `Tracked.resuming` (the poll skips a reserved session), the watched rows "push of a reply", "reply to a busy session" (always), "identity after a resume" (a session with a link), alerts `reply not delivered` and `reply failed`.
- **`agents_wake.rs`**: `agents.session.resume`, `.unlinked`, `.attach` (pilot only), `.send` (pilot only), `agents.push.list`; the answer scan (baseline, keyed insert), the delivery tick inside `agents.session.refresh` (no new timer). `session list` gains `links` and `pending_replies`.

### A-2 documentation check (as asked)
No supported way to push a message into a running session from outside Claude Code, so **stop then resume stays**. Read: agent view, cross-session messaging, channels and channels reference (details and sources in `arbitrations.md`). Channels are a research preview, need `--dangerously-load-development-channels` with a confirmation dialog and are ignored in non-interactive mode; `SendMessage` is a tool of a Claude session (helper session rejected); the per-session inbox socket is documented (path in `CLAUDE_CODE_MESSAGING_SOCKET`, optional auth line) but **the message format after the auth line is not**, nor how an outside process learns the path. Worth watching: the day that format is documented the adapter is the only place that changes.

### Trade-offs and where to find them
- A push is idle-only and a notice: the pushed text carries the reading's own `next` line, the read route (`agents reply`) stays the truth (`wake.rs` `push_text`; the body is cut, never the key, at 1000 characters).
- The stop of a push does not apply `copy_in_use` (`agents_wake.rs` `deliver` calls `launcher.stop` directly; test row 59).
- A delivery blocks the tick up to the adapter's timeouts; the tick reads the tool again afterwards (`session_refresh`), tested by the count of reads (row 61).
- `attach` holds the launch lock across one tool read (8 s at most).
- One push per tick, the oldest **deliverable** one: a busy session's push does not hold the others back.
- Slicing change: the port's `resume`, `wake.rs` and the adapter's resume came here from PR 1 (see PR 1).

### A-6, the live run: Quentin's gesture
`crates/cli/tests/agents_wake_live.rs`, `#[ignore = "ST-38b: live, needs Claude Code login"]`, at most three sessions (haiku, low, `--max-budget-usd 0.10` each), everything removed at the end.
1. Once: `cd ~/Documents/arbitre-live/repo && claude`, accept the trust prompt (create the repository first with `git init` and one commit if it does not exist; `$ARBITRE_LIVE_DIR` moves it).
2. `cargo test -p arbitre --all-features --test agents_wake_live -- --ignored --nocapture`.
3. Paste the output here. What it settles: the wording of a wake and of a copy; whether the positional message is accepted; whether a copy keeps `--name` and its settings (decides the rule "identity after a resume"); the model read from the transcript; `stop` on an idle session; `--bg` with the sandbox. If it contradicts S7, only the adapter, its fixtures (`resume_same.txt`, `resume_copy.txt`) and that rule change.

### Wrong cases tried
Each broken once, the named test fails. Pure (`tests/wake.rs`, `tests/session.rs`): running state allowed to resume; capability check dropped; empty text accepted; leading dash allowed; stamp boundary 120 s (`<=`); retry cut at 6 instead of 5; alert at 600 s excluded; idle planned as a plain wake; body not cut for the key; note not cut at 500; message dropped from the resume vector; poll not skipping a reserved session. Wiring (`agents_wake_tests.rs`, `tests/agents_wake.rs`): planned state not rechecked under the lock (a survivor until a direct test); other work item's session allowed (binary); missing copy not checked; phase check dropped; cap counting the session itself (a survivor until a cap-of-one test); cap ignored; failed tool not restoring the state; a link written for the same reference; unverified depositor made a carrier; dedupe by stored keys dropped (a survivor until a "not twice" test); baseline ignored; fresh read before the stop dropped (the wrong case of PROP-ST38b-2); stop never called; attempts not counted; no `reply failed` alert; the late alert repeated; text shown to a session (binary); a session seeing another's pushes; `send` without capability accepted; no second read after a delivery; an unlinked candidate already claimed listed; attach of a claimed reference; attach of a running session.

### Mutation catch-up (suspended this sprint)
`crates/agents/src/wake.rs`, `crates/agents/src/adapters/claude_code.rs` (`resume_args`, `parse_resumed`, `Launcher::resume`), `crates/cli/src/wiring/agents_wake.rs`, `agents_session.rs` (`poll_once`, `session_refresh`).

### Checks
`scripts/ci.sh` green on this head. PR 3 adds `where`, the restart test and the decision document.
