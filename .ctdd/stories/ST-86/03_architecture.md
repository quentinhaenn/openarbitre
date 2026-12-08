# ST-86 PR 2: architecture (short)

Zones in `zones.toml`. Real zones today: ST-01 gives `crates/cli/src/**` Gen, so `agents_roadmap.rs` is Gen and `agents.rs` Std; PR 2 may raise, never lower, so both are listed Std. No new crate, no new dependency (`jiff` is already in `crates/cli`). Frozen contract untouched; additions are add-only (specs, last section).

| File | Role | Change |
|---|---|---|
| `crates/cli/src/wiring/agents_dates.rs` | `parse_date`, read/write of the `milestone` and `end` records, body of `dates.set` | new, Std |
| `crates/cli/src/wiring/agents_roadmap.rs` | `left`: reads the date records, adds `target`/`after_end`/`end`, sorts milestones, extends the digest | extend, raised to Std |
| `crates/cli/src/wiring/agents.rs` | declares the module, chains the descriptor, dispatches the action | extend |
| `crates/cli/src/wiring/agents_dates_tests.rs`, `agents_roadmap_tests.rs` | tests | new, extend |
| `crates/web/ui/src/left.ts`, `screens/Progress.tsx` | types, date inputs | extend, Gen |
| `docs/glossary.md`, `docs/contract/ST-86.md`, `crates/cli/tests/pilot_only/ST-86.txt` | contract text and pilot list (not `CONTRIBUTING.md`) | extend, new |

## Decisions
1. **One new file for the value logic**, the roadmap file only gets read-side glue.
2. **Reuse, not rebuild**: the record pattern of `agents_epic.rs` (`record`, `present`, `map_store`, `map_apply`, `lock`), `pilot_only` + `mutating` as `agents.epic.drop`, the filters and refusal ids of `roadmap_left`, `jiff::civil::Date`. The CLI line and MCP tool come from the catalogue descriptor (verified in T-5), no hand-written door.
3. **Dates are data next to the view, not in the epic**: `agents.epic.open` is untouched (A-2).
4. **ISO text is the stored form**; comparison and ordering on it (valid ISO days sort as dates).
5. **Not done (YAGNI)**: a milestone entity, an index of records, orphan cleanup, time of day, per-project end.

## Flow
`dates.set`: validate pair and date, check the key exists among `records("epic")` (skipped when clearing), under the lock write or delete one record, answer. `left`: existing read, one `records("milestone")` and one `records("end")`, merge into the rows, sort, digest.

6. **Milestones global**: the target map is keyed by milestone text only; each block looks its milestones up in it. The end map is keyed by the epic's stored repo text.
7. **Record ids**: the store accepts any non-empty id, so keys are the texts themselves (no hex fallback).
