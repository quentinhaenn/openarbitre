# Implementation plan: ST-11, Recalculate overnight, tool closed (v2)

v3 (independent read): watchdog deadline in T-3 (cases 40, 41), PR 2 and 3 gated on A-8; closed-day wording. v2 (after `05_da_review.md`): one agenda read counted in T-2 (F-1); case 12 input fixed (F-2); ST-10 inherits the "job context reads the credential" test (F-6, in the PR bodies and the decision record).

Traceability: `01_story.md` (AC-1.1 to 4.2), `02_specs.md` (RG-ST11-1 to 8, cases 1 to 39), `03_archi.md`. Mutation testing is suspended (sprint v4.1): catch-up on `recompute.rs`, `tasks.rs`, `signals.rs`. Each behaviour has one test tried against one broken variant, listed in the PR ("wrong case tried"). Task status goes in `state.json` `tasks` as each starts and ends. Before each PR: `cargo fmt --check`, `cargo clippy -p <crate> --all-targets --all-features -- -D warnings`, `cargo test -p <crate> --all-features` for `arbitre-plan` and `arbitre` (cli).

## Cycle
Full (size M; Core zone Full for the rule; the job runs unattended and reads credentials later). Not light: it is not a Gen/Std-only story.

## Dependencies
ST-12 and ST-13 are merged (`propose`, `question::derive`, `capacities`). ST-35 is merged (`agent.rs`). **Not blocked by S8 or ST-10**: the job runs on `Plan::default()` (no agenda) and on `SimAgenda`; the credentials path is the `Agenda` port error. When ST-10 builds the Google agenda in `modules::all()`, nothing here changes.

## Gate (A-8)
PR 1 goes ahead whatever the answer. PR 2 and PR 3 start only on Quentin's answer to A-8 (default: after ST-10, when a calendar read overnight matters). Nothing in PR 1 depends on them.

## PR split
- **PR 1, `st-11/recompute`: the rule** (T-1, T-2). `plan.recompute` in `arbitre-plan`; useful alone: `arbitre plan recompute` by hand stores the day's questions with no move. Full zone.
- **PR 2, `st-11/task`: the command and the registry** (T-3 to T-5). `arbitre background-task`, `tasks.rs`, signals and `deposit_once`, the `test-actions` agenda hook. After PR 1. Std zone.
- **PR 3, `st-11/install`: the system job** (T-6 to T-8). launchd install and uninstall reusing ST-35's helper, the Linux document, the decision record. After PR 2. Gen zone, macOS real test recorded in the body.

## Tasks

| Task | PR | Content | Files | Cases |
|---|---|---|---|---|
| T-1 | 1 | `recompute.rs`: `plan.recompute` (closed-day skip, `propose`, `may_create`/`may_retire` false on a port failure, one write, output); `propose` and `Day` made crate-visible; descriptor, input none, output `{day, agenda, skipped, asked, retired}`, dispatch; unit tests on literals | `recompute.rs`, `dayarb.rs`, `lib.rs` | 1, 3, 5-15 |
| T-2 | 1 | Module tests with `SimAgenda`, `SimStore`, simulated clock: idempotence by store position, catch-up, on/off clock property, failure kinds, apply-after-recompute, two stores merged, item order, one agenda read per run (a counting `Agenda` wrapper); wrong cases; reviewer and ponytail-review (`07_review_pr1.md`); PR | `tests/recompute.rs` | 2, 4, 16-19 |
| T-3 | 2 | `signals::deposit_once`; `tasks.rs`: registry slice, `run` with module check, `catch_unwind`, failure signals, calendar-not-read signal from the `plan_recompute` result (none when `closed_day`), watchdog deadline, report and exit code; unit tests with fake tasks | `signals.rs`, `tasks.rs` | 21-23, 26, 28, 29, 40 |
| T-4 | 2 | `main.rs`: `background-task` before the catalogue (`open_existing`, enabled modules, no `show_and_mark`, stderr lines, exit code); `ARBITRE_TEST_AGENDA` hook under `test-actions` (`modules.rs`, `fake.rs`, `arbitre-plan/sim`); registration of `plan_recompute` | `main.rs`, `modules.rs`, `wiring/fake.rs`, `Cargo.toml` | 20, 24, 25, 27 |
| T-5 | 2 | Integration tests through the binary (`crates/cli/tests/background.rs`): runs, no store, unreadable store, disabled module, credentials signal then shown once by a later command, same-day dedupe; wrong cases; review (`07_review_pr2.md`); PR | `tests/background.rs` | 20, 24-30, 41 |
| T-6 | 3 | `agent.rs`: extract `load(host, label, plist)` from `install`; `plist_job(binary, at, store_env, log)`; `install_job(host, at, store_env)`, `uninstall_job`; `--at` parse (`HH:MM`); unit tests: exact text, escaping, `--at` valid and invalid; the serve text test untouched | `agent.rs` | 31-34, 38 |
| T-7 | 3 | `background-task install [--at]` and `uninstall` wiring (host from `host_settings`, store chosen), tests with a fake `launchctl`: twice, outside macOS, uninstall; `docs/background-task.md` (usage, Linux units), `docs/decisions/ST-11-background-task.md` | `main.rs`, `agent.rs`, `docs/` | 35-37 |
| T-8 | 3 | Real test on the Mac: install, `launchctl kickstart`, check log and store, uninstall; wrong cases; review (`07_review_pr3.md`); PR with the log excerpt | | 39 |

Order: T-1, T-2 (PR 1); T-3, T-4, T-5 (PR 2; T-3 is independent of T-1's code and can start beside T-1 in a second subagent, merged after PR 1); T-6 to T-8 (PR 3; T-6 is independent and can run beside PR 2).

## Wrong cases to try (T-2, T-5, T-8)
create questions on a port failure; retire on a port failure; skip the existing-id check (second run creates, or refuses the write); skip the closed-day test; write a planned day; check only active questions (answered one recreated, case 6 and 7); `T` read twice across midnight; let one failing task stop the next; leave `catch_unwind` out; drop the watchdog (case 40 hangs); signal on a closed day (case 41); consume signals in the job (`show_and_mark`); dedupe on the message without the date (case 29 fails) or not at all (case 28); create a store when none exists; add `KeepAlive` to the job plist (restart loop); drop `RunAtLoad` (Mac off at fire time); invert the `--at` bounds.

## Risks
- The generic conformance replays every action: the output properties are declared; grep the catalogue count tests before T-1.
- `ARBITRE_TEST_AGENDA` needs `arbitre-plan/sim` in the cli `test-actions` build: check the feature wiring in T-4 (`crates/cli/Cargo.toml`).
- `deposit_once` reads every signal record of the device: fine at a signal a day; named ceiling in a `ponytail:` comment.
- Real launchd cannot run in CI: T-8 is a manual check recorded in the PR; the text and the load sequence are tested on a fake.
- `propose` is shared with ST-13: a signature change there (review of a later ST-13 fix) moves T-1.
- Same-time run of login and fire (decision 10): at worst one failed task and a signal, recovered at the next fire.
