# ST-102: architecture (short)

- Wiring only (`crates/cli/src/wiring/`): no new module, port, type or dependency; the frozen Rust types are untouched.
- `agents_dates.rs` keeps one record writer: category and field come from the pair; the epic pair adds a name existence check. `read` returns `targets` and `epic_ends`.
- `agents_roadmap.rs::remaining` receives `Dates` and `today: &str`; flags are computed there, pure (the clock is read once in the action body).
- UI: `left.ts` maps `end`, `after_target` (`afterTarget`), `overdue`; `Progress.tsx` reuses `DateInput` with `input={{ epic: e.name }}` (field name chosen by key: `milestone` gives `target`, else `end`).
- Deprecation instead of removal is forced by the frozen-contract rule (add-only); recorded in `docs/contract/ST-102.md`.
- Risk: two pairs share the `end` key in one action; mitigated by the exclusive-pair check and its tests.
