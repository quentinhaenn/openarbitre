# Review: ST-15a

## PR 1 (`st-15a/port`, T-1)

Reviewer skill and `ponytail:ponytail-review` run on the diff against `04_plan.md` T-1, `02_specs.md` RG-ST15-2, RG-ST15-6 and cases 18, 20, 32-34.

### Verdict: APPROVED

### Conformity
| Item | Status | Notes |
|---|---|---|
| `Block.key`, `OwnBlock`, `Patch`, `own_blocks`, `update`, `Rc` forwarding | done | `agenda.rs` |
| Sim: marker (`key`, `title`, `written`), create stamps `written`, refuses an existing key | done | case 33, `update_patches...` |
| Sim: `update` and `delete` refuse a foreign id | done | case 32; case 20 for malformed keys |
| Sim `delete` of foreign events (ST-09 tests) | checked | no test deleted a foreign event; nothing to adapt |
| Google stub: `own_blocks`, `update` `Refused` | done | `wiring/calendar.rs` test |
| Callers adapted (`Block` literals, `Counting`) | done | |
| Case 36 (attendee flag) | deferred | not in T-1's case list; the sim flag lands with PR 2, where case 36 is tested |
| Case 18 (foreign events only) | covered | `own_blocks_carry_key...` (a meeting is not returned) |

### Findings
- R-1 [MINOR] `create` also refuses a malformed key (beyond the plan): an event written with one would be invisible to `own_blocks`. Kept, tested (case 34), noted in the PR body.
- R-2 [MINOR] `add_marked` is a test helper on the public sim; needed for cases 20 and 17.

### Ponytail
`Marker` stays private to the sim; no new trait; `Event` not widened (A-6); `well_formed` private until ST-15b needs it. Lean already. net: -0 lines possible.

### Wrong cases tried (all caught by `tests/agenda.rs`)
Sim delete lets a foreign id through; update lets a foreign id through; create allows an existing key; create allows a malformed key; span patch does not re-arm `written`; create does not stamp `written`; `own_blocks` returns malformed keys; update accepts an empty span; update ignores the title; `own_blocks` ignores the window.

### Mutation catch-up (suspended)
`crates/plan/src/agenda.rs`.
