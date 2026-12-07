# Architectural framing: ST-51, Terminals

Sources: `02_specs.md` (RG-ST51-*), `01_story.md` (spike result), `docs/decisions/ST-35-serve.md`, `ST-36-presence.md`, `ST-38a-launcher.md`, `ST-50-orchestrator.md`, `ST-45-interface-stack.md`, frame `.ctdd/cadre/03_archi.md`. Code read at `b2c0c16` (main). Descriptive: the plan decides the how. Phase 3 applied by hand, format of ST-50. **v2 after the devil's advocate review (`05_da_review.md`).**

## Facts that shape the design

| Fact | Where | Consequence |
|---|---|---|
| `tiny_http` answers through a blocking `Read`; its socket is a `BufWriter` of 1 024 bytes and the chunked encoder holds 8 192 bytes; nothing flushes between reads | `tiny_http` 0.12.0 `client.rs`, `chunked_transfer` 1.5.0; spike row 1 (headers not received after 3 s) | A normal streamed response cannot carry keystroke echoes. The stream goes through `Request::upgrade` (headers flushed, then the raw socket) with an explicit flush per event. |
| `Request::upgrade` returns one `Box<dyn ReadWrite + Send>`: no split, no timeout | `tiny_http` `request.rs` | No WebSocket (no duplex): output on the upgraded socket, input on separate `POST`s. |
| The server has 4 worker threads, each handles one request at a time; `/api/changes` parks a closure, not a thread. **Each open connection also holds one `tiny_http` pool thread** (`for rq in client` in `lib.rs`, blocked on the next request until the upgraded stream is dropped) | `serve/mod.rs` `WORKERS`, `changes.rs`, `tiny_http` `lib.rs`, `client.rs` | A stream cannot stay on a worker. `serve_one` hands the upgraded socket to a thread named `terminal`; the worker returns at once. A terminal costs three threads while a stream is attached: the supervisor, the stream writer and the connection's pool thread (the last unnamed). |
| The thread set at rest is documented and tested; the presence thread exists only while a window is open | `crates/cli/tests/serve.rs` `idle_threads` (RG-ST35-4.6) | Terminal threads exist only while a terminal is open and carry their own name; the test still passes at rest and a new test checks none remains after a close. |
| Exposure rules (host, fetch-site, origin) are pure and apply to every `/api/` request; the pilot route adds the window and the same-origin pair (`pilot_origin_ok`: exactly one own `Origin`); a `GET` read needs no window. **A browser sends no `Origin` on a same-origin `GET`** (an `EventSource` included), but does send `Sec-Fetch-Site: same-origin` | `serve/expose.rs`, `serve/routes.rs` `handle`, `gate.rs`; Fetch standard | The `POST` routes reuse `pilot_origin_ok`; the `GET out` cannot (it would refuse every real `EventSource`): a new pure `stream_origin_ok` in `expose.rs` (`Sec-Fetch-Site` required `same-origin`, any `Origin` own). The window applies to the stream too (its output is as sensitive as its input). |
| The window is read through `ctx.presence.is_open()`: **a lock read each call** (`observe` calls the injected lock reader, `CGSessionCopyCurrentDictionary` on macOS), not a plain in-memory read; the presence watcher already polls it every 2 s while a window is open | `presence.rs` `is_open`, `observe`, `watch`; `lock.rs` | One read per terminal per second from its supervisor is affordable; no other timer. On anything but macOS the lock is `Unreadable`, so **no window can be opened on Linux (CI) through the real route** (`presence::open` needs `Lock::Unlocked`): stream tests run in-crate with an injected `Presence` (T-7). |
| Pilot actions run as `UiUser` through `call`, from the interface's route; `pilot_only` actions are absent from a session's catalogue | `serve/routes.rs`, `agents_pilot.rs`, ST-39, ST-50 | `agents.terminal.open/close` are `pilot_only` actions called by `serve` the way the pilot route calls any; nothing new for MCP. |
| The Claude Code adapter is "the only door to `claude`": `launch_args`, `resume_args`, `BIN_VAR` (**`ARBITRE_CLAUDE`**); its `bin` is private and `Agents` holds a `Box<dyn Launcher>`; a session record's `tool` is always `"claude"` (`agents_session.rs` `launch`), so it cannot tell a simulator session apart. `claude attach <id|name>` exists (2.1.337) | `adapters/claude_code.rs`, `agents.rs` `Agents::new`, `claude attach --help` | The command comes from the launcher: `Launcher::attach(tool_ref) -> Option<(program, args)>` (default `None`, so the simulator cannot be entered). `serve` receives `program`, `args`, `cwd` and never builds a claude command line itself. |
| `libc` is a workspace dependency of `crates/cli`, used with `unsafe` and `// SAFETY:` comments; `webauthn::b64url_encode` and `getrandom` exist | `serve/mod.rs`, `serve/webauthn.rs`, `Cargo.toml` | pty (`openpty`, `ioctl`, `kill`), event encoding and ids need no new Rust dependency. |
| A session's `tool_ref` is stored on its record; the observed state comes from `session list` rules | `agents_session.rs` `Rec`, `session_list` | `agents.terminal.open` reuses the session read and the state words; no second source. |
| ST-35 CSP is `default-src 'self'; img-src 'self' data:; frame-ancestors 'none'` and the build has no inline script | `serve/expose.rs` `security_headers` | `EventSource` and `fetch` to the same origin are allowed. An emulator that injects `<style>` elements may not be: checked in T-9 (not measured, `xterm.js` is not installed). |
| No terminal emulator in the UI; the output of `claude attach` is a full-screen program | `package.json`; `claude attach --help` | A-1: an emulator is a new dependency (amendment), or no in-page terminal. |
| `tiny_http::Request::upgrade` writes the response itself and **adds `Connection: upgrade` and an `Upgrade` header** to it; the spike used a raw-socket client, not a browser | `tiny_http` 0.12.0 `request.rs`, `response.rs` `raw_print` | Whether a browser's `EventSource` accepts a `200` carrying them is not measured: T-1 checks it before any transport code. |
| `std::process::exit(0)` in the signal thread; nothing else runs at stop | `serve/mod.rs` signal thread | The thread calls `Registry::shutdown` first (RG-ST51-1.3 (e)). |
| `log_refusal` writes the request path, which for a terminal route contains the id | `serve/mod.rs` `log_refusal` | The id may appear in the refusal log; it opens nothing (RG-ST51-2.4). |
| `agents.*` actions in the catalogue are callable by the generic `POST /api/pilot/<action>` | `routes.rs` `pilot_route`, `gate.rs` `go` | The two actions are registered in PR 2 with the routes (catalogue truthful), and their direct use writes records only (RG-ST51-1.1 stated limit). |

## Threat model

A terminal is a program with a keyboard and a screen, reachable from a web page. **Asset**: what the pilot can do in a session (type as the pilot: answer a permission, redirect the work, paste a command into an agent's prompt) and what the session shows (code, secrets it printed). With A-2 (b) the asset would be a shell on the machine.

| # | Threat | Actor | Control | Residual |
|---|---|---|---|---|
| T1 | A foreign page drives or reads the terminal (CSRF, cross-site `EventSource`, DNS rebinding) | a website the pilot visits | host check (421), `Sec-Fetch-Site` same-origin, own `Origin`, all from ST-35, applied to the `GET` too; no CORS header; the window | none new; a browser that sends neither header is outside ST-35's model |
| T2 | The terminal stays open after the pilot left (window closed, tab closed or reloaded, stream stalled) | time | each terminal's **supervisor** reads the window each second, with or without a stream; `pagehide` beacon `close`; `IDLE_SECS` (120) without a stream; process ended on `serve` stop through the signal thread; the end never depends on the stream thread | up to 1 s after a window closes; a stalled client's stream thread stays until the client closes |
| T3 | An agent session opens or reads a terminal | semi-trusted session (MCP, token) | actions `pilot_only` (absent from its catalogue, `not_pilot_action`); routes are HTTP, not MCP; the child gets no `ARBITRE_*` variable (INV-ST51-4) | **inherited from ST-36**: a local process that forges the headers can reach the pilot routes while a window is open. The terminal raises the price of that (it becomes input to a session, **including the answers the attach client accepts that a message does not: permission prompts, mode keys, slash commands; T-1 (f) measures whether the session's sandbox still binds them, A-2, A-6**); with A-2 (b) it would raise it to a shell. Stated, not fixed here. |
| T4 | Output contains secrets (a session printed a token) | the session | behind the window, `no-store`, never stored, never logged, ring in memory dropped at the end (INV-ST51-5) | the page holds it while open |
| T5 | Escape sequences in the output attack the page | a session (it controls what it prints) | A-1 (a): only the core emulator, no clipboard, link or image add-on (OSC 52 clipboard writes and hyperlinks need add-ons); the emulator writes to a canvas or its own DOM, never `innerHTML` of program text | emulator bugs; version pinned, in the amendment |
| T6 | Resource exhaustion (many terminals, huge input, huge output) | a bug or the page | `TERMINALS_MAX` 2, one per session, `INPUT_MAX`, `RING_MAX`, one thread each, `IDLE_SECS` | bounded: about 2 threads and 512 KiB |
| T7 | A leftover process (an `attach` client or a stuck child) | a crash | `SIGHUP` to the group, `SIGKILL` after 2 s, reaped under one lock (no signal to a recycled pid); master `FD_CLOEXEC`, slave closed in the parent; `serve` stop ends all; stuck ones are named on standard error | a `serve` killed with SIGKILL leaves its children (they exit when the pty closes, the master being held by `serve` only) |
| T8 | The pilot types something destructive | the pilot | out of scope: it is the pilot's authority; the record says who (the pilot), which session, when | no keystroke audit by design (T4) |
| T9 | A terminal used to answer a gesture (typing "yes") | an agent or the pilot | a gesture is authorized only by `agents.gesture.authorize` with the proof and the window (ST-39, ST-36) | none |

## Codebase scope

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/agents/src/terminal.rs` (new) | — | pure: `validate_size`, `check_caps`, `Ring` (push, bounded, `from(offset)`), `attach_ok(state, attach_offered, tool_ref)`, the reason words, bounds constants, `Timing` | creation (Full) |
| `crates/agents/src/adapters/claude_code.rs`, `launcher.rs` (+ the simulator) | the only door to `claude`; the `Launcher` port | `attach_args(tool_ref)` (+ a literal test); `Launcher::attach` with a default `None`; the adapter implements it, the simulator answers a scripted command in its tests | modification (small) |
| `crates/agents/src/{lib,refusal}.rs` | module list, ids | one `mod` line, four ids | one line each |
| `crates/cli/src/wiring/agents_terminal.rs` (new child) | — | `open` (checks 3 of RG-ST51-1.1, record write, output), `close` (record write); descriptors in `agents.rs` | creation |
| `crates/cli/src/wiring/agents.rs` | descriptors, dispatch | `mod` line, two descriptors, dispatch | modification (small) |
| `crates/cli/src/serve/terminal.rs` (new) | — | the registry (`Mutex<Vec<Entry>>`, never held across I/O; reserved `opening` entries), `openpty` (master `FD_CLOEXEC`) + spawn + reap under one child lock, **the supervisor thread** (poll on the master with a timeout: reads into the `Ring`, checks the window, idle and child exit each `POLL_SECS`), the stream writer (`upgrade`, flush, heartbeat, no end rule), non-blocking input with a bounded wait, resize, close, `shutdown` | creation (Std) |
| `crates/cli/src/serve/{routes,mod}.rs` | route table, `serve_one`, signal thread | the `terminal/` branch (`open` after the catalogue is built, the others before the store is opened), `Handled::Stream { id, from }`, `serve_one` hands the stream to a thread, the signal thread calls `Registry::shutdown`; `Ctx` gains the registry | modification (moderate) |
| `crates/cli/src/serve/expose.rs` | exposure rules | `stream_origin_ok` (pure, + rows); `pilot_origin_ok` and `host_ok` reused as they are (a test pins the five routes) | modification (small) |
| `crates/cli/src/serve/tests_terminal.rs` (new, in-crate, like `tests_go.rs`), `crates/cli/tests/serve.rs` | in-process tests | a real `tiny_http` server on port 0 with an injected `Presence` (window opened directly), a fake `claude` script, a raw-socket client; `idle_threads` unchanged | creation |
| `crates/web/ui/src/{terminal.ts, terminal.test.ts}` (new) | — | pure: SSE event decode, input queue (serial, coalesced), words, reconnect rule | creation |
| `crates/web/ui/src/screens/Terminal.tsx` (new), `Sessions.tsx`, `Orchestrator.tsx` (ST-50 PR 2), `Panel.tsx`, `greyed.ts` | screens | the panel, three entry points, greyed entry reworded or removed | modification |
| `package.json`, lockfile, `docs/decisions/ST-45-interface-stack.md` | UI stack | `@xterm/xterm` pinned, amendment — **only if A-1 (a)** | modification |
| `crates/web/dist/` | committed build | rebuilt | regenerated |
| `crates/core`, `crates/sqlite`, frozen contract | | none (no type of the frozen contract changes; routes and ids are add-only rows in `CONTRIBUTING.md`) | none |

### Targeted tree
```
crates/agents/src/terminal.rs                           new (pure)
crates/agents/src/adapters/claude_code.rs, launcher.rs   attach_args, Launcher::attach
crates/agents/src/{lib.rs, refusal.rs}                  one line each
crates/agents/tests/terminal.rs                         new
crates/cli/src/wiring/agents_terminal.rs                new
crates/cli/src/wiring/agents.rs                         descriptors
crates/cli/src/serve/terminal.rs                        new (pty, registry, stream)
crates/cli/src/serve/{routes.rs, mod.rs}                the terminal branch, stream hand-off
crates/cli/src/serve/tests_terminal.rs                in-crate tests (injected Presence, fake claude)
crates/web/ui/src/{terminal.ts, terminal.test.ts, screens/Terminal.tsx} + edits
crates/web/dist/**                                      rebuilt
docs/decisions/ST-51-terminals.md                       the why, the spike numbers (written with the code)
docs/decisions/ST-35-serve.md                           addendum: upgrade for streams, the 1 024 / 8 192 byte buffers
CONTRIBUTING.md                                         routes, ids, record, actions, glossary
```

## Existing patterns to follow

| Pattern | Where | Follow? | Notes |
|---|---|---|---|
| Pure rules in `arbitre-agents`, wiring and serve glue do I/O | `session.rs`, `orchestrator.rs`, ST-50 | Yes | `terminal.rs` takes plain values |
| Pilot actions called by the interface's route as `UiUser` | `gate.rs`, ST-39, ST-50 `start`/`retire` | Yes | `open`/`close` |
| The adapter is the only door to `claude` | ST-38a | Yes | `attach_args`; `serve` never names `claude` |
| Window first, then the action, refusals logged by rule | ST-36 | Yes | same order, same logger |
| Parked closures, no thread at rest | ST-35 | Adapted | a thread exists only for an open terminal; `idle_threads` guards it |
| Add-only ids, records, routes listed in `CONTRIBUTING.md` | ST-36, ST-50 | Yes | |
| `// SAFETY:` on each `unsafe` call, `libc` already used | `serve/mod.rs` | Yes | `openpty`, `ioctl`, `kill` in `serve/terminal.rs` only |
| Fake tool binary through the env override | `BIN_VAR`, ST-38a tests | Yes | the binary test points `ARBITRE_CLAUDE_BIN` at a script |
| Pure mappers tested with `node --test`, committed build | `model.test.ts`, ST-45 | Yes | |
| Greyed with its story when the catalogue lacks the action | `greyed.ts` | Yes | |

## Interfaces to define

### New (pure, `terminal.rs`)
```
pub const TERMINALS_MAX: usize = 2; PER_SESSION = 1; INPUT_MAX = 16_384; RING_MAX = 262_144;
pub const COLS: RangeInclusive<u16> = 20..=400; ROWS = 5..=200;
pub struct Timing { idle, heartbeat, poll, kill_grace, input_wait }   // Default = the spec's values; tests shorten them
pub fn validate_size(cols: i64, rows: i64) -> Result<(u16, u16), Refusal>;       // terminal_input_invalid
pub fn check_caps(open: &[(String /*id*/, String /*session*/)], session: &str) -> Result<(), Refusal>; // terminal_limit
pub fn attach_ok(state: State, attach_offered: bool, tool_ref: Option<&str>) -> Result<(), Refusal>;   // terminal_session_invalid
pub struct Ring { .. }  // push(&[u8]); end() -> u64; from(offset) -> Replay { reset: bool, start: u64, bytes: Vec<u8> }
pub enum EndReason { Closed, Exited, Window, Idle, Shutdown, Failed }   // as_str() for the record and the event
```
`attach_args(tool_ref: &str) -> Vec<String>` in `claude_code.rs`: `["attach", tool_ref]`. `Launcher::attach(&self, tool_ref: &str) -> Option<(String, Vec<String>)>` (default `None`).

### New (`serve/terminal.rs`, I/O)
```
pub struct Registry { .. }                                  // Mutex<Vec<Entry>>; held to check caps and insert, never across I/O
pub fn open(reg, spec: Spawn{program,args,cwd,cols,rows}, timing) -> Result<Id, String>;   // openpty, spawn, supervisor thread
pub fn input(reg, id, &[u8]) -> Result<(), InputError>; pub fn resize(reg, id, cols, rows); pub fn close(reg, id, EndReason); pub fn shutdown(reg);
pub fn stream(reg, id, from: Option<u64>, out: Box<dyn ReadWrite + Send>);   // runs on its own thread; writes only, no end rule
```
Wire format and routes: RG-ST51-2.1 and 3.1. No change to any frozen type.

## Decisions

- **Output on an upgraded socket, input on `POST`**: the only duplex-free design `tiny_http` permits (spike rows 1 to 3). One-way events and keep-alive posts are also what a browser can do without a library.
- **Ids as capabilities are not the gate.** The window and the origin rules are; the id only names the terminal. A separate ticket would protect nothing the origin rules and the window do not (a local process that forges headers can also run commands directly).
- **The child belongs to `serve`, not to the launcher or the agents module.** The pty, the registry and the threads are an HTTP-server concern (they live and die with the window and the process); the agents side only says *what* to run (`Launcher::attach` gives `program` and `args`; the record gives `cwd`) and records the facts. The launcher gains one defaulted method that answers a command; it never sees a pty.
- **`claude attach` only (A-2 (a))**: the wireframe's "Enter the session" is the session, not a shell; a shell in a browser tab is the largest privilege this story could add, for no screen of the frame. If A-2 (b) is chosen the change is one more `Spawn` source (`$SHELL` in the copy, `terminal_session_invalid` for a session without a copy) and a threat row T3 that becomes a shell; the specs name nothing else.
- **No keystroke or output record.** A record of what a terminal showed would keep secrets and re-create the thread problem ST-50 solved properly; open and close facts are enough for the governance question "who entered which session when".
- **`logs` only if A-3 (b)**: reading the last lines of a session is a separate, read-only capability and the only part of the story (PR 4) that adds a second `Launcher` method.

## Anti-patterns to avoid
- A streamed `Response` with a blocking reader for the stream (stalls at 1 024 and 8 192 bytes: spike row 1).
- A worker thread pinned by a stream (four workers serve the whole interface).
- A hand-written WebSocket (about 120 lines, a hand SHA-1, and still half-duplex).
- A thread, a timer or a registry entry that survives the terminal (`idle_threads`).
- Building the claude command line, reading `ARBITRE_CLAUDE` or naming `claude` in `serve/`.
- Logging, storing or caching terminal bytes.
- Passing any `ARBITRE_*` variable to the child.
- Deriving "can enter" in the client: the catalogue (`agents.terminal.open`) and the session state the server returned decide.

## Risks of the design
- `claude attach` may not behave under a pty owned by `serve` (size, detach, exit code): T-1 runs it first; the story stops if it fails.
- xterm.js and the CSP (injected styles) and its size: T-9; a loosened CSP goes back to Quentin.
- `libc::openpty` on Linux links `libutil`: the CI runner is Linux; T-5 runs the process tests there (PR green) and falls back to `posix_openpt`/`grantpt`/`unlockpt`/`ptsname_r` if needed.
- One stream per terminal and a thread per stream and per supervisor: fine for 2 terminals; the upgrade is a poll set when more are wanted (`ponytail:` in code). A stalled client pins its stream thread (no handle to interrupt a blocked write).
- `Request::upgrade` plus a browser `EventSource`, and xterm.js under the CSP, are unmeasured: T-1 (b), (c) before any code. A refusal of the stream is unreadable by `EventSource`: the page asks `GET /api/presence` (RG-ST51-3.2).
