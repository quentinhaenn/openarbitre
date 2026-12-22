# ST-238 P-0: Verify stops blocking the page

Light cycle, size S: the pilot accepted D-1 and signed the contract row `law_verify_running` on 2026-12-22. What was run is in the PR.

## Need

While Verify runs, the page refuses every other pilot action for 10 minutes, and each further click holds one more HTTP worker, then runs the whole suite again (`../01_story.md`, cases B and F). P-0 removes these two effects. It gives neither progress, nor a kept failure, nor a stop: that is P-1 and P-2.

## Acceptance criteria

- AC-1 While a `law.verify` asked over HTTP runs, another one is refused at once with `law_verify_running`. The message names the repository and the start. Nothing more is run, no worker is held.
- AC-2 It holds across repositories, as the lock of `law.verify` does today.
- AC-3 The mark goes away however the run ends: verdicts, refusal or panic.
- AC-4 A caller who may not verify gets its own refusal, during a run as at any time: an untrusted client `principal_forbidden`, an undeclared repository `repo_not_declared`. It does not learn what is running.
- AC-5 The command line and MCP are unchanged.
- AC-6 In the page, the other actions work from the first second of a Verify, and Verify can start while another action is in progress. It still needs an open window.
- AC-7 The page says that a verification is already running, not "No verdict was recorded".

## Design

- `serve/routes.rs`: the mark is a field of `Ctx` (repository, start), not a `static`: `cargo test` runs the tests of a program as threads of one process, and a shared mark would make them refuse each other. It is set and released by a guard around the call. The repository rule that runs before the call for a request without the secret now runs for one with the secret too, so that the mark comes after every check (AC-4). It also comes before the input schema: with the secret, an input with an unknown key can now read `repo_not_declared` or `law_verify_running` instead of `input_invalid`. No right changes.
- `store.tsx`: `runAside`, the same as `run` without `busy`; `Laws.tsx` uses it for Verify only. `busy` protects an open Touch ID prompt, and Verify opens none.
- `laws.ts`: `verifyLines` gives `law_verify_running` its own words.
- `wiring/law.rs` is not touched.

## Red tests

"Red today" is what the test must show before the code. A guard passes today: it is kept only after the wrong case beside it was tried and seen to fail.

| # | Where | Test | Red today, or wrong case to try |
|---|---|---|---|
| T-1a | `crates/cli/tests/serve_law.rs` (new) | `three_more_verifies_are_refused_at_once_and_run_nothing`: `cargo` held by a shim; three more requests each answer `law_verify_running` within 5 s, the message holds the repository's path; `actions` answers within 5 s; once released, the first gets its verdict and the shim was called **once** | Red: the three wait, `actions` does not answer |
| T-1b | same | `a_verify_of_another_repository_is_refused_and_names_the_one_that_runs`: the message names the first, not the second | Red: it waits |
| T-1c | same | `a_client_that_left_still_blocks_a_second_run_until_the_first_ends`: the first client closes its connection; the second is refused; after the release, a third request reaches `cargo` | Red: the second waits, then runs |
| T-1d | same | `a_failed_run_leaves_the_next_one_free`: the shim prints a compilation error, `law_test_run_failed`; the next request reaches `cargo` | Guard: release the mark only on success |
| T-1e | same | `the_command_line_is_not_held_by_a_run_of_the_page`: `anvil law verify` on the same store and repository reaches `cargo` while the first is held | Guard: put the mark in the store or in a lock file |
| T-1f | `serve/tests_go.rs` | `a_panic_in_a_verify_leaves_the_next_one_free`: `handle` with a call that panics (500 `internal_error`), then with the spy: reached | Guard: clear the mark by hand after the call instead of a guard |
| T-1g | `serve/tests_go.rs` | `during_a_verify_a_caller_that_may_not_keeps_its_own_refusal`: mark set; no fetch site: `principal_forbidden`; undeclared repository, with and without the secret: `repo_not_declared`; no answer holds the path of the running one | Guard: test the mark before the checks |
| T-2a | `laws.test.ts` | `verifyLines` of `law_verify_running` is exactly the message, without "No verdict was recorded." | Red |
| T-2b | `render/laws.mjs` | the stub holds `law.verify`; "Compile (check)" on the same repository answers while "Verify running" is shown; both calls were sent | Red: "Another action is running" |
| T-2c | `render/laws.mjs` | the stub holds `law.compile`; Verify is sent | Red: same words |
| T-2d | `render/laws.mjs` | the stub answers `law_verify_running`: the page shows the message, and the button can be used again | Red |

The shim is the pattern of `serve_compute.rs` (a program first in `PATH`, held while a file exists, 30 s at most, one line per call): no compilation. The declared repository comes from a sandbox store, its simulated window and `anvil.memory.project.set`, as in the trials of `../01_story.md`. Nothing changes in `tests/support/`, which is frozen.

## Tasks

- **T-1** `serve_law.rs`, two tests in `tests_go.rs`, then `routes.rs`. Rules AC-1 to AC-5. Reuse: `Held` and `until` of `serve_compute.rs` as a model, `fx`, `real` and `spy` of `tests_go.rs`, `contain`.
- **T-2** `laws.test.ts`, `render/laws.mjs`, then `store.tsx`, `Laws.tsx`, `laws.ts`. Rules AC-6 and AC-7. The stub needs a delay per action (`S.slow` is per repository today, so it would hold `law.status` too).
- **T-3** `law_tests.rs`, boy-scout: `hits_left_by_a_killed_run_are_not_counted` plants its eight folders and removes them while it holds `SERIAL`, so it never touches a neighbour's run and leaves nothing in the real target folder. Check: list `law-hits` before and after. Limit: under `cargo test` the planted numbers can already be used, and the test then proves nothing; nextest gives each test its own process.
- T-1 and T-2 share no file: two coders in parallel.

## Checks before the PR is ready

`cargo fmt --check`; `clippy -p anvil`; `nextest -p anvil --all-features` on `serve_law`, `serve_compute`, `serve`, the `law` and `tests_go` tests; `npm test`; `npm run build` then `node render/laws.mjs`. Conformance not run: no action is added or changed in the catalogue, and its suite never calls `law.verify`. Independent review, then the wrong cases above.

## Limits left

One worker is held during a run; a failure after the page's 10 minutes is lost; a reload, or leaving the screen, forgets that a run is in progress until the next click; a run that never ends (a test that hangs) refuses every Verify of the page, on all repositories, until the service restarts; the pilot can now move the checkout during a run, which then ends in `revision_moved`.
