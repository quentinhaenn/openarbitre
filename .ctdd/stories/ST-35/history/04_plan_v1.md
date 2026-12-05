# Implementation Plan — ST-35: `arbitre serve` and the local PWA

## Traceability
- Inputs: `01_story.md`, `01b_ux.md`, `02_specs.md` (v2), `03_archi.md`; cadre `04_plan.md` v4.1 § ST-35, § Collisions, § A-7, § "Gestes réservés à Quentin" (CI-35); `.ctdd/spikes/S6.md`.
- Date: 2026-12-05 · Status: v1 (to be challenged by the devil's advocate).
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
- **P-6 (supersedes spec 3.6/4.4 details)**: refusal log is capped **per process**: at most 1 line per second sustained (burst 10), at most 1 MiB written per run, then one "log full" line and silence; the agent log file is truncated at `serve` start when above 1 MiB. Reason: AC-3.6 "cannot grow without bound"; 10 lines/s could fill a disk over weeks under attack.
- **P-7 (supersedes spec 4.4)**: no `Nice`. `ProcessType = Background` and `LowPriorityIO = true` already lower scheduling priority; one key fewer to justify.
- **P-8**: `serve install` binary path is `std::env::current_exe()` canonicalised; `--web <dir>` defaults to `crates/web/dist` relative to the current directory.
- **P-9**: the start-up store check opens the store once and drops it; per-call opens follow.
- **P-10**: the CI idle script uses the dev-profile binary (`cargo build --locked -p arbitre`), starts it on a temp store created by one CLI call, waits 5 s (start-up burst), then measures 60 s. Threshold 2 voluntary switches per second (S6); first CI run decides tightening, in a later `ci-change` PR outside ST-35.
- **P-11**: `docs/decisions/ST-35-serve.md` holds the *why* (parked requests, feedback loop, `tiny_http` limits, no embedding, thresholds); code comments stay one line with a pointer.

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

## Human gates
- **G-1** (before PR 1 is opened): lane F agrees to `call.rs` and the small `main.rs` change (collision table). Asked in the PR 1 description; recommendation: go.
- **G-2** (before CI-35 or PR 3 is declared done): Quentin runs `arbitre serve install` on the Mac, opens the page, confirms the list and the live update, and reads `scripts/local/serve-footprint.sh` result. Agents do not load a launchd agent on their own.
- **G-3**: `ci-change` label on CI-35 (Quentin alone).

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
- **Description**: `serve/expose.rs`: `host_ok`, `origin_ok(method, origins, port)`, `method_allowed(kind, method)`, `security_headers(kind)`, body bound constant and `body_ok(content_length)`. No I/O.
- **Deliverable**: `crates/cli/src/serve/expose.rs` with unit tests on literal values: every Host row of matrix 3 (rows 1 to 7 incl. upper case, look-alike, other port, `[::1]`, trailing dot, missing, duplicate), every Origin row (own, other, `null`, absent on `POST`, two Origins, absent on `GET`), headers contain `frame-ancestors 'none'` and `nosniff`, no `Access-Control-` ever, body limit boundary (1 MiB exact accepted, +1 refused).
- **Completion**: tests green; wrong case: make `host_ok` accept a suffix match, watch row 3 fail.
- **Effort**: S

#### T-3: Refusal log and change registry, pure
- **Zone**: Supporting (Std)
- **Specs**: RG-ST35-3.6 (as P-6), 4.5; INV-ST35-6
- **Depends on**: T-1
- **Description**: `serve/log.rs`: `RefusalLog` over an injected clock: 1 line/s sustained, burst 10, 1 MiB per run, then one "log full" line; truncation helper for the log file at start. `serve/changes.rs`: generation counter and parked list (cap 8, oldest answered `204`), `park`, `bump_and_answer`, `answer_all(status)`; parked items are an opaque handle type with a `respond` closure so tests need no socket.
- **Deliverable**: both files with unit tests (burst then throttle on literal clock values; byte cap boundary; ninth park evicts the oldest with 204; answer after bump gets the new generation; `answer_all(503)`).
- **Completion**: green; wrong case: cap 9 instead of 8, watch the eviction test fail.
- **Effort**: S

#### T-4: The server: start, stop, routes, static files, call route
- **Zone**: Generic
- **Specs**: RG-ST35-1.1 to 1.5, 2.1, 2.2, 2.3, 2.5, 3.5, 4.6, 6.1 (routes); INV-ST35-1, 7, 9, 10; PROP-ST35-1, 2, 4
- **Depends on**: T-2, T-3
- **Description**: `serve/mod.rs` (`run(args) -> Done`: clap sub-command `serve [--port N] [--store P] [--web …]` with `install`/`uninstall` words reserved for T-10; bind `127.0.0.1` only; start-up store check P-9; port-in-use message; `listening:` line P-3; four worker threads on `recv()`; signal thread with `sigwait` and main thread parked; stop within 2 s; truncate log), `serve/routes.rs` (host → method/origin → route → body bound → `call` with `Author::UiUser`; `GET /api/actions`; `GET /api/<action>?input=<JSON>` reads, `POST` writes, `405` when the method does not match `mutating`; `pilot_only` → refusal `presence_required` before `call`; static files from `<data>/web/` with canonical-path check, plain "not installed" page, manifest/favicon/touch-icon from that directory else `204`; all headers from T-2; refusals logged by T-3), `serve/refresh.rs` (empty with a one-line rule), one line in `main.rs` routing the word `serve`, `Cargo.toml` lines `tiny_http`, `libc` (`workspace = true`) and `serde_json` unchanged.
- **Deliverable**: `crates/cli/src/serve/{mod,routes,refresh}.rs`; `crates/cli/tests/serve.rs` (required-features `test-actions`) with raw-HTTP rows: every matrix row of US-1 (1 to 8), US-2 (1 to 8, 11), US-3 (1 to 18) and US-6 (1 to 2) of the specs, asserting literal statuses and that the store is unchanged after each refused write (by reading the store).
- **Completion**: tests green on macOS and Linux; `127.0.0.1`-only checked by a connection to a non-loopback local address of the host when one exists (skipped with a printed reason otherwise: the one allowed skip, no `#[ignore]`); wrong cases: drop the Origin check (rows 8 to 10 fail), let `GET` call a write (row 12 fails).
- **Effort**: L

#### T-5: Watcher and `/api/changes`
- **Zone**: Generic
- **Specs**: RG-ST35-2.4, 4.1; INV: none; PROP-ST35-3
- **Depends on**: T-4
- **Description**: `serve/watch.rs` with one `fn watch(dir: &Path, wake: impl Fn())` per OS (`#[cfg(target_os = "macos")]` kqueue, `#[cfg(target_os = "linux")]` inotify), 100 ms coalescing by one-shot sleep after an event, then `writes_since(last)` and `bump_and_answer` only if a newer write exists; initial `last` read once at start; check once after registering; watch setup failure logged once and the page then never gets `live` (RG-ST35-2.4 last point). Route `GET /api/changes?since=n`. On stop, `answer_all(503)`.
- **Deliverable**: `serve/watch.rs`, route in `routes.rs`, rows in `tests/serve.rs`: CLI write → parked request answered within 500 ms (matrix US-2 row 9); **no feedback**: with a parked request, 20 `GET` reads produce no answer within 1.5 s; `-wal` deletion and recreation (last CLI process closes) still signals the next write; no page open, a CLI write causes no work visible as a bump (generation stays readable by the next `since=` call); watcher setup failure row (watched directory removed before start).
- **Completion**: tests green on both OS; wrong case: signal on any file event (no position check), the no-feedback row fails.
- **Effort**: L

#### T-6: The GUI test surface and the generic parity
- **Zone**: Generic
- **Specs**: RG-ST35-2.1, 2.3; PROP-ST35-2; A-2
- **Depends on**: T-4
- **Description**: `crates/cli/tests/support/surfaces/gui.rs` (`Gui`, `pilot()` true; `actions()` from `GET /api/actions`; `call()` spawns serve on the `Env` store and vars, sends the right method and an own-origin `Origin` for writes, parses the document, kills the server) and the pub raw client of P-5; one line in `all()` of `surfaces/mod.rs`. Run `conformance`, then fix what it shows.
- **Deliverable**: the two files; conformance green with `fake-a`, `fake-b`, `plan`, `diff` registered.
- **Completion**: `cargo test -p arbitre --all-features --test conformance` green; a pilot-only name appears only in GUI `actions()`; R-2 outcome written in the PR if a difference showed up; wrong case: make `serve` use `Author::CliUser` for one call and see the pilot check differ (or document why not observable).
- **Effort**: M

#### T-7: Idle guarantees, decision record, local measure
- **Zone**: Generic
- **Specs**: RG-ST35-4.1, 4.3, 4.6; INV-ST35-9, 10 (docs); PROP-ST35-6
- **Depends on**: T-5, T-6, and the T-12 footprint script (built on its own branch, D-2)
- **Description**: Linux-only test `idle_threads` in `tests/serve.rs` (`#[cfg(target_os = "linux")]`): start, wait 2 s, list `/proc/<pid>/task/*/comm` and require the documented set (accept, pool ≥ 4 and ≤ 6, watcher, signal, worker); `docs/decisions/ST-35-serve.md` (P-11, CONTRIBUTING pointer in README of the repo, one paragraph "Running the server"); run `scripts/local/serve-footprint.sh` on the Mac from the CI-35 branch against the PR 2 release binary and paste the numbers in the PR 2 body.
- **Deliverable**: test, decision record, README paragraph, PR body numbers (CPU %, peak RSS, wake-ups line from `top`).
- **Completion**: CPU < 0.5 %, RSS < 50 MiB on the Mac; thread-set test green on Linux CI; wrong case: add a sleeping thread, watch `idle_threads` fail.
- **Effort**: M

### PR 3 — PWA and agent (branch `st-35/pr3`, after PR 2 merged)

#### T-8: `arbitre-web`: crate, pure view model, workspace health
- **Zone**: Generic
- **Specs**: RG-ST35-7.1; PROP-ST35-8
- **Depends on**: PR 2 merged
- **Description**: first run `cargo clippy --workspace --all-targets` with an empty crate that depends on Leptos (R-1) and decide the fallback if red; then `crates/web` (`Cargo.toml` name `arbitre-web`, edition/license from the workspace, `arbitre-core` dependency only) with `lib.rs`: `rows(&Value) -> Result<Vec<Row>, Banner>` from the `item list` document, overdue text marker, `Screen` (loading, empty, banner, table, reconnecting), `Conn` state transitions (live ⇄ reconnecting). Native tests on literal documents (including the empty store and the `module_not_enabled` document).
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
- **Completion**: G-2 answered by Quentin.
- **Effort**: S

### PR 4 — CI-35 (branch `st-35/ci`, from `main`, label `ci-change` set by Quentin)

#### T-12: The three scripts
- **Zone**: Generic (scripts)
- **Specs**: RG-ST35-4.2, 4.3; PROP-ST35-5, 6
- **Depends on**: T-4 for a binary to measure; **written and tried early on a branch from `main` plus PR 2's binary** (D-2); merged after PR 2 and PR 3; needs CI-1 for `trunk` (D-3)
- **Description**: `scripts/ci.d/70-st35-serve-idle.sh` (Linux: builds, creates a temp store, starts serve with `--port 0`, 5 s settle, 60 s window, sums `voluntary_ctxt_switches` from `/proc/<pid>/task/*/status` before and after, fails above 2/s, fails if the server did not print `listening:` within 10 s or the thread sum is zero; on macOS prints "Linux only" and succeeds, but fails when `GITHUB_ACTIONS=true` on a non-Linux runner), `scripts/ci.d/71-st35-pwa-build.sh` (`trunk build` of `crates/web` with the pinned version check like the other tools), `scripts/local/serve-footprint.sh` (release binary, 10 min, `ps` CPU and RSS every 10 s, `top -l` wake-ups on macOS, thresholds 0.5 % and 50 MiB, never called by `ci.sh`). No path under `crates/` is touched.
- **Deliverable**: three scripts.
- **Completion**: `scripts/ci.sh` green on Linux CI; **wrong case tried**: a local patch adding a 100 ms loop to `serve` makes `70` fail (output pasted in the PR body); the clean binary passes; footprint numbers pasted.
- **Effort**: M

## Order of execution
```
G-1 → T-1 (PR 1) ─→ T-2, T-3 ─→ T-4 ─→ T-5 ─┐
                                       └→ T-6 ─┴→ T-7 (PR 2) ─→ T-8 → T-9 → T-10 → T-11 (PR 3, G-2)
T-12 (scripts, tried on a side branch after T-4) ──────────────→ PR 4 after PR 2 and PR 3 and CI-1 (G-3)
```
T-2 and T-3 are independent; T-5 and T-6 are independent after T-4.

## Dependencies
- **D-1**: ST-A1 PR 1 and PR 2, ST-05, ST-22 merged (satisfied at `main` 5a4e2c0).
- **D-2**: T-7 needs the footprint script, which lives in the CI-35 PR: the script is written on its own branch right after T-4 and used from there; it reaches `main` only via PR 4.
- **D-3**: PR 4 waits for CI-1 (`TRUNK_VERSION` in `scripts/tools.env`, `trunk` installed in `ci.yml`). Not merged at 2026-12-05.
- **D-4**: lane F's agreement on `call.rs` (G-1) and no other lane touching `main.rs` between PR 1 and PR 2.

## C-TDD invariants and properties
| Item | Tasks | Verification |
|---|---|---|
| INV-ST35-1 loopback only | T-4 | process test: listening address, non-loopback connection refused |
| INV-ST35-2, 3 Host, Origin | T-2, T-4 | literal-value unit tests + raw-HTTP rows 1 to 11 |
| INV-ST35-4 no write by GET | T-4 | rows 12 and store-unchanged assertion |
| INV-ST35-5 headers | T-2, T-4 | unit + one raw-HTTP row per response kind |
| INV-ST35-6 body bound | T-2, T-4 | boundary unit + raw rows 17, 18 |
| INV-ST35-7 `UiUser` | T-1, T-4, T-6 | pilot check differs by author in `call` unit test; conformance |
| INV-ST35-8 agent keys | T-10 | literal plist text test |
| INV-ST35-9 no loop in `refresh.rs` | T-4, T-7 | idle thread-set test (Linux); file is empty |
| INV-ST35-10 manifest, icons | T-4, T-9 | raw rows US-6; `trunk build` output list |
| PROP-ST35-1 bind failure | T-4 | second listener test |
| PROP-ST35-2 CLI parity | T-6 | generic conformance with the GUI surface |
| PROP-ST35-3 change signal | T-5 | CLI write wakes parked request < 500 ms; no feedback |
| PROP-ST35-4 pilot-only refused | T-4 | raw row 15 |
| PROP-ST35-5 idle wake-ups | T-12 | CI script; wrong case tried |
| PROP-ST35-6 CPU, RSS | T-7, T-12 | local script on the Mac, numbers in PR 2 |
| PROP-ST35-7 install/uninstall | T-10 | fake `launchctl`, temp home |
| PROP-ST35-8 first screen = `item list` | T-8, T-6 | literal view-model tests; document equality through parity |
