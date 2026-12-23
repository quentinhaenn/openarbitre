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

Round 2, same reviewer, by reading, on `65e61889`. **Verdict: merge after fixes.** Round 1 is closed; nothing loosened elsewhere; `agents.session.list` reveals nothing new.

| Finding | Answer |
|---|---|
| The epic fix of round 1 let a launch start when its wait is on another project's story, or in a legacy epic with two projects | fixed: every epic is read, the waits are those of the launch's project, each story is looked up where it is declared; `a_story_waits_for_the_story_of_another_project_until_it_ends`, `a_legacy_epic_still_holds_its_stories_with_two_projects` |
| "What the pilot sees" was wrong on the Work page, more so when both projects hold the name | text corrected; the page itself is a follow-up |
| Two sentences on merges and on stopped sessions | corrected |

Round 3, same reviewer, by reading: these answers and the field `project` on each row of `agents.session.list` (asked by the pilot). **Verdict: go.** Two low findings, left as they are: the refusal of a launch that waits on another project's story does not name that project; the lookup of such a story has no fallback for a legacy epic, so it refuses. A wait on a story nobody declared is ignored, as specified.

Older than this change, left as they are: reopening a phase of a work item also clears the merge go of another project's gesture that declares the same name (it only removes a go); `returned_ids` looks a work item up by its bare name, so a session can be shown as ended without a return; the agent panel picks a live session by name alone (`agentPanel.ts`).
