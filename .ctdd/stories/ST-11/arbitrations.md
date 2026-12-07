# Arbitrations for Quentin: ST-11

Defaults below are taken and the work continues; a different answer is cheap to apply before the code starts.

## A-1: What does "keep the plan current" mean overnight?
- **Question**: the job runs with the tool closed. What does it write?
- **Options**: (a) derive and store the day's questions, retire the gone ones, report the capacity source; write no planned day. (b) (a) plus apply the routine moves (`plan.arbitrate.apply` as is): the morning opens on an amended week. (c) (a) plus a cache of the capacities read overnight (so the screen can show "as of 06:30" when the live read fails). (d) rebuild the week plan from scratch.
- **Default**: (a). It matches your framing (you accept or adjust in the morning); it is the only thing the job can add, since the proposal is already computed live at open from the store and the calendar. (b) moves your plan while you sleep; (c) has no calendar to cache yet and `plan.arbitrate` already reports a failed read; (d) contradicts ST-13 ("amend, never rebuild").
- **Recommendation**: (a). Reversible: (c) is one stored record and one field; (b) is a call to the existing apply.

## A-2: What fires the job, and when?
- **Options**: (a) launchd `StartCalendarInterval` daily at 06:30 plus `RunAtLoad`; (b) as (a) plus `StartInterval` hourly, so a failure is retried through the day; (c) a loop inside `serve`.
- **Default**: (a). Verified in `man launchd.plist`: a missed calendar interval fires at wake (several coalesced into one), and `RunAtLoad` covers a Mac that was off at 06:30 (the agent loads at login). The job is stateless, so a late or double run is harmless (idempotence). (b) wakes the machine 24 times a day for a rare case; (c) needs `serve` running, which is not the point.
- **Known gap**: a fire in a dark wake (no network) fails the calendar read and is not retried before the next fire or login; (b) is the upgrade, to decide on evidence once a calendar is connected.
- **Hour**: 06:30 local (RENVOI-7), changed by `install --at HH:MM`.
- **Recommendation**: (a), 06:30.

## A-3: Calendar unreadable (credentials expired or unreachable): what does the job do?
- **Options**: (a) create no new question, keep the open ones, deposit a signal. (b) recompute on the setting capacity (v3 literal) and create the questions it derives.
- **Default**: (a). The setting capacity is the full day, larger than the real one: an option "move to Wednesday" could name a day that has no room once the meetings are counted. The proposal and its questions are still shown at open from the live read. Differs from v3's "recompute without calendar read"; the capacity is reported as not read, never silently the setting.
- **Recommendation**: (a). Reversible: (b) is one flag in `recompute.rs`.

## A-4: Closed day (weekend, all-day absence)?
- **Options**: (a) the job does nothing; (b) it runs for the next worked day.
- **Default**: (a). Today's proposal on a closed day pushes everything to the next worked day: no question helps. The next worked morning computes its own day. Holidays are in the calendar as all-day absences when a calendar is connected (AMB-7 stays open).
- **Recommendation**: (a).

## A-5: Where is a failure seen?
- **Question**: signals reach the CLI at the next command (stderr); the interface has no signal surface. A screen user would not see "the calendar was not read overnight".
- **Options**: (a) signal only; the screen shows the live `agenda` field of `plan.arbitrate` when the read fails (already so); (b) add a signal strip to the interface (a story of its own); (c) store an item "reconnect your calendar" (Needs you shows agent gestures only, so this would also need a new card source).
- **Default**: (a). (c) is a new item kind and a create/retire rule for an advice, not a decision.
- **Checked (independent read)**: no `signal` in `crates/cli/src/serve` or `crates/web/ui/src`; the screen shows `agenda` on Day and Week only. A failed night is "never silently wrong" (live proposal, "N questions will be asked when you apply"), not "never silent" on screen.
- **Recommendation**: (a) now; (b) as a separate story (a signal read action plus one line on Day) once ST-10 makes a failure possible. Today the source is `none`, which never fails.

## A-6: Where does the install command live?
- **Options**: (a) `arbitre background-task install|uninstall`, in the CLI crate beside `serve install`, not a catalogue action; (b) `arbitre plan schedule install` (v3), a module action.
- **Default**: (a). `arbitre-plan` is `no_std` and has no business writing a launchd file; the job is shared with ST-19 (sync), so it belongs to no module. Reuses ST-35's `Host`, `launchctl` and load loop.
- **Recommendation**: (a).

## A-7: Names
- **Default**: command `arbitre background-task`, registry `crates/cli/src/tasks.rs`, task `plan_recompute` (snake_case, doubles as the signal source), action `plan.recompute`. Reversible by rename before the code.

## A-8: Is the story worth three PRs now?
- **Facts (independent read)**: the proposal is computed live at open and the job applies no move, so the job's only effect is that questions are open on the Day screen without pressing Apply. Source `none` cannot fail, so the calendar path (the reason for S8, the signal, the deadline) has no effect before ST-10. The interface could call `plan.recompute` on open at no launchd cost.
- **Options**: (a) all three PRs as planned; (b) PR 1 now (`plan.recompute`, by hand or from the interface at open), PR 2 and 3 after ST-10, when an overnight read matters; (c) PR 1 and PR 2 now (registry for ST-19), install later; (d) drop the story, keep nothing.
- **Default**: (b) for PR 2 and 3 (held, not deleted: the documents stay valid). PR 1 proceeds.
- **Recommendation**: (b). It costs one PR for the behaviour you can use, and avoids a daily job with nothing to read. Reversible: PR 2 and 3 are specified.
- **Decision (Quentin, 2026-12-07):** (b) kept (PR 1 now, PR 2 and 3 after ST-10).

## A-9: Run deadline
- **Options**: (a) a watchdog thread, 60 s for the run, signal and exit 1; (b) none, the adapter alone bounds its reads.
- **Default**: (a). S8 saw a blocked job with no failure code; launchd then starts no later fire.
- **Recommendation**: (a); 60 s is a constant to tune with the first real calendar read.
- **Decision (Quentin, 2026-12-07):** 60 s watchdog kept.

## A-10: Locked keychain (from spike S8)
- **Decision (Quentin, 2026-12-07):** the runner skips its run when the keychain is locked (no dialog, no hang); the computation happens on open anyway.
