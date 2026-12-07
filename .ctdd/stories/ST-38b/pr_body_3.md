## ST-38b: where were we, the restart test, the decision document (PR 3 of 3: T-7, T-8)

Branch `st-38b/pr3`, stacked on `st-38b/pr2`. Plan: `.ctdd/stories/ST-38b/04_plan.md`.

### What changes
- **T-7** `arbitre.item.where` (foundation, open, read only): `{items, counts}` over the same reading as `arbitre.item.list`, only active or unknown items, never done or deleted, `waiting_pilot` on each row, the pilot's first then the order of the pile. `where_of` is pure.
- **T-8** `tests/agents_wake.rs`: the restart (a stopped session, a link, two pending pushes and a role read back identically; delivered later, one per tick, oldest first) and the whole chain once (a proven session deposits, the pilot's go is written, the next tick stops, wakes with the text). `docs/decisions/ST-38b-resume-push.md` (the why, the A-2 documentation check, what ST-43 and ST-50 read, the pilot actions for the interface), `CONTRIBUTING.md`, `07_review.md`.

### Trade-offs and where to find them
- `where` lists items only (M5): sessions and pending pushes are in `session list` and `push list`.
- The live facts are not in the decision document yet: the section "Contract run" is marked pending until Quentin's run of `agents_wake_live` (PR 2).

### Wrong cases tried
Each broken once, the named test fails: a done item listed; the pilot's items not first; an unknown item counted as waiting; unknown items dropped; every item counted active.

### Mutation catch-up (suspended this sprint)
`crates/cli/src/wiring/arbitre_item.rs` (`where_of`); the files of PR 1 and PR 2 are listed in their bodies and in `07_review.md`.

### Checks
`scripts/ci.sh` green on this head. Phase 8: `07_review.md`.
