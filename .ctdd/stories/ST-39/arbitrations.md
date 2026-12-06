# Arbitrations for Quentin: ST-39 (all answered 2026-12-06, see the end)

The plan holds the recommended option of each entry; a different answer is cheap to apply before phase 6. A-1 to A-4 change code; A-5 and A-6 change a default and the slicing.

## A-1 : What does "conversation archived" mean for a session?
- **Question**: RG-28.2 returns a session only when it is stopped and its conversation archived; RG-28.3 counts an unarchived conversation as unsaved work. The launcher port has no notion of archive.
- **Options**: (a) "stopped, never purged": Claude Code keeps the transcript of a stopped session until someone runs `claude purge`, which OpenArbitre never does; returning a session removes only its private files and marks the record `released`; (b) never recoverable until the tool exposes an archive: every session lands in the question; (c) a pilot action "archive" per session before it can be returned.
- **Recommendation**: (a). It matches what spike S7 measured (`stop` keeps the transcript, `rm` drops the job, `purge` deletes) and nothing destructive is called. Cost: OpenArbitre does not verify the transcript exists; a `ponytail:` names it.

## A-2 : May the pilot's accord remove a copy that has changes?
- **Question**: RG-28.3 says unsaved work is returned only with the pilot's explicit accord. The `Repo` port is frozen and has no force: `worktree_remove` refuses a copy with modified or untracked files.
- **Options**: (a) no: the accord covers `not_proven`, `go_authorized` and `no_rule` only; a dirty copy stays and the pilot cleans it by hand; commits not pushed are safe (the branch is kept when not merged); (b) amend the port (`worktree_remove(..., force)`), a foundation amendment that stops the other lanes, for a case the pilot can do with `git`.
- **Recommendation**: (a). Never losing work is the blocking rule of the story; (b) buys convenience at the cost of the safest property. Revisit if real use shows many dirty leftovers.

## A-3 : Who starts the end of a work item?
- **Question**: "fin(c)" has to be detected: the review merges in the forge without OpenArbitre being asked.
- **Options**: (a) an action `agents.chantier.end`, idempotent, open to any caller, refused while the work item is not ended; the pilot, a session or the interface calls it, and a one-line registration in the refresh loop can follow in a later story; (b) the refresh loop runs it now (a change to `serve/refresh.rs`, a forge read and a release on a timer).
- **Recommendation**: (a). No change to `serve/` (owned by the interface lane), no release on a timer for a first version of a rule whose blocking property is "never lose work"; the question reaches the pilot's stack when someone calls `end`. Cost: until the interface or the loop calls it, the pilot has to ask.

## A-4 : Which go is gated, and what about a hostile agent?
- **Question**: the frame gates a gesture "de portée fusion" (RG-32.2 (b)). ST-33 scopes are `draft`, `preprod`, `merge`, `production`. The deposit's `copy` and `chantier` are written by the agent.
- **Options**: (a) `merge` only; the gate holds for every work item the gesture is tied to (verified depositor's, copy marker's, declared), so omitting the declaration or lying about the copy does not escape it; a session that removes its token from its environment still escapes (threat model excludes it); (b) also `production`; (c) refuse any `merge` gesture from an unverified depositor.
- **Recommendation**: (a). Same as the frame; (b) adds a rule nobody asked for; (c) would also block the pilot's own agents outside OpenArbitre.

## A-5 : Default cycle, roles, and the pilot being gated
- **Question**: the frame lists "need, specifications, devil's advocate, plan, code, review" in RG-32.1 but its own matrix (row 9) has plan validated before the devil's advocate runs. Roles are free text until ST-38b. Launching is refused for the pilot too when the role is outside the current phase.
- **Options**: (a) built-in cycle `story`, `specs`, `plan`, `da`, `code`, `review` with roles `story-writer`; `specificateur`, `architecte`; `planner`; `devil-advocate`; `code`: `skeleton`, `codeur`; `reviewer`; all validated by the pilot; the pilot may set another default or per repository (`cycle-set`); (b) the order of RG-32.1's sentence; (c) exempt the pilot from the role check.
- **Recommendation**: (a). It follows the matrix and this repository's own cycle (plan then challenge). The role check applies to the pilot as RG-32.2 (a) says; a pilot who wants an ad-hoc role amends the phase roles, which is a single action.

## A-6 : Story size and slicing
- **Question**: the plan sums to 640 min (human scale) against 419 in the frame (+53%): forge and Docker injection, the merge gate in `grant` and in the executor take, the real `is_ancestor`, the `released` mark of sessions and the foundation guard were not counted.
- **Options**: (a) one story, three PRs (T-1 to T-4 pure and adapters; T-5, T-6 store, actions, gates; T-7 to T-9 cleanup, end to end, docs); (b) split into ST-39a (cycle: T-1, T-5, T-6) and ST-39b (cleanup: T-2, T-3, T-4, T-7, T-8).
- **Recommendation**: (a). Estimates are divided by at least 3 for agents; the three PRs are the review guard. The halves share only the chantier record and the launch lock. If ST-52 only needs the cycle half, (b) lets it start earlier.

## Minor points (grouped, defaults taken)
- Phase store contract for ST-52 (PL-16): one record `agents/chantier/<name>` with `phases`, `history`, `review`, `end`, `alert`, `freed` (layout in `03_archi.md`), read through `agents.chantier.show` or `Chantier::decode`; add-only fields. ST-52's owner confirms before PR 3 merges.
- A work item with no record (created before this story) is not enforced and shown "no cycle".
- `agents.chantier.abandon` (pilot only) is added: RG-28.6 speaks of abandoned work items and a review that never merges has no other end.
- Rule (e) added to the copy default: a copy with a live session attached is never returned.
- `show` and `list` never call the forge; only `end` does.
- Decision items `ph-…` and the end question `cl-…` are plain items closed by their own actions; the foundation guard refuses `item.done/reopen/choose` on them (one condition in `arbitre_pilot.rs`).
- Untracked-only copies rely on git's refusal to remove them; ignored files (build output) go with a clean copy.
- The local branch of a squash-merged copy stays; OpenArbitre never fetches (a review head missing locally leaves the copy in the question).
- ST-42 is still changing `crates/agents/` and `crates/memory/`: implementation starts after it merges, with a rebase before T-1.
- Mutation testing stays suspended; the catch-up includes `chantier.rs` and `resource.rs`.

## Quentin's answers (2026-12-06)

- **A-2 to A-6**: accepted as recommended (option a each).
- **A-1**: amended. A returned session is stopped; OpenArbitre does not purge its conversation and leaves it to Claude Code's own retention. The conversation stays recoverable for a while after the merge, then disappears on its own. Carried into `02_specs.md` (RG-ST39-4.2) and `04_plan.md` (T-7, `session` kind); `03_archi.md` needs no change (it never named an archive): "stopped, never purged by OpenArbitre; Claude Code's retention applies".
