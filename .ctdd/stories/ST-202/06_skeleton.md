# ST-202 skeleton (tests first)

- Data (T-1): `fixtures/mvp/store/{snapshot,expected}.json`; values are literal, rows keyed `at-10/11/12` (names are lowercase words), model roles and states, project `p`, repo `/anvil-fixture/app`.
- Stubs (`todo!()`): `launcher.rs` (`FaultyLauncher`, `Fault`, `ReadKind`, `SimCrash`, `Calls`; Clone over `Arc<Mutex>`) and `snapshot.rs` (`plant`, `plant_sim`, `Planted`, `Live`).
- Red: `crates/agents/tests/mvp_fault_launcher.rs` 12 of 12 (one per fault, V10 listing, 5-times fault then 6th call ok, crash by `catch_unwind` with the `SimCrash` marker, FIFO queue, boxed clone); `crates/cli/tests/mvp_store_snapshot.rs` 8 red (3 profiles read back through `agents chantier show --project p`, scoped records, unmapped list, `plant_sim` listing, plant/sim agreement, completeness).
- Green from the start by design: the role/state vocabulary test and the `Chantier::fields()` probe (data and model only).
- Choices the coder must follow: messages `sim: no reference`, `sim: exits 1`, `sim: read failed`, `sim: resume refused`, `sim: stop failed`; sim refs `sim-N` in profile order, names `an-<session>`; `plant_sim` needs a fresh sim; `calls()` counts the crashing call; unavailable reads do not reach the inner tool; sessions planted under `scoped(project, id)`, copy `/anvil-fixture/copies/<item>/<session>`.
- Open point for phase 7: `show --project p` needs only the record's `project` field (not a registry); unverified until green.
- No file under `crates/cli/src` or any existing file touched; no dependency added.
