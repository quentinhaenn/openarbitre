## ST-49 PR 1: project as a server notion (T-1 to T-4)

Adds the read-only foundation action `arbitre.project.list` (`arbitre project list`, MCP `arbitre_project_list`): projects with their waiting requests (count, critical, ids, basis) and started sessions (live count, ids), plus `unassigned` and `reason`. The project of a request or session is derived at reading, nothing is stored. Answers A-1 to A-8 (all accepted as recommended) are in `.ctdd/stories/ST-49/arbitrations.md`. The interface is PR 2 (`st-49/ui`, stacked).

### Trade-offs and where to find them
- Derived, not stored: `docs/decisions/ST-49-project.md`; rule in `crates/memory/src/membership.rs` (`owner`, `partition`, pure, `no_std`).
- Identity of a repository: ST-42's `same_dir`, made `pub(super)` (the only edit in `arbitre_memory.rs`), cached per distinct pair of texts in `crates/cli/src/wiring/arbitre_project.rs`.
- One definition of "waiting", "live", "critical": `waiting()` and `critical_settings()` in `agents.rs` (`gesture show` now reads the setting through the same helper), `session_facts()` over a `recs_now` that `session list` also uses (`agents_session.rs`).
- A bound session gets its own project row only; an unlaunched caller reads everything (like `gesture list`).
- Report points follow their session's repository (basis `declared`), DA F-1.

### Tests, wrong cases tried
`crates/cli/tests/project.rs` (through the binary) and `membership.rs` unit and proptest. Wrong case tried for each: unambiguity inverted; `Proven` basis dropped; item `Active` check removed; recipient check removed; `critical` forced false; `live` forced true; bound filter disabled; `unassigned` shown to a bound session; module-disabled check removed; item-less record not skipped. All failed a test.

Cost: 300 requests and 50 sessions, release build, whole process with start-up: 50 ms (threshold 100 ms), `cargo test --release -p arbitre --test project -- --ignored --nocapture`.

### Gaps
- PROP-ST49-3 has no counting store (reads are fixed whole-category reads; the measure above stands in).
- Row 27 is unit-tested only (no surface produces it).
- Mutation suspended; catch-up: `crates/memory/src/membership.rs`.
