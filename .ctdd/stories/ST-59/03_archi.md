# Architecture: ST-59, Slipped from yesterday and capacity

Phase 3 applied by hand (`architecte` returned instructions only). Zone: **Supporting**: a pure rule plus thin actions in an existing module, no new dependency, no new port, no foundation change (frozen contract untouched: only add-only action names and fields).

| File | Role | Change |
|---|---|---|
| `crates/plan/src/day.rs` | pure rules: `slipped`, `later`, `fits`, `tomorrow`, capacity decode | new |
| `crates/plan/src/item.rs` | `planned_of`, `planned_change`; `to_value` takes the day and sets the two flags; `Edit` gains planned options | extend |
| `crates/plan/src/lib.rs` | `Pile` reads the day; descriptors; `edit`; `revalidate` | extend |
| `crates/plan/src/actions.rs` | `plan.day`, `plan.overflow`, `plan.push`, `plan.capacity.*` (no rule) | extend |
| `crates/web/ui/src/screens/Today.tsx`, `model.ts`, `greyed.ts` | capacity card, banner, badges, proposal dialog, later list | extend |

Decisions
1. **Day beside the extension, not inside it** (like `rank`): `Extension` keeps its four always-written fields; `planned_day` is written only when set or cleared, so no existing record changes.
2. **One rule**: `fits` is the single rule behind the capacity line, `over` and the proposal (removing from the bottom until it fits leaves exactly the longest fitting prefix).
3. **Confirm by ids**: the proposal is a read; the push takes the ids shown and recomputes, so a changed list refuses rather than moves something unseen.
4. **No calendar**: all tasks count as without a time (frame 04b "without a time first" is a no-op until the calendar source).
5. Capacity lives in `plan/settings/capacity` beside `weights`; not pilot-only (A-2).
