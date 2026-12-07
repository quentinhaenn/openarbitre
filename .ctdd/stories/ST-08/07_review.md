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
