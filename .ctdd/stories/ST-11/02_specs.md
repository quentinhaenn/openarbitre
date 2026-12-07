# Functional specifications: ST-11, Recalculate overnight, tool closed

Sources: `01_story.md`, SPEC-US-13 (RG-13.4, 13.6, 13.7), ST-13 specs (`.ctdd/stories/ST-13/02_specs.md`: day list, proposal, question ids and states, `derive`), ST-09 (`capacities`, `AgendaError`), ST-04 (`signals::deposit`), ST-35 (`agent.rs`). Written in English.

## Glossary
| Term | Definition |
|---|---|
| today `T` | the clock's local date, read once per run. |
| source | `none` (no agenda, the setting), `read` (calendar read), or the port error id (`agenda_unreachable`, `agenda_credentials`, `agenda_refused`): the `agenda` of ST-13. |
| derived questions | the questions of ST-13's `arbitrate_day` for `T`, with their `new`/`open`/`closed` state against every stored item (`question::derive`). |
| recompute | the action `plan.recompute` (module `plan`). |
| task | one line of the registry `crates/cli/src/tasks.rs`: a snake_case name and a function. |
| fire | one start of `arbitre background-task` (launchd or by hand). |
| signal | a record of ST-04 (`signals::deposit`), shown once at the next CLI command. |

## RG-ST11-1: Recompute stores the day's questions, never a move `@Invariant`
```
recompute(T):
  propose as ST-13 (first_sight, one agenda read for H, arbitrate_day, derive)
  if the first day of the capacities is closed -> skip(closed_day), store/retire/plan nothing
  if source is none or read:
      create the derived questions whose state is new
      retire the open plan questions that are not derived
  else (port failure): create nothing, retire nothing
  write no planned day
output: day T, agenda source, skipped (`closed_day` or `none`), asked, retired
```
- `T` is `Day.today` from `propose`, never a second clock read (midnight). Writes are one atomic apply: creations and retirements together (as `plan.arbitrate.apply`). `first_sight` may write ranks, as every plan action does (existing, idempotent).
- Mutating, open to any caller (it only stores what `plan.arbitrate.apply` already stores, derived, never an answer).

## RG-ST11-2: Idempotence `@Invariant` (INV-56, RG-13.7)
Two recomputes with the same store, calendar and clock: the second creates and retires nothing and writes no change (`asked` 0, `retired` 0). One situation gives one open question, also after two devices ran it and merged (ST-13 ids).

## RG-ST11-3: Catch-up is the rule, not a state `@Property` (RG-13.6)
The result depends on the store, the calendar and `T` only. A fire after a gap (Mac off or asleep for days) computes `T`; earlier days owe nothing; their open questions are retired by RG-ST11-1 because their dated key is no longer derived. Nothing records when the last run was.

## RG-ST11-4: Calendar unavailable `@Invariant` (F-14)
`AgendaError::CredentialsUnavailable` (and `Unreachable`, `Refused`) from the port: the recompute still succeeds as an action (`agenda` = the error id, `asked` 0, `retired` 0), and the task deposits a signal (RG-ST11-6). Open questions stay (ST-13's `may_retire` rule). No credential code here: the failure comes through the port, or from the simulated agenda.

## RG-ST11-5: Registry and run `@Invariant`
- `crates/cli/src/tasks.rs` holds the list, one line per task, append at the end (as `modules.rs`). ST-11 registers `plan_recompute`; ST-19 will add `sync`.
- `arbitre background-task` runs the tasks in list order. A task is a function of the store and the clock returning the action's result or an error. A task that returns `Err` or panics does not stop the next ones; its failure is a signal; the exit code is 1 when any task failed, else 0; each error line goes to standard error.
- A task names a module: when the store's enabled modules lack it, the task is skipped, no signal.
- A run has a wall-clock deadline (`DEADLINE`, 60 s, a constant in `tasks.rs`; S8: a keychain dialog or a dead network would hang it, and launchd starts no second instance while one runs). A watchdog thread started with the run, at expiry: deposits the signal `<T> background-task: timeout after <n> s`, writes it to standard error and exits 1. The deadline is a parameter of `run` so a test uses 1 s.
- The command opens the store only when it exists (`open_existing`): no store, or an empty file, is a no-op with exit 0 and no output; an unreadable store is exit 1 with the error line. It does not run `signals::show_and_mark` (that would consume the signals it deposits).

## RG-ST11-6: Signals `@Invariant`
- Task failure: source = the task name, message `<T> <task>: <error id>: <message>`.
- Calendar not read (`agenda` is not `none`/`read`): source `plan_recompute`, message `<T> calendar not read (<error id>): capacity not up to date, no new question`.
- No calendar signal when `skipped` is `closed_day` (the weekend verdict comes from the setting, the failed read changed nothing).
- The message ends with the retry: `run arbitre plan recompute`.
- Same source and same message already stored on this device (read or unread): not deposited again (`signals::deposit_once`). A new day has a new message.
- Shown by the existing `signals::show_and_mark` at the next `arbitre` command.

## RG-ST11-7: The macOS job `@Invariant` (ST-35 helper)
- A launchd agent labelled `dev.openarbitre.background`, file `~/Library/LaunchAgents/dev.openarbitre.background.plist`, log `~/Library/Logs/arbitre-background.log`.
- Text: `ProgramArguments` = binary, `background-task`; `RunAtLoad` true; `StartCalendarInterval` {Hour, Minute} (default 6, 30; a LaunchAgent runs from login only, S8 Q4); no `KeepAlive` (a failed run is the log and the next fire, not a restart loop); `ProcessType` Background; `LowPriorityIO`; `StandardOutPath`/`StandardErrorPath` the log; `ARBITRE_STORE` in `EnvironmentVariables` only when the store was chosen at install (as `serve install`).
- `arbitre background-task install [--at HH:MM]`: `HH:MM` 00:00 to 23:59, else a usage error; writes the file, unloads then loads (the ST-35 load loop), idempotent. Refuses outside macOS with `unsupported_system` and a pointer to the Linux documentation. `uninstall` unloads and removes the file; the store and the log stay.
- The unit and the plist text are pure and tested on literals; `launchctl` is a command passed in (a fake one in tests).

## RG-ST11-8: Linux `@Invariant`
Documented, not implemented: `docs/background-task.md` gives a systemd user service (`ExecStart=arbitre background-task`) and a timer (`OnCalendar=*-*-* 06:30:00`, `Persistent=true`: a missed run fires at start), and the enable command. Not tested in CI (stated); a decision record states why (YAGNI: one Linux user, no install code until asked).

## Case matrix

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 1 | Urgent item that does not fit today, worked day | Nominal | recompute | calendar read, `SimAgenda` | one open question item, source `read`, `asked` 1, no planned day changed, the agenda read once | 1 |
| 2 | Same, second recompute | Edge | recompute twice | same store, clock, calendar | second: `asked` 0, `retired` 0, no write (store position unchanged) | 1, 2 |
| 3 | Slipped and new items, no question | Nominal | recompute | worked day | no question, no planned day changed (moves are only a proposal) | 1 |
| 4 | `plan.arbitrate.apply` run after recompute | Edge | apply | question stored by recompute | no second question (state `open`), moves applied | 1, 2 |
| 5 | Situation gone (item edited shorter) | Edge | recompute | open question stored | question retired, `retired` 1 | 1 |
| 6 | Question answered | Edge | recompute | closed question (answered) | not recreated, no write | 1, 2 |
| 7 | Question retired earlier | Edge | recompute | `Deleted` question | not recreated, the write is not refused | 1 |
| 8 | Yesterday's question, today's recompute | Edge | recompute | open question keyed yesterday, item still urgent | yesterday's retired, today's created | 1, 3 |
| 9 | Saturday | Edge | recompute | weekend, no agenda | `skipped: closed_day`, no question item and no planned day written (ranks already given, so the store position is unchanged) | 1 |
| 10 | All-day absence today | Edge | recompute | calendar has an absence | `skipped: closed_day`, no write | 1 |
| 11 | No agenda connected | Nominal | recompute | `Plan::default()` | source `none`, questions on the setting capacity | 1 |
| 12 | Credentials unavailable | Error | recompute | `SimAgenda` fails `CredentialsUnavailable`; an urgent item longer than the setting capacity (a question even on the setting) | action succeeds, source `agenda_credentials`, `asked` 0 | 4 |
| 13 | Credentials unavailable, an open question exists | Error | recompute | same | open question kept, `retired` 0 | 4 |
| 14 | Calendar unreachable / refused | Error | recompute | failure `Unreachable`, `Refused` | as 12, source `agenda_unreachable` / `agenda_refused` | 4 |
| 15 | Calendar back after a failure | Edge | recompute | failure cleared | question created, source `read` | 1, 4 |
| 16 | Gap of three days then a fire | Edge | recompute at D, then D+3 | D a Monday (2026-01-12), D+3 the Thursday (a worked day: a weekend would skip and retire nothing); clock jumps, store kept | D+3 computes D+3; D's question retired; no question item dated D+1 or D+2 | 3 |
| 17 | Clock on, off, on over a week | Property | recompute at random days | simulated clock | after any run, open plan questions are exactly the derived ones in state `new` or `open` of that day (or unchanged when the source failed or the day is closed) | 1, 3 |
| 18 | Two devices run the same night | Property | recompute on two stores, then merge | same situation | one open question (same id) | 2 |
| 19 | Two orders of items | Property | recompute | same items inserted in two orders | same questions | 2 |
| 20 | Task runs | Nominal | `background-task` | store with `plan`, an urgent unfit item | exit 0, one question, nothing on stdout, nothing consumed from signals | 5 |
| 21 | Task fails | Error | a registered task returns `Err` | two tasks registered | the next task still runs, one signal for the first, exit 1, error on stderr | 5, 6 |
| 22 | Task panics | Error | a task panics | two tasks | the next still runs, a signal, exit 1 | 5, 6 |
| 23 | Order | Nominal | three tasks | — | run in list order (witness through the store) | 5 |
| 24 | No store | Edge | `background-task` | no file | exit 0, no output, no store created | 5 |
| 25 | Unreadable store | Error | corrupt file | — | exit 1, error line, no signal | 5 |
| 26 | Module `plan` disabled | Edge | `background-task` | `plan` not enabled | task skipped, no signal, exit 0 | 5 |
| 27 | Calendar not read: signal | Error | `background-task` | simulated failure `agenda_credentials` | one signal "calendar not read (agenda_credentials)…", exit 0 (the task did its job) | 4, 6 |
| 28 | Same failure fired twice the same day | Edge | `background-task` twice | same `T` | one signal | 6 |
| 29 | Same failure the next day | Edge | `background-task` on `T+1` | — | a second signal (new date) | 6 |
| 30 | Signal shown | Nominal | `arbitre plan day` after 27 | — | the signal line on stderr once, then not again | 6 |
| 31 | Plist text | Nominal | `plist_job` | binary, 06:30, no store env | exactly the expected text (RunAtLoad, StartCalendarInterval, no KeepAlive, Background, LowPriorityIO, log) | 7 |
| 32 | Store chosen / special characters | Edge | `plist_job` | store path with `&` and `<` | `EnvironmentVariables` present and escaped | 7 |
| 33 | `--at 07:05` | Nominal | `install --at 07:05` | fake `launchctl` | file has Hour 7, Minute 5 | 7 |
| 34 | `--at` invalid | Error | `24:00`, `6:5`, `abc` | — | usage error, nothing written | 7 |
| 35 | Install twice | Edge | `install` twice | fake `launchctl` | one file, loaded once after unload, same text | 7 |
| 36 | Install outside macOS | Error | `install` | os `linux` | `unsupported_system`, nothing written, message points to `docs/background-task.md` | 7, 8 |
| 37 | Uninstall | Nominal | `uninstall` | installed | file removed, store and log kept; second `uninstall` says `not installed` | 7 |
| 38 | Serve agent untouched | Regression | `serve install` | — | its plist text unchanged (ST-35 test stays green) | 7 |
| 40 | A task hangs | Error | `run` with deadline 1 s | a fake task that sleeps 5 s | signal `timeout`, exit 1, error on stderr, within 3 s | 5, 6 |
| 41 | Calendar failure on a closed day | Edge | `background-task` | `agenda_unreachable`, a Saturday | exit 0, no signal | 6 |
| 39 | Real macOS | Acceptance | `install`, `launchctl kickstart`, check the log | the Mac | the job ran, a question stored, the log line present; recorded in the PR | 7 |

Properties: after any run on a worked day with a read or absent calendar, no planned day differs from before (case 3, 17); the number of writes of a second identical run is 0 (case 2).
