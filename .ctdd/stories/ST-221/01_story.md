# ST-221: uncertain delivery of a message to an existing session

Zone: Full (`launcher.rs`, `agents_session.rs` family, adapter). Frozen contract: not amended; rows in `docs/contract/ST-221.md`. Found while fixing ST-216 PR 1 (#563); approved by the pilot on 2026-12-22 as a separate PR.

## Need

`ClaudeCode::resume()` maps `Ran::TimedOut` and `Ran::Unreadable` to `LaunchError::Other` after the process started. That gives `resume_failed`, restores the state, and the push path (ST-38b) retries up to `K_TRIES`: a message can be delivered twice.

## Pilot's rules (2026-12-22)

When the process started but delivery is uncertain: no automatic retry; an explicit state "delivery unconfirmed"; the message and its session are kept; the pilot checks before any resend; a test shows no double delivery after a timeout or unreadable output. A lost session is kept apart from an uncertain delivery: the session is not declared lost by default.

## Acceptance criteria

- AC-1 The adapter's `resume` answers `LaunchError::DeliveryUnconfirmed` for a timeout, an unreadable output and an exit 0 with an unrecognised answer. A non-zero exit and a spawn failure keep their meaning.
- AC-2 A push whose resume ends so is stored `unconfirmed` (message, time kept) and is never picked again by the tick or a reconcile.
- AC-3 The session is not `lost`, keeps its record, copy and tool reference; its state is the one before the reservation.
- AC-4 A direct `session resume` with a prompt keeps the prompt as an `unconfirmed` push and answers `delivery_unconfirmed`.
- AC-5 `push list` and `session list` show it, with the time.
- AC-6 The pilot settles it with one action: `delivered`, or `resend` (back to `pending`: a new delivery cycle with the ordinary tries on a certain failure; a new uncertain outcome returns it to `unconfirmed` and needs the pilot).
- AC-7 End to end with a fake `claude` that starts and then times out, or answers over 1 MiB: the tool is called exactly once across later ticks.

## Tasks

T-1 adapter. T-2 push settle + direct resume. T-3 list fields. T-4 `agents.push.resolve`. T-5 contract and docs.
