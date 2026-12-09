# ST-108: devil's advocate (findings applied, pilot decision 2026-12-09)

1. Old RG-105-5.4 deleted; 1.6(a) reclassified "by design" (an up-to-date store gets no writes on open). Kept as a test that the bytes are unchanged on open (CASE-108-1). Definition of Done refinement: no `ensure`/`advance` step is skipped, an index version bump must still rebuild (CASE-108-4); if the bytes test fails, each step writes only when needed. 1.6(b), `check_all` through `exec`, stays.
2. No-ops: keep the IMMEDIATE transaction, skip `set_clock` and the inserts when nothing changed; `advance_watermark` uses `ON CONFLICT DO UPDATE ... WHERE excluded.mark > mark`.
3. FTS5 short words: scan in Rust (`to_lowercase().contains`, any-of), `ponytail:` comment on the full partition scan; no column, no new rusqlite feature.
