# Requirements: ST-11, Recalculate overnight, tool closed

Sources: `.ctdd/cadre/history/04_plan_v3.md` "ST-11" (US-13 AC-13.2 re-read and capacities, AC-13.7; RG-13.4 read, 13.6, 13.7; PROP-19 part, 21; INV-56; CONFLIT-7; RG-G7; RENVOI-7); `.ctdd/cadre/02_specs.md` SPEC-US-13; `.ctdd/cadre/04_plan.md` v4.3 epic 5 and the v4.2 note ("ST-11 depends on S8 and reuses the launchd install of ST-35"); ST-35 (`crates/cli/src/serve/agent.rs`); ST-04 signals (`crates/cli/src/signals.rs`); ST-12 and ST-13 (`.ctdd/stories/ST-12/`, `ST-13/`, code in `crates/plan/src/{week,weekplan,arbitrate,dayarb,question,dayplan}.rs`); issue #70. Written in English.

## Pilot's framing (2026-12-07; wins over the v3 sheet)

The overnight job keeps the week plan current so that the morning proposal is ready when the pilot opens the tool. The pilot decides each morning: the job never applies a move on his behalf.

## What "keep current" means (decided here, arbitration A-1)

With today's code the week plan is the planned day of each item, amended each morning by `plan.arbitrate.apply`. The calendar is read live by every `plan.arbitrate` / `plan.day` call (`capacities`, one read, no cache). So the proposal is always computed fresh at open, and what an overnight job can add is exactly this:

1. **Store the day's questions** (`plan.arbitrate.apply` already creates them next to the moves): the urgent item that does not fit, the pushed item with no room this week. They wait as open questions on the Day screen ("Questions for you", answerable without pressing Apply first; `Needs you` lists agent gestures only and does not show them), with their options. Questions of a past day, whose situation is gone, are retired.
2. **Read the calendar once** (when one is connected) and say so: the result states which capacity the questions rest on (`read`, `none` = the setting, or the port error id). When the read fails, the job stores nothing new and tells the pilot (signal), so a question never rests on a wrong capacity.
3. **Write no planned day.** The moves (slipped, new, urgent that fits, pushed items) stay a proposal until he accepts or adjusts them.

Not done (YAGNI, see `03_archi.md`): a cache of capacities (no calendar is connected yet; `plan.arbitrate` reads live and already reports `agenda` when the read fails), a stored copy of the proposal, an automatic week plan build.

## Where this differs from the v3 sheet
- **No move is applied, no "recalcul" that rewrites the plan.** v3 named the job `plan.recalcul` and required capacities "up to date" as a stored state. Here the action is `plan.recompute`: derive and store the questions, report the capacity source. The capacity is not stored: "not up to date" is the live `agenda` field (`agenda_credentials`, `agenda_unreachable`) that `plan.arbitrate` already shows.
- **Credentials unavailable: no new question**, not "a recompute on the setting capacity" (v3 literal): a question created on a capacity larger than the real one could offer a day that does not fit (A-3). Open questions are kept. The signal is the visible result.
- **Command and names in English**: `arbitre background-task` (v3 `tache-de-fond`), registry `crates/cli/src/tasks.rs` (v3 `taches.rs`), task `plan_recompute` (v3 `plan.recalcul`); the install is `arbitre background-task install` (v3 `arbitre plan schedule install`): a module crate is `no_std` and cannot touch the system (A-6).
- **Closed day: the job does nothing** (weekend, calendar absence). RG-13.4 says "worked day"; the weekend rule is the one `capacities` already has.
- **No holiday calendar** (AMB-7 stays open; an all-day absence in a connected calendar closes the day).
- **Stateless**: no "last run" record. Idempotence and catch-up come from the rule (a pure function of store, calendar, clock), not from state. launchd does the catch-up (verified in `man launchd.plist`: a missed calendar interval fires at wake, coalesced; a Mac that was off runs the job at login with `RunAtLoad`).
- **After login only** (S8 Q4): a LaunchAgent exists from the GUI login; before it nothing runs, and there is no "waiting for login" state to show. "Overnight" means: the Mac awake or asleep with the session open fires at the interval (at wake when asleep); a Mac off at fire time runs the job at the next login (`RunAtLoad`).
- **A failed night is never silently wrong, not never silent**: the screen computes the proposal live, so a failed or missing overnight run only leaves the questions unstored, and the Day screen says so ("N questions will be asked when you apply") and shows `agenda` when the live read fails. The signal reaches the CLI; a signal on screen is a separate story (A-5, A-8).
- **Signals are shown by the CLI only**: `signals::show_and_mark` runs at the next `arbitre` command; the interface has no signal surface (no `signal` in `crates/web/ui/src`). The live `agenda` field of `plan.arbitrate` is the screen-side cue (A-5).

## Target user
The pilot, at the first opening of the day, at the terminal or on the Today screen.

## User Stories

### US-1: Questions wait for me at wake-up
**As** the pilot, **I want** the questions of the day stored overnight, **so that** the Day screen's "Questions for you" is ready, answerable with no Apply first, when I open the tool.
- [ ] AC-1.1: After the job runs on a worked day, every question `plan.arbitrate` showed as `new` for today exists as an open item (ST-13 ids; an answered or retired one stays as it is), with no planned day changed.
- [ ] AC-1.2: Running the job again with the same store, calendar and clock changes nothing (INV-56, RG-13.7).
- [ ] AC-1.3: A question of an earlier day whose situation is gone is retired by the next run; an answered or retired question is never recreated.
- [ ] AC-1.4: On a closed day (weekend, all-day absence) the job stores no question, retires none and changes no planned day (the rank sync of `first_sight` aside, as for every plan action).

### US-2: It runs without the tool open, and catches up
**As** the pilot, **I want** the job to run by itself and to run late when the Mac slept, **so that** I never depend on having opened the tool.
- [ ] AC-2.1: A per-user launchd job runs `arbitre background-task` every day at a chosen time (default 06:30) and at login; installing twice gives one job; uninstalling leaves the store and the log.
- [ ] AC-2.2: With a simulated clock on and off over several days, the first run after a gap computes for that day's date; nothing is owed for the missed days.
- [ ] AC-2.3: Installed and checked on macOS; the equivalent systemd user timer is documented for Linux (`Persistent=true`).

### US-3: A failure is never silent
**As** the pilot, **I want** to be told when the calendar could not be read or a task failed, **so that** I do not trust a stale picture.
- [ ] AC-3.1: Credentials unavailable or expired (`AgendaError::CredentialsUnavailable`), or the calendar unreachable: no new question, open questions kept, a signal naming the day and the reason, shown at the next command; the live `plan.arbitrate` reports the same `agenda` id.
- [ ] AC-3.2: A task that fails deposits a signal and does not stop the next tasks; the process exit code is 1 and the error is on standard error (the launchd log).
- [ ] AC-3.3: The same failure twice the same day gives one signal. No signal on a closed day (nothing was owed).
- [ ] AC-3.4: A run that hangs (a keychain dialog, a network read without answer: S8 Q1, Q2) is cut at a deadline: a signal, exit 1. Without it launchd never starts the next fire while the first still runs, and the job is dead and silent.

### US-4: One command, a registry
**As** a maintainer, **I want** the job to be one command running a list of tasks, **so that** ST-19 adds the sync with one line.
- [ ] AC-4.1: `arbitre background-task` runs, in order, the tasks of `crates/cli/src/tasks.rs`, one line per task; ST-11 registers `plan_recompute`.
- [ ] AC-4.2: The job does not create a store; with no store it does nothing and exits 0; with the module `plan` disabled the task is skipped without a signal.

## Out of scope (stated)
- The Google adapter and where credentials live (ST-10, spike S8): the job calls `plan` through the existing `Agenda` port; no keychain code. Until a calendar is connected the agenda is absent and the source is `none`.
- The sync task (ST-19), a capacity cache, a signal surface in the interface, a holiday calendar, a hook on wake events.
- Applying moves, building the week plan on its own, answering questions.
