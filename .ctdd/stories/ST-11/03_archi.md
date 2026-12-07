# Architecture: ST-11, Recalculate overnight, tool closed

Zone: **Full** for the recompute rule (`crates/plan/src/recompute.rs`); **Std** for the task runner (`crates/cli/src/tasks.rs`, `signals::deposit_once`: ordering, isolation, dedupe, exit code); **Gen** for the system glue (launchd job, command wiring, Linux document). No new crate, no new dependency. Frozen contract untouched (`Context`, `Module`, `Clock`, `Store`, `ItemOp`, `Actor`); a new action `plan.recompute` is add-only in the catalogue (the generic conformance replays it; its output properties are declared). No new record category: the questions are the ST-13 items; nothing else is stored.

| File | Role | Change |
|---|---|---|
| `crates/plan/src/recompute.rs` | action `plan.recompute`: closed-day skip, `propose`, create new questions, retire gone ones, one write, output `{day, agenda, skipped, asked, retired}`; descriptor | new |
| `crates/plan/src/dayarb.rs`, `lib.rs` | `propose` and `Day` visible to the crate (`pub(crate)`); descriptor and dispatch of `plan.recompute` | extend |
| `crates/plan/tests/recompute.rs` | module tests with `SimAgenda`, `SimStore`, simulated clock: idempotence, catch-up, failure, two devices | new |
| `crates/cli/src/tasks.rs` | registry (one line per task, `plan_recompute`), `run(store, clock, modules) -> Report`, failure and panic isolation, signals, exit code | new |
| `crates/cli/src/signals.rs` | `deposit_once(store, now, source, message)`: skip when the same source and message exist on this device | extend |
| `crates/cli/src/main.rs` | first word `background-task`: runs `tasks`, or `install`/`uninstall`, before the catalogue, like `serve` and `status-line` | extend |
| `crates/cli/src/serve/agent.rs` | `load(host, label, plist)` extracted from `install` (write, bootout, bootstrap loop) and reused; `plist_job`; `install_job`, `uninstall_job` | extend |
| `crates/cli/src/modules.rs`, `wiring/fake.rs` | with `test-actions`: `ARBITRE_TEST_AGENDA=credentials\|unreachable` gives `Plan` a failing `SimAgenda` (the hook of ST-35's `ARBITRE_TEST_OS`) | extend |
| `docs/background-task.md`, `docs/decisions/ST-11-background-task.md` | usage, Linux systemd units, the why (statelessness, launchd catch-up, no cache) | new |

## Decisions
1. **Reuse `propose`, add no rule.** What the job stores is exactly what `plan.arbitrate.apply` stores for questions (`question::derive`: create `new`, retire gone, never recreate). `recompute` is `apply` minus the moves, plus the closed-day skip and the failure rule. DRY: one derivation, two callers. A user running `plan.arbitrate.apply` the same morning finds the questions `open` and creates none (case 4).
2. **Stateless.** No "last run" record, no stored capacity. Idempotence follows from `derive` (existing id: no create); catch-up follows from the clock (the job computes `T`); the dated question keys retire the days that were missed. A state record would need its own merge and its own failure modes for no behaviour the rule lacks. Ceiling: the pilot cannot see "last overnight run at 06:31"; the upgrade is one record (A-1 option c).
3. **A failed calendar read creates and retires nothing.** `capacities` falls back to the setting (ST-12): larger than the real day, so a derived option could name a day with no room. `propose` already carries `may_retire`; `recompute` adds the symmetrical `may_create`, both false on a port error (`source` not `none`/`read`). The visible result is the signal.
4. **The failure is visible through the existing channel.** `signals::deposit` (ST-04) is shown at the next CLI command. Dedupe by (source, message) with the date in the message: one signal per failure per day (`deposit_once` reads `store.records("arbitre","signal")`, the same read `show_and_mark` does). The interface has no signal surface; the live `agenda` field of `plan.arbitrate` is the screen cue (A-5, out of scope).
5. **The registry is a slice.** `const TASKS: &[(&str, &str, TaskFn)]` (name, module, function), append only. The runner calls the action through the catalogue and `call::call` (the same path as a user command, with `Author::System`, as `serve/refresh.rs` does), catches panics with `catch_unwind`, deposits a signal per failure, and returns a report. The task name is the signal source (`is_snake`). A task is skipped when its module is not enabled.
6. **Not a catalogue action.** `background-task` is handled in `main.rs` before the catalogue like `serve` and `status-line`: it must not show (consume) signals, must not create a store, and is shared with ST-19 (no owning module).
7. **Agenda construction stays in `modules::all()`.** Today `Plan::default()` (no agenda, source `none`). ST-10 and S8 will build the Google agenda there; if credentials are unavailable the adapter's methods return `CredentialsUnavailable` and everything here already works. The test hook builds a failing `SimAgenda` under `test-actions` (needs `arbitre-plan/sim`). No keychain code, no credential type, no dependency on S8.
8. **launchd, reusing ST-35.** `Host`, `launchctl`, `domain`, the bootout/bootstrap retry loop become `load(host, label, plist_text)`, used by `install` and `install_job`; `plist_job` is a second pure text function with `StartCalendarInterval` and `RunAtLoad`, no `KeepAlive`. The serve plist test stays untouched (case 38). `man launchd.plist` (checked): a missed calendar interval fires on wake, coalesced; a Mac off at fire time loads the agent at login, hence `RunAtLoad`. A second run the same day is harmless by decision 2.
9. **Linux is a document.** `OnCalendar` plus `Persistent=true` is the exact analogue; writing install code for a platform with one user and no test machine is YAGNI. A `ponytail:` comment on `install_job`'s refusal names the ceiling and the upgrade (a `systemd` branch of `load`).
10. **Concurrency.** The job and `serve` open the store separately, as the CLI does; two job runs at once (login plus fire) could both create the same question: the second `Create` on a taken id refuses the atomic write, the task fails with a signal and the next fire recovers (known consequence, cheap: the failure leaves the first run's result in place). Not worth a lock.

11. **A deadline for the run (S8).** A keychain read can block on a dialog and a network read without a network can block long; launchd never starts a second instance of a running job, so one hang kills every later fire silently. A watchdog thread (sleep `DEADLINE`, deposit the signal, `process::exit(1)`) is the smallest cut: a blocking call cannot be cancelled from inside. The Google adapter (ST-10) bounds its own read too; this one is the backstop. Ceiling: one deadline for the whole run (`ponytail:`), per task if ST-19's sync needs longer.

## Flow of `plan.recompute`
`propose` (`first_sight`, **one** agenda read for `H`, `arbitrate_day`, `derive`) → `caps[0].closed`: output `skipped: closed_day`, no write → source `none`/`read`: ops = create the `new` questions + retire the gone → one `write` (empty ops: no write) → output (`skipped: none`). The closed test reads the first day of the capacities `propose` already has: no second calendar read.

## Flow of `arbitre background-task`
`open_existing(store)` (none: exit 0) → modules, enabled set → for each task in `TASKS`: module enabled? → run (catch panics) → `Err` or panic: `deposit_once(failure)`, mark failed → `agenda` of a `plan_recompute` result not `none`/`read`: `deposit_once(calendar not read)` → errors on stderr → exit 1 if any failed.

## Known consequences
- No cache: if the calendar is down at open, capacity is the setting and `plan.arbitrate` says `agenda_unreachable` (existing behaviour); the questions stored the night before stay.
- A calendar that fails every night gives one signal per day, shown at the next command.
- No hourly retry: a failed night is retried at the next fire or login, or by running `arbitre plan recompute` by hand.
- A fire during a dark wake (no network) fails the read; the night's questions are then not stored (the live proposal still shows them) until the next fire, login or a manual `arbitre plan recompute`.
- After a failed read, yesterday's open questions stay open until a successful run; `question_stale` keeps an answer from applying a past date.
- Re-run `arbitre background-task install` after moving or reinstalling the binary (the plist records its path).
- The job exists from login (S8 Q4): never before it, on a reboot the run at login (`RunAtLoad`) can precede the network and fail `agenda_unreachable` (a signal, the live proposal unaffected); an hourly `StartInterval` (A-2 b) is the upgrade if this happens in use.
- Questions stored overnight show on the Day screen (state `open`), not in "Needs you" (gestures only): the badge count does not change.
- ST-10 inherits the test "the job context (launchd) can read the credential"; nothing here proves it.
- A weekday holiday is a worked day until a calendar (all-day absence) says otherwise (AMB-7).
- On a closed day the job writes nothing, so a question of Friday stays open over the weekend and is retired Monday by the dated key.
