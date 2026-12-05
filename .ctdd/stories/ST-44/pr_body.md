# ST-44: pilot actions on gestures and return to the session

Pure rules in `crates/agents/src/{pilot,reply}.rs`; wiring in `crates/cli/src/wiring/{agents_pilot,agents_reply}.rs`.

## Trade-offs (where)
- Go checks 1-6 from the store, copy read outside any write, one apply (`agents_pilot.rs::grant`). No lock: concurrent grants converge; a go landing after a redeposit reads `stale` (`gesture_changed`), tested.
- Only the stale-notice refusal writes (one field, `stale`).
- Redeposit refreezes only when the head moved (`Agents::redeposit`); same-head replay unchanged.
- Q1 (b): `agents.gesture.resolve --as withdrawn` sets the item `deleted` (reads `withdrawn`, never decided); refused on done or executing.
- Deviation: list gets `authorization` and `stale` columns only; `to` would duplicate the existing `recipient`.
- Deviation: the foundation `render` sorts keys, so `state:` is not the first text line (JSON and text carry the same word). Needs a render amendment or key naming decision.
- `settings set` input list is required (catalogue rule); empty list = pass `[]` from the interface.
- Tests moved the real-git helpers to `tests/support/agents.rs` (shared by deposit and reply tests).

## Wrong case tried
Dropped the fingerprint comparison (go step 5): 3 pure tests fail. `>` to `>=` on the note limit: boundary test fails. Withdraw as `done` instead of `deleted`: withdraw test fails.

## Mutation
Suspended; catch-up on `pilot.rs`, `reply.rs`.
