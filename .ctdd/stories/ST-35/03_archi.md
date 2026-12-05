# Architectural Framing — ST-35: `arbitre serve` and the local PWA

Descriptive: the frame the plan works in, not the plan. Codebase read on 2026-12-05 at `main` 5a4e2c0 (ST-01 to ST-05, ST-22, ST-A1 PR 1 and 2 merged). Sources: `02_specs.md`, `.ctdd/cadre/03_archi.md` ("Extension du 2026-12-05" items 9, 10, 12), `.ctdd/spikes/S6.md`, CONTRIBUTING ("Adding a surface", "Frozen contract", "Verification"), `tiny_http` 0.12.0 source (read in the cargo registry).

## 1. Codebase perimeter

### Impacted modules
| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/cli/src/main.rs` | binary entry, `run`, `execute` (clap leaf → `Value` input → dispatch) | `serve` must call a catalogue action from a name and a `Value`, with `Author::UiUser`, and `serve` words must be routed before clap | One line routing `serve` (collision table) **plus** extraction of the dispatch half of `execute` (see 3.1) |
| `crates/cli/src/serve/` | does not exist | the whole story | New (lane U owner) |
| `crates/cli/src/store.rs` | `location`, `open`, `open_existing`, `block_on`, error maps | reused as is by `serve` (open per call) | None |
| `crates/cli/src/cli/mod.rs` | clap tree, `input(leaf, action)` | untouched; the HTTP path builds `Value` from JSON through `arbitre_core::decode` and `conforms` | None |
| `arbitre-core` | contract | `decode`, `conforms`, `encode`, `document`, `check_pilot`, `Author::UiUser`, `Store::writes_since` are enough | None (frozen) |
| `crates/web` (`arbitre-web`) | does not exist | PWA, Leptos CSR | New crate; already in `scripts/lib/graph.py` ALLOWED (`core`, `plan`, `sqlite`); ST-35 uses `arbitre-core` only |
| `crates/cli/Cargo.toml` | deps | `tiny_http`, `libc`, `serde_json` (from dev to normal), one line each, `workspace = true` | Edit |
| `Cargo.toml` (root) | workspace | `members = ["crates/*"]` picks `crates/web` up; `leptos` etc. stay in the crate | None unless the foundation amendment A-7 is chosen |
| `crates/cli/tests/support/surfaces/` | surfaces registry | `gui.rs` + one line in `all()` | New file, one line |
| `scripts/ci.d/70-st35-serve-idle.sh`, `71-st35-pwa-build.sh`, `scripts/local/serve-footprint.sh` | CI | new | **CI-35, `ci-change` PR** |
| `scripts/ci.d/20-st01-browser.sh` | wasm32 `cargo check` for `arbitre-core`, `arbitre-plan` (frozen `*-st01-*`) | does not cover `arbitre-web`; CI-1 (`62-st…-wasm.sh`) is not merged yet | `71-st35-pwa-build.sh` covers it |

### Targeted tree
```
crates/cli/src/
├── main.rs                 ← `serve` words routed; dispatch half moved out of `execute`
├── call.rs                 ← NEW (3.1): `call(action, input, author, ...) -> Outcome`, used by `execute` and `serve`
└── serve/
    ├── mod.rs              ← `run(args) -> Done`: argument parsing, start, stop (sigwait thread)
    ├── expose.rs           ← pure: host_ok, origin_ok, method rules, headers, limits (RG-ST35-3.x). Std zone
    ├── routes.rs           ← route table: static files, /api/actions, /api/<action>, /api/changes, manifest
    ├── changes.rs          ← parked change requests + generation counter
    ├── watch.rs            ← kqueue (macOS) / inotify (Linux) wake-ups; one `fn watch(dir, notify)` per OS, `cfg`-selected
    ├── agent.rs            ← plist text (pure), install/uninstall (injected `launchctl` command)
    ├── log.rs              ← rate-limited refusal log (pure core: a token counter over an injected clock)
    └── refresh.rs          ← empty at birth; one line per refresh loop (ST-34, ST-36, ST-38a)
crates/web/                 ← NEW crate `arbitre-web`
├── Cargo.toml, index.html, Trunk.toml, manifest.webmanifest, icon.png (+ apple-touch-icon.png)
└── src/{lib.rs (pure: view model, connection state), main.rs (Leptos mount, fetch)}
crates/cli/tests/{serve.rs, serve_agent.rs} + support/surfaces/gui.rs
scripts/ci.d/{70-st35-serve-idle.sh, 71-st35-pwa-build.sh}, scripts/local/serve-footprint.sh
```

## 2. Existing patterns

| Pattern | Where | Respect? | Notes |
|---|---|---|---|
| Logic in the foundation, interfaces only wire | AGENTS.md | Yes | `serve` is routing, header rules, process lifetime; no business rule |
| Store opened per command, dropped on return | `main.rs` `run` | Yes | `serve` opens per call (`store::open`): no shared handle, no `Send`/`Sync` question (the `Store` port has none, RG-ST02-6.2), a replaced file is picked up. `ponytail:` a pool if a measurement asks |
| Catalogue → CLI/MCP/GUI surfaces; `Surface` registry in `tests/support/surfaces/mod.rs` | CONTRIBUTING "Adding a surface" | Yes | `gui.rs` overrides `pilot()` to true; its `actions()` reads `GET /api/actions` (what the user sees) |
| Output checked against schema (`settle`) | `main.rs` | Yes | the shared `call` keeps `settle` |
| `finish`/`render`/`document` for results | `main.rs` | Yes | `serve install|uninstall` return an `Outcome` and go through `finish`, so `--json` works for free |
| `cfg`-free pure functions with an OS string passed in (`location(.., os)`) | `store.rs` | Yes | `agent.rs` takes `os`, `home`, `uid`, binary path as arguments; only the thin `launchctl` call is OS-bound |
| Test-only hooks behind `test-actions` | `Cargo.toml` features | Yes | `ARBITRE_LAUNCHCTL` (command replaced in tests) read only under `test-actions` |

## 3. Interfaces

### 3.1 `call` — the one dispatch (extracted, not duplicated)
`execute` in `main.rs` does three things: check `pilot_only` (`check_pilot`), open the store and show signals, build input from clap and dispatch to the foundation or to a module (`foundation::execute` / `Module::execute`), then `settle`. Only the middle step differs for the HTTP path (input comes from JSON, author is `UiUser`). Plan: move "open store, dispatch by first word, `settle`" into `call.rs` taking `(action, input: Value, author, modules, handle)`. `execute` keeps clap and calls it. This is a refactor of a file the frozen-contract list does not name but that every lane shares (collision table: `main.rs` one line per non-catalogue command): it needs the owner of `main.rs` (lane F) to agree and should land **first and alone** (one small PR) so no copy of the dispatch exists. Rejected: copying `execute` into `serve/` (a second dispatcher drifts; parity test would catch it late).

Signals shown to the user on stderr (`signals::show_and_mark`) are a CLI courtesy: `call` does not show them for the server (they would be consumed, never seen).

### 3.2 HTTP surface (no new trait)
`serve/expose.rs` exposes pure functions, no trait (one implementation: AGENTS.md):
```
host_ok(host_header: Option<&str>, port) -> bool
origin_ok(method, origin_headers, port) -> bool
response_headers(kind) -> fixed list     # CSP, nosniff, no-store
```
`routes.rs` maps `(method, path)` to an action; the handler order is fixed: host → method/origin → route → limits → call → headers on every response, errors included.

### 3.3 Change signal: parked requests, no thread, no timer
`GET /api/changes?since=<n>`: if the generation differs from `n`, answer immediately with the current one; otherwise **park** the `tiny_http::Request` in a list guarded by a mutex and return from the handler. The watcher, on a real change, increments the generation and answers every parked request. At most 8 parked (the oldest answered `204` to make room). No server timeout, no heartbeat: a parked request costs memory only (and one pool thread of `tiny_http`, which holds the connection). The client re-issues after each answer; a dropped connection is its "reconnecting" signal. This resolves CONFLICT-ST35-1 and keeps RG-ST35-4.1.
Long-poll over a held event stream: chosen because `tiny_http` streams a body only through a blocking `Read` (one thread blocked in the reader, one more concern) while a parked request is plain data.

### 3.4 Watcher
One thread blocked in the kernel queue: macOS `kqueue` with `EVFILT_VNODE` on the store's directory and on the main file and `-wal` file if present (reopened after a directory event: SQLite deletes and recreates `-wal`), Linux `inotify` on the directory (`IN_MODIFY | IN_CREATE | IN_DELETE | IN_MOVED_*`). Both through `libc` (A-7, S6 measured 0 wake-ups). An event only **wakes a check**: the watcher coalesces for 100 ms (a one-shot sleep after an event, never at rest), then asks the store for `writes_since(last)` and signals only if a write is newer than the last seen position. Reason: the server's own per-call opens create and delete `-wal`/`-shm` and would otherwise signal itself in a loop (page re-reads → events → signal → re-read): a feedback loop at 100 % CPU. This also absorbs `-shm` noise. Initial `last` is read once at start. `ponytail:` scanning writes after `last` reads whole writes; a head-position query in the adapter if volume asks (amendment of `arbitre-sqlite`, lane F).

### 3.5 Threads at rest (documented set, tested by RG-ST35-4.6)
`tiny_http` accept thread and ≥ 4 pool threads (idle threads above 4 die after 5 s: one wake-up each after a burst, none at true rest; read in `util/task_pool.rs`), one worker loop thread (`recv`), the watcher, a signal thread (`sigwait` after blocking `SIGINT`/`SIGTERM` in every thread). **The main thread parks** (joins the signal thread) so ST-36 can run `CFRunLoop` on it for screen-lock notifications (S6 reservation 3).

### 3.6 PWA (`arbitre-web`)
Pure part (`lib.rs`, native tests): `rows(&Value) -> Vec<Row>`, `overdue` marker text, `Screen` state (loading, empty, banner(message), table, reconnecting), `ConnState` transitions. Browser part (`main.rs`): Leptos mount, `fetch` to `/api/...`, the change loop. It parses documents with `arbitre_core::decode` (no JSON crate added). Reaches only `arbitre-core` (allowed table has more, unused). Built by `trunk build` into `crates/web/dist`; `serve install` copies it. `cargo build` never needs `dist/` (plan F-10).

### 3.7 Agent
`agent.rs`: `plist(binary, port, store_env, home) -> String` (pure) and `install(...)`. Label `dev.openarbitre.serve` `[HYPOTHESIS]`. Keys per RG-ST35-4.4. `launchctl bootout gui/<uid>/<label>` then `bootstrap gui/<uid> <plist>`; `<uid>` from `libc::getuid`. Logs: `~/Library/Logs/arbitre-serve.log`; size cap by truncating at start when over 1 MiB `[HYPOTHESIS]` (launchd has no rotation; `newsyslog` is system-level and needs admin, excluded by AC-5.5).

### 3.8 Dependencies (A-7 read against ST-35's real needs)
| Need | Choice |
|---|---|
| HTTP | `tiny_http` 0.12.0 (declared, no `ssl` feature) |
| kqueue / inotify / `sigwait` / `getuid` | `libc` 0.2.191 (declared, previously transitive) |
| JSON in `serve` | not needed: `arbitre_core::{decode, encode, document}` already parse and print the documents; `serde_json` stays a dev dependency |
| `p256`, `sha2` | **not used in ST-35** (ST-36). They stay declared and unused (no crate depends on them, no lint fires) |
| `base64ct` (A-7) vs hand-written base64url (S6) | not needed in ST-35; ST-36 decides |
| PWA | `leptos` (CSR), `web-sys`/`wasm-bindgen`/`js-sys` as pulled by it, `trunk` (tool). Used by a single crate: `rule_shared` (≥ 2 users) does not require a workspace declaration, but CONTRIBUTING says a new shared dependency is a foundation amendment: a one-crate dependency is not shared; recorded in `docs/decisions/` by the plan |

## 4. DDD classification
| Component | Zone | Rigour |
|---|---|---|
| `serve/expose.rs` (host, origin, method, headers, limits) | Supporting / Std | Std (70 %), literal-value tests; suspended mutation this sprint |
| `serve/agent.rs` plist text, `serve/log.rs` rate limiter | Supporting / Std | Std |
| `serve/{routes,changes,watch,mod,refresh}.rs`, `call.rs` | Generic | Gen; behaviour proven by process tests |
| `crates/web` pure part | Generic | Gen |
| `crates/web` Leptos mount | Generic | none; compiled for wasm, not driven |

`zones.toml` follows (`Std` for the first two rows, `Gen` for the rest) — a zone is never lowered afterwards (judge).

## 5. Dependencies and coupling
| Internal | Coupling |
|---|---|
| `arbitre-core` | read-only use of the frozen contract |
| `arbitre-sqlite` via `store.rs` | open per call; `writes_since` for the watcher |
| `modules.rs` (`all()`, `catalog`) | the catalogue of enabled modules, as the CLI builds it |
| ST-36 | adds routes, the presence window, `core/presence.rs`; uses the main thread; takes `serve/` over from ST-35 |
| ST-38a | one line in `serve/refresh.rs` |

External: `launchctl` (macOS), the browser. Contract tests: the generic conformance (surface `gui.rs`) is the contract between `serve` and the CLI.

## 6. Constraints
- **Backward compatibility**: no change to the catalogue, schemas or error ids; `main.rs` change is a pure refactor (existing tests unchanged and green is the proof).
- **Performance**: RG-ST35-4.x. A call costs one store open plus the action; no cache.
- **Migration**: none.
- **Threat model**: pages in the browser, not local processes (RG-25.15 residual).
- **`tiny_http` limits (read in source)**: no cap on header size, no cap on connections (one pool thread per connection), no read timeout set. RG-ST35-3.7 and 4.5 as written (16 KiB headers, 16 connections, 10 s read) **cannot be enforced** by the library. What is enforceable: body size (`Content-Length` checked, chunked read bounded), parked change requests (8), handler work (the store wait is 5 s), 4 call-handling workers. A browser page cannot craft oversized headers or slow connections (the browser's own limits apply); only a local process can: residual risk. The specs are amended accordingly (v2 note in `02_specs.md`).
- **Serving files**: `<data>/web/` only; paths canonicalised and checked to stay inside; symlinks not followed.
- **Origin of writes**: the page and the API share one origin, so no CORS is ever needed.
- **WAL and visibility**: `serve` and the CLI never share a handle; a read by `serve` sees what the CLI committed (WAL).

## 7. Anti-patterns and debt that touches ST-35
| Item | Where | Impact | Recommendation |
|---|---|---|---|
| Dispatch lives in a binary's `main.rs` | `crates/cli/src/main.rs` | cannot be reused without extraction | Extract (3.1); first PR, alone |
| `ports.rs.bak` committed | `crates/core/src/` | none for ST-35 | Boy-scout: a one-line deletion if no one else owns it (not ours: report) |
| `serde_json` only a dev dependency | `crates/cli/Cargo.toml` | none: ST-35 does not need it normally | Leave |
| A-7 text vs real need (`base64ct`, `p256`, `sha2` listed for `serve`) | plan | declared but unused until ST-36 | Report; no action |
| CI-1 (`62-…wasm.sh`, `61-…edges.sh`) not merged | `scripts/ci.d/` | `arbitre-web` wasm check missing | `71-st35-pwa-build.sh` covers `trunk build` (which compiles wasm) |
