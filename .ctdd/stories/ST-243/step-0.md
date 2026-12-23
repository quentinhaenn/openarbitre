# ST-243, step 0 - A store acts only at its own place

Full cycle, size M to L; it ships whole, since the real store needs the take-over to act again. **Built, and signed by the pilot on 2026-12-23: rules, contract rows, and the change to the frozen `conformance.rs`.** The rest of ST-243 (one authorisation model) stays a proposal.

## Need

A copy of a store holds the original's sessions, approvals and keys, and Anvil acts on them as if they were its own. Opening the copy is enough: no click, no Touch ID. The daily backup `<store>.<YYYY-MM-DD>.bak` is such a copy, in the store's own folder.

The first version of this step closed the call sites one by one. An independent review found five more. This version has one rule at the door. The same reviewer read it twice: the rule holds. The corrections of the second reading, `owned` first among them, are folded in and were not read again.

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

- **R-1 A store has a place.** `<store file>.home` lies beside the store file, links resolved. It records four things: the path of the store file; the disk's number of the `.home` file itself; the store's own random number (its `device`, which every copy keeps); and whether a Touch ID key was ever enrolled (`owned`). The store is **at its place** when the first three are true now. Otherwise, `.home` absent or unreadable included, it is a **copy**.
- **R-2 A copy only reads.** Every writing action is refused with `store_is_copy`, whoever asks; the message gives the path and what to do. No background work, no daily backup, no terminal, no key enrolled or removed. `serve install` puts the page files in place, so that the copy can be served and taken over, then refuses `store_is_copy` before the plist and any `launchctl` call, exit code non-zero; the message gives the next step (start `anvil serve`, take it over from the page). *Changed after the review of 2026-12-23, signed by the pilot on 2026-12-23.*
- **R-3 `.home` is written in three cases only:**
  - Anvil creates a store (the file is absent or empty): always, over any `.home` left there, `owned` false.
  - The first key is enrolled: the key first, then `owned` true. Cut short between the two, the store still counts as owned, since it holds a key record; `owned` is repaired at the next opening at its place.
  - The pilot takes a store over: `owned` true.

  A creation cut short needs no case of its own: `.home` is written and synced inside the creation transaction, before its commit. A cut leaves no store, and the next opening creates it, over any `.home` left there. A committed store that is not at its place is a copy, even when it holds no write (a backup of a new store).

  Opening any other store never writes it.
- **R-4 Taking over** is one action of the page, `anvil.store.adopt`, reserved to the pilot: Touch ID, with a key the store holds. The page first shows the path, that the other store must no longer be used, and two counts:
  - sessions whose working copy is not under this folder's `worktrees`: marked released, without touching them;
  - approvals not yet used: **always cancelled** by a take-over that changes the place, whether or not a session comes from elsewhere. *Changed after the review of 2026-12-23, signed by the pilot on 2026-12-23.*

  A store already at its place is unchanged: 0 and 0, nothing cancelled.

  Refused in a sandbox (`sandbox_no_write`), on a file named `<store>.<YYYY-MM-DD>.bak`, and when another existing store of the folder is at its place: they would share `worktrees`, `sessions` and `exec`.
- **R-5 New is written, never guessed** (the pilot's third condition). A store is owned if its `.home` says so, **or** if it holds any key record, readable or not. A key is enrolled without a touch only in a store at its place that is not owned. In an owned store where no key can be read, no window opens and no key is enrolled: `presence_unreadable`. The place is checked first, so a copy answers `store_is_copy`. **At this step that closes the page's pilot rights only**: the terminal's writes go on as today until step 3 of the model. Today a key that cannot be read counts as "no key", and anyone may enrol the next one (`enrolled`, `serve/presence.rs`; by reading).
- **R-6** The platform's default store is never a sandbox, whatever lies beside it.
- **R-7** `docs/journeys/README.md` no longer advises a copy of the real store.

## Questions, one by one

| Question | Answer |
|---|---|
| **Where is the check, so that a new action cannot forget it?** | In `call::execute`, before the input is read. The command line, MCP, the page and the background work all go through it. It reads the `mutating` flag every action must declare. A second lock, in case a flag is wrong: once open, a copy is set to SQLite's `query_only`, so a write fails; it is also the only lock of `exec-envelope`. One test goes through every writing action of the catalogue, another tries a direct write. **What it does not catch:** a reading action that acts outside without writing. One is known, `agents.setup.show`, which releases an old session (`drop_old`): it is corrected here |
| **First opening after the update** | The real store has no `.home`, and neither has a copy. Neither takes the place: both only read until the pilot's touch. **Cost: one Touch ID after the deployment, with the two counts of R-4 shown first. Until it, agents already running are refused when they write**, so the pilot does it at once, as a step of the deployment |
| **Reached through a link** | At its place: both paths are resolved |
| **Restore by `cp` to the same path** | At its place, no touch: `.home` stays beside the file put back, and a store's own backup has its number. **A copy put over another store is refused**: the number differs. **A backup from before the first key** comes back closed (`presence_unreadable`): put a later one back |
| **Moved on purpose** | Only reads until the take-over. Moved back, it acts again with no touch |
| **Another Mac, or the whole folder put back by a copy** | Only reads, even at the same path: a copied `.home` has another number on the disk. Then the take-over, **if the key exists on that Mac**: a key kept in iCloud Keychain follows, a key kept in the Chrome profile does not. Without it, the recovery code of the model's step 2 is needed; until then the store there only reads |
| **A sandbox made from a copy** | Only reads, and cannot be taken over: its presence is simulated. An empty sandbox is a store of its own, at its place, and keeps all it can do today |
| **Notices marked as read** | Shown on each command, never marked: they stay unread for the original |
| **Daily backup** | None from a copy; the original's is unchanged. A `.bak` can be opened to be read. Opening it changes the file (SQLite's journal, the search tables), never its records: to keep it intact, read a copy of it |
| **Tests** | `SqliteStore::open` writes the place when it creates a store, so the tests' stores have one without a change. The refusals and `query_only` are in `crate::store`, so a test that opens a store directly can still prepare it. **`conformance.rs` copies its store**: its helper must give the copy a place. Otherwise check 5 fails, and check 7 stays green while every action answers `store_is_copy`; it gets an assertion against that |

The files side of R-1 was tried with a model of the rule on this Mac (APFS), 15 cases, path and file number only, all as written above: no `.home`; take-over; linked folder; linked file; dated backup; renamed copy; copy one folder up; whole folder by `cp -Rp`, by `cp -cR`, by `ditto`; restore by `cp`; folder moved; folder put back by copy; folder moved back; file replaced by rename. The store's number was read on real throwaway stores: the same in the original, its `.bak` and its renamed copy, another in another store. The model is not the product's code. Another disk format was not tried.

## Contract, signed by the pilot on 2026-12-23

| Element | Before | After |
|---|---|---|
| New refusal `store_is_copy` | none | every writing action, the terminal, enrolling or removing a key, `serve install` (after the page files), and `anvil.store.adopt`, as in R-2 and R-4 |
| New refusal `presence_unreadable` | a store whose keys cannot be read accepts a new one | R-5 |
| New action `anvil.store.adopt` (`pilot_only`, mutating) | none | takes the open store over: `{path, released, cancelled}`; the two counts before the touch come with `GET /api/presence`. The only write accepted on a copy |
| New file `<store file>.home` | none | the place of a store |
| `GET /api/presence` | | adds `copy: true` or `false`, for the page's line "This is a copy: it only reads" |
| `GET /api/presence` on a copy | | adds `adopt: {path, sessions, approvals}`, the counts shown before the touch |
| `anvil.store.adopt` on a store at its place | | succeeds, `released` 0 and `cancelled` 0, nothing written |

Dropped from the first version: `session_not_here`, `store_is_backup`, a sandbox that starts nothing, and the count on the real store before the deployment. "Stop session" cannot be refused on a store at its place.

## Plan

- **T-1** `anvil-sqlite`: `.home` as in R-3 (temporary file, then rename; the number read back from the store), `at_place()`, `take_place()`, `set_owned()`, and `query_only`, set once opening is over.
- **T-2** `call::execute`: the check. `signals::show_and_mark` shows only. `drop_old` does nothing on a copy.
- **T-3** `serve`: background work looks at the place at each turn, so a take-over needs no restart for it. The daily backup is made only when `serve` starts: after a take-over, restart it once. The terminal, enrol, remove and `serve install` refuse. The key's counter is not written on a copy: otherwise the window could not open there, and nothing could be taken over.
- **T-4** `anvil.store.adopt`: reopens the store for writing, releases and cancels, writes `.home` **last**. Cut short, it leaves a copy. Its screen.
- **T-5** R-5 in `challenge` and `enrol`, which sets `owned` after the first key; R-6 in `is_sandbox`; R-7 (done in this branch); one line in the deployment and restore runbooks.

## Red tests

| Rule | Test | Today |
|---|---|---|
| R-2 | `call_tests.rs`, `every_writing_action_of_the_catalogue_is_refused_on_a_copy` | red |
| R-1, R-2 | `agents_wake.rs`, `only_reads_wherever_it_lies`: another folder, dated `.bak`, renamed, one folder up; then the original still acts | red |
| R-1 | same file, `one_wrong_part_of_the_place_is_enough_to_only_read`: path, file number, store number, each alone | red, first because no `.home` exists |
| R-2 | same file, `a_sandbox_made_from_a_store_only_reads` | red |
| R-2 | `call_tests.rs`, `a_direct_write_in_a_copy_fails` | red |
| R-4 | `serve/tests_go.rs`, `the_window_opens_on_a_copy_even_when_the_keys_counter_moved` | red on its last line (`copy`); the opening itself is a guard |
| R-5 | same file, `a_store_whose_only_key_is_unreadable_enrols_no_new_one` | red |
| R-5 | same file, `a_backup_from_before_the_first_key_enrols_no_new_one`: only `owned` can tell | red |
| R-5 | same file, `enrolment_stores_a_key_and_leaves_the_window_closed` (already there) | **green**: a new store takes its first key |
| R-3 | `agents_wake.rs`, `a_store_with_no_recorded_place_only_reads` | red |
| R-1 | `agents_wake.rs`, `a_store_reached_through_a_link_still_acts`, `a_backup_put_back_over_the_store_acts_again` | **green**: guards |
| R-2 | `serve_agent.rs`, `install_on_a_copy_only_puts_the_page_in_place`; `serve/tests_go.rs`, `a_copy_alone_in_a_folder_gets_the_page_and_is_taken_over` | red (review of 2026-12-23) |
| R-4 | `serve/tests_go.rs`, `a_take_over_cancels_the_approvals_with_no_session_from_elsewhere` | red (review of 2026-12-23) |
| R-2, R-4 | `sandbox.rs`, `a_sandbox_made_from_a_store_cannot_act_with_its_window_open` | red |
| R-6 | `sandbox.rs`, `the_default_store_is_never_a_sandbox` | red |

**To write before the code of T-4**, once its screen and answer are signed: a take-over that succeeds, what it releases and cancels, its refusal on a `.bak` and beside a store at its place, a take-over cut short. With the code: `drop_old`, `exec-envelope`, `serve install`, the background work and the backup.

## Limits

- A restore in place (same path) is not a take-over: approvals used or revoked since the backup come back unused, and sessions live in the backup can be resumed. The restore runbook moves `.home` aside, so that the store put back needs a take-over.
- Any program of the pilot's Unix user can write a `.home` file, edit the store, or call `claude` and `git` itself.
- A store with no key and no `.home` cannot be taken over: only throwaway stores are in that case.
- A copy cannot show what a writing action computes, the report of a pull request for instance.
- After a take-over, nothing tells the other store: if it is still at its own place, both act. The page says so before the touch. Just after the update, a renamed copy taken over before the real store would keep the real store's approvals: the path shown is then the only guard.
- `anvil calendar connect` and `disconnect` are not actions and do not meet the check: a copy can still change the calendar's keychain entry (step 4 of the model).
- An older `anvil` ignores `.home` and acts as today.
- **Until this is in:** no `anvil` command on a `.bak` or a copy.
