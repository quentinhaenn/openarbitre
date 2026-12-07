# Devil's Advocate review: ST-58

Applied by hand (the skill returns instructions only), against `01_story.md`, `02_specs.md`, `03_archi.md` and the code at `origin/main` (1624530). Written by the session that wrote the specs, so not an independent read; the findings below come from re-reading the code paths, not the specs.

## Iteration 1: verdict PASSES WITH RESERVATIONS

No blocking finding that only Quentin must answer: every question has a reversible default in `arbitrations.md`. Findings folded into the specs and plan v2.

### [MAJOR] F-1: the gate checks the fingerprint, so the page must send it
- Axis: Integration. Source: `serve/gate.rs::go` (`seen.fingerprint` against the card for any call with an `id`).
- A defer call without `seen` is refused `gesture_changed`. Folded: RG-3.2 (`pilotCall` adds `seen` as for every action), a card.test row.

### [MAJOR] F-2: input bounds live in the schema only
- Axis: Security and integrity. Source: `gate.rs::conforms`, `exec_limit_set` (`unreachable!` after the schema).
- A caller that bypasses the schema (a unit test, a future surface) with a huge `minutes` would overflow `now + m * 60000`. Folded: RG-1.1 clamps in the rule; T-1 tests 10081 and a huge value.

### [MAJOR] F-3: the order cannot depend on a stored field that never expires
- Axis: Edge cases. `deferred_until` stays in the record after the time.
- "Deferred" is computed against now, never from the field alone (glossary); equal is not deferred; a timer re-applies the order at the earliest future expiry, since nothing else triggers a re-render (AC-2.3). Folded: RG-2.2, R-4.

### [MAJOR] F-4: "changed" for the clear
- Axis: Correctness. Clearing an absent deferral must write nothing and say `changed: false`, else "Show now" on a plain request adds a record write that wakes the watchers for nothing. Folded: RG-1.2, T-2 test.

### [MAJOR] F-5: tests that list the pilot actions
- Axis: Regressions. `crates/cli/tests/pilot.rs` lists every pilot-only name; `serve/tests_go.rs` counts calls. Folded: R-1, T-3.

### [MINOR] F-6: "this afternoon" at 23:00
- Axis: Edge cases. Offered only before 12:00 local, so it is never zero or negative; "tomorrow" is the 09:00 of the next calendar day, so always positive and under a week. DST days shift by an hour, accepted. Folded: RG-3.1.

### [MINOR] F-7: the Touch ID window to snooze
- A-1 states the cost. No change.

### [MINOR] F-8: a deferred request that goes stale or is re-deposited
- A-6 keeps the deferral; the row still shows "Source changed". No change.

## Verdict
Plan v2 is consistent with the specs; nothing blocks the code PR.
