# ST-102: architecture (short)

- Wiring only (`crates/cli/src/wiring/`): no new module, port or dependency; frozen Rust types untouched.
- `agents_dates.rs`: two writers (`target_write`, `epic_end_write`); `read` returns `targets` only.
- `agents_epic.rs`: `Epic.end` decoded from the record, exposed on the row; `epic.open` writes it empty at creation (a dropped name keeps its old fields in the store).
- `agents_roadmap.rs::remaining` receives `today`; flags computed there, pure.
- UI: `left.ts` maps `end`, `after_target`, `overdue` on epics; `Progress.tsx` reuses `DateInput` with `input={{ epic: e.name }}`.
- Removal of the repository end is an amendment granted by the pilot (`05_devil.md`, `docs/contract/ST-102.md`).
