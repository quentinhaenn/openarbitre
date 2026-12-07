# Devil's Advocate review: ST-61

Applied by hand (the skill returned instructions only), against `01_story.md`, `02_specs.md`, `03_archi.md` and the code at `origin/main`.

## Iteration 1: verdict PASSES WITH RESERVATIONS

No blocking finding that only Quentin can answer. Findings below were folded into plan v2 (T-1 to T-5) or the specs.

### [MAJOR] F-1: a done request with an old failure
- Axis: Edge cases. Source: SPEC-US-1/RG-1.2 first draft, matrix row 7.
- A request marked done by the pilot after an earlier failed run would have said "Run failed". Folded: RG-1.2 row 6 (done shows only success).

### [MAJOR] F-2: unknown with the go kept lets the session re-run
- Axis: Security and integrity. Source: `exec::settle` (non critical unknown keeps `authorized`), StoryWriter US-2 "no retry offered on unknown".
- The page can hide Authorize, but the session's `run` still works. Not closable inside this story without touching the executor (authorization, Full). Folded: CONFLICT-1 and arbitration A-3 for Quentin; UI says "withdraw the go".

### [MAJOR] F-3: an outcome older than the current go
- Axis: Coherence. Source: `settle` keeps the go after failure; a new go does not clear `last_outcome`.
- Without a rule, a new go shows an old failure. Folded: RG-1.2 row 5 and A-2, with the equality boundary tested.

### [MAJOR] F-4: "Check live state" must not become a back door
- Axis: Security. Source: AC-3.2.
- `agents.exec.recover` is not pilot-only: callable by anyone, but it only closes runs whose lease is free, and the page uses it without presence. Folded: RG-3.1 states no `run`, `grant`, `revoke`; T-4 asserts the calls made.

### [MAJOR] F-5: records without `cause` or `code`
- Axis: Regressions. Source: `pilot.rs` `Outcome::decode` (three keys), ST-44 tests.
- A strict decode would turn old records into `Malformed`. Folded: RG-1.1 lenient fields, matrix row 11, T-1 test.

### [MINOR] F-6: row action width
- "Check live state" is wider than the 110 px action cell. Folded in T-4.

### [MINOR] F-7: 07a wording
- Frame 07a shows "Dismiss", the page has "Send back". Not this story (stale request); left, noted for the frame review.

## Axes without a finding
- Completeness: every AC maps to a rule or task.
- Error cases: recover refused and unreadable outcome have rows (15, 14).

## Recommendation
Proceed to implementation with plan v2. Question for Quentin (non-blocking): A-3.
