# ST-120 coder brief

Make `cargo test -p arbitre-memory --all-features --test kg_tbox --test kg_fact --test kg_validate --test kg_reach` green (26 red tests on `todo!()`). Never edit a test; if one looks wrong, stop and report it.

Allowed files: `crates/memory/src/kg/{mod,tbox,refs,fact,validate,reach}.rs`, `.ctdd/stories/ST-120/state.json` (task statuses). Nothing else. `crates/memory` is `#![no_std]` with `alloc`: no `std`, no I/O.

Read: `.ctdd/stories/ST-120/{01_story,04_plan}.md`, `.ctdd/cadre/kg-model/kg-model.md` sections 2, 3, 5, 7.

Reuse: `arbitre_core::{encode, decode, Value, normal_form, Change, LocalChange, RecordId, RecordState, Store, Principal, Author}`; record module name `crate::record::MODULE` (`"arbitre"`); field encoding as the v1 records do (`record.rs`: JSON text per field via `encode`).

Validation order (the tests rely on it), first refusal wins:
1. Per node: `STATEMENT` (trimmed, 1..=2000 chars), `NAME` (Concept: required, normal form 1..=64 chars; any other class: must be `None`), `POLARITY` (required on Finding and Hypothesis, `None` elsewhere).
2. Per triple, ends resolved from the batch's nodes, then `Facts::node`, then `Ref::parse`: `NO_STORED_END` if both ends are refs; `UNKNOWN_END` if an end is neither; for `supersedes` between different classes `SUPERSEDES_CLASS`, else `CLASS` when `allows` is false; `SYMMETRIC_ORDER` when symmetric and `s > o`; `VIOLATES_POSITIVE`; `CROSS_ENVIRONMENT` then `CROSS_PROJECT` between two stored ends (a ref end never crosses); `DUPLICATE` (in the batch twice, or `Facts::has_triple`).
3. Batch level: `CONCEPT_NAME_TAKEN` (stored active name in the same scope, or two Concepts of the batch with one name in one scope); `NO_CONCERNS` for every Finding of the batch without a `concerns` triple in the batch or stored, and for an `Unlink` of a Finding's `concerns` when `concerns_count` is 1 and the batch adds none.

Checks: `cargo fmt`, `cargo clippy -p arbitre-memory --all-targets --all-features -- -D warnings`, `cargo test -p arbitre-memory --all-features` (whole crate). One commit, message "ST-120: implementation", no Co-Authored-By trailer. Do not push. Never restore a file with its old mtime. Report: files changed, test results, any test you found wrong.
