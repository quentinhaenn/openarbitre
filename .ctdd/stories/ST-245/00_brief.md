# ST-245: a work item finds its own pull request

Need (rehearsal of 2026-12-23, `docs/rehearsal-r2`): nothing makes a work item name its pull request, except the reviewer's session or the pilot's command line. Without it, the pilot's questions reach nobody, the merge only warns that no cycle was checked, and the work item does not close at the merge. And a question nobody can receive is shown nowhere.

Decided by the orchestrator for the night of 2026-12-23; the rows on the merge gate and the contract wait for the pilot's signature. Nothing is merged before.

## Rules

1. **Found by repository and branch** (ST-223 RG-19). During the round of `agents.session.refresh`, before the questions are routed, a live work item without a review takes the pull request that is open, not from a fork, in the repository of the work item, and whose head branch is the branch Anvil recorded for a session of this work item (current attempt, or last submitter; never a released or lost one).
2. **Never a guess.** Two candidates, a branch shared by sessions of two work items, a pull request another live work item already holds, a list or an origin that cannot be read: nothing is written.
3. **Never replaced.** A review already set, by a session or by the pilot, stays.
4. **No agent decides it.** No new action, no role card changed, no input. The write is the system's, as the session path writes it today: only the field `review`, so the `rev` the pilot has on screen stays valid.
5. **The merge does not depend on the round.** `prs.merge`, `diff.gate` and `diff.override` find the work item by its review, else by rule 1 on the pull request being judged. What cannot be told apart (rule 2) refuses `cycle_refused` when at least one work item is concerned; no work item at all stays the warning `no_work_item`.
6. **A question without an addressee is shown.** Needs you lists each entry of `unrouted`: the pull request, that no work item holds it so no agent will answer, and a link to the question in Review. It leaves the list when it is routed, answered or withdrawn.

## Known effect

Once a pull request is named, a submission needs GitHub to be readable (`precheck_failed` otherwise). This already holds for a pull request named by hand; it now comes earlier.
