# ST-221 plan

Zones: all touched files are Full (`launcher.rs`, `agents_session.rs` family) or adjacent (`agents_wake.rs`, adapter); full cycle.

- T-1 `crates/agents/src/adapters/claude_code.rs`: `resume` per RG-221-1. Rules RG-221-1. Reuse `run`, `Ran`.
- T-2 `crates/cli/src/wiring/agents_wake.rs`: `deliver` (RG-221-2), `session_resume` (RG-221-4), `resume_error`. Reuse `new_push`, `settle_resume(extra)`.
- T-3 same file: `pushes()` reads `unconfirmed_at`; `push_list` row; `session_list` in `agents_session.rs` adds `unconfirmed_replies` (a sibling of `pending_replies`).
- T-4 `push_resolve` (RG-221-5).
- T-5 `docs/contract/ST-221.md` (already written), `docs/decisions/ST-38b-resume-push.md` one line.

Tests (red first): `crates/agents/tests/adapter_resume.rs`; `crates/cli/src/wiring/agents_wake_unconfirmed_tests.rs`; `crates/cli/tests/agents_wake.rs` (binary, over-cap); `crates/cli/tests/pilot_only/ST-221.txt`.

## Devil's advocate (short)

- A woken session may in truth have received the message: the state restored is `stopped` and a poll corrects it; the message is kept, never resent without the pilot. Accepted.
- A pilot `resend` after a real delivery duplicates: that is the pilot's call after checking (the rule).
- Exit 0 with an unrecognised answer is treated as uncertain too: the process ran to its end and may have delivered. Deviation from the brief's two cases, same rule.
- No alert word added: the views carry the state (no new alert vocabulary in a signed list).
