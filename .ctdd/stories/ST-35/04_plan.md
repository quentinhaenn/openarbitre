# Implementation Plan — ST-35: `arbitre serve` and the local PWA

## Traceability
- Inputs: `01_story.md`, `01b_ux.md`, `02_specs.md` (v2), `03_archi.md`; cadre `04_plan.md` v4.1 § ST-35, § Collisions, § A-7, § "Gestes réservés à Quentin" (CI-35); `.ctdd/spikes/S6.md`.
- Date: 2026-12-05 · Status: v2 (folds DA F-1 to F-14, `05_da_review.md`; v1 in `history/04_plan_v1.md`). Specs amended to v3 by "Amendments from plan v2" in `02_specs.md`.
- Cadre budget: size M, arbitration medium, duration 296 min. **Mutation runs are suspended this sprint: no task runs `cargo mutants`.** "Wrong case tried" (AGENTS.md) still applies: each test group is broken once and watched fail, said in the PR.

## Technical context
- **Codebase**: `arbitre` (binary; `main.rs` dispatch; `store.rs`; `modules.rs`), `arbitre-core` (frozen), `arbitre-sqlite`, merged modules `arbitre-plan`, `arbitre-diff`. New: `serve/` in `arbitre`, crate `arbitre-web`, `call.rs`.
- **Stack**: Rust 2024; `tiny_http` 0.12.0, `libc` 0.2.191 (declared); Leptos CSR + `trunk` for the PWA; shell + awk for the CI scripts.
- **Patterns**: catalogue as the single source; store opened per call; pure functions with the OS/home passed in; test-only hooks behind `test-actions`; surfaces registry; results through `finish`/`render`.

## Decisions taken by this plan (within the specs' latitude)
- **P-1 (KISS)**: no new trait. `serve` is functions: pure rule functions (`expose.rs`, `log.rs`, `agent.rs` plist) and a thin impure shell.
- **P-2**: **three code PRs plus CI-35**: PR 1 `call.rs` extraction alone (refactor, shared with lane F's ST-07); PR 2 server (everything testable without a browser or launchd); PR 3 PWA crate + agent install. CI-35 is a separate `ci-change` PR touching no `crates/` path (judge rule).
- **P-3**: `--port 0` is accepted and means "any free port"; the first stdout line of `serve` is `listening: http://127.0.0.1:<port>`. Reason: tests need ephemeral ports without a race; by hand and under launchd the port is the fixed default. Spec RG-ST35-1.2 reads "fixed unless 0".
- **P-4**: the GUI test surface starts one server per call (spawn, request, kill). `ponytail:` cache one per store path if the conformance run exceeds its timeout (R-6).
- **P-5**: the test HTTP client is ~40 lines of raw `TcpStream` in `support/surfaces/gui.rs` (needs to forge `Host` and `Origin`); `pub fn` there, reused by `tests/serve.rs`. No HTTP client dependency.
- **P-6 (F-5, F-9; specs amended)**: refusal log capped **per process**: at most 1 line per second sustained (burst 10), at most 1 MiB written per run, then one "log full" line and silence. `serve` never truncates or opens any file other than the store and `<data>/web/` (no log-file path in `serve`). Total growth is at most 1 MiB per server run; restarts are throttled to one per 30 s. Reason: AC-3.6; 10 lines/s could fill a disk over weeks under attack.
- **P-7 (F-5; specs amended)**: no `Nice`. `ProcessType = Background` and `LowPriorityIO = true` already lower scheduling priority; one key fewer to justify.
- **P-8**: `serve install` binary path is `std::env::current_exe()` canonicalised; `--web <dir>` defaults to `crates/web/dist` relative to the current directory.
- **P-9**: the start-up store check opens the store once and drops it; per-call opens follow.
- **P-10**: the CI idle script uses the dev-profile binary (`cargo build --locked -p arbitre`), starts it on a temp store created by one CLI call, waits 5 s (start-up burst), then measures 60 s. Threshold 2 voluntary switches per second (S6); first CI run decides tightening, in a later `ci-change` PR outside ST-35.
- **P-11**: `docs/decisions/ST-35-serve.md` holds the *why* (parked requests, feedback loop, `tiny_http` limits, no embedding, thresholds, signals not shown by `serve` (F-14)); code comments stay one line with a pointer.

## Decisions folding the DA review (v2)
- **P-12 (F-1)**: `serve` uses `store::open_existing` at start and on every call, never `store::open`. Absent store at start → exit 1, message `no store at <path>: run any arbitre command once to create it`, nothing listening. A call finding no store (deleted while running) → the tool-error document `storage_unavailable` ("the store no longer exists"), server keeps running, next call after restore works. `serve install` creates no store.
- **P-13 (F-2)**: on every request the enabled set is read from the store and the catalogue built, exactly as `run` does (`foundation::enabled` + `modules::catalog`); `GET /api/actions` and calls use that catalogue; a disabled module's action answers the `module_not_enabled` document. No cache.
- **P-14 (F-3)**: `routes` calls `conforms(&action.input, &input)` before `call`; failure (wrong type, unknown key, missing required, non-object body, duplicate `input` parameter) → usage document id `input_invalid`, HTTP 400, nothing executed.
- **P-15 (F-4)**: every handler runs inside `catch_unwind` (function `contain`, pure and unit-tested with a panicking closure): a panic answers the `internal_error` tool-error document, HTTP 500, one log line; the worker continues.
- **P-16 (F-5)**: the specs are amended in place (`02_specs.md`, "Amendments from plan v2") for P-3, P-6, P-7, P-12, P-14, P-15, P-18, P-21; matrix rows changed accordingly.
- **P-17 (F-6)**: T-8 declares `leptos`, `wasm-bindgen`, `web-sys`, `js-sys` in root `[workspace.dependencies]` (default features off, features added by the crate) and adds their rows to `docs/decisions/ST-01-dependencies.md`; this touches lane F's root `Cargo.toml` and is a foundation amendment: **gate G-4**. Exact versions are those `cargo add` resolves at T-8 (recorded in the PR). `rule_shared` is satisfied by construction.
- **P-18 (F-7)**: a request on `/api/` carrying an `Origin` that is not own is refused, reads included; a request carrying `Sec-Fetch-Site` other than `same-origin` or `none` is refused (`cross-site`, `same-site`: another local web app is refused too). Browsers send that header on `no-cors` requests where they send no `Origin`. Absent headers (curl, tests, old browsers) are accepted: residual documented. The parked list keeps "answer the oldest `204` when full" (zombie parks from reloaded tabs must not lock the live page out).
- **P-19 (F-8)**: the footprint script and a Linux process test run on a **seeded store of 1,000 items** (`arbitre plan add` loop in the script; a seeding helper over `SqliteStore` in the test); T-5 first measures the start-up cost of `writes_since` on it. If peak RSS after start exceeds 50 MiB less the S6 margin (30 MiB), stop: request from lane F a head-position query on `arbitre-sqlite` (**G-5**, amendment of the adapter), do not ship a full-journal read.
- **P-20 (F-9)**: process rows assert the log: one refused request writes exactly one stderr line carrying the rule id, method, truncated path and value, never a body; a flood of 200 refusals in under 1 s writes at most 11 lines then the summary.
- **P-21 (F-10; specs amended)**: `call` is reached through an injected function in `routes.rs` (`fn` pointer, test double records the author): unit test asserts `Author::UiUser` for a read and a write. `check_pilot` with `UiUser` is a no-op; in ST-35 the only pilot gate is `presence_required` before `call` (ST-36 replaces it with the window). Spec RG-ST35-2.2 reworded.
- **P-22 (F-11)**: G-2 lists the UX criteria (list, live update, `kill` the server then "reconnecting" within 5 s then "live" after restart, empty store sentence, module-not-enabled banner, both colour schemes) and one observed `kill -9` restart no sooner than 30 s.
- **P-23 (F-12)**: T-4 split into T-4a (process: arguments, bind, store check, signals masked **before** the server is created, workers, stop, listening line) and T-4b (routes, validation, panic containment, pilot refusal, static files); `HEAD` answered as `GET` without body; query parsing is a pure function (`parse_query`) with rows for percent-decoding, non-UTF-8, duplicate `input`.
- **P-24 (F-13)**: R-11 added; `71` runs `trunk build --locked`-style pinned (version check like other tools); failure to download tooling is a red check with the message, no silent skip.

## Pre-plan analysis

### Over-engineering detected
- **A `Server` trait / handler registry** for ST-36 to extend: ST-36 adds match arms in `routes.rs`. Skipped (P-1).
- **Connection and header caps** (spec v1): not enforceable with `tiny_http` without replacing it; specs v2 dropped them, residual documented.
- **Service worker / offline**: out (story US-6).
- **Event stream (SSE) and threads per client**: replaced by parked requests (archi 3.3).
- **A shared store handle or pool**: per-call open is enough.

### Under-engineering detected
- **Dispatch lives in `main.rs`** (archi 3.1): PR 1 fixes it before anything else.
- **The self-signalling loop** (server's own opens touch `-wal`/`-shm`): the watcher must compare store positions (archi 3.4); a test fails if reads signal.
- **A-7 lists `p256`/`sha2`/`base64ct` for `serve`**, unused here: nothing to do, noted.
- **CI-1 not merged** (`TRUNK_VERSION`, trunk install in `ci.yml`): CI-35's `71-st35-pwa-build.sh` needs it (D-3).

### Risks
| # | Risk | Prob. | Impact | Mitigation |
|---|---|---|---|---|
| R-1 | Leptos compiled natively slows or breaks `cargo test/clippy --workspace` (members = `crates/*`) | Medium | CI time, red lint | T-8 does this first; fallback `default-members` in root `Cargo.toml` (foundation amendment, lane F) or a `cfg(target_arch = "wasm32")` body in `main.rs` of the crate with an empty native `main` |
| R-2 | `Author::UiUser` changes a result (creator/actor fields) so `(code, doc)` parity breaks | Medium | T-6 red | read how `author` reaches documents; if real, the difference is the catalogue's and the parity test compares as the contract says: stop and report to lane F, do not special-case |
| R-3 | kqueue/inotify subtleties: `-wal` deleted and recreated, event before registration, rename | Medium | missed or looping signals | watch the directory + files, re-arm, one `writes_since` check after registering; tests for create/delete and for no feedback |
| R-4 | A parked `tiny_http` request is dropped on shutdown without answer | Low | client sees reset | answer all parked with 503 on stop (T-5) |
| R-5 | CI-1 not merged when CI-35 is ready | Medium | `71` cannot land | D-3: CI-35 waits for CI-1; if late, `71` is split out and `70` goes alone |
| R-6 | Conformance with one spawn per call exceeds time | Medium | T-6 slow | P-4 cache per store |
| R-7 | Linux idle bench noisy or above 2/s from `tiny_http` pool threads at start | Medium | red CI | 5 s settle, measure, adjust threshold with the first run's data in the CI-35 PR |
| R-8 | Real `launchctl` behaviour differs from the fake (domain, `bootstrap` flags, throttle) | Medium | install does not work on the Mac | gate G-2: Quentin runs install on his Mac and confirms; the agent never loads a real agent unasked |
| R-9 | `serve` code is unix-only (`libc`) in a workspace that otherwise compiles anywhere | Low | Windows build breaks | `#[cfg(unix)]` on `serve/watch.rs` and signal code; non-unix `serve` answers a refusal `unsupported` (3 lines); no Windows CI exists |
| R-10 | Static path handling bug (traversal, symlink) | Low | file disclosure | canonicalise, require prefix, refuse symlinks, 4 test rows |
| R-11 | `trunk` downloads `wasm-bindgen` tooling at build: network, version drift | Medium | `71` flaky or red | pin versions in `tools.env` (CI-1), red with a clear message, no skip |
| R-12 | `writes_since` from the start reads the whole journal (P-19) | Medium | memory above the bound on a real store | measured in T-5 on 1,000 items; G-5 if over |
| R-13 | `Sec-Fetch-Site` absent in older browsers | Low | the P-18 rule does not apply there | Origin rule still applies in CORS mode; residual documented |

## Human gates
- **G-1** (before PR 1 is opened): lane F agrees to `call.rs` and the small `main.rs` change (collision table). Asked in the PR 1 description; recommendation: go.
- **G-2** (before PR 3 is declared done): Quentin runs `arbitre serve install` on the Mac and checks the list in P-22 (list, live update, reconnecting/live after a kill and restart, empty store, module-not-enabled banner, both colour schemes, one `kill -9` restart no sooner than 30 s). Agents do not load a launchd agent on their own.
- **G-3**: `ci-change` label on CI-35 (Quentin alone).
- **G-4** (before PR 3's first commit): lane F agrees to the root `Cargo.toml` and `ST-01-dependencies.md` rows for the PWA dependencies (P-17).
- **G-5** (only if T-5's measure fails, P-19): lane F adds a head-position query to `arbitre-sqlite`.

## Tasks

### PR 1 — `call.rs` (branch `st-35/pr1`, from `main`)

#### T-1: Zones file and the `call` extraction
- **Zone**: Generic
- **Specs**: RG-ST35-2.2 (author), archi 3.1
- **Depends on**: G-1
- **Description**: write `.ctdd/stories/ST-35/zones.toml` (Std: `serve/expose.rs`, `serve/log.rs`, `serve/changes.rs`, `serve/agent.rs`; Gen: the other new files, `call.rs`, `crates/web/**`, the new tests and `gui.rs`; no Full file); move "open store, dispatch by first word, `settle`" out of `execute` in `main.rs` into `crates/cli/src/call.rs`, signature `call(action, input: Value, author: Author, modules, handle: Located-like)`; `execute` keeps clap input and the signal display and calls it; move the `settle` unit test with it.
- **Deliverable**: `crates/cli/src/call.rs`, edited `main.rs`, `zones.toml`.
- **Completion**: no behaviour change: every existing test green unchanged (`scripts/ci.sh`); `main.rs` shrinks; `rg "foundation::execute"` shows one call site.
- **Effort**: S

### PR 2 — the server (branch `st-35/pr2`, after PR 1 merged)

#### T-2: Exposure rules, pure
- **Zone**: Supporting (Std)
- **Specs**: RG-ST35-3.1, 3.2, 3.3 (method rule), 3.4, 3.7; INV-ST35-2, 3, 4, 5, 6
- **Depends on**: T-1
- **Description**: `serve/expose.rs`: `host_ok`, `origin_ok(method, path, origins, port)` (writes need an own Origin; any request on `/api/` carrying a foreign Origin is refused, P-18), `fetch_site_ok(value)` (P-18), `method_allowed(kind, method)`, `security_headers(kind)`, body bound constant and `body_ok(content_length)`. No I/O.
- **Deliverable**: `crates/cli/src/serve/expose.rs` with unit tests on literal values: every Host row of matrix 3 (rows 1 to 7 incl. upper case, look-alike, other port, `[::1]`, trailing dot, missing, duplicate), every Origin row (own, other, `null`, absent on `POST`, two Origins, absent on `GET`, foreign on an API `GET`), `Sec-Fetch-Site` values (`same-origin`, `none` accepted; `cross-site`, `same-site` refused; absent accepted), headers contain `frame-ancestors 'none'` and `nosniff`, no `Access-Control-` ever, body limit boundary (1 MiB exact accepted, +1 refused).
- **Completion**: tests green; wrong case: make `host_ok` accept a suffix match, watch row 3 fail.
- **Effort**: S

#### T-3: Refusal log and change registry, pure
- **Zone**: Supporting (Std)
- **Specs**: RG-ST35-3.6 (as P-6), 4.5; INV-ST35-6
- **Depends on**: T-1
- **Description**: `serve/log.rs`: `RefusalLog` over an injected clock: 1 line/s sustained, burst 10, 1 MiB per run, then one "log full" line (P-6; no file handling). `serve/changes.rs`: generation counter and parked list (cap 8, oldest answered `204`), `park`, `bump_and_answer`, `answer_all(status)`; parked items are an opaque handle type with a `respond` closure so tests need no socket.
- **Deliverable**: both files with unit tests (burst then throttle on literal clock values; byte cap boundary; ninth park evicts the oldest with 204; answer after bump gets the new generation; `answer_all(503)`).
- **Completion**: green; wrong case: cap 9 instead of 8, watch the eviction test fail.
- **Effort**: S

#### T-4a: The process: arguments, bind, store check, signals, workers, stop
- **Zone**: Generic
- **Specs**: RG-ST35-1.1 to 1.3, 1.5; INV-ST35-1; PROP-ST35-1
- **Depends on**: T-2, T-3
- **Description**: `serve/mod.rs`: `run(args) -> Done` with a clap sub-command `serve [--port N] [--store P] [--web DIR]` (`install`/`uninstall` words reserved for T-10); signals `SIGINT`/`SIGTERM` blocked with `pthread_sigmask` **before** the `tiny_http` server is created (its threads inherit the mask), then a `sigwait` thread, main thread parked (archi 3.5); bind `127.0.0.1` only, port-in-use message; start-up store check with `open_existing` (P-12); `listening:` line (P-3); four worker threads on `recv()` calling a `handle(request)` stub that answers 404; stop within 2 s; one line in `main.rs` routing the word `serve`; `Cargo.toml` lines `tiny_http`, `libc` (`workspace = true`).
- **Deliverable**: `crates/cli/src/serve/mod.rs`, `main.rs` line, `Cargo.toml`; `crates/cli/tests/serve.rs` (required-features `test-actions`) with matrix US-1 rows 1 to 5 and 8 (start, non-loopback connection refused when the host has another address, `--port 9000` via the printed line, port taken, absent store: exit 1 and message of P-12, SIGTERM exit 0 within 2 s; SIGINT likewise).
- **Completion**: green on macOS and Linux; the non-loopback row prints its reason and passes when the host has no other address (the one allowed skip, no `#[ignore]`); wrong case: bind `0.0.0.0`, watch the non-loopback row fail.
- **Effort**: M

#### T-4b: Routes, validation, containment, static files
- **Zone**: Generic
- **Specs**: RG-ST35-1.4, 2.1, 2.2 (as amended), 2.3, 2.5, 3.5, 3.6, 3.7, 4.6, 6.1 (routes); INV-ST35-4, 5, 6, 7, 9, 10; PROP-ST35-2, 4
- **Depends on**: T-4a
- **Description**: `serve/routes.rs`: order host → Sec-Fetch-Site → method/origin → route → body bound → catalogue rebuilt from the store (P-13) → `conforms` on input (P-14) → `call` through an injected function with `Author::UiUser` (P-21), all inside `contain` (P-15); `GET /api/actions`; `GET /api/<action>?input=<JSON>` (pure `parse_query`, P-23) for reads, `POST` for writes, `405` when the method does not match `mutating`; `HEAD` as `GET` without body; `pilot_only` → refusal `presence_required` before `call`; per-call `open_existing` (P-12); static files from `<data>/web/` with canonical-path check, symlinks refused, plain "not installed" page, manifest and icon routes else `204`; headers from T-2; refusals logged by T-3 (one line, P-20); `serve/refresh.rs` (empty with a one-line rule).
- **Deliverable**: `routes.rs`, `refresh.rs`; unit tests (`parse_query` rows, `contain` with a panicking closure, injected-`call` author test); `tests/serve.rs` raw-HTTP rows: matrix US-1 rows 6 and 7, US-2 rows 1 to 8 and 11, US-3 rows 1 to 18 (as amended), US-6 rows 1 and 2, plus the new rows of the amendments (input wrong type, extra key, missing required, non-object body, duplicate `input`; `Sec-Fetch-Site: cross-site` refused; foreign Origin on an API `GET`; module enabled by the CLI while serve runs then listed and callable, disabled then gone; one refused request writes exactly one log line with the P-20 fields; 200 refusals write at most 11 lines), each asserting literal statuses and that the store is unchanged after a refused write.
- **Completion**: tests green on macOS and Linux; wrong cases: drop the Origin check (US-3 rows 8 to 10 fail), let `GET` call a write (row 12 fails), skip `conforms` (input rows fail), cache the catalogue (module rows fail).
- **Effort**: L

#### T-5: Watcher and `/api/changes`
- **Zone**: Generic
- **Specs**: RG-ST35-2.4, 4.1, 4.5; PROP-ST35-3
- **Depends on**: T-4b
- **Description**: `serve/watch.rs` with one `fn watch(dir: &Path, wake: impl Fn())` per OS (`#[cfg(target_os = "macos")]` kqueue, `#[cfg(target_os = "linux")]` inotify), 100 ms coalescing by one-shot sleep after an event, then `writes_since(last)` and `bump_and_answer` only if a newer write exists; initial `last` read once at start **and its cost measured first on a seeded store of 1,000 items (P-19, G-5 if peak RSS after start exceeds 30 MiB)**; check once after registering; watch setup failure logged once and the page then never gets `live` (RG-ST35-2.4 last point). Route `GET /api/changes?since=n`. On stop, `answer_all(503)`.
- **Deliverable**: `serve/watch.rs`, route in `routes.rs`, rows in `tests/serve.rs`: CLI write → parked request answered within 500 ms (matrix US-2 row 9); **no feedback**: with a parked request, 20 `GET` reads produce no answer within 1.5 s; `-wal` deletion and recreation (last CLI process closes) still signals the next write; no page open, a CLI write causes no work visible as a bump (generation stays readable by the next `since=` call); watcher setup failure row (watched directory removed before start); Linux-only test that VmRSS after start on the seeded store stays under 50 MiB; nine parked requests: the oldest answers 204, eight stay.
- **Completion**: tests green on both OS; wrong case: signal on any file event (no position check), the no-feedback row fails.
- **Effort**: L

#### T-6: The GUI test surface and the generic parity
- **Zone**: Generic
- **Specs**: RG-ST35-2.1, 2.3; PROP-ST35-2; A-2
- **Depends on**: T-4b
- **Description**: `crates/cli/tests/support/surfaces/gui.rs` (`Gui`, `pilot()` true; `actions()` from `GET /api/actions`; `call()` spawns serve on the `Env` store and vars, sends the right method and an own-origin `Origin` for writes, parses the document, kills the server) and the pub raw client of P-5; one line in `all()` of `surfaces/mod.rs`. Run `conformance`, then fix what it shows.
- **Deliverable**: the two files; conformance green with `fake-a`, `fake-b`, `plan`, `diff` registered.
- **Completion**: `cargo test -p arbitre --all-features --test conformance` green; a pilot-only name appears only in GUI `actions()`; R-2 outcome written in the PR if a difference showed up; wrong case: make the catalogue cached or the action list static and see checks 1 and 2 fail. The author invariant is proved by T-4b's injected-`call` unit test, not here.
- **Effort**: M

#### T-7: Idle guarantees, decision record, local measure
- **Zone**: Generic
- **Specs**: RG-ST35-4.1, 4.3, 4.6; INV-ST35-9, 10 (docs); PROP-ST35-6
- **Depends on**: T-5, T-6, and the T-12 footprint script (built on its own branch, D-2)
- **Description**: Linux-only test `idle_threads` in `tests/serve.rs` (`#[cfg(target_os = "linux")]`): start, wait 2 s, list `/proc/<pid>/task/*/comm` and require the documented set (accept, pool ≥ 4 and ≤ 6, watcher, signal, worker); `docs/decisions/ST-35-serve.md` (P-11, CONTRIBUTING pointer in README of the repo, one paragraph "Running the server"); run `scripts/local/serve-footprint.sh` on the Mac from the CI-35 branch against the PR 2 release binary, **on the seeded 1,000-item store** (P-19), and paste the numbers in the PR 2 body.
- **Deliverable**: test, decision record, README paragraph, PR body numbers (CPU %, peak RSS, wake-ups line from `top`).
- **Completion**: CPU < 0.5 %, RSS < 50 MiB on the Mac; thread-set test green on Linux CI; wrong case: add a sleeping thread, watch `idle_threads` fail.
- **Effort**: M

### PR 3 — PWA and agent (branch `st-35/pr3`, after PR 2 merged)

#### T-8: `arbitre-web`: crate, pure view model, workspace health
- **Zone**: Generic
- **Specs**: RG-ST35-7.1; PROP-ST35-8
- **Depends on**: PR 2 merged, G-4
- **Description**: after G-4, declare `leptos`, `wasm-bindgen`, `web-sys`, `js-sys` in root `[workspace.dependencies]` with their rows in `docs/decisions/ST-01-dependencies.md` (P-17); then run `cargo clippy --workspace --all-targets` with an empty crate that depends on Leptos (R-1) and decide the fallback if red; then `crates/web` (`Cargo.toml` name `arbitre-web`, edition/license from the workspace, `arbitre-core` dependency only) with `lib.rs`: `rows(&Value) -> Result<Vec<Row>, Banner>` from the `item list` document, overdue text marker, `Screen` (loading, empty, banner, table, reconnecting), `Conn` state transitions (live ⇄ reconnecting). Native tests on literal documents (including the empty store and the `module_not_enabled` document).
- **Deliverable**: `crates/web/{Cargo.toml,src/lib.rs}`; tests; `scripts/ci.sh` green locally.
- **Completion**: `cargo test -p arbitre-web` green; wrong case: drop the overdue marker, watch its test fail.
- **Effort**: M

#### T-9: Leptos mount, fetch loop, manifest, icons
- **Zone**: Generic
- **Specs**: RG-ST35-6.1, 7.1
- **Depends on**: T-8
- **Description**: `main.rs` (mount, `fetch` of `/api/arbitre.item.list`, change loop `GET /api/changes?since=`, reconnect with a short pause only after a failure, never at rest), `index.html`, `Trunk.toml` (output `dist/`), `manifest.webmanifest`, `icon.png` and `apple-touch-icon.png` (flat square generated once by a throwaway script), CSS with `prefers-color-scheme`, contrast ≥ 4.5:1 checked by computing the ratio on the two palettes in a native test.
- **Deliverable**: crate files; `trunk build` produces `dist/` containing `index.html`, wasm, js, manifest, icons.
- **Completion**: `trunk build` green locally; `serve --web crates/web/dist`… (see T-10) shows the list in a real browser, checked by the agent with `curl` for the routes and by Quentin at G-2 for the page itself.
- **Effort**: M

#### T-10: `serve install` and `uninstall`
- **Zone**: Supporting (Std) for the plist text; Generic for the rest
- **Specs**: RG-ST35-4.4, 5.1, 5.2; INV-ST35-8; PROP-ST35-7
- **Depends on**: T-9
- **Description**: `serve/agent.rs`: `plist(binary, port, store_env, home) -> String` (keys of 4.4 without `Nice`, P-7, `ThrottleInterval` 30), `install(os, home, uid, binary, web_src, data_dir, launchctl)`, `uninstall(...)`; `launchctl` command read from `ARBITRE_LAUNCHCTL` only under `test-actions`; `serve install|uninstall` words go through `finish`; output keys `address`, `agent`, `interface`, `log`.
- **Deliverable**: `agent.rs` with unit tests on the literal plist text and on `os = "linux"` refusal; `crates/cli/tests/serve_agent.rs`: fake `launchctl` script that records its arguments, temporary `HOME`, one run of every row of matrix US-5 (1 to 8), second run prints the same four lines.
- **Completion**: green; wrong case: remove `ProcessType` from the plist, watch the literal-text test fail.
- **Effort**: M

#### T-11: README and G-2
- **Zone**: Generic
- **Specs**: AC-5.x, UX § 3
- **Depends on**: T-10
- **Description**: README section "The local interface" (build `trunk build`, `arbitre serve install`, log path, `launchctl print` one-liner, uninstall, residual risk); PR 3 body asks Quentin for G-2.
- **Deliverable**: README text; PR 3 body.
- **Completion**: G-2 (list of P-22) answered by Quentin.
- **Effort**: S

### PR 4 — CI-35 (branch `st-35/ci`, from `main`, label `ci-change` set by Quentin)

#### T-12: The three scripts
- **Zone**: Generic (scripts)
- **Specs**: RG-ST35-4.2, 4.3; PROP-ST35-5, 6
- **Depends on**: T-4b for a binary to measure; **written and tried early on a branch from `main` plus PR 2's binary** (D-2); merged after PR 2 and PR 3; needs CI-1 for `trunk` (D-3)
- **Description**: `scripts/ci.d/70-st35-serve-idle.sh` (Linux: builds, creates a temp store, starts serve with `--port 0`, 5 s settle, 60 s window, sums `voluntary_ctxt_switches` from `/proc/<pid>/task/*/status` before and after, fails above 2/s, fails if the server did not print `listening:` within 10 s or the thread sum is zero; on macOS prints "Linux only" and succeeds, but fails when `GITHUB_ACTIONS=true` on a non-Linux runner), `scripts/ci.d/71-st35-pwa-build.sh` (`trunk build` of `crates/web` with the pinned version check like the other tools), `scripts/local/serve-footprint.sh` (release binary, store seeded with 1,000 items by an `arbitre plan add` loop, 10 min, `ps` CPU and RSS every 10 s, `top -l` wake-ups on macOS, thresholds 0.5 % and 50 MiB, never called by `ci.sh`). No path under `crates/` is touched.
- **Deliverable**: three scripts.
- **Completion**: `scripts/ci.sh` green on Linux CI; **wrong case tried**: a local patch adding a 100 ms loop to `serve` makes `70` fail (output pasted in the PR body); the clean binary passes; footprint numbers pasted.
- **Effort**: M

## Order of execution
```
G-1 → T-1 (PR 1) ─→ T-2, T-3 ─→ T-4a ─→ T-4b ─→ T-5 ─┐
                                                └→ T-6 ─┴→ T-7 (PR 2) ─→ G-4 → T-8 → T-9 → T-10 → T-11 (PR 3, G-2)
T-12 (scripts, tried on a side branch after T-4b) ──────────────→ PR 4 after PR 2 and PR 3 and CI-1 (G-3)
```
T-2 and T-3 are independent; T-5 and T-6 are independent after T-4b.

## Dependencies
- **D-1**: ST-A1 PR 1 and PR 2, ST-05, ST-22 merged (satisfied at `main` 5a4e2c0).
- **D-2**: T-7 needs the footprint script, which lives in the CI-35 PR: the script is written on its own branch right after T-4b and used from there; it reaches `main` only via PR 4.
- **D-3**: PR 4 waits for CI-1 (`TRUNK_VERSION` in `scripts/tools.env`, `trunk` installed in `ci.yml`). Not merged at 2026-12-05.
- **D-4**: lane F's agreement on `call.rs` (G-1) and no other lane touching `main.rs` between PR 1 and PR 2.

## C-TDD invariants and properties
| Item | Tasks | Verification |
|---|---|---|
| INV-ST35-1 loopback only | T-4a | process test: listening address, non-loopback connection refused |
| INV-ST35-2, 3 Host, Origin | T-2, T-4b | literal-value unit tests + raw-HTTP rows 1 to 11 + `Sec-Fetch-Site` and foreign-Origin read rows |
| INV-ST35-4 no write by GET | T-4b | rows 12 and store-unchanged assertion |
| INV-ST35-5 headers | T-2, T-4b | unit + one raw-HTTP row per response kind |
| INV-ST35-6 body bound | T-2, T-4b | boundary unit + raw rows 17, 18 |
| INV-ST35-7 `UiUser` | T-4b | injected-`call` unit test records `Author::UiUser` for a read and a write (P-21) |
| INV-ST35-8 agent keys | T-10 | literal plist text test |
| INV-ST35-9 no loop in `refresh.rs` | T-4b, T-7 | idle thread-set test (Linux); file is empty |
| INV-ST35-10 manifest, icons | T-4b, T-9 | raw rows US-6; `trunk build` output list |
| PROP-ST35-1 bind failure | T-4a | second listener test |
| PROP-ST35-2 CLI parity | T-6 | generic conformance with the GUI surface |
| PROP-ST35-3 change signal | T-5 | CLI write wakes parked request < 500 ms; no feedback |
| PROP-ST35-4 pilot-only refused | T-4b | raw row 15 |
| PROP-ST35-5 idle wake-ups | T-12 | CI script; wrong case tried |
| PROP-ST35-6 CPU, RSS | T-5, T-7, T-12 | local script on the Mac on a 1,000-item store, numbers in PR 2; Linux VmRSS test |
| PROP-ST35-7 install/uninstall | T-10 | fake `launchctl`, temp home |
| PROP-ST35-8 first screen = `item list` | T-8, T-6 | literal view-model tests; document equality through parity |

## Arbitrations (Quentin, 2026-12-05)

- **Q1: (a)** default port 8406, changeable with `--port`.
- **Q2: (a)** installable page (web app manifest, Dock icon), no offline mode.
