# ST-56 review (self-check only; the real review is run by the coordinator)

Sheet: `.ctdd/stories/ST-60/01_story.md`. Shipped in one PR with ST-60.

## Self-check
- The contract stays additive: one repeatable flag `sub`, two new pilot-only actions, optional `subs` in `show` and `agents.reply`. Not blocked.
- AC-5: `tick_and_add_never_touch_the_go_nor_modified_at` holds a go, then compares `authorized`, `fingerprint`, `revision`, `stale`, `modified_at`, `key` and the state word before and after a tick, an add and a second tick. Wrong case tried: tick writing `modified_at` instead (the test fails).
- AC-4 bounds: 12 and 13, 200 and 201, index = count, done request, unknown request. Wrong cases tried: `>=` to `>` on the count and on the index, the active check removed.
- The new actions live in a new Std file (`agents_subs.rs`); `agents_pilot.rs` is untouched. No path to the authorization was found.
- UI: pin, strip, checklist, close confirmation and "Complete and close" are pure functions in `card.ts`, tested. Wrong cases tried: pinned when all ticked, confirmation when none open, inverted `untick`.

## debt (berzerk 2026-12-07)
- `sub` is a repeatable flag and `untick` a required boolean, because the catalogue refuses optional lists and booleans (same as `object` and `step`); CLI and MCP default them.
- A request with sub-steps open also stays in the ranked list, so it shows twice with "In progress for you".
- The top-bar pin is a native `details` list, not a popover with focus handling; the close confirmation is `window.confirm`.
- The panel's Close button appears only when the request has a `done` action (authorize); a decision with sub-steps cannot be closed from there.
- No browser test of the checklist.
- `conformance` not run locally; mutation catch-up files: `crates/agents/src/note.rs`, `crates/cli/src/wiring/agents_subs.rs`.
