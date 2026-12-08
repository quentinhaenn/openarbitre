# ST-15a contract additions (add-only)

- No action, record category or error id: the rule is a library of `arbitre-plan` (`reconcile::reconcile`, `blocksync::{apply, sync}`), wired by ST-15b. Nothing in `Context`, `Module`, `Clock` or `Store` changes.
- Port `Agenda` (not frozen): `Block.key`, `own_blocks`, `update`, and the rules of PR 1 (a foreign id is `Refused` on `update` and `delete`; `create` of an existing or malformed key is `Refused`).
- Simulator only: `SimAgenda::touch` (hand move, `written` kept) and `set_guest` (an attendee: no longer an own block). Its key check is the calendar crate's (a real date).
- PR 3: `draw_days` (crate-private) takes `pins: &[(key, start)]` and `DayInput.cut`; `plan.blocks` passes no pin, so its output is unchanged. The caller (ST-15b) builds pins from `own_blocks`.
