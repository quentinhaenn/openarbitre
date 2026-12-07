# Architecture: ST-15a, Block reconciliation

Zone: **Full** for every file (`zones.toml`). Crate `arbitre-plan`; one edit to the CLI wiring so it still compiles. No new crate, no new dependency. Frozen contract untouched: `Context`, `Module`, `Clock`, `Store` do not change; no catalogue action, no record category, no error id (the rule is a library function, A-3). The port `Agenda` is `arbitre-plan`'s own, not the frozen contract.

| File | Role | Change |
|---|---|---|
| `crates/plan/src/agenda.rs` | port: `Block.key`; `OwnBlock`; `Agenda::own_blocks`, `Agenda::update`; `Rc` forwarding; `SimAgenda` (marker, `written`, refuse foreign id on `update`/`delete`, refuse an existing key on `create`) | extend |
| `crates/plan/src/reconcile.rs` | pure `reconcile(window, wanted, own) -> Result<Vec<Op>, ReconcileError>`; types `Op`, `Patch`, `ReconcileError` | new |
| `crates/plan/src/blocksync.rs` | `apply(agenda, ops) -> Applied` and `sync(agenda, window, wanted)` = `own_blocks` then `reconcile` then `apply` | new |
| `crates/cli/src/wiring/calendar.rs` | `GoogleAgenda`: `own_blocks` and `update` answer `Refused` like `create` and `delete` (read-only until ST-15b) | extend |
| `crates/plan/src/lib.rs` | `pub mod reconcile; pub mod blocksync;` | extend |
| `crates/plan/src/draw.rs` (ST-14's, PR 3 only) | `draw_days` gains `pins: &[(key, start)]`: valid pins placed first, checked before the now cut (RG-ST15-8) | extend (after ST-14 PR 1) |
| `crates/plan/tests/reconcile.rs` | module-level tests on `SimAgenda`: cases 1-35, properties P-1 to P-6 | new |
| existing tests (`tests/agenda.rs`, `tests/recompute.rs`) | `Block` literals gain `key`; `Counting` forwards the two new methods; the sim `delete` tests keep their meaning | adapt |

## Decisions
1. **One pure function, one thin loop.** `reconcile` has no I/O, no clock and no store: the same inputs give the same operations on every device. `apply` is the only code that touches the port. This is the "declarative reconciliation" pattern of `.ctdd/cadre/03_archi.md`.
2. **Ownership by type, not by flag.** The rule takes `OwnBlock`, which only `Agenda::own_blocks` builds, from events with a well-formed marker key. A foreign event has no way into the function, so "never an operation on a foreign event" holds by construction; the sim refusing a foreign id is the second line (PROP-14, defense in depth).
3. **Identity is the key, not the event id.** A wanted block and an own block meet on `key` (ST-14's deterministic id); the event id is only the handle for `Update`/`Delete`. Extra copies, two devices, a hand-copied event all reduce to "several own blocks of one key".
4. **Hand changes by the `written` stamp.** The marker keeps the span the tool last wrote. Event span equal to it: the tool owns the place and may move it. Different or unknown: someone moved it, the place is theirs (A-2). No state in the store, no extra record: the calendar carries it.
5. **Day logic stays out.** `reconcile` compares spans and titles only; it knows no day, zone or capacity. Moving a block to another day is just a different span. What a hand move *means* for the stack is ST-16 (RG-ST15-7), upstream of this rule.
6. **No action, no wiring into `plan.recompute`.** In production the only real agenda is read-only (ST-10) and ST-14's output is not wired yet; connecting the rule now would run a loop whose every write is `Refused`. ST-15b wires `sync` to the Google adapter (A-3).
7. **Pins close the loop with the draw.** ST-14 draws from scratch and ignores own events; without pins every grid step of the clock, and every upstream change, would turn into `Update`s, and a hand-placed block could be overlapped by a wanted one. Pins are an extra argument, additive (empty = ST-14), and make `reconcile` a quiet diff. Owned here because only this story has `own_blocks`; the caller (ST-15b) chains own_blocks, pins, draw, reconcile, apply.
8. **Port extension over a second trait.** `own_blocks` and `update` join `Agenda` (A-6): the adapters already implement the whole trait and answer `Refused` for writes.
9. Not done (YAGNI): re-arming a touched block, a tombstone for a block deleted by hand, a retry or backoff loop, batching, a time-of-day search for overlap (ST-14), a trait for "reconcilable agendas".

## Flow of `sync`
`own_blocks(from, to)` (one read; `Unreachable` etc. returned as is, nothing written) → `reconcile(window, wanted, own)` (`Err` returned as is) → `apply(ops)` in the order delete, update, create → `Applied { done, skipped, stopped }`.

## Interface with ST-14 (settled, A-1 and ST-14 A-14)
A `Vec<Block>` for the window, the port's `Block {key, title, start, end}` (`key` added by this story's PR 1): unique opaque `key` per block (`<date>/<hex>` per item, `<date>/daily`), `title` already the final visible title, `start`/`end` whole minutes (ST-14's grid is 15 minutes; a pinned start is the calendar's, a whole minute), inside the window, no overlap logic left to this rule. The window is whole local days. Merge order: this PR 1, ST-14 PR 1, then ST-14 PR 2 and this PR 2, then this PR 3, then ST-15b.
