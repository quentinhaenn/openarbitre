# Devil's Advocate review: ST-70, Session states as the wireframe lists them

Phase 5 run by the writing session as a separate adversarial pass (the `devil-advocate` skill loaded; its 7 axes and severities followed). It is not an independent reader: the verdict is the author's best attack against the code, to be re-read by Quentin or the reviewer. Code read at `8b3341d`: `crates/cli/src/wiring/{agents,agents_session}.rs` (`deposit`, `caller`, `session_list`, `recs_now`), `crates/agents/src/adapters/claude_code.rs`, `crates/web/ui/src/{model.ts,screens/Sessions.tsx}`, `agents_pilot.rs` `send_back_gesture`.

## Iteration 1 (specs v1, plan v1): PASSE AVEC RÉSERVES

### [MAJOR] F-1 : An unproven caller can put a wait on someone else's session
- **Axe**: Sécurité & intégrité. **Source**: RG-ST70-2.1 ("empty `session` for an unproven caller"); `agents.rs` `deposit` (`("session", ctx.caller.clone().unwrap_or_default())`, `("verified", ...)` as two separate fields); `agents_session.rs` `caller` / `caller_with` (the caller is the *claimed* id, proof checked apart). **Tasks**: T-3.
- **Description**: the `session` field holds the id the caller claims, proven or not; `verified` says whether the token matched. The specs assume an unproven deposit has an empty `session`, so it counts for nobody. It does not: a caller that claims session `a` without its token writes `session = a`, `verified = 0`.
- **Proof**: with the rule as written, such a deposit turns `a` into `waiting_answer`. Display only (INV-ST70-3 holds, nothing is authorized), but it makes the "Waiting for you" filter and the later notification forgeable, and matrix row 10 tests the wrong premise (empty `session`).

### [MAJOR] F-2 : Silent on a long tool run (false positive) is not stated
- **Axe**: Edge cases. **Source**: RG-ST70-3.1; 01_story US-3 ("should be working"); A-1 cost paragraph. **Tasks**: T-2, T-3.
- **Description**: a session that runs one long command (a 40 minute build) writes nothing to its transcript until the command returns, so `active` plus a stale transcript is shown `silent` although it works. The specs call the transcript "the one record of the tool's activity" without stating this case; no matrix row covers it, and the UI line "No sign of life" would be false.
- **Proof**: the transcript is written per message, not per second; the claim in RG-ST70-3.1 is stronger than the source supports.

### [MINOR] F-3 : Time source of the age
- **Axe**: Edge cases. **Source**: RG-ST70-3.1 (age = now minus mtime), `session_list` (`ctx.clock.now()`), CONTRIBUTING "Pinned time `ARBITRE_TEST_NOW`". **Tasks**: T-3.
- **Description**: the clock may be pinned in tests while mtime is the real file time; ages computed across the two are meaningless. Row 11 does not say how the fixture is dated.

### [MINOR] F-4 : Plan effort sum is wrong
- **Axe**: Complétude. **Source**: `04_plan.md` Traceability ("270 min"): tasks sum to 230 (40+30+60+20+60+20).

### [MINOR] F-5 : Name clash with `waiting`
- **Axe**: Cohérence. **Source**: `session_list` already computes `waiting = self.pending_replies(...)` (pushes not yet delivered); `gestures` has a row field `waiting` (who deposited). **Tasks**: T-3.
- **Description**: a third "waiting" in the same function invites a mix-up between undelivered pilot messages and pending asks.

## Axes sans faille détectée
- Complétude: every RG, INV and PROP maps to a task and a matrix row (RG-1.1 T-1; 2.1 T-3; 3.1 T-2/T-3; 4.1 T-5; INV-3 row 12).
- Régressions: add-only fields, `State`, `live`, the cap, `refresh` and the orchestrator untouched; the UI falls back without `shown` (row 14).
- Over/under-engineering: no new variant, port, record or setting; one read per list.
- Cohérence with #212: the only `crates/agents/` file is `adapters/claude_code.rs`, absent from #212's file list (checked with `gh pr view 212`).

## Applied (iteration 2)
- F-1: RG-ST70-2.1 now requires `verified = 1`; matrix row 10 replaced by "claimed id, `verified` 0: no ask" and a test in T-3; plan wrong case added.
- F-2: RG-ST70-3.1 states the false positive and the ceiling; matrix row 11b; arbitration A-1 cost names it; the UI wording is "No sign of activity for N min" (activity in the transcript, not life).
- F-3: T-3 dates the transcript fixture from the context clock (`set_modified` relative to the pinned now).
- F-4: sum corrected to 230. F-5: the new function is named `asks`, the field `ask`; the existing `waiting` is not reused.

Verdict after changes: PASSE AVEC RÉSERVES (reserve: F-2 stays a stated ceiling, decided by A-1 for Quentin).
