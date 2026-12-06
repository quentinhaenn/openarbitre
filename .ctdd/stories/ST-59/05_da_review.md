# Devil's Advocate review: ST-59, Slipped from yesterday and capacity

Phase 5 applied by hand (`devil-advocate` returned instructions only). Code read: `crates/plan/src/{lib,item,actions,stack}.rs`, `crates/web/ui/src/screens/Today.tsx`.

## Iteration 1 (plan v1): PASSES WITH RESERVATIONS

### [MAJOR] F-1 : Hidden later items break the move buttons
- **Axis**: Regressions. **Tasks**: T-7. The Today list hides `later` items but `plan.move` takes a stack position. The up and down buttons send `position -/+ 1`: next to a hidden task that is a swap with a task the pilot cannot see, and the button seems dead.
- **Proof**: `Today.tsx` sends `i.position - 1`; stack positions count every active item.
- **Fix (applied in v2)**: move to the stack position of the visible neighbour.

### [MAJOR] F-2 : A push by prefix or with duplicates can move an unseen task
- **Axis**: Security (data). **Tasks**: T-5. `resolve` accepts a 4-character prefix; a duplicate id would hide a size mismatch.
- **Fix (applied)**: `plan.push` compares the ids as a set against the proposal's full ids; any other input is `proposal_changed`.

### [MINOR] F-3 : Sum overflow
- Durations are at most 2400 min, a list of thousands cannot overflow `u32` in practice, but the sum is computed in `u64` and capped at `u32::MAX` at the edge; free.

### [MINOR] F-4 : A slipped task never leaves the banner unless acted on
- Intended (A-3 of the arbitrations); the keep-for-today button and done close it. No change.

### [MINOR] F-5 : Conformance
- Descriptors must declare reads (`plan.day`, `plan.overflow`, `plan.capacity.show`) as non-mutating and name every output property (`slipped`, `later` added to `item_props`). Covered by T-4 and the conformance suite in T-8.

Verdict: PASSES WITH RESERVATIONS; F-1 and F-2 folded into the plan, no iteration 2.
