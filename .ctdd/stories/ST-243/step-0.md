# ST-243, step 0 - A store acts only at its own place

Full cycle, size M. **Waits for the pilot's go: no product code yet. The red tests are written and formatted; they were neither compiled nor run.**

## Need

A copy of a store holds the original's sessions, approvals and keys, and Anvil acts on them as if they were its own. Opening the copy is enough: no click, no Touch ID. The daily backup `<store>.<YYYY-MM-DD>.bak` is such a copy, in the store's own folder.

The first version of this step closed the call sites one by one. An independent review found five more. This version has one rule at the door.

## What a copy does today

Tried on throwaway stores with the release build and a stub for `claude`, except where marked.

| From a copy | On what belongs to the original |
|---|---|
| `serve`, with no request, or the one command `agents session refresh` | stops idle sessions of ended items; resumes a session with its waiting message. Same from a dated `.bak`, or a copy renamed in the same folder |
| `agents.session.stop`, `.resume`, `.launch` | accepted; a launch cuts a branch and a worktree in the real clone |
| `agents.gesture.run`, on a command approved in the original and not yet run | run from the copy with no Touch ID, **then run again in the original** |
| abandoning a work item from a copy renamed in the same folder | the private files of the original's session are deleted. Its working copy was kept in the trial; by reading, a clean one is removed |
| a sandbox made from a copy | all of the above, approvals included, with simulated presence; and **a real shell** in the original's repositories (`/api/terminal/open`) |
| the background `reconcile`, by reading | launches an agent the original still owed; removes the working copy of a launch cut short |

## Rules

- **R-1 A store has a place.** Beside the store file, `<store file>.home` records its path, links resolved, and the disk's number of that `.home` file itself. The store is **at its place** when both are true now; otherwise it is a **copy**.
- **R-2 A copy only reads.** Every writing action is refused with `store_is_copy`, whoever asks; the message gives the path and what to do. Its background work does not start, no daily backup is made, no terminal opens, no key is enrolled.
- **R-3 The place is written in two cases only:** by Anvil when it creates a new store; by the pilot, who takes a store over (R-4). Never on opening an existing one.
- **R-4 Taking over** is one action of the page, `anvil.store.adopt`, reserved to the pilot: Touch ID, with a key the store already holds. The page says first what the store is, that the other one must no longer be used, and what will happen: sessions whose working copy is not under this folder's `worktrees` are marked released, without touching them; approvals not yet used are cancelled. Refused in a sandbox (`sandbox_no_write`), and when another store of the same folder is at its place (`store_is_copy`): they would share `worktrees`, `sessions` and `exec`.
- **R-5** The platform's default store is never a sandbox, whatever lies beside it.
- **R-6** `docs/journeys/README.md` no longer advises a copy of the real store.

## Questions, one by one

| Question | Answer |
|---|---|
| **Where is the check, so that a new action cannot forget it?** | In `call::execute`, before the input is read. The command line, MCP, the page and the background work all go through it. It reads the `mutating` flag every action must declare. A second lock, in case a flag is wrong: a copy is opened with SQLite's `query_only`, so a write fails. A test goes through the whole catalogue. **What it does not catch:** a reading action that acts outside without writing. One is known, `agents.setup.show`, which releases an old session (`drop_old`): it is corrected here |
| **First opening after the update** | The real store has no `.home`, and neither has a copy. Neither takes the place: both only read until the pilot's touch. **Cost: one Touch ID after the deployment. Until it, agents already running are refused when they write**, so it is done at once, by the pilot, as a step of the deployment |
| **Reached through a link** | At its place: both paths are resolved |
| **Restore by `cp` to the same path** | At its place, no touch: `.home` stays beside the file put back |
| **Moved on purpose** | Only reads until the take-over. Moved back, it acts again with no touch |
| **Another Mac, or the whole folder put back by a copy** | Only reads, even at the same path: a copied `.home` has another number on the disk. Then the take-over |
| **A sandbox made from a copy** | Only reads, and cannot be taken over: its presence is simulated. An empty sandbox is a store of its own, at its place, and keeps all it can do today |
| **Notices marked as read** | Shown on each command, never marked: they stay unread for the original |
| **Daily backup** | None from a copy; the original's is unchanged. A `.bak` can be opened to be read. SQLite may leave a `-wal` file beside it |
| **Tests** | Stores made by `anvil` or by `crate::store::open` get their place on creation. 28 test files also open one with `SqliteStore::open`; those that create it that way need a line in the shared helper `populate` or their own. How many was not counted |

The files side of R-1 was tried with a model of the rule on this Mac (APFS), 15 cases, all as written above: no `.home`; take-over; linked folder; linked file; dated backup; renamed copy; copy one folder up; whole folder by `cp -Rp`, by `cp -cR`, by `ditto`; restore by `cp`; folder moved; folder put back by copy; folder moved back; file replaced by rename. The model is not the product's code. Another disk format was not tried.

## Contract, to sign

| Element | Before | After |
|---|---|---|
| New refusal `store_is_copy` | none | every writing action, the terminal, the enrolment of a key and `anvil.store.adopt`, as in R-2 and R-4 |
| New action `anvil.store.adopt` (`pilot_only`, mutating) | none | takes the open store over: `{path, released, cancelled}`. The only write accepted on a copy |
| New file `<store file>.home` | none | the place of a store |
| `GET /api/presence` | | adds `copy: true` or `false`, for the page's line "This is a copy: it only reads" |

Dropped from the first version: `session_not_here`, `store_is_backup`, a sandbox that starts nothing, and the count on the real store before the deployment. "Stop session" cannot be refused on a store at its place.

## Plan

- **T-1** `store.rs`: write `.home` on creation, before the store file; `at_home(path)`; `query_only` on a copy (`anvil-sqlite`).
- **T-2** `call::execute`: the check. `signals::show_and_mark` shows only. `drop_old` does nothing on a copy.
- **T-3** `serve`: background work and backup look at `at_home` at each turn, so a take-over needs no restart; the terminal and the enrolment refuse; `copy` in the presence state.
- **T-4** `anvil.store.adopt`, and its place on the page.
- **T-5** R-5 in `is_sandbox`; R-6 (done in this branch); the deployment and restore runbooks: one line each.

## Red tests

| Rule | Test | Today |
|---|---|---|
| R-2 | `call_tests.rs`, `every_writing_action_of_the_catalogue_is_refused_on_a_copy` | red |
| R-1, R-2 | `agents_wake.rs`, `only_reads_wherever_it_lies`: another folder, dated `.bak`, renamed, one folder up; then the original still acts | red |
| R-1, R-2 | same file, `a_sandbox_made_from_a_store_only_reads`, `a_folder_copied_whole_only_reads` | red |
| R-3 | same file, `a_store_with_no_recorded_place_only_reads` | red |
| R-1 | same file, `a_store_reached_through_a_link_still_acts`, `a_backup_put_back_over_the_store_acts_again` | **green**: guards |
| R-2, R-4 | `sandbox.rs`, `a_sandbox_made_from_a_store_cannot_act_with_its_window_open` | red |
| R-5 | same file, `the_default_store_is_never_a_sandbox` | red |

Written with the code: a take-over that succeeds (it needs a key in the test, so it is in process), what it releases and cancels, `drop_old`, the background work and the backup.

## Limits

- Any program of the pilot's Unix user can write a `.home` file, edit the store, or call `claude` and `git` itself.
- A store with no key and no `.home` cannot be taken over: only throwaway stores are in that case.
- After a take-over, nothing tells the other store: if it is still at its own place, both act. The page says so before the touch.
- `anvil calendar connect`, `disconnect` and `serve install` are not actions and do not meet the check: a copy can still change the calendar's keychain entry, or install itself as the service, which then only reads.
- An older `anvil` ignores `.home` and acts as today.
- **Until this is in:** no `anvil` command on a `.bak` or a copy.
