## ST-59: slipped from yesterday and capacity (lane P, issue #140)

Makes the greyed parts of the Today screen real: a planned day per task, `slipped` and `later` marks, a capacity setting, the day load against it, and the push-overflow proposal of frame 04b (shows what would move, moves only on confirmation, "bring back" undoes it).

### What changed
- `arbitre-plan`: new pure rules `crates/plan/src/day.rs` (`slipped`, `later`, `fits`, `tomorrow`, `decode_capacity`); actions in `crates/plan/src/dayplan.rs`: `plan.day`, `plan.overflow` (reads), `plan.push`, `plan.capacity.show`, `plan.capacity.set`; `plan.edit` gains `--planned` and `--remove-planned`; items carry `slipped` / `later` flags and a real `planned`.
- Storage: field `planned_day` in `plan/item/<id>` (beside the extension, written only when set), `plan/settings/capacity.minutes`; `revalidate` names `bad_planned` and `bad_capacity`. No existing record changes.
- React Today screen (`crates/web/ui`): capacity card with minus and plus, banner and badge for slipped tasks ("Keep for today"), line where capacity runs out, proposal dialog (Cancel / Move N), "Planned for later" list with "Bring back". `crates/web/dist` rebuilt.
- Cycle: `.ctdd/stories/ST-59/` (01 to 05, 07, `state.json` with `tasks`, `arbitrations.md`).

### Trade-offs (where to look)
- Day beside the extension, not in it: `crates/plan/src/item.rs` `planned_of`.
- One rule for the line, `over` and the proposal: `day::fits`; the first task is never pushed alone for being too long.
- Push takes the ids shown and refuses `proposal_changed` otherwise: `dayplan.rs` `push`.
- Move buttons send the visible neighbour's stack position so hidden "later" tasks do not swallow a click (DA F-1): `model.ts` `neighbourPosition`.
- No calendar: "tasks without a time first" is a no-op until the calendar source; slipped tasks are marked, not listed first (arbitrations A-1, A-3). Capacity is not pilot-only (A-2).

### Wrong cases tried (code broken once, test watched failing)
Rust (`crates/plan`): slipped `<` to `<=`; later `>` to `>=`; fit `<=` to `<`; drop the keep-one-task minimum; drop the push id-set check; overflow tail shifted by one; `""` no longer reads as none; capacity lower bound 0; later tasks counted in the load; drop the `planned`/`remove_planned` conflict; tomorrow = today; `over` without saturation; done items slipping; drop `nothing_to_push`. CLI: time zone Tokyo changed to UTC fails the binary test.
UI (`model.test.ts`): neighbour position by arithmetic; capacity floor 0; step 60; `later` flag dropped; "not planned" kept as a day; banner plural inverted; day with a missing number accepted.

### Mutation catch-up (suspended this sprint)
`crates/plan/src/day.rs`, `crates/plan/src/dayplan.rs`, `crates/plan/src/item.rs` (Full by omission, `.ctdd/stories/ST-59/zones.toml`).

### Questions for Quentin
`.ctdd/stories/ST-59/arbitrations.md`: A-1 (slipped first or marked only), A-2 (capacity pilot-only?), A-3 (nothing slips until a day exists). Defaults taken.

CI: see the check on the PR (`scripts/ci.sh` green locally).
