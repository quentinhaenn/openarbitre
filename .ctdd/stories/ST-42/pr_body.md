## ST-42 PR 1: pure rules of the shared memory (vocabulary, contradictions, promotion, freshness)

First of the three planned PRs of ST-42 (`.ctdd/stories/ST-42/04_plan.md`): T-1 to T-3, pure `no_std` functions in `arbitre-memory`, no store, no wiring, no behaviour change for users. T-4 to T-9 (records, reconcile, surfaces, launch binding, measure) are **not** in this PR.

Quentin's answers of 2026-12-06 are carried into specs, archi and plan. A-5 and A-8 amended: one launch-message line (T-7), and one grouped stack item `Knowledge to arbitrate (N)`. Consequence written in the docs: questions are records only, with no item (so no stack slot of their own); only the group item `mg-<generation>` exists on the core side.

### Trade-offs and where to find them
- `crates/memory/src/tbox.rs`: vocabulary = built-in version 1 + fold of stored versions (one record kind, one source of truth). `vocab::untyped` delegates to it. Stale stored versions are skipped, not fatal.
- `contradict.rs`: motif (a) pairs knowledge ids, motifs (b) and (c) pair edge ids; `kind_of` targets are class names.
- `promote.rs`: usages arrive already filtered (active) with a `trusted` flag decided by the wiring (A-1).
- `fresh.rs`: a path missing from the reader map counts as unreadable, so nothing is `up_to_date` unless compared.
- Ceiling: removing a class does not check that other entries still reference it.

### Wrong case tried (13)
Each broken once, the named test fails: name length bound (`names_compare_in_normal_form`); frozen check off, refused name not cleared on add, unknown end unchecked (`frozen_entries_*`, `adding_a_refused_name_*`, `an_unknown_end_*`); value inequality forced true, compatible filter removed (`single_valued_*`, `a_compatible_pair_*`); N off by one, trusted filter off, moot filter off (`promote` tests); print comparison dropped, `confirmed` threshold 1, alert on own withdrawal, missing path treated absent (`fresh` tests).

### Mutation catch-up (suspended this sprint)
Files to mutate: `crates/memory/src/{tbox,contradict,promote,fresh,vocab}.rs`.

### Checks
`scripts/ci.sh` green locally (no mutation); wasm32 check of `arbitre-memory` passes.
