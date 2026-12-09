# ST-106: devil's advocate (findings applied, pilot decision 2026-12-09)

1. Ids come from `Store::reserve_stamp(now)`: it issues the stamp and commits the clock row in one IMMEDIATE transaction, so ids are unique across processes, with no retry and no schema change. Applied: RG-106-1.
2. Dropped: `peek_stamp`, the old RG-105-1.3 (retry), CASE-105-3 and the rival-store double. Applied: spec and T-1.
3. Store test doubles updated: `memory/tests/reads.rs:19`, `plan/tests/props.rs:350`. Applied: T-1.
4. Before merge, `decode_items` runs over a read-only copy of the pilot's real store so no item drops silently into `bad_records`. Applied: RG-106-5, T-5.
