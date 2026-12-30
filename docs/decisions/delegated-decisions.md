# Decision: a work item can decide its own intermediate phases

- Date: 2026-12-30 · Story ST-252 · Decided by the delegated orchestrator, inside the pilot's mandate of the same day ("delegated intermediate validations must be explicit, traceable, compatible with the authority contracts"). Contract: [`ST-252.md`](../contract/ST-252.md).

## Problem

Each phase of a cycle waited for the pilot. ST-248 needed four copy-pastes and a presence at each step. The wanted shape is one substantial validation before the autonomous work, then one reception.

## Decision

1. **The pilot delegates one work item**, by an explicit, revocable gesture (`agents.chantier.delegate`, `pilot_only`). Nothing else turns it on: no setting, no cycle, no project default.
2. **A session gives a verdict, the system decides.** The verdict is an input of the hand-over; the decision is a separate entry, written by `system`, from a closed table. It is never written as the pilot's.
3. **The proof does not come from the session.** The sealed tests are run by Anvil at the `code` hand-over, in the session's copy: all must pass, the copy must be clean, the seal intact. `skeleton` must seal something. A run that ended well proves nothing.
4. **The sheet and the last phase stay the pilot's.** The system neither validates nor reopens a sheet, so no session can lower the bar it is judged by. The challenge may tighten the sheet; removing a rule goes back to the pilot.
5. **Bounded.** Three returns to one phase since the last pilot decision, two continuations of one session. Beyond, the item waits for the pilot and says why.

This amends INV-A2 (ST-208): a phase gated by the pilot becomes `validated` by a pilot event, or by a system decision under a live delegation that the pilot granted on that item.

## Refused

- **Validating on the exit of a session.** A finished run is not a proof.
- **A session that validates itself.** It would hold the pilot's authority; the table and the author `system` keep the two apart.
- **A project-wide or permanent delegation.** One item is the smallest grant that serves the need.
- **A second state machine.** Delegation is one row in the existing table and one step after the existing hand-over.

## Known limits

- The review is another session's judgment, on the same provider unless the pilot declares otherwise. It is independent of the coder, not infallible: the last phase is the pilot's for that reason.
- A cycle without a `skeleton` phase has no sealed proof, so it keeps waiting for the pilot at each phase.
- Opening the pull request stays outside: the pilot receives a branch.
