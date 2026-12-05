# Functional Specifications — ST-35: `arbitre serve` and the local PWA

## Traceability
- Source: `.ctdd/stories/ST-35/01_story.md`, `01b_ux.md`; binding context: `.ctdd/cadre/02_specs.md` RG-25.12, RG-25.15 (INV-166), `03_archi.md` (items 9, 10, 12; arbitrations Q-A1, Q-A2), `.ctdd/spikes/S6.md`, `04_plan.md` v4.1 § ST-35.
- Date: 2026-12-05. Status: DRAFT v3 (amendments from plan v2 at the end; Q1 and Q2 of the story are answered by recommendation; see Questions).
- Rule ids: `RG-ST35-<US>.<n>`; invariants `INV-ST35-n`, properties `PROP-ST35-n`.

## Glossary
| Term | Definition |
|---|---|
| own origin | `http://localhost:<port>` or `http://127.0.0.1:<port>`, the port being the one the server listens on |
| loopback host | a `Host` header equal, case-insensitive, to `localhost:<port>` or `127.0.0.1:<port>` (no other form: no `[::1]`, no trailing dot, no port-less form) |
| read | a catalogue action with `mutating = false` |
| write | a catalogue action with `mutating = true` |
| call | one request naming a catalogue action and its input; answered with the action's result document, same `(code, doc)` as the CLI `--json` |
| change signal | the notice sent to open pages that the store changed |
| rest | no request in flight, no open page, no store change |
| agent | the per-user launchd job that runs `arbitre serve` |
| interface files | the built PWA, installed in `<data>/web/` |

## Specifications by user story

### SPEC-US-1: Stable local address
**Ref:** US-1

**RG-ST35-1.1: Loopback only** `@Invariant`
- **AC:** [US-1/AC-1.3]
- **Formal:** every listening socket of `serve` has address `127.0.0.1`. No option, environment variable or argument changes the address (only the port).
- **Errors:** an attempt to configure another address → usage error, nothing started.

**RG-ST35-1.2: Fixed port, explicit conflict** `@Property`
- **AC:** [US-1/AC-1.2], [US-1/AC-1.4]
- **External state:** the machine's ports. **Simulator:** a second listener on the port, in the test.
- **Formal:** the server listens on `--port` if given, else the default (8406, Q1). If the bind fails, it exits with code 1, message naming the port, nothing served. It never retries another port.

**RG-ST35-1.3: Start-up needs a readable store** `@Property`
- **AC:** [US-1/AC-1.1], edge case "store missing"
- **Formal:** `serve` locates the store with the CLI's rules (`--store`, `ARBITRE_STORE`, default) and opens it once; if that fails it exits with the CLI's error and code, before listening.

**RG-ST35-1.4: Interface files** `@Property`
- **AC:** [US-1/AC-1.1], edge case "files not installed"
- **Formal:** the interface files are read from `<data>/web/` at request time. If `index.html` is absent the server still starts; `GET /` answers 200 with a plain page naming the fix (`arbitre serve install`). A path outside `<data>/web/` (`..`, absolute, encoded) is never served (404).

**RG-ST35-1.5: Stop** `@Property`
- **AC:** [US-1/AC-1.5]
- **Formal:** on SIGINT or SIGTERM the server stops accepting, finishes or drops in-flight requests within 2 s, exits 0.

#### Matrix: US-1
| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 1 | Start with defaults | Nominal | `serve` | store readable, port free | listening on 127.0.0.1:8406 only | 1.1, 1.2 |
| 2 | Connect to the LAN address | Error | TCP to the Mac's IP:8406 | server running | connection refused | 1.1 |
| 3 | Port taken | Error | `serve` | another listener | exit 1, message names 8406 | 1.2 |
| 4 | `--port 9000` | Nominal | | | listens on 9000 only; Host and Origin rules use 9000 | 1.2, 3.1 |
| 5 | Store absent | Error | `serve --store missing.db` | no file | CLI's error and code, no listener | 1.3 |
| 6 | No interface files | Edge | `GET /` | `<data>/web/` empty | 200 plain page with the fix | 1.4 |
| 7 | Traversal | Error | `GET /../x`, `GET /%2e%2e/x` | | 404 | 1.4 |
| 8 | SIGTERM | Nominal | signal | idle | exit 0 within 2 s | 1.5 |

### SPEC-US-2: Reads and live updates
**Ref:** US-2

**RG-ST35-2.1: Call routes** `@Property`
- **AC:** [US-2/AC-2.1], [US-2/AC-2.5], [US-3/AC-3.3]
- **Formal:** routes under `/api/`: `GET /api/<action>?input=<URL-encoded JSON object>` calls a read; `POST /api/<action>` with a JSON object body calls a write. `<action>` is a catalogue action name as listed by `GET /api/actions`. The result is `200` with the CLI `--json` document for success and for catalogue refusals and tool errors alike (the document carries `error.code`); transport problems use 4xx (400 malformed, 404 unknown action, 405 wrong method for the action, 413 body too large, 431 headers too large, 503 at capacity).
- **Formal:** for every action of the build, `(code, doc)` through the route equals the CLI's on the same store and input; the `code` is returned in the document envelope, not as the HTTP status.
- **Errors:** invalid JSON or an input not conforming to the action's schema → the catalogue's usage error document (same as the CLI), HTTP 400.

**RG-ST35-2.2: Author** `@Invariant`
- **AC:** story rules
- **Formal:** every call executed by `serve` carries `Author::UiUser`; `check_pilot` is applied with it (see RG-ST35-3.5 for the missing presence).

**RG-ST35-2.3: Action list** `@Property`
- **AC:** [US-2/AC-2.5]
- **Formal:** `GET /api/actions` lists the catalogue of the enabled modules (name, summary, mutating, pilot_only), the GUI surface's `actions()`. It is the same set as the CLI's plus pilot-only actions.

**RG-ST35-2.4: Change signal** `@Property`
- **AC:** [US-2/AC-2.4], [US-4/AC-4.1]
- **External state:** the store file and its write-ahead file. **Simulator:** a second process writing through the CLI.
- **Formal:** a change to the store file or its write-ahead file, by any process, is turned into one change signal within 500 ms; a page holding the signal channel open receives it and the first screen re-reads and shows the change within 2 s end to end. Several changes inside 100 ms may collapse into one signal. With no page open, no work is done beyond the file watch.
- **Formal:** the signal carries no data (a generation number at most); the page re-reads through RG-ST35-2.1.
- **Errors:** if the file watch cannot be set up, the server starts anyway, logs it once, and pages show "reconnecting" never "live" (no silent polling fallback).

**RG-ST35-2.5: Store errors** `@Property`
- **AC:** [US-2/AC-2.3], edge cases
- **Formal:** a store busy beyond the existing wait, a store replaced or deleted, or a module not enabled returns the catalogue/CLI error document for that call; the server keeps running and serves the next call.

#### Matrix: US-2
| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 1 | List items | Nominal | `GET /api/arbitre.item.list?input={}` | 2 items | same document as `arbitre item list --json` | 2.1 |
| 2 | Parity on every action | Nominal | each action, minimal input | fresh store | same `(code, doc)` as CLI | 2.1 |
| 3 | Write by POST | Nominal | `POST /api/arbitre.item.edge.retire`, valid input | | same effect and document as CLI | 2.1 |
| 4 | Bad JSON | Error | `?input={` | | usage document, 400 | 2.1 |
| 5 | Unknown action | Error | `/api/x.y` | | 404 | 2.1 |
| 6 | Write by GET | Error | `GET /api/<mutating>` | | 405, nothing written | 2.1, 3.3 |
| 7 | Read by POST | Edge | `POST /api/<read>` | | 405 `[HYPOTHESIS]` keeps routes unambiguous | 2.1 |
| 8 | Disabled module | Error | read of a disabled module | | `module_not_enabled` document | 2.5 |
| 9 | CLI adds an item, page open | Nominal | | signal channel open | signal in < 500 ms, row shown < 2 s | 2.4 |
| 10 | No page open, 60 s | Edge | | | no wake-up beyond RG-ST35-4.2 | 2.4, 4.1 |
| 11 | Store deleted while running | Error | list | file removed | error document; next call after restore works | 2.5 |
| 12 | Watch setup fails | Error | | | start, one log line, no "live" | 2.4 |

### SPEC-US-3: Exposure (RG-25.15)
**Ref:** US-3

**RG-ST35-3.1: Host check** `@Invariant` (INV-166)
- **AC:** [US-3/AC-3.1]
- **Formal:** `accept(request) ⇒ host_ok(request.Host, port)` where `host_ok(h, p) ⇔ lower(h) ∈ {"localhost:p", "127.0.0.1:p"}`. Checked first, before routing, for every method and path including static files. Missing, empty or duplicate `Host` → refused.
- **Errors:** refused with 421 and no body detail, logged.

**RG-ST35-3.2: Origin check on writes** `@Invariant` (INV-166)
- **AC:** [US-3/AC-3.2]
- **Formal:** a request with method other than `GET` and `HEAD` is accepted only if it has exactly one `Origin` and `Origin ∈ {http://localhost:p, http://127.0.0.1:p}`. `Origin: null`, absent, or any other value → refused (403), logged.

**RG-ST35-3.3: No write by GET** `@Invariant` (INV-166)
- **AC:** [US-3/AC-3.3]
- **Formal:** for every request with method `GET` or `HEAD`, no catalogue write is executed and no store record changes, whatever path and query. (`GET`/`HEAD` handlers have no write path: they call only reads.)

**RG-ST35-3.4: Response headers** `@Invariant`
- **AC:** [US-3/AC-3.4], [US-3/AC-3.7]
- **Formal:** every response (pages, API, errors) carries `Content-Security-Policy` with `frame-ancestors 'none'` and `X-Content-Type-Options: nosniff`; API responses carry `Cache-Control: no-store`; no response carries any `Access-Control-*` header; `OPTIONS` is answered 405.
- **Note:** the page's own scripts, WASM and styles need `script-src`/`style-src` allowances the architecture settles; the CSP is as strict as the PWA allows (default-src 'self').

**RG-ST35-3.5: Pilot-only actions without presence** `@Property`
- **AC:** [US-3/AC-3.5]
- **Formal:** until ST-36 introduces the presence window, a call to a `pilot_only` action is refused with refusal id `presence_required` (message: the presence proof arrives with ST-36), nothing executed. The window is in-memory state; ST-35 holds it permanently closed.
- **Errors:** none else.

**RG-ST35-3.6: Refusal log** `@Property`
- **AC:** [US-3/AC-3.6]
- **Formal:** each refusal by RG-ST35-3.1, 3.2, 3.5 or the limits of RG-ST35-3.7 writes one line to standard error: UTC time, rule id, method, path (truncated to 200 bytes), and the offending header value truncated to 100 bytes. Never a body, never a cookie. Lines are rate-limited to 10 per second; excess is counted and one summary line is written per second. The agent's log file is size-capped by the agent setup (RG-ST35-5.1).

**RG-ST35-3.7: Request limits** `@Invariant`
- **AC:** [US-3/AC-3.1] edge, [US-4/AC-4.5]
- **Formal (v2, after `03_archi.md` § 6):** body ≤ 1 MiB (`Content-Length` above → 413 before reading; a body without length is read through a bound); a call is bounded by the store's wait (5 s). Values are constants of `serve`.
- **Residual (v2):** `tiny_http` 0.12 enforces no header-size cap, no connection cap and no read timeout; a browser page cannot produce such requests, a local process can (RG-25.15 residual risk). Not tested; documented in the README.

#### Matrix: US-3
| # | Case | Type | Input | Expected | Rule |
|---|---|---|---|---|---|
| 1 | Own page reads | Nominal | `GET`, Host `localhost:8406` | served | 3.1 |
| 2 | Rebinding | Error | Host `evil.test:8406` | 421, logged | 3.1 |
| 3 | Look-alike | Error | Host `localhost.evil.test:8406` | 421 | 3.1 |
| 4 | Other port | Error | Host `localhost:9999` | 421 | 3.1 |
| 5 | Upper case | Edge | Host `LOCALHOST:8406` | served | 3.1 |
| 6 | No Host (HTTP/1.0) | Error | | 421 | 3.1 |
| 7 | `[::1]`, `0.0.0.0`, trailing dot | Error | | 421 | 3.1 |
| 8 | Cross-site write | Error | `POST`, Origin `https://evil.test` | 403, logged, nothing written | 3.2 |
| 9 | Origin null | Error | | 403 | 3.2 |
| 10 | Origin absent on POST | Error | | 403 | 3.2 |
| 11 | Own-origin write | Nominal | `POST`, Origin `http://localhost:8406` | executed | 3.2 |
| 12 | Write by GET | Error | `GET /api/<mutating>?input=…` | 405, store unchanged | 3.3 |
| 13 | Framing | Edge | any page | `frame-ancestors 'none'` present | 3.4 |
| 14 | CORS probe | Edge | `OPTIONS`, any `Origin` | 405, no `Access-Control-*` | 3.4 |
| 15 | Pilot-only | Error | `POST /api/<pilot_only>` | refusal `presence_required`, store unchanged | 3.5 |
| 16 | Log flood | Edge | 1000 refused requests in 1 s | at most 10 lines plus one summary per second | 3.6 |
| 17 | Oversized body | Error | `Content-Length` 2 MiB | 413, nothing read, nothing written | 3.7 |
| 18 | Body without length, 2 MiB | Error | chunked | cut at the bound, 413 | 3.7 |

### SPEC-US-4: Performance guard
**Ref:** US-4

**RG-ST35-4.1: No timer at rest** `@Property`
- **AC:** [US-4/AC-4.1]
- **External state:** the process at rest. **Simulator:** the process itself, observed.
- **Formal:** at rest no thread wakes on a timer: the accept loop, the file watch and the signal handling block on the kernel. No thread sleeps in a loop. A held change-signal connection (RG-ST35-2.4) holds no timer either (settled in the architecture; CONFLICT-ST35-1).

**RG-ST35-4.2: CI wake-up bench** `@Property`
- **AC:** [US-4/AC-4.2]
- **Formal:** on Linux, `arbitre serve` on a temporary store, 60 s at rest; voluntary context switches summed over all threads (`/proc/<pid>/task/*/status`) over the window divided by 60 ≤ threshold (initially 2 per second, S6). A deliberate 100 ms loop makes the check fail; it is tried once (the wrong case).
- **Errors:** server not listening within 10 s, or a thread count of zero → the check fails (never passes on an empty measure).

**RG-ST35-4.3: Local footprint script** `@Property`
- **AC:** [US-4/AC-4.3]
- **Formal:** `scripts/local/serve-footprint.sh` (never run by `scripts/ci.sh`) starts a release `arbitre serve` on a temporary store, waits 10 min at rest, reports average CPU % and peak RSS from `ps`, exits non-zero if CPU ≥ 0.5 % or RSS ≥ 50 MiB. Run before any merge touching `serve/`; the result is pasted in the PR body.

**RG-ST35-4.4: Agent definition** `@Invariant`
- **AC:** [US-4/AC-4.4]
- **Formal:** the agent file declares: `ProcessType = Background`, `RunAtLoad = true`, `KeepAlive = { SuccessfulExit = false }`, `ThrottleInterval ≥ 30`, `Nice > 0` `[HYPOTHESIS]`, `LowPriorityIO = true`, absolute path of the binary, `StandardErrorPath` and `StandardOutPath` in `~/Library/Logs/`, arguments `serve --port <p>` (store location only through the environment of the agent file when `--store`/`ARBITRE_STORE` was set at install).
- **Rationale kept in the plan:** exit 0 on a signal does not restart; crashes restart no faster than once per 30 s.

**RG-ST35-4.5: Boundedness** `@Property`
- **AC:** [US-4/AC-4.5]
- **Formal (v2):** RG-ST35-3.7's body bound holds; at most 8 change requests are parked (a ninth makes the oldest answer `204`; never an unbounded list); a parked request holds no timer.

**RG-ST35-4.6: Refresh seam** `@Invariant`
- **AC:** [US-4/AC-4.6]
- **Formal:** `serve/refresh.rs` exists, contains no loop and no timer, and a comment-level rule: a loop added later is bounded in time and woken by an event or a request. A test lists the threads of an idle server and fails if there are more than the documented set `[HYPOTHESIS: accept workers, watcher, signal]`.

#### Matrix: US-4
| # | Case | Type | Input | Expected | Rule |
|---|---|---|---|---|---|
| 1 | Idle 60 s on Linux | Nominal | | ≤ 2 voluntary switches/s | 4.2 |
| 2 | 100 ms loop added | Error (wrong case) | | bench fails | 4.2 |
| 3 | Idle 10 min on Mac | Nominal | script | CPU < 0.5 %, RSS < 50 MiB | 4.3 |
| 4 | Server not up | Error | bench | check fails | 4.2 |
| 5 | Crash | Edge | `kill -9` | restarts after ≥ 30 s | 4.4 |
| 6 | Persistent start failure | Edge | store unreadable | at most 2 start attempts a minute | 4.4 |
| 7 | `kill -TERM` | Edge | | not restarted | 4.4 |
| 8 | 9 change requests parked | Edge | | the oldest answers 204; 8 stay parked | 4.5 |
| 9 | Extra idle thread | Error | | thread-set test fails | 4.6 |

### SPEC-US-5: Install and uninstall
**Ref:** US-5

**RG-ST35-5.1: Install** `@Property`
- **AC:** [US-5/AC-5.1] to [US-5/AC-5.5]
- **External state:** `~/Library/LaunchAgents`, `<data>/web/`, `launchctl`. **Simulator:** the file system under a temporary home, `launchctl` replaced by a command passed in (a path in an environment variable, test only).
- **Formal:** `serve install [--port p]`: (1) the built interface directory (default `crates/web/dist`, option `--web <dir>`) must contain `index.html`, else refusal naming the build command; (2) its contents are copied to `<data>/web/` replacing the previous copy; (3) the agent file `~/Library/LaunchAgents/<label>.plist` is written (RG-ST35-4.4) with the absolute path of the running binary; (4) the agent is unloaded if loaded, then loaded (`launchctl bootout`/`bootstrap` of `gui/<uid>`); (5) output: keys `address`, `agent`, `interface`, `log`. Idempotent: a second run gives the same files and one loaded agent. Writes only under the user's home and the data directory.
- **Errors:** not macOS → refusal, nothing written; no `index.html` → refusal; `launchctl` fails → tool error carrying its message, files left as written.

**RG-ST35-5.2: Uninstall** `@Property`
- **AC:** [US-5/AC-5.3]
- **Formal:** `serve uninstall` unloads the agent if loaded and removes the agent file; the store, `<data>/web/` and the log are untouched; absent agent → success, output says "not installed".

#### Matrix: US-5
| # | Case | Type | Expected | Rule |
|---|---|---|---|---|
| 1 | Install after build | Nominal | four keys; plist valid; interface copied; load called | 5.1 |
| 2 | Install twice | Edge | same four lines; one load after one unload | 5.1 |
| 3 | No built interface | Error | refusal naming the build command; nothing written | 5.1 |
| 4 | Linux | Error | refusal | 5.1 |
| 5 | `launchctl` fails | Error | tool error with its message | 5.1 |
| 6 | Uninstall | Nominal | plist removed, store kept | 5.2 |
| 7 | Uninstall when absent | Edge | success, "not installed" | 5.2 |
| 8 | Moved binary | Edge | next install records the new path | 5.1 |

### SPEC-US-6: Installable page
**Ref:** US-6

**RG-ST35-6.1: Manifest and icons** `@Invariant`
- **AC:** [US-6/AC-6.1], [US-6/AC-6.2]
- **Formal:** `GET /manifest.webmanifest` returns a manifest with name, `display: standalone`, `start_url: /`, an icon; `GET /favicon.ico` and `GET /apple-touch-icon.png` answer 200 with an image (S6 note). No service worker is registered: no offline cache.

#### Matrix: US-6
| # | Case | Type | Expected | Rule |
|---|---|---|---|---|
| 1 | Manifest | Nominal | valid JSON with the four fields | 6.1 |
| 2 | Favicon, touch icon | Nominal | 200 `image/*` | 6.1 |
| 3 | Server stopped | Edge | no cached shell; browser error | 6.1 |

### SPEC-US-7 (first screen, from `01b_ux.md`)
**RG-ST35-7.1: First screen** `@Property`
- **AC:** [US-2/AC-2.1] to [US-2/AC-2.4]; UX criteria
- **Formal:** the page shows one row per item of `arbitre.item.list` in the CLI's order; overdue items carry the text "overdue"; empty → empty-state sentence; refused read → banner with the catalogue message; connection state "live"/"reconnecting" follows the change channel within 5 s; a change signal triggers one re-read.
- **Verification:** the PWA is compiled for wasm; its logic (view model from the document, state machine of connection) is plain functions tested natively; the browser itself is not driven in ST-35 `[HYPOTHESIS]` (the repo has `20-st01-browser.sh`, to be inspected by the architect).

## Dependencies
| Dependency | Type | Description | Impact |
|---|---|---|---|
| ST-A1 PR 2 (merged) | Internal | `pilot_only`, `Author::UiUser`, `check_pilot`, workspace deps | Blocking, satisfied |
| `arbitre-plan` (ST-05, merged), `arbitre-diff` (ST-22) | Internal | modules whose actions the GUI surface exercises | Non-blocking |
| `tiny_http`, `libc`, `serde_json` | External | server, kqueue/inotify, JSON; already in `[workspace.dependencies]` | Non-blocking. `p256` and `sha2` are for ST-36, unused here |
| `trunk`, `leptos` (PWA) | External tool and crate | `arbitre-web` | `leptos` and `trunk` are new: declared by this story or by CI-1 (see CONFLICT-ST35-3) |
| CI-35 (label `ci-change`) | Process | the two CI scripts | Gate for the CI PR, Quentin's gesture |
| CONTRIBUTING frozen contract | Internal | surfaces registry: `gui.rs` plus one line in `all()` | Non-blocking |

## Conflicts and ambiguities
| # | Rules | Description | Proposed resolution |
|---|---|---|---|
| CONFLICT-ST35-1 | RG-ST35-2.4 vs 4.1 | A held change-signal connection (long-poll or event stream) usually implies a server timeout or heartbeat, i.e. a timer. | No heartbeat and no server-side timeout: the connection is held until a change or until the client leaves; the client reconnects. The architect picks the mechanism; the bench keeps one such connection open for the duration in a second run `[HYPOTHESIS]`. |
| CONFLICT-ST35-2 | RG-ST35-3.5 vs frozen parity check | The GUI surface `pilot()` is true and offers pilot-only actions, but ST-35 refuses them all. | The GUI surface lists them (`actions()`) and refuses when called; the parity test only requires `GUI \ pilot_only ⊆ CLI ⊆ MCP` and that pilot-only names appear nowhere else. To confirm in the code that no check calls a pilot-only action through the GUI. |
| CONFLICT-ST35-3 | A-7 list vs ST-35 scope | A-7 declares `base64ct` and the S6 spike hand-wrote base64url; `leptos`, `web-sys`, `js-sys` are not in `[workspace.dependencies]`. WebAuthn is ST-36. | ST-35 adds only what it uses: `tiny_http`, `libc`, `serde_json` normal-dependency; the PWA crate declares `leptos` (client side rendering) with its own versions in the crate until the foundation amendment A-7 lists them; the architect names the exact set. |
| CONFLICT-ST35-4 | Plan "GET /api/…" vs writes | The plan says the PWA is a client of `GET /api/…`; ST-36 needs writes. | Writes are `POST` here (RG-ST35-2.1); the plan wording is read as "the API". |
| CONFLICT-ST35-5 | AC-1.4 vs launchd | A taken port makes the agent fail at every start; with the throttle this is one failed start per 30 s, which is not "no polling" but a bounded failure. | Accepted; the log line names the port. |

## Candidate invariants (C-TDD summary)

### @Invariant
- `INV-ST35-1`: every listening socket is on `127.0.0.1` — RG-ST35-1.1
- `INV-ST35-2`: `accept ⇒ host_ok(Host, port)` — RG-ST35-3.1 (INV-166)
- `INV-ST35-3`: `accept ∧ method ∉ {GET, HEAD} ⇒ Origin ∈ own origins` — RG-ST35-3.2 (INV-166)
- `INV-ST35-4`: `method ∈ {GET, HEAD} ⇒ no store write` — RG-ST35-3.3 (INV-166)
- `INV-ST35-5`: every response carries `frame-ancestors 'none'`, none carries `Access-Control-*` — RG-ST35-3.4
- `INV-ST35-6`: request limits (headers, body, connections, time) — RG-ST35-3.7
- `INV-ST35-7`: every call runs with `Author::UiUser` — RG-ST35-2.2
- `INV-ST35-8`: the agent definition declares `ProcessType = Background`, throttled restart — RG-ST35-4.4
- `INV-ST35-9`: `serve/refresh.rs` has no loop or timer — RG-ST35-4.6
- `INV-ST35-10`: manifest and icon routes — RG-ST35-6.1

### @Property
- `PROP-ST35-1`: bind failure is explicit, no other port — simulator: second listener — RG-ST35-1.2
- `PROP-ST35-2`: `(code, doc)` through the route equals the CLI's for every action — simulator: the real binary on the same store — RG-ST35-2.1
- `PROP-ST35-3`: a store change by another process becomes a change signal in < 500 ms — simulator: CLI process — RG-ST35-2.4
- `PROP-ST35-4`: pilot-only actions are refused without presence — RG-ST35-3.5
- `PROP-ST35-5`: idle wake-ups under the threshold; a 100 ms loop fails the bench — simulator: the process observed — RG-ST35-4.2
- `PROP-ST35-6`: local CPU and memory under thresholds — RG-ST35-4.3
- `PROP-ST35-7`: install and uninstall are idempotent, write only under home and data — simulator: temporary home, fake `launchctl` — RG-ST35-5.1, 5.2
- `PROP-ST35-8`: the first screen's rows equal `item list` — RG-ST35-7.1

## Amendments from plan v2 (v3 of these specs; they prevail over the rules and rows above)
Made after the devil's advocate review (`05_da_review.md`); numbering of plan decisions P-n in `04_plan.md`.
- **RG-ST35-1.2 (P-3)**: `--port 0` means any free port; the first line on standard output is `listening: http://127.0.0.1:<port>`. Without `--port`, the port is fixed (default Q1).
- **RG-ST35-1.3 and 2.5 (P-12)**: the store is only ever opened if it exists (never created by `serve`). Absent at start: exit 1, message `no store at <path>: run any arbitre command once to create it`, nothing listening (matrix US-1 row 5). Deleted while running: the call answers the tool-error document `storage_unavailable`; the server keeps running (US-2 row 11).
- **RG-ST35-2.1 (P-13, P-14, P-15)**: the catalogue (enabled modules) is read from the store on every request. The input is checked with the action's schema before the call: wrong type, unknown key, missing required key, non-object body or a repeated `input` parameter → usage document id `input_invalid`, HTTP 400, nothing executed. A panic in a handler → tool-error document `internal_error`, HTTP 500, the server keeps serving.
- **RG-ST35-2.2 (P-21)**: every call executed by `serve` carries `Author::UiUser`. `check_pilot` with that author never refuses; the only gate for pilot-only actions in ST-35 is RG-ST35-3.5.
- **RG-ST35-3.2 (P-18)**: besides writes, any request on `/api/` carrying an `Origin` that is not an own origin is refused; any request carrying `Sec-Fetch-Site` other than `same-origin` or `none` is refused (403, logged). Absent headers are accepted (residual).
- **RG-ST35-3.6 (P-6, P-20)**: at most 1 line per second sustained (burst 10), at most 1 MiB per run, then one "log full" line; a refused request writes exactly one line with rule id, method, truncated path and value, never a body. Matrix US-3 row 16 reads: 1,000 refused requests in 1 s write at most 11 lines. `serve` handles no log file.
- **RG-ST35-4.4 (P-7)**: no `Nice` key; `ProcessType = Background`, `LowPriorityIO = true`, `ThrottleInterval` 30.
- **RG-ST35-4.3 (P-19)**: the local footprint is measured on a store seeded with 1,000 items; start-up memory on that store stays under 50 MiB.

## Questions for Quentin
- **Q1 (port).** Default port: (a) 8406, the one tested in S6, fixed, `--port` to change; (b) another number you choose. Recommendation (a): nothing in the cycle depends on the number; a fixed value keeps bookmarks and the installed app stable.
- **Q2 (installable page).** (a) manifest and icons, no offline (US-6); (b) a plain tab only. Recommendation (a): about 20 lines and it stops the browser asking for icons; no service worker.
