# Devil's Advocate Review — ST-35 (iteration 1, on plan v1)

## Overall verdict
**PASSE AVEC RÉSERVES.** The plan covers the exposure rules and the performance guard well and the PR split is sound. Nothing blocks the core need, but nine MAJOR faults would each give a wrong or untestable build; none requires a new architecture. No second iteration is needed if the plan folds them.

## Faults

### [MAJOR] F-1: Opening per call creates a store that does not exist
- **Axis**: Edge cases / Error cases
- **Source**: SPEC RG-ST35-1.3, 2.5, matrix US-1 row 5, US-2 row 11; `crates/cli/src/store.rs` (`open` does `create_dir_all` then creates; `open_existing` returns `None` when absent)
- **Tasks**: T-1, T-4
- **Description**: the plan says "store opened per call" (P-9, archi) and `call` takes a handle, but never says which of `open` / `open_existing` serve uses.
- **Proof**: with `open`, `serve --store missing.db` starts instead of exiting with the CLI's error (row 5), and a store deleted while running is silently replaced by a new empty one: the page shows an empty list instead of the error row 11 demands, and the user's data appears gone.

### [MAJOR] F-2: The catalogue is built once or per call: not decided
- **Axis**: Cohérence
- **Source**: SPEC RG-ST35-2.3 ("catalogue of the enabled modules"), conformance checks 1 and 2 (`CONTRIBUTING.md`, "Adding a surface"); `main.rs` `run` (enabled state read before each parse)
- **Tasks**: T-4, T-6
- **Description**: `module enable/disable` runs through the CLI while `serve` is up. Nothing in T-4 says the enabled set is re-read on each `GET /api/actions` and each call.
- **Proof**: checks 1 and 2 ("actions visible when enabled, gone when disabled") would fail on a long-lived server, and a disabled module would stay callable (`module_not_enabled` exit 4 path lost).

### [MAJOR] F-3: Input is never validated against the action's schema
- **Axis**: Sécurité & intégrité
- **Source**: SPEC RG-ST35-2.1 ("input not conforming → usage document, 400"); `catalog.rs` `conforms`; `cli/mod.rs` `input` ("conforming input by construction")
- **Tasks**: T-1, T-4
- **Description**: on the CLI the input comes from clap and conforms by construction (RG-ST03-4.4); from HTTP it is arbitrary JSON. No task calls `conforms` on input, and the matrix has only "bad JSON".
- **Proof**: wrong types, unknown keys or missing required keys reach modules that assume conformity (ST-03 contract); the spec's error case has no implementation and no test row (wrong type, extra key, missing required, non-object body).

### [MAJOR] F-4: A panic in a handler kills a worker
- **Axis**: Cas d'erreur
- **Source**: `main.rs` `main` (`catch_unwind` → `internal_error`); archi 3.5 (4 worker threads)
- **Tasks**: T-4
- **Description**: the CLI contains panics per process; `serve` is long-lived with four workers and no containment is planned.
- **Proof**: four panics (any action bug) leave a listening server that answers nothing; launchd does not restart it (no exit). Violates the "never lose the server" intent of Q-A2.

### [MAJOR] F-5: The plan overrides the specs without amending them
- **Axis**: Cohérence
- **Source**: plan P-3 (`--port 0`), P-6 (log rates 1/s, burst 10, 1 MiB), P-7 (no `Nice`) vs SPEC RG-ST35-1.2, 3.6 (10 lines/s), 4.4 (`Nice > 0 [HYPOTHESIS]`), matrix US-3 row 16
- **Tasks**: T-2, T-3, T-4, T-10
- **Description**: the plan says "supersedes" but the specs still state the old values; the Skeleton reads the specs.
- **Proof**: matrix row 16 ("at most 10 lines per second plus one summary") contradicts the T-3 tests derived from P-6; two sources of truth for one value.

### [MAJOR] F-6: A new shared dependency (Leptos and friends) bypasses the dependency rule
- **Axis**: Régressions
- **Source**: `docs/decisions/ST-01-dependencies.md` ("a shared dependency is declared once in `[workspace.dependencies]` by the story whose component first uses it"; changes are a foundation amendment); ST-A1 SPEC RG-STA1-12.1 (every A-7 dependency in the workspace table); plan collision table (`Cargo.toml` racine owned by lane F); archi § 3.8 and spec CONFLICT-ST35-3 (propose crate-local versions)
- **Tasks**: T-8, T-9
- **Description**: the plan puts `leptos`, `web-sys`, `wasm-bindgen`, `js-sys` in the crate with their own versions and does not touch the root `Cargo.toml` or the decision record.
- **Proof**: against RG-STA1-12.1 and the record's rule; also `rule_shared` fails as soon as a second crate uses one of them. The root `Cargo.toml` is lane F's file: no gate or request to lane F exists in the plan.

### [MAJOR] F-7: A hostile web page can starve the live update
- **Axis**: Sécurité & intégrité
- **Source**: SPEC RG-ST35-3.2 (Origin checked on writes only), 4.5 (cap 8, oldest answered `204`); archi 3.3
- **Tasks**: T-3, T-5
- **Description**: `GET /api/changes` passes the Host check when a page fetches `http://localhost:<port>/...`, and reads carry no Origin rule. A page can park 8 requests and keep evicting the real page's parked request, or re-issue reads in a loop.
- **Proof**: the real page gets `204`, re-parks, is evicted again: a churn that costs CPU at the very moment the performance guard is meant to hold; no row in the matrix or in T-5 tests this, while AC-3 "stays responsive for the others" is a story promise.

### [MAJOR] F-8: The memory bound is measured on an empty store
- **Axis**: Edge cases
- **Source**: SPEC RG-ST35-4.3, 2.4 (initial `last` read once); `Store::writes_since` ("each decoded and validated"); plan T-5, T-7; S6 §4 ("the real server will grow, hence the margin")
- **Tasks**: T-5, T-7, T-12
- **Description**: start-up reads the whole journal to find the last position, and the footprint script runs on a temporary store with no data. The 50 MiB and 0.5 % thresholds are never checked against a realistic store (the cadre plans 1,000 items for display time in ST-06).
- **Proof**: RSS after start-up on a large journal is unknown; the guard can be green on CI and red on the pilot's store a month later.

### [MAJOR] F-9: Refusal logging is not verified end to end
- **Axis**: Complétude
- **Source**: SPEC RG-ST35-3.6, AC-3.6, "Cas d'erreur … refus, journalisé" (RG-25.15)
- **Tasks**: T-3, T-4
- **Description**: T-3 tests the rate limiter on a fake clock; T-4 asserts statuses and store state. No row asserts that a refused request writes one line to standard error with the fields of 3.6 (rule id, truncated path and value, no body), nor that a flood writes few lines. The plan also does not say how `serve` knows the agent's log file to truncate (P-6): by hand it runs with a terminal as stderr.
- **Proof**: the "logged" half of RG-25.15 can regress unseen; truncating a path built from `HOME` in tests could touch a real file if mis-set.

### [MAJOR] F-10: INV-ST35-7 has no test that can fail
- **Axis**: Complétude
- **Source**: SPEC RG-ST35-2.2 ("`check_pilot` applied with `UiUser`") vs RG-ST35-3.5 (pilot-only refused before any call); AGENTS.md "Tests must be able to fail"; plan T-6 wrong case ("or document why not observable")
- **Tasks**: T-1, T-4, T-6
- **Description**: the invariant is asserted by a test "or a justification": no observable difference is planned. And the plan refuses pilot-only itself, so `check_pilot` with `UiUser` is never executed by ST-35.
- **Proof**: the two spec rules conflict in practice, and the invariant is unverified.

### [MINOR] F-11: The human gate omits the UX criteria and the launchd runtime rows
- **Source**: `01b_ux.md` § 7 (reconnecting within 5 s, empty state, banner, contrast), SPEC matrix US-4 rows 5 to 7, AC-2.4 (2 s end to end)
- **Tasks**: T-9, T-10, T-11
- **Description**: G-2 asks for the list and the live update only; the other criteria and the crash-restart rows have no check, not even a manual one.

### [MINOR] F-12: T-4 is too large and leaves details open
- **Source**: plan T-4 (about 35 matrix rows, L); archi 3.5
- **Description**: no checkpoint inside the task. Open details: signals must be blocked in the main thread before `tiny_http` starts its threads (else the mask does not apply to them); duplicate `input` parameter, percent-decoding, non-UTF-8 query; `HEAD`.

### [MINOR] F-13: `trunk build` in CI needs the network
- **Source**: plan T-12 (`71`), risks R-1 to R-10
- **Description**: `trunk` fetches `wasm-bindgen` tooling at build time; a pinned version and offline behaviour are not in the risks.

### [MINOR] F-14: The CLI's courtesy signals are skipped by `serve` without a stated rule
- **Source**: archi 3.1 (`show_and_mark` not called), `main.rs` `execute`, conformance check 5 (compares store writes)
- **Description**: marks written by the CLI path but not by the GUI path could differ in the compared writes when a signal is pending.

## Axes without fault
- **Régressions on the existing code**: PR 1 is behaviour-neutral with a clear proof (existing tests unchanged).
- **Sécurité of the pure rules**: Host, Origin, method and header rules are specified by literal rows and covered by T-2 and T-4.
- **Cohérence of the PR order**: PR 1 → 2 → 3, CI-35 last; the dependency on CI-1 is declared.

## Recommendation
Return to the Planner for F-1 to F-10; F-11 to F-14 may be folded or recorded. No second iteration is needed if v2 folds them and the specs are amended where the plan changed a value (F-5).
