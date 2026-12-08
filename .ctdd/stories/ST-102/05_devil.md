# ST-102: devil's advocate (pilot decision 2026-12-08: follow it)

- **A-1 (amendment granted): remove the repository end, do not deprecate it.** It shipped hours earlier and only our interface used it. A deprecated pair keeps an input that does nothing, a record nobody reads and a descriptor lie. Removal list and the "old records stay, unread" note: `docs/contract/ST-102.md`.
- **A-2 corrected: store the end on the epic record.** `record()` (agents.rs) writes field by field, so `epic.open` keeps `end` and `epic.drop` removes it with the epic; no orphan record. Found while testing: the store keeps the fields of a dropped record under its tombstone and a later write revives them, so `epic.open` writes `end` empty when it creates an epic (a reused name starts with no end). A clear writes empty text (there is no field delete in `Change`).
- **Existence check:** `state(EPIC, name)` filtered on `Status::Present`; a dropped epic gives `epic_unknown`. Clearing a missing epic is a no-op (no write, so no orphan record).
- **Visible change:** a milestone with only a target no longer carries `after_end`; a test asserts the key is absent; `left.test.ts` updated.
- **Flags:** `after_target` (end > milestone target) and `overdue` (end < `arbitre_plan::today(clock)`, local day, strict). "The epic is listed" dropped from the rule. Test with the clock at 2026-12-20T23:30Z in Europe/Paris: end 2026-12-20 is overdue (`SimClock::set_timezone` exists).
- **Mismatched pairs** `{epic, target}` and `{milestone, end}`: `dates_invalid`.
- **Known ceiling:** a stored `end` that does not parse is dropped silently (not counted in `reason`, unlike a milestone target).
