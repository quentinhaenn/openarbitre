# ST-243, step 0 - A copy of a store touches nothing real

Full cycle, size S to M. **Waits for the pilot's go: no product code yet. The red tests are written and formatted; they were neither compiled nor run.**

## Need

A copy of a store holds the original's sessions, and Anvil acts on them as if they were its own. Serving the copy is enough: its background work stops them, and resumes them with the messages that were waiting. A sandbox made from a copy adds simulated presence, so the pilot's gestures pass without Touch ID.

## What a copy can do today

Tried on throwaway stores, release build, a stub for `claude` (`01_story.md`, E-14 to E-22).

| From the copy | On what belongs to the original | After this step |
|---|---|---|
| background work of `serve` | stops idle sessions of ended items; delivers waiting messages (stop, then resume) | nothing sent or stopped; the message stays `pending` in the copy |
| `agents.session.stop`, `.resume` | accepted | refused `session_not_here` |
| `agents.session.send` | queued, then delivered by the background work | queued in the copy, never delivered |
| `agents.gesture.run` | a gesture waiting in the original is approved on the copy, and run | refused in a sandbox, `sandbox_no_write`. A copy made by hand has the pilot's keys: approving there takes his Touch ID |
| `agents.exec.recover` | marks the original's running command as lost, **in the copy only**; the command goes on | unchanged |
| `agents.gesture.interrupt` | `gesture_not_running`, because of the line above | refused in a sandbox, `sandbox_no_write` |
| `agents.session.launch` | a new branch and worktree in the real clone, and a real `claude` | refused in a sandbox, `sandbox_no_write`, before anything is written. From a copy made by hand: unchanged, as from any store |
| `diff.hook.install` | the hook of the real clone | refused in a sandbox, `sandbox_no_write`. From any other store: unchanged (step 2) |
| ending a work item | the working copies stay; by reading, `docker compose down` goes by session id and would reach the original's containers | skipped for a session that is not here |
| a key enrolled from the simulated window, then the marker deleted (by reading) | an ordinary store with a key of one's own | enrolment refused in a sandbox, `sandbox_no_write` |

**What a sandbox made from a copy can still do:** read everything the original held, its messages and knowledge included; change and approve anything in its own records; compile and verify laws in a repository, as any store can.

## Rules

- **R-1** A store acts on a session only when the session's working copy lies in the store's own data folder, both paths resolved. Otherwise a caller gets `session_not_here`, and the background work passes over it without a write.
- **R-2** A sandbox starts nothing: no session, whatever asks for it (launch, orchestrator, setup, triage, the machine's next phase); no gesture; no hook. `sandbox_no_write`, before any write.
- **R-3** A sandbox enrols no key.
- **R-4** The platform's default store is never a sandbox, whatever lies beside it.
- **R-5** `docs/journeys/README.md` no longer advises a copy of the real store.

## Contract, to sign

| Element | Before | After |
|---|---|---|
| New refusal `session_not_here` | none | `agents.session.stop` and `.resume` on a session whose working copy is outside the store's folder |
| `sandbox_no_write` | GitHub, Google and paid analysis | also what R-2 and R-3 list |

## Plan

- **T-1** R-1: one helper on the session record, read where the tool is stopped or resumed: `stop_live` (`agents_session.rs`), `session_resume` and `deliver` (`agents_wake.rs`), `drop_old` (`agents_setup.rs`), and the `Compose` release (`agents_end.rs`). `data_dir` gives the folder.
- **T-2** R-2: one check at the head of `launch_of` (`agents_session.rs`), the point every launch goes through; three names added to the list in `call::execute`.
- **T-3** R-3 in `enrol` and the `enrol` challenge (`serve/presence.rs`); R-4 in `is_sandbox` (`sandbox.rs`).
- **T-4** R-5, and the `sandbox` lines of the glossary.

Watch: tests that run in process give sessions made-up copies (`/copy`, for instance). R-1 will refuse them, and their fixtures need a folder of their own. How many was not counted; it is what decides between S and M.

## Red tests

| Rule | Test | Today, by the experiments or by reading |
|---|---|---|
| R-1 | `agents_wake.rs`, `delivers_none_of_the_originals_messages_and_the_original_still_does` | red: the copy resumes `fk1` |
| R-1 | same file, `neither_resumes_nor_stops_a_session_of_the_original` | red: both accepted |
| R-1 | same file, `a_store_reached_through_a_link_still_owns_its_sessions` | **green**: it guards against comparing paths without resolving them |
| R-2 | same file, `a_sandbox_launches_nothing_and_leaves_the_clone_as_it_was` | red: launched |
| R-2 | `call_tests.rs`, `gestures_and_hooks_in_a_sandbox_answer_sandbox_no_write` | red: not in the list |
| R-3 | `sandbox.rs`, `a_sandbox_enrols_no_key_even_with_its_window_open` | red: a challenge is given |
| R-4 | same file, `the_default_store_is_never_a_sandbox` | red: a secret is given |

Not covered by a red test: the background stop of ended items and `drop_old` (same helper as `stop_live` or a second call to it), the `Compose` release (no docker in these tests), launches other than `agents.session.launch`. T-1 and T-2 add an in-process test for each with its code.

## Limits

- A program written to get round this can edit the store, or call `claude` and `git` itself.
- A data folder moved to another path loses its hold on the sessions it had started; put back at its old path, it has it again.
- Until this is in: no copy of the real store is served, by hand or as a sandbox. The same holds for a backup opened beside the running service.
