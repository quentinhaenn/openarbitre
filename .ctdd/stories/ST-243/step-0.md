# ST-243, step 0 - A copy of a store touches nothing real

Full cycle, size S to M. **Waits for the pilot's go: no product code yet. The red tests are written and formatted; they were neither compiled nor run.**

## Need

A copy of a store holds the original's sessions, and Anvil acts on them as if they were its own. Serving the copy is enough: its background work stops them, and resumes them with the messages that were waiting. The daily backup, `<store>.<YYYY-MM-DD>.bak`, is such a copy, in the store's own folder. A sandbox made from a copy adds simulated presence, so the pilot's gestures pass without Touch ID.

## What a copy can do today

Tried on throwaway stores, release build, a stub for `claude` (`01_story.md`, E-14 to E-22, and E-23, E-24 below).

| From the copy | On what belongs to the original | After this step |
|---|---|---|
| background work of `serve` | stops idle sessions of ended items; delivers waiting messages (stop, then resume) | nothing sent or stopped; the message stays `pending` in the copy |
| the same from a dated `.bak` in the store's folder, or a copy renamed there; served, or by the one command `agents session refresh` (E-23) | the session resumed with its waiting message | the `.bak`: refused `store_is_backup`, by every command; the renamed copy: nothing sent |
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

**E-23.** Store of five sessions, one message waiting. `agents session refresh` on `anvil.db.2026-12-21.bak`, then on `renamed.db`, both in the store's folder: each time the stub got `--resume fk1` with the message. `serve` on another dated `.bak` for 40 s: the same, and a backup of the backup was written. **E-24.** Five kinds launched on a store reached through a link: the five working copies resolve inside its `worktrees` folder.

## Rules

- **R-1** A store acts only on the sessions it started. The launch records the path of the store file, links resolved, in the session (`store`), and it must be the path of the store in use. A session that has no such field, started before this step, is judged by its folder: its working copy must lie in the data folder of the store, both paths resolved. Otherwise a caller gets `session_not_here`, and the background work passes over it without a write.
- **R-2** A sandbox starts nothing: no session, whatever asks for it (launch, orchestrator, setup, triage, the machine's next phase); no gesture; no hook. `sandbox_no_write`, before any write.
- **R-3** A sandbox enrols no key.
- **R-4** The platform's default store is never a sandbox, whatever lies beside it.
- **R-5** `docs/journeys/README.md` no longer advises a copy of the real store.
- **R-6** No command opens a file Anvil named as a backup: a name that ends in `.<YYYY-MM-DD>.bak` with a real date, links resolved, is refused `store_is_backup` where every command chooses its store. `serve` alone would not be enough: one command line call delivers the messages too. The file is not opened, so it stays intact.

## Contract, to sign

| Element | Before | After |
|---|---|---|
| New refusal `session_not_here` | none | `agents.session.stop` and `.resume` on a session that another store file started |
| New refusal `store_is_backup` | a dated `.bak` opens like any store | every command, `serve` and `mcp` included, when the chosen store is a dated `.bak`. To read one: copy it under another name, in another folder |
| New stored field `store` on a session | none | written at launch, in no output |
| `sandbox_no_write` | GitHub, Google and paid analysis | also what R-2 and R-3 list |

## Where each kind of session has its working copy

The question: would R-1 refuse "Stop session" on a real session of the pilot?

| Kind | Working copy | How it was checked |
|---|---|---|
| launched by hand, story draft, inbox triage, orchestrator, project setup | `<data>/worktrees/p-<hash>/<item>/<session>` | tried: all five inside, with the store reached through a link (E-24) |
| the machine's next phase, `agents.reconcile`'s owed launch | the same | read: `launch_machine` ends in `launch_of`, like the five above; `launch_of` is the only code that writes `copy` |
| launched while the caller sits in the main checkout or in another session's copy | the same: `repo` says what to cut, not where | read |
| adopted by name (`reconcile`), or attached by hand | unchanged: both write `tool_ref`, never `copy` | read |
| a session no project was declared for | `<data>/worktrees/<item>/<session>`, no `p-` folder | read |
| started before projects were separated (ST-134) | the same, no `p-` folder. ST-134 changed that path only; it adds no external session | read |
| external sessions (ST-241) | none: an access is a record of another kind, with nothing to stop or resume | read on its branch |
| results a session waits for (ST-224) | no change to the session record | read on its branch |
| a Claude session the pilot starts alone | not in the store: Anvil cannot stop it today either | read |

What could still be outside: a session started before the data folder was moved or renamed. By the rebrand plan of 2026-12-12 the old folder was deleted, not moved. **The real store was not read**: before the deployment, count its live sessions whose working copy lies outside `<data>/worktrees`, on a copy of the fresh backup placed elsewhere. More than zero stops the deployment.

## Backup and restore

- **Runbook** (`docs/decisions/ST-197-work-state-in-store.md`): unchanged. The `.bak` is copied to `anvil.db` with `cp`, and the store has its own path again, so R-1 holds. By reading, with a guard test; not rehearsed.
- **Drill** (`restore_drill.py`): run on a dated `.bak` of a throwaway store, with a stand-in for the binary that refuses every dated `.bak`: passed. It opens `work.db`, `anvil.db` and `second.bak`, which has no date.
- **Cutover script**: reads the dated file with `cp` and `sqlite3`, never with the binary. By reading; not run.
- **`serve`'s daily backup** copies the open store, it does not open the `.bak`.

**A copy renamed by hand in the same folder: closed by R-1**, thanks to the field `store`, for every session started after this step. For a session started before, it is only named here: such a copy still acts on it. One served store per folder was considered and set aside: a command line call needs no server, so it would not stop E-23. The field costs one value written at launch; renaming the pilot's own store file would cut it from the sessions it had started.

## Plan

- **T-1** R-1: `store` written in `reserve`; one helper on the session record, read where the tool is stopped or resumed: `stop_live` (`agents_session.rs`), `session_resume` and `deliver` (`agents_wake.rs`), `drop_old` (`agents_setup.rs`), and the `Compose` release (`agents_end.rs`). `data_dir` gives the folder.
- **T-2** R-2: one check at the head of `launch_of` (`agents_session.rs`), the point every launch goes through; three names added to the list in `call::execute`.
- **T-3** R-3 in `enrol` and the `enrol` challenge (`serve/presence.rs`); R-4 in `is_sandbox` (`sandbox.rs`).
- **T-4** R-6 in `store::selected`, with the date rule of `backup.rs` (`date_in`, made to work without the store's name).
- **T-5** R-5, and the `sandbox` lines of the glossary.

Watch: tests that run in process give sessions made-up copies (`/copy`, for instance). R-1 will refuse them, and their fixtures need a folder of their own. How many was not counted; it is what decides between S and M.

## Red tests

| Rule | Test | Today, by the experiments or by reading |
|---|---|---|
| R-1 | `agents_wake.rs`, `delivers_none_of_the_originals_messages_and_the_original_still_does` | red: the copy resumes `fk1` |
| R-1 | same file, `neither_resumes_nor_stops_a_session_of_the_original` | red: both accepted |
| R-1 | same file, `a_store_reached_through_a_link_still_owns_its_sessions` | **green**: it guards against comparing paths without resolving them |
| R-1 | same file, `a_renamed_copy_in_the_same_folder_acts_on_no_session` | red (E-23) |
| R-1 | same file, `a_session_with_no_recorded_store_is_judged_by_its_folder` | **green**: guards the sessions already running |
| R-1 | `agents_triage_tests.rs`, `every_kind_of_session_lives_in_the_stores_folder_and_can_be_stopped` | **green**: guards "Stop session" for the five kinds |
| R-6 | `agents_wake.rs`, `a_dated_backup_is_opened_by_no_command` | red (E-23) |
| R-6 | `store.rs`, `a_dated_backup_is_refused_and_other_names_are_not` | red |
| R-6 | `agents_wake.rs`, `a_backup_put_back_over_the_store_acts_on_its_sessions_again` | **green**: guards the restore |
| R-2 | `agents_wake.rs`, `a_sandbox_launches_nothing_and_leaves_the_clone_as_it_was` | red: launched |
| R-2 | `call_tests.rs`, `gestures_and_hooks_in_a_sandbox_answer_sandbox_no_write` | red: not in the list |
| R-3 | `sandbox.rs`, `a_sandbox_enrols_no_key_even_with_its_window_open` | red: a challenge is given |
| R-4 | same file, `the_default_store_is_never_a_sandbox` | red: a secret is given |

Not covered by a red test: the background stop of ended items and `drop_old` (same helper as `stop_live` or a second call to it), the `Compose` release (no docker in these tests), launches other than `agents.session.launch`. T-1 and T-2 add an in-process test for each with its code.

## Limits

- A program written to get round this can edit the store, or call `claude` and `git` itself.
- A store file moved or renamed loses its hold on the sessions it had started; put back at its old path, it has it again. Two stores at the same path, one after the other, are the same store for R-1: that is what makes the restore work.
- Until this is in: no copy of the real store is served, by hand or as a sandbox. No command at all is given a `.bak`.
