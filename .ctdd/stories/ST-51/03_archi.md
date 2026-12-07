# Architectural framing: ST-51, Terminals

Sources: `02_specs.md` (RG-ST51-*), `01_story.md` (spike result), `docs/decisions/ST-35-serve.md`, `ST-36-presence.md`, `ST-38a-launcher.md`, `ST-50-orchestrator.md`, `ST-45-interface-stack.md`, frame `.ctdd/cadre/03_archi.md`. Code read at `b2c0c16` (main). Descriptive: the plan decides the how. Phase 3 applied by hand, format of ST-50.

## Facts that shape the design

| Fact | Where | Consequence |
|---|---|---|
| `tiny_http` answers through a blocking `Read`; its socket is a `BufWriter` of 1 024 bytes and the chunked encoder holds 8 192 bytes; nothing flushes between reads | `tiny_http` 0.12.0 `client.rs`, `chunked_transfer` 1.5.0; spike row 1 (headers not received after 3 s) | A normal streamed response cannot carry keystroke echoes. The stream goes through `Request::upgrade` (headers flushed, then the raw socket) with an explicit flush per event. |
| `Request::upgrade` returns one `Box<dyn ReadWrite + Send>`: no split, no timeout | `tiny_http` `request.rs` | No WebSocket (no duplex): output on the upgraded socket, input on separate `POST`s. |
| The server has 4 worker threads, each handles one request at a time; `/api/changes` parks a closure, not a thread | `serve/mod.rs` `WORKERS`, `changes.rs` | A stream cannot stay on a worker. `serve_one` hands the upgraded socket to a thread named `terminal`; the worker returns at once. |
| The thread set at rest is documented and tested; the presence thread exists only while a window is open | `crates/cli/tests/serve.rs` `idle_threads` (RG-ST35-4.6) | Terminal threads exist only while a terminal is open and carry their own name; the test still passes at rest and a new test checks none remains after a close. |
| Exposure rules (host, fetch-site, origin) are pure and apply to every `/api/` request; the pilot route adds the window and the same-origin pair; a `GET` read needs no window | `serve/expose.rs`, `serve/routes.rs` `handle`, `gate.rs` | Terminal routes reuse `handle`'s prelude and `pilot_origin_ok`, and add the window to the `GET` stream too (a terminal's output is as sensitive as its input). |
| The window is read through `ctx.presence.is_open()` (a cheap in-memory read) | `presence.rs` | The stream thread polls it each second; no new timer elsewhere. |
| Pilot actions run as `UiUser` through `call`, from the interface's route; `pilot_only` actions are absent from a session's catalogue | `serve/routes.rs`, `agents_pilot.rs`, ST-39, ST-50 | `agents.terminal.open/close` are `pilot_only` actions called by `serve` the way the pilot route calls any; nothing new for MCP. |
| The Claude Code adapter is "the only door to `claude`": `launch_args`, `resume_args`, `BIN_VAR`; `claude attach <id|name>` and `claude logs <id|name>` exist (2.1.337) | `adapters/claude_code.rs`, `claude attach --help` | `attach_args(tool_ref)` lives next to `launch_args`; `serve` receives `program`, `args`, `cwd` and never builds a claude command line itself. |
| `libc` is a workspace dependency of `crates/cli`, used with `unsafe` and `// SAFETY:` comments; `webauthn::b64url_encode` and `getrandom` exist | `serve/mod.rs`, `serve/webauthn.rs`, `Cargo.toml` | pty (`openpty`, `ioctl`, `kill`), event encoding and ids need no new Rust dependency. |
| A session's `tool_ref` is stored on its record; the observed state comes from `session list` rules | `agents_session.rs` `Rec`, `session_list` | `agents.terminal.open` reuses the session read and the state words; no second source. |
| ST-35 CSP is `default-src 'self'; img-src 'self' data:; frame-ancestors 'none'` and the build has no inline script | `serve/expose.rs` `security_headers` | `EventSource` and `fetch` to the same origin are allowed. An emulator that injects `<style>` elements may not be: checked in T-9 (not measured, `xterm.js` is not installed). |
| No terminal emulator in the UI; the output of `claude attach` is a full-screen program | `package.json`; `claude attach --help` | A-1: an emulator is a new dependency (amendment), or no in-page terminal. |

## Threat model

A terminal is a program with a keyboard and a screen, reachable from a web page. **Asset**: what the pilot can do in a session (type as the pilot: answer a permission, redirect the work, paste a command into an agent's prompt) and what the session shows (code, secrets it printed). With A-2 (b) the asset would be a shell on the machine.

| # | Threat | Actor | Control | Residual |
|---|---|---|---|---|
| T1 | A foreign page drives or reads the terminal (CSRF, cross-site `EventSource`, DNS rebinding) | a website the pilot visits | host check (421), `Sec-Fetch-Site` same-origin, own `Origin`, all from ST-35, applied to the `GET` too; no CORS header; the window | none new; a browser that sends neither header is outside ST-35's model |
| T2 | The terminal stays open after the pilot left | time | window read each second by the stream thread; ends the terminal on close or expiry; `IDLE_SECS`; process ended on `serve` stop | up to 1 s after a window closes |
| T3 | An agent session opens or reads a terminal | semi-trusted session (MCP, token) | actions `pilot_only` (absent from its catalogue, `not_pilot_action`); routes are HTTP, not MCP; the child gets no session identity (INV-ST51-4) | **inherited from ST-36**: a local process that forges the headers can reach the pilot routes while a window is open. The terminal raises the price of that (it becomes input to a session); with A-2 (b) it would raise it to a shell. Stated, not fixed here. |
| T4 | Output contains secrets (a session printed a token) | the session | behind the window, `no-store`, never stored, never logged, ring in memory dropped at the end (INV-ST51-5) | the page holds it while open |
| T5 | Escape sequences in the output attack the page | a session (it controls what it prints) | A-1 (a): only the core emulator, no clipboard, link or image add-on (OSC 52 clipboard writes and hyperlinks need add-ons); the emulator writes to a canvas or its own DOM, never `innerHTML` of program text | emulator bugs; version pinned, in the amendment |
| T6 | Resource exhaustion (many terminals, huge input, huge output) | a bug or the page | `TERMINALS_MAX` 2, one per session, `INPUT_MAX`, `RING_MAX`, one thread each, `IDLE_SECS` | bounded: about 2 threads and 512 KiB |
| T7 | A leftover process (an `attach` client or a stuck child) | a crash | `SIGHUP` to the group, `SIGKILL` after 2 s, reaped; `serve` stop ends all; stuck ones are logged | a `serve` killed with SIGKILL leaves its children (they exit when the pty closes) |
| T8 | The pilot types something destructive | the pilot | out of scope: it is the pilot's authority; the record says who (the pilot), which session, when | no keystroke audit by design (T4) |
| T9 | A terminal used to answer a gesture (typing "yes") | an agent or the pilot | a gesture is authorized only by `agents.gesture.authorize` with the proof and the window (ST-39, ST-36) | none |

## Codebase scope

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/agents/src/terminal.rs` (new) | — | pure: `validate_size`, `check_caps`, `Ring` (push, bounded, `from(offset)`), `attach_ok(state, tool, tool_ref)`, the reason words, bounds constants | creation (Full) |
| `crates/agents/src/adapters/claude_code.rs` | the only door to `claude` | `attach_args(tool_ref)` (+ a literal test) | modification (small) |
| `crates/agents/src/{lib,refusal}.rs` | module list, ids | one `mod` line, six ids | one line each |
| `crates/cli/src/wiring/agents_terminal.rs` (new child) | — | `open` (checks 3 of RG-ST51-1.1, record write, output), `close` (record write); descriptors in `agents.rs` | creation |
| `crates/cli/src/wiring/agents.rs` | descriptors, dispatch | `mod` line, two descriptors, dispatch | modification (small) |
| `crates/cli/src/serve/terminal.rs` (new) | — | the registry (`Mutex<Vec<Entry>>`), `openpty` + spawn + reap, reader thread into the `Ring` with a `Condvar`, the stream writer (`upgrade`, flush, heartbeat, window poll), input, resize, close | creation (Std) |
| `crates/cli/src/serve/{routes,mod}.rs` | route table, `serve_one` | the `terminal/` branch of `handle` (a new `Handled::Stream { id, from }`), `serve_one` hands the stream to a thread; `Ctx` gains the registry | modification (moderate) |
| `crates/cli/src/serve/expose.rs` | exposure rules | none: `pilot_origin_ok` and `host_ok` reused as they are (a test pins the five routes) | none |
| `crates/cli/tests/{serve_terminal.rs (new), serve.rs}` | binary tests | a fake `claude` script through `ARBITRE_CLAUDE_BIN`; `idle_threads` unchanged | creation |
| `crates/web/ui/src/{terminal.ts, terminal.test.ts}` (new) | — | pure: SSE event decode, input queue (serial, coalesced), words, reconnect rule | creation |
| `crates/web/ui/src/screens/Terminal.tsx` (new), `Sessions.tsx`, `Orchestrator.tsx` (ST-50 PR 2), `Panel.tsx`, `greyed.ts` | screens | the panel, three entry points, greyed entry reworded or removed | modification |
| `package.json`, lockfile, `docs/decisions/ST-45-interface-stack.md` | UI stack | `@xterm/xterm` pinned, amendment — **only if A-1 (a)** | modification |
| `crates/web/dist/` | committed build | rebuilt | regenerated |
| `crates/core`, `crates/sqlite`, frozen contract | | none (no type of the frozen contract changes; routes and ids are add-only rows in `CONTRIBUTING.md`) | none |

### Targeted tree
```
crates/agents/src/terminal.rs                           new (pure)
crates/agents/src/adapters/claude_code.rs               attach_args
crates/agents/src/{lib.rs, refusal.rs}                  one line each
crates/agents/tests/terminal.rs                         new
crates/cli/src/wiring/agents_terminal.rs                new
crates/cli/src/wiring/agents.rs                         descriptors
crates/cli/src/serve/terminal.rs                        new (pty, registry, stream)
crates/cli/src/serve/{routes.rs, mod.rs}                the terminal branch, stream hand-off
crates/cli/tests/serve_terminal.rs                      new (fake claude)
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
pub const COLS: RangeInclusive<u16> = 20..=400; ROWS = 5..=200; IDLE_SECS = 1800; HEARTBEAT_SECS = 15;
pub fn validate_size(cols: i64, rows: i64) -> Result<(u16, u16), Refusal>;       // terminal_size_invalid
pub fn check_caps(open: &[(String /*id*/, String /*session*/)], session: &str) -> Result<(), Refusal>; // terminal_exists, terminal_limit
pub fn attach_ok(state: State, tool_is_claude: bool, tool_ref: Option<&str>) -> Result<(), Refusal>;   // terminal_session_invalid
pub struct Ring { .. }  // push(&[u8]); end() -> u64; from(offset) -> Replay { reset: bool, start: u64, bytes: Vec<u8> }
pub enum EndReason { Closed, Exited, Window, Idle, Shutdown, Failed }   // as_str() for the record and the event
```
`attach_args(tool_ref: &str) -> Vec<String>` in `claude_code.rs`: `["attach", tool_ref]`.

### New (`serve/terminal.rs`, I/O)
```
pub struct Registry { .. }                                  // Mutex<Vec<Entry>>; held through caps check and insert
pub fn open(reg, spec: Spawn{program,args,cwd,cols,rows}) -> Result<Id, String>;   // openpty, spawn, reader thread
pub fn input(reg, id, &[u8]); pub fn resize(reg, id, cols, rows); pub fn close(reg, id, EndReason);
pub fn stream(reg, id, from: Option<u64>, window: impl Fn() -> bool, out: Box<dyn ReadWrite + Send>);   // runs on its own thread
```
Wire format and routes: RG-ST51-2.1 and 3.1. No change to any frozen type.

## Decisions

- **Output on an upgraded socket, input on `POST`**: the only duplex-free design `tiny_http` permits (spike rows 1 to 3). One-way events and keep-alive posts are also what a browser can do without a library.
- **Ids as capabilities are not the gate.** The window and the origin rules are; the id only names the terminal. A separate ticket would protect nothing the origin rules and the window do not (a local process that forges headers can also run commands directly).
- **The child belongs to `serve`, not to the launcher or the agents module.** The pty, the registry and the threads are an HTTP-server concern (they live and die with the window and the process); the agents side only says *what* to run (`program`, `args`, `cwd`) and records the facts. A `Launcher` trait method would have forced every launcher (including the simulator) to know a pty.
- **`claude attach` only (A-2 (a))**: the wireframe's "Enter the session" is the session, not a shell; a shell in a browser tab is the largest privilege this story could add, for no screen of the frame. If A-2 (b) is chosen the change is one more `Spawn` source (`$SHELL` in the copy, `terminal_session_invalid` for a session without a copy) and a threat row T3 that becomes a shell; the specs name nothing else.
- **No keystroke or output record.** A record of what a terminal showed would keep secrets and re-create the thread problem ST-50 solved properly; open and close facts are enough for the governance question "who entered which session when".
- **No `Launcher` change for the terminal; `logs` only if A-3 (b)**: reading the last lines of a session is a separate, read-only capability and the only part of this story that touches the launcher.

## Anti-patterns to avoid
- A streamed `Response` with a blocking reader for the stream (stalls at 1 024 and 8 192 bytes: spike row 1).
- A worker thread pinned by a stream (four workers serve the whole interface).
- A hand-written WebSocket (about 120 lines, a hand SHA-1, and still half-duplex).
- A thread, a timer or a registry entry that survives the terminal (`idle_threads`).
- Building the claude command line, reading `ARBITRE_CLAUDE_BIN` or naming `claude` in `serve/`.
- Logging, storing or caching terminal bytes; putting a terminal id in a refusal line.
- Passing the session's token or any `ARBITRE_*` identity variable to the child.
- Deriving "can enter" in the client: the catalogue (`agents.terminal.open`) and the session state the server returned decide.

## Risks of the design
- `claude attach` may not behave under a pty owned by `serve` (size, detach, exit code): T-1 runs it first; the story stops if it fails.
- xterm.js and the CSP (injected styles) and its size: T-9; a loosened CSP goes back to Quentin.
- `libc::openpty` on Linux links `libutil`: the CI runner is Linux; T-5 runs the binary test there (PR green) and falls back to `posix_openpt`/`grantpt`/`unlockpt`/`ptsname_r` if needed.
- One stream per terminal and a thread per stream: fine for 2 terminals; the upgrade is a poll set when more are wanted (`ponytail:` in code).
