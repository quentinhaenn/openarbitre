# ST-223: B.3 Review decisions, verdict freshness and their link to merge (full cycle)

Unit B.3 of stream B. Origin: `decision-diff/` rev 2.5 (RB-V2, V6, RB-L1 to L10, RB-X2 to X4, RB-R10, RB-M4), `cross-review-ab.md` (matrix, Q-B1 to Q-B6), scenarios S2 and S4. Full zones and authorization: full cycle, pilot validation of the plan before any logic.

## Need

The pilot reads decisions but cannot yet judge them: verdicts exist only on the older summary decisions (`diff.review`), and the merge check is injected by the HTTP gate alone, so a merge made by a gesture is not checked against B's facts. The pilot needs a verdict that holds only for what they were shown, a refusal that survives rewrites and removals, and one merge answer on every Anvil path that names what is missing.

## User stories

- US-1: I accept, reject or question one decision, and I am told exactly what that covers.
- US-2: when the code or its evidence changes, my verdict stops applying and I see what changed.
- US-3: my rejection stays owed until I clear it myself, even if the change is split or removed.
- US-4: I ask about a line no decision explains; the question reaches the session that owns the PR, or waits.
- US-5: whatever path asks for the merge, the answer and its reasons are the same.

## Acceptance criteria

| AC | Criterion | Proof |
|---|---|---|
| AC-1 | A verdict is stored with actor, head, review revision, time and the presented snapshot; two verdicts give two records | S2 step 3 |
| AC-2 | A verdict on a head or review revision that is not current is refused and nothing is written | S2-V6 |
| AC-3 | `n <= 6` to `n < 6`: `stale`, with what changed; an unrelated import: still accepted; a zone raised to Full or a new caller with identical code: `stale` | RB-V2, V6, V7, AB-03 |
| AC-4 | Rejected, changed, removed: still owed; split in two, one accepted: the other still owes; report unavailable: still listed; log unreadable: `unknown` | AB-05, 06, 07, S4-V1 to V4 |
| AC-5 | No accept or reject on an unexplained line, in the served actions and in the write | S2 acceptance 3 |
| AC-6 | A request on a decision or on lines survives a restart; a duplicate answer is ignored; an answer for another PR is refused; an answer to an outdated target is history only | AB-08, 10, 11 |
| AC-7 | The matrix of `cross-review-ab.md` is applied by every Anvil path that merges: `prs.merge`, the grant of a gesture and its run by an agent; CLI and MCP read the same rows and cannot merge (`pilot_only`) | AB-12, AB-13, S2-V9 |
| AC-8 | An override lifts only the reasons it names, never a cycle, freshness or rejection reason; it is recorded with the merge | AB-12 |
| AC-9 | An agent (any non-pilot principal) can write no verdict, acknowledgement or override | authorization |
| AC-10 | All of it works on the deterministic profile, with no model | product direction |

## Out of scope

Screens (C.3); delivery of requests to sessions (S-A6); correction requests (A); human authors other than the pilot (RB-L4 names them; one pilot in the MVP); finer correspondence by fragment (CX-02, after the study); merges made on the forge (detected by A).
