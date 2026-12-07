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
- **Options**: (a) signal only; the screen shows the live `agenda` field of `plan.arbitrate` when the read fails (already so); (b) add a signal strip to the interface (a story of its own); (c) store an item "reconnect your calendar" in Needs you.
- **Default**: (a). (c) is a new item kind and a create/retire rule for an advice, not a decision.
- **Recommendation**: (a) now; (b) as a separate story if you want signals on screen.

## A-6: Where does the install command live?
- **Options**: (a) `arbitre background-task install|uninstall`, in the CLI crate beside `serve install`, not a catalogue action; (b) `arbitre plan schedule install` (v3), a module action.
- **Default**: (a). `arbitre-plan` is `no_std` and has no business writing a launchd file; the job is shared with ST-19 (sync), so it belongs to no module. Reuses ST-35's `Host`, `launchctl` and load loop.
- **Recommendation**: (a).

## A-7: Names
- **Default**: command `arbitre background-task`, registry `crates/cli/src/tasks.rs`, task `plan_recompute` (snake_case, doubles as the signal source), action `plan.recompute`. Reversible by rename before the code.
