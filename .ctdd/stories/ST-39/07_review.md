# Review: ST-39 (PR 1 to PR 3, T-1 to T-9)

Phase 8: the `reviewer` and `ponytail:ponytail-review` skills were invoked on the diff `origin/main..st-39/pr3`. Both returned instructions only; their axes and formats were applied by hand. PR 1 is `d0247e5`, PR 2 `04ae228`, PR 3 the branch head (stacked, local branches `st-39/story`, `st-39/pr2`, `st-39/pr3`).

## Verdict: APPROVED, with the gaps below named

## Conformity
| Rule | Status | Notes |
|---|---|---|
| RG-ST39-1.1 to 1.3, INV-ST39-1, 2, PROP-ST39-1 | covered | rows 1, 5 to 8 (store level), proptest over submit, validate, resume, reopen, amend |
| RG-ST39-1.4, INV-ST39-3 | covered | rows 2 to 4, 25, 71, 74; through the binary (launch refused, nothing left) and store |
| RG-ST39-1.5 to 1.8, INV-ST39-5, 6 | covered | rows 9 to 22, 24; a real session hands over through the binary (rows 9, 11, 12) |
| RG-ST39-1.9, 1.11, INV-ST39-16 | covered | rows 24, 34, 35, 72; lock held by a test process blocks `end` (row 76 in spirit) |
| RG-ST39-1.10, INV-ST39-15 | covered | row 23 (`ph-`, `cl-` guard) |
| RG-ST39-2.1, 2.2, INV-ST39-4, 7 | covered | rows 28 to 33, 69, 70; go and the take-time gate |
| RG-ST39-2.3, 2.4, PROP-ST39-3 | covered | rows 36 to 41, 73 |
| RG-ST39-3.x, INV-ST39-8, 13, 14 | covered | rows 42 to 44, 66, 67; `resources` |
| RG-ST39-4.1 to 4.6, INV-ST39-9 to 11, PROP-ST39-2, 4, 5, 7 | covered | truth table, real git (squash, untracked, unpushed, push between), accord split |
| RG-ST39-4.7, INV-ST39-12 | covered at rule level | V1 kinds carry one marker: row 65 and 78 only with the fake kind (`resource.rs` tests) |
| Row 27 (two first launches), PROP-ST39-5 (two `end`) | covered | two real processes each |

## Gaps (not hidden)
- **Release order** compose, copy, session is not asserted: swapping copy and session survives the tests (no recorded call log across the three ports). The order matters for Compose only (stop before the files go); that one is a plain array in `Agents::pass`.
- **R-2** (`docker compose -p <name> down` without its file) is an `#[ignore]` test that was **not run**: the Docker daemon was off. Until it passes, an unresolved project stays `kept(unreadable)`.
- Row 63 (branch survives with the commit) and row 50 (R-1) pass with real git: R-1 holds, git refuses an untracked-only copy.
- A forge read per copy at the verdict (quota ceiling), `resources` does not apply the shared rule (single marker), `end` holds the lock while Docker runs.
- Release of a session removes `<data>/sessions/<id>` and marks the record; it does not call the tool's `rm`/`purge` (A-1 as answered).

## Findings applied
- Reviewer: `Env::copies` also listed session copies still on disk after git removed the worktree (the simulator keeps the directory): a second `end` tried to remove it again and a real git would have kept it forever as `changes`. Only worktrees git lists under the work item's directory count now. Test row 61.
- Reviewer: comparing the gesture's and the session's `copy` with the listed path as text fails on `/var` against `/private/var`: `same_path` (canonical, in `resource.rs`) is used.
- Reviewer: the ids of phase decisions could collide when an amended cycle reuses a phase name: the id includes the number of hand-overs (`Decision::seq`).
- Reviewer: a first-launch refusal must leave no record: the record is written in the same batch as the session record, `undo` deletes it only when no other session holds it.
- Ponytail: `with_docker`/`with_data` are `#[cfg(test)]`; `Rec` fields opened only where the new files read them; no trait with one implementation (`Kind` has three kinds and a test one); no new dependency. The wiring is split into `agents_chantier.rs` and `agents_end.rs` (the plan had one file) to stay readable. net: 0 lines worth cutting beyond the above.

## Wrong cases tried
Per behaviour, each broken once, the named test fails (listed in the PR bodies): 8 in T-1, 2 in T-4, 3 in T-3, 14 in T-2, 15 in T-5/T-6 (the 16th, the released session in the cap count, survived until the binary test of T-8), 17 in T-7, 6 in T-8. Survivors left: the release order only.

## Mutation catch-up (suspended this sprint)
Files to mutate: `crates/agents/src/{chantier,resource}.rs`, `crates/agents/src/adapters/docker.rs`, `crates/sources/src/git.rs` (`ancestor`), `crates/cli/src/wiring/{agents_chantier,agents_end}.rs` and the edits to `agents_session.rs` (`launch_gate`, `undo`, `released`), `agents_pilot.rs`, `agents_exec.rs`, `arbitre_pilot.rs` (`guard`).
