## ST-34: sources and reconciliation

Gestures citing a review or CI run are reconciled against the forge by `arbitre source refresh`; unreachable forge = honest `unknown`; one grouped "already done?" question, only for what the pilot flags.

### Trade-offs (where)
- Closing as `Module("agents")`, source named in the fact and alert (D-3): `wiring/sources.rs` `run`; `docs/decisions/ST-34-sources.md`.
- No timer, no thread, no read-triggered run (D-5): only the action starts a run; `serve/refresh.rs` joins a call made during a run.
- Failed reading replaces the last good one: age shown is the attempt's (`Reading`, decision record).
- Grouped question needs `source suspect` (Q3 (c)); both pilot actions are `pilot_only` (serve answers `presence_required` until ST-36).
- Amendments: `ForgeObject.passed`, command word `source`, disposition `arbitre/source` (`CONTRIBUTING.md`).
- Deviation: `arbitre_sources::refresh` is only the I/O half; ST-36 calls the action (`wiring::sources::run`) when `source status` says `due`, at most every `max_age / 2`; ST-36 verifies "flagged never current first" and "within one minute".
- Boy-scout: clippy fixes in earlier ST-34 tests; `ports.rs.bak` deleted.

### Mutation (suspended): files for the catch-up
`crates/core/src/source.rs`, `crates/sources/src/refresh.rs`, `crates/cli/src/wiring/sources.rs` (Std).

### Wrong case tried
- `reconcile_source(true` -> `false`: closing and malformed-object tests fail.
- Gesture closed as `Actor::Foundation` instead of `Module("agents")`: refused, two tests fail.
- `suspect` without the by-hand check: answer test fails; `changed` forced false: fails.
- Reading write dropped: unknown/age and aged-reread tests fail.
- Serve guard removed: 4 forge calls instead of 2, test fails.
- Survived: removing `.skip(1)` on secondary objects (equivalent: the main object is read open or closed the same way).
- T-1 to T-4: see the earlier commits' tests (close on `Open`, flag the main object, one question per gesture).
