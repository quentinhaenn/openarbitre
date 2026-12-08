# ST-86 PR 2: devil's advocate (findings and how each is addressed)

1. Contract file: entries go in `docs/contract/ST-86.md` (ST-89), `CONTRIBUTING.md` untouched; `tests/pilot_only/ST-86.txt` lists `agents.roadmap.dates.set`, else `pilot.rs` fails. Done in 02, 03, 04.
2. Milestones global across repositories (pilot decision 2026-12-08): D-1 says so; test with two repos sharing a milestone text.
3. Clear vs missing: input presence (`input_text`, `Option`), not `s()`; test: milestone without target is `dates_invalid`, record kept.
4. Clearing skips the existence check; test with a vanished milestone.
5. Zones: `agents_roadmap.rs` is Gen, `agents.rs` Std today; both listed Std (raised, never lowered).
6. UI dates: formatted from Y/M/D parts, fixed locale; pure formatter tested with a negative offset.
7. Post on blur/Enter only for a full ISO date or empty; test: typing writes nothing.
8. `end` key = epic's stored repo text exactly; trailing-slash test.
9. Hex fallback dropped (any non-empty id accepted).
10. Existence check reads `records("epic")` only.
11. Milestone match case-sensitive: glossary line, one test.
12. PR 3/4 lines fixed (local day, per-repo ends, colours from `KIND`/`TONES`); `ponytail:` line for the per-repo end, no "project end" wording in the UI.
