# ST-134 RG-134-3: a session's work item is the one it was started for (2026-12-22)

Range: branch `fix/name-only-actions`, on top of `fix/gesture-item-identity` (#618) and `fix/close-merged-identity` (#605).

Round 1, independent Opus review by reading (it ran no test). **Verdict: merge after fixes.**

| Finding | Answer |
|---|---|
| The epic check of a launch read the caller's project, not the one the launch lands in | fixed: `epics_in` with the scope of the launch's repository; `a_launch_waits_for_the_epic_of_the_project_it_lands_in_whoever_asks` |
| The contract section said "no right is gained", which is false once a repository leaves its project | rewritten: the wider right is stated, and what memory does |
| `copy_prefix` accepted any path that contains `worktrees/p-<hash>` | the exact shape of `scoped_copy_path` only, next to it |
| Four paths filed as displays act: the pilot's `resume`, the note's recipient, the launch gate, the deletion of a failed launch's record | fixed here, one test each |
| `same_item` was not symmetric | the two keys are compared; `the_same_work_item_holds_both_ways` |
| No test on `declare-ended` | `declaring_a_session_ended_looks_at_its_own_work_item` |
| `session_item_key` copied `key_of` | it calls it |

After the review, the displays and the launch cap moved here too, so that the pilot sees what the actions do: `mine_of`, the sheet proposal, `lost_by_launch`, `cap_count`, `agents.session.list`. `is_of` and `SessionRow.chantier_key` are deleted. The push key `changes` has no test of its own.

Round 2, on the fixes: not run yet.
