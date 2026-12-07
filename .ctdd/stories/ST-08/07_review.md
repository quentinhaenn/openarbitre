# Phase 8 review: ST-08

Skills `reviewer` and `ponytail:ponytail-review` run on the diff (same session as the author; read from the specs and code).

## reviewer: APPROVED

| Rule | Status | Where |
|---|---|---|
| RG-7.3 / AC-1 fixed never rewritten | covered | `tests/durations.rs` `an_explicit_duration_is_fixed...` (type edit, later corrections, proposed untouched) |
| RG-7.5 / PROP-11 | covered | `tests/durations.rs` generator (200 histories, no overshoot, convergence bound) |
| RG-7.6 similar | covered | `duration.rs` tests: boundary 2/4, other type, case, accents, symmetry, empty |
| RG-7.4 default | covered | `propose_without_similar_correction_is_the_default` |
| AMB-9 | covered | same integration test (proposed item read back unchanged) |
| DA F-1..F-5 | folded | suite green, u64 sums with 70 000 corrections, order test, `corrections` comment |

- R-1 (minor, kept): mutant `minutes_of(input).is_none()` to `true` in `add` is equivalent (the explicit minutes overwrite the proposal afterwards); the guard only saves a store read. Listed for the mutation catch-up.
- Wrong cases tried: 9 breaks, 8 caught; the ninth is R-1. A missed accent (`ñ`) was caught only after adding a test: fixed.

## ponytail-review

Lean already. Ship. `fold` returns `Option` (applied), no index, no stemming, no new dependency, no new field. net: -0 lines possible.

## Open
Mutation catch-up: `crates/plan/src/duration.rs` (Std), `crates/plan/src/lib.rs` (Full, `Pile::corrections`, `add`).

## Independent review

Read from specs and diff, by a session other than the author's. Spec conformance holds: a fixed duration is written only by `plan.add/edit --minutes`, `similar` is deterministic and symmetric with no AI, proposals stay between the old proposal and the correction.

- F-1 (fixed): `Pile::corrections` filter `stored != Deleted` (RG-ST08-3) survived removal; no test. Added `a_deleted_item_is_no_longer_a_correction`, which fails under the mutant.
- F-2 (left): `is_work` in `corrections` excludes only `Knowledge`; a mutant dropping it is probably equivalent or needs a Knowledge fixture. Left for the mutation catch-up.
- F-3 (left): `add` loads the whole `Pile` (ranking included) only to read corrections; a lighter read is possible, not worth a new path at this size.
- F-4 (left): corrections also come from items addressed to others (any non-deleted work item with a fixed duration); RG-ST08-3 says "the pilot's work items", ambiguous. Pilot to confirm if it matters.
- Other mutants tried (threshold, rounding, origin filter): caught. Comments and size: lean, no over-engineering found.
