# Functional specifications: ST-51, Terminals

## Traceability
- Source: `01_story.md` (this folder, with the spike result); plan v4.3 epic 2 sheet ST-51 and PL-17; ST-50 (`.ctdd/stories/ST-50/`, merged server: `agents.orchestrator.*`); ST-35 specs (RG-ST35-3.1 to 3.4 exposure rules, 4.6 thread set) and ST-36 (pilot route, presence window).
- Code read at `b2c0c16` (main): `crates/cli/src/serve/{mod,routes,gate,expose,changes,presence,webauthn}.rs`, `crates/cli/tests/serve.rs` (`idle_threads`), `crates/agents/src/{launcher,session}.rs`, `crates/agents/src/adapters/claude_code.rs`, `crates/cli/src/wiring/{agents,agents_session,agents_wake}.rs`, `crates/web/ui/src/{greyed.ts,screens/Sessions.tsx}`; `claude attach|logs --help` (2.1.337); `tiny_http` 0.12.0 and `chunked_transfer` 1.5.0 sources.
- Rule ids are `RG-ST51-n.m`; frame words `session`, `work item` (code: `chantier`), `pilot`. A **terminal** here is one pty with one child process attached to one session, owned by the `arbitre serve` process.
- Status: DRAFT v1 (phase 5 pending). Phase 2 applied by hand, format of ST-50. A-1 to A-4 pending: **the defaults below are the recommendations**; a different answer changes the rules named in `arbitrations.md`.

## Glossary

| Term | Definition |
|---|---|
| terminal | A pty plus its child, in memory of the `serve` process, with an id (32 hex characters from `getrandom`), a session, a replay ring and a size. Never stored. |
| attach command | `<claude> attach <tool_ref>` built by the Claude Code adapter (`attach_args`, next to `launch_args`: the only door to `claude`); the executable is the one the launcher uses (`ARBITRE_CLAUDE_BIN`, else `claude`). |
| ring | The last `RING_MAX` (262 144) bytes of the terminal's output with absolute offsets (`Ring`), for a stream that starts or resumes. |
| offset | The absolute byte count of output produced since the terminal opened; the SSE `id:` of an event is the offset **after** its bytes. |
| window | The presence window (Touch ID, ST-36). |
| `TERMINALS_MAX` | 2 open terminals in all; `PER_SESSION` 1. `INPUT_MAX` 16 384 bytes per input call. `COLS`/`ROWS` 20..=400 / 5..=200. `IDLE_SECS` 1 800 without input or output being read. `HEARTBEAT_SECS` 15. |

## Specifications by user story

### SPEC-US-1 : Open a terminal on a session
**Ref:** US-1, ST-38a (sessions, `tool_ref`), ST-50 (orchestrator sessions are sessions).

**RG-ST51-1.1 : Open** `@Invariant`
- **AC:** AC-1.1, AC-1.3, AC-1.5. **Expression:** `POST /api/terminal/open {session, cols, rows}` (window and origin first, RG-ST51-2.1) checks, first failure wins, nothing written on a refusal: (1) `cols` and `rows` within bounds (`terminal_size_invalid`, pure `validate_size`); (2) caps, over the registry of the `serve` process under its lock: no open terminal on that session (`terminal_exists`, naming it) and fewer than `TERMINALS_MAX` open in all (`terminal_limit`; pure `check_caps`); (3) `agents.terminal.open {session}`, a `pilot_only` action run as the pilot's, which refuses with `terminal_session_invalid` unless the session exists and is not released, its observed state is `active`, `waiting_permission` or `inactive` (a stopped, lost or unknown session is refused naming the state), its tool is the Claude Code adapter and it has a `tool_ref`. The registry lock is held from (2) to the entry, so two opens cannot both pass the caps.
- **Output of the action:** `{terminal, session, program, args, cwd}`: the id (32 hex characters, `getrandom`), and what `serve` spawns (`program` = the launcher's executable, `args` = `attach_args(tool_ref)`, `cwd` = the session's copy). It writes the record `agents/terminal/<id>`: `session`, `opened_at` (ms). If the spawn then fails, `serve` closes the record with reason `failed` and answers `terminal_session_invalid` with the tool's message.
- **Output of the route:** `{terminal}` (the id).

**RG-ST51-1.2 : Process and size** `@Invariant`
- **AC:** AC-1.1, AC-1.2. **Expression:** `serve` opens a pty of `cols x rows` (`TIOCSWINSZ` before the child starts), runs `program args` in `cwd` with the pty as stdin, stdout, stderr and controlling terminal, in its own session (`setsid`, `TIOCSCTTY`), with the environment of `serve` plus `TERM=xterm-256color`; **the session's token and `ARBITRE_*` identity variables are not passed** (the child is the pilot's, not a session). A resize is `TIOCSWINSZ`; the kernel signals the foreground group.
- **Output of resize:** `{result: resized}`.

**RG-ST51-1.3 : End** `@Invariant`
- **AC:** AC-1.4. **Expression:** a terminal ends when (a) the pilot closes it, (b) the child exits, (c) the window closes (RG-ST51-2.2), (d) `IDLE_SECS` pass with no input and no stream attached, (e) `serve` stops. Ending: `SIGHUP` to the child's group, `SIGKILL` after 2 s, the child reaped, the pty closed, the ring dropped, the registry entry removed, `agents.terminal.close {id, reason}` written (`closed_at`, `reason` in `closed`, `exited`, `window`, `idle`, `shutdown`). The session itself is never stopped by an end. A terminal that cannot be killed (still running 2 s after `SIGKILL`) is reported `terminal_stuck` in the refusal log and left to the OS.
- **Note:** a `serve` killed without cleanup leaves records without `closed_at`; a reader treats them as ended (stated limit).

#### Case matrix: US-1

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 1 | Nominal open | Nominal | session `active`, 100 x 30 | none open | record written, `program`/`args` = `attach <tool_ref>`, `cwd` = copy | 1.1 |
| 2 | Idle and waiting | Nominal | `inactive`, `waiting_permission` | — | both open | 1.1 |
| 3 | Stopped | Error | `stopped` | — | `terminal_session_invalid` naming `stopped`; no record | 1.1 |
| 4 | Lost, unknown | Error | `not_found`, `unknown` | — | `terminal_session_invalid` | 1.1 |
| 5 | Released or absent | Error | released id; no such id | — | `terminal_session_invalid` | 1.1 |
| 6 | Other tool | Error | a session of the simulator | — | `terminal_session_invalid` | 1.1 |
| 7 | Size bounds | Edge | cols 19, 20, 400, 401; rows 4, 5, 200, 201 | — | 20 and 400, 5 and 200 accepted; the others `terminal_size_invalid` | 1.1 |
| 8 | Same session twice | Error | open on session A | A has one | `terminal_exists` naming the terminal | 1.1 |
| 9 | Third terminal | Error | open on C | A and B open | `terminal_limit` | 1.1 |
| 10 | Two sessions | Nominal | A then B | none | both open | 1.1 |
| 11 | Spawn fails | Error | `program` does not exist | — | record closed with reason `failed`; registry empty; `terminal_session_invalid` | 1.1 |
| 12 | Order of checks | Edge | size invalid, caps full, session stopped | — | `terminal_size_invalid`; with a valid size: `terminal_limit`; with room: `terminal_session_invalid` | 1.1 |
| 13 | A session calls it | Error | proven session | — | not in its catalogue (`not_pilot_action`) | 1.1 |
| 14 | Child sees a pty | Nominal | child `stty size` | 100 x 30 | prints `30 100` | 1.2 |
| 15 | Resize | Nominal | resize 120 x 40 | open | child `stty size` prints `40 120`; out of bounds `terminal_size_invalid` | 1.2 |
| 16 | No identity passed | Edge | `ARBITRE_SESSION` and token set in `serve`'s environment | open | child's environment has neither | 1.2 |
| 17 | Close | Nominal | pilot closes | open | child gone, registry empty, `closed_at` written with reason `closed` | 1.3 |
| 18 | Child exits | Nominal | child exits | open | stream ends, entry removed, reason `exited` | 1.3 |
| 19 | Idle | Edge | `IDLE_SECS` with no input and no stream | open | ended, reason `idle` | 1.3 |
| 20 | Stop `serve` | Edge | SIGTERM | two open | no child process remains | 1.3 |
| 21 | Session untouched | Property | close | a live session | the session is still live after the end | 1.3 |

### SPEC-US-2 : Local only, behind the window
**Ref:** US-2, ST-35 RG-ST35-3.1 to 3.4 (host, fetch-site, origin), ST-36 (pilot route, window).

**RG-ST51-2.1 : The gate** `@Invariant`
- **AC:** AC-2.1, AC-2.2. **Expression:** routes (add-only; `serve/routes.rs`): `POST /api/terminal/open`, `POST /api/terminal/<id>/in`, `POST /api/terminal/<id>/resize`, `POST /api/terminal/<id>/close`, `GET /api/terminal/<id>/out`. Every one runs, in this order: the host, fetch-site and origin rules of ST-35 (the `GET` too: `Sec-Fetch-Site` `same-origin` and an own `Origin` when sent), then **the window must be open** (`presence_required`), then the id (`terminal_unknown`), then its own checks. Open runs `agents.terminal.open` as the pilot's action through the same dispatcher the pilot route uses. First failure wins and writes nothing; a refusal is logged by its rule, never with a byte of terminal data. The terminal routes are not in the catalogue, are not reachable by `arbitre mcp`, and the actions are absent from a session's catalogue.

**RG-ST51-2.2 : The window bounds the stream** `@Invariant`
- **AC:** AC-2.1. **Expression:** while a stream is attached, the window is read at least once a second; when it is closed or expired the stream sends `event: closed` with `data: window`, ends, and the terminal ends (reason `window`). A terminal is not kept alive without the window (A-4).

**RG-ST51-2.3 : Input and bounds** `@Invariant`
- **AC:** AC-2.4. **Expression:** `in` takes a body of 1 to `INPUT_MAX` bytes, written to the pty master in arrival order; 0 bytes or more than `INPUT_MAX` is `terminal_input_invalid` and nothing is written; the id of a terminal that ended is `terminal_unknown`. The ring never exceeds `RING_MAX` (the oldest bytes go). At most one stream per terminal: a second `out` takes over (the first gets `event: closed`, `data: replaced`).

**RG-ST51-2.4 : What is recorded** `@Invariant`
- **AC:** AC-2.3. **Expression:** only `agents/terminal/<id>` (`session`, `opened_at`, `closed_at`, `reason`). No output byte, no input byte and no terminal id beyond the record is written to the store, a file or the refusal log; the output response carries `Cache-Control: no-store`.

#### Case matrix: US-2

| # | Case | Type | Input | Expected | Rule |
|---|------|------|-------|----------|------|
| 22 | Window closed | Error | each of the five routes | `presence_required` (403 for the stream); nothing spawned or written | 2.1 |
| 23 | Foreign origin | Error | `in` with `Origin: http://evil.example` | refused by the origin rule before the window is read | 2.1 |
| 24 | Cross-site stream | Error | `GET out` with `Sec-Fetch-Site: cross-site` | refused | 2.1 |
| 25 | Wrong host | Error | `Host: evil.example` | 421 as for every route | 2.1 |
| 26 | Unknown id | Error | `in`, `resize`, `close`, `out` with a random id; a malformed id | `terminal_unknown`; a malformed one the same | 2.1 |
| 27 | Window closes | Edge | stream attached, window closed | `closed`/`window` within 2 s, child gone, record reason `window` | 2.2 |
| 28 | Window expires then reopens | Edge | the same terminal id after reopen | `terminal_unknown` (ended; never resumed) | 2.2 |
| 29 | Input bounds | Edge | 0, 1, 16 384, 16 385 bytes | 0 and 16 385 `terminal_input_invalid`, nothing written; 1 and 16 384 written | 2.3 |
| 30 | Order of input | Property | 200 calls in sequence, one connection | the child received the bytes in call order | 2.3 |
| 31 | Ring bound | Edge | child prints 1 MiB | ring holds exactly the last 262 144 bytes; offsets absolute | 2.3 |
| 32 | Second stream | Edge | two `out` on one terminal | first receives `replaced` and ends; second works | 2.3 |
| 33 | Nothing leaks | Property | run a terminal printing `SECRET-xyz`, close | no file in the store directory and no refusal-log line contains it; the `out` response has `no-store` | 2.4 |
| 34 | Idle threads | Edge | nothing open | the thread set of `idle_threads` is unchanged; after a close, no `terminal` thread remains | 2.3 |

### SPEC-US-3 : The stream and the screens
**Ref:** US-3, spike result (`01_story.md`), ST-45 `completion`, wireframe 03a, 01b.1, 01c.7.

**RG-ST51-3.1 : Stream framing and resume** `@Invariant`
- **AC:** AC-1.1, AC-1.5. **Expression:** `GET /api/terminal/<id>/out` answers `200`, `Content-Type: text/event-stream`, no length, and writes with an explicit flush after every event: `id: <offset>\ndata: <base64url of the bytes>\n\n` (events of at most 16 384 bytes); a comment line `: hb\n\n` every `HEARTBEAT_SECS`; at the end `event: closed\ndata: <reason>\n\n`. A stream starts at the `Last-Event-ID` header (or the `from` query value) if it is within the ring, else at the start of the ring with a first `event: reset` (the client clears its screen); an offset beyond the produced output starts the stream at the end. Only an event whose bytes are all in the ring is sent (no partial event).

**RG-ST51-3.2 : The client keeps order** `@Invariant`
- **AC:** AC-1.1. **Expression:** the page sends input one call at a time (the next after the previous answered), coalescing keystrokes typed meanwhile into one body of at most `INPUT_MAX`; on a failed call it shows the words and stops sending. It resizes with `resize` after the panel's size settles (250 ms), never faster. On a dropped stream the page reconnects with the last `id` and says "Reconnecting" meanwhile; after 3 failures in a row it says the connection is lost.

**RG-ST51-3.3 : Where it is offered** `@Invariant`
- **AC:** AC-3.1 to AC-3.4. **Expression:** `agents.terminal.open` in the catalogue (`GET /api/actions`) turns on, for a live session: a **Terminal** button on each Sessions row opening a panel under the row (03a); the project home's orchestrator line (01b.1); **Enter the session** in the request panel of a request whose originating session is live (01c.7). Without the action: greyed with story ST-51 (`greyed.ts`, `messages` reworded, as ST-50 left it). Opening needs the window: the page opens the Touch ID prompt first (as `Send`) and keeps what was typed. Keyboard: the panel has a **Close** button before the terminal in tab order; inside the terminal every key goes to the program (Tab and Esc included) except **Shift+Esc**, which moves focus to Close; a line under the terminal says so.

**RG-ST51-3.4 : Words** `@Invariant`
- **AC:** AC-1.5. **Expression:** one sentence per refusal and per end reason, written once in the client from the server's ids (`presence_required`: "Open the Touch ID window to use a terminal."; `terminal_session_invalid`: "This session is not running."; `terminal_exists`: "A terminal is already open on this session."; `terminal_limit`: "Two terminals are open already."; closed/`window`: "The Touch ID window closed: the terminal was closed."; closed/`exited`: "The program in the terminal ended."; closed/`idle`: "The terminal was closed after 30 minutes without use."; closed/`replaced`: "This terminal was opened in another panel.").

#### Case matrix: US-3 (pure parts by `node --test`; stream by the binary test)

| # | Case | Type | Input | Expected | Rule |
|---|------|------|-------|----------|------|
| 35 | Echo | Nominal | open `cat`, input `hi\n` | events decode to `hi\r\nhi\r\n`, ids increasing, each after its bytes | 3.1 |
| 36 | Flush | Property | one byte of output | received within 250 ms (not held for 1 KiB or 8 KiB) | 3.1 |
| 37 | Latency | Property | 100 keystroke round trips through the real binary | p95 under 20 ms (the spike measured 0.27 ms; the bound is for CI noise) | 3.1 |
| 38 | Resume | Nominal | stream dropped after offset N, output continues, `Last-Event-ID: N` | no byte lost or repeated | 3.1 |
| 39 | Resume out of ring | Edge | offset below the ring start | `event: reset`, then from the ring start | 3.1 |
| 40 | Resume at the end | Edge | offset equal to the produced length | no replay, next event is new output | 3.1 |
| 41 | Heartbeat | Edge | no output for 15 s (clock injected) | `: hb` sent; a write error ends the stream and the stream thread | 3.1 |
| 42 | Serial input | Nominal | keys typed while a call is in flight | one coalesced next call, order kept | 3.2 |
| 43 | Failed call | Error | input answers `terminal_unknown` | sending stops, sentence shown | 3.2 |
| 44 | Reconnect | Edge | stream error | "Reconnecting", request with the last id; 3 failures in a row: "connection lost" | 3.2 |
| 45 | Offered | Nominal | catalogue with the action; live session | button on the row, the project line, "Enter the session" | 3.3 |
| 46 | Greyed | Edge | catalogue without it | greyed with ST-51; nothing fetched | 3.3 |
| 47 | Stopped session | Edge | stopped row | no Terminal button | 3.3 |
| 48 | Window closed | Edge | Open with the window closed, prompt declined | one prompt; no `open` call after a decline | 3.3 |
| 49 | Leaving by keyboard | Nominal | Shift+Esc | focus on Close; Esc alone reaches the program | 3.3 |
| 50 | Words | Nominal | each id and each reason | the literal sentences above | 3.4 |

## Invariants and properties

| Id | Statement | Source |
|---|---|---|
| INV-ST51-1 | No terminal route and no terminal byte is served without the open window and the ST-35 origin rules; no session can open one | RG-ST51-2.1 |
| INV-ST51-2 | A terminal never outlives the window that authorized its stream, nor the `serve` process | RG-ST51-1.3, 2.2 |
| INV-ST51-3 | At most `TERMINALS_MAX` terminals, one per session; every buffer is bounded (`RING_MAX`, `INPUT_MAX`) | RG-ST51-1.1, 2.3 |
| INV-ST51-4 | The child of a terminal carries no session identity | RG-ST51-1.2 |
| INV-ST51-5 | Terminal content is never stored, logged or cached; only open and close facts are | RG-ST51-2.4 |
| INV-ST51-6 | A stream event is sent only after its bytes are in the ring, in offset order, with an explicit flush | RG-ST51-3.1 |
| INV-ST51-7 | Ending a terminal never stops its session | RG-ST51-1.3 |
| PROP-ST51-1 | For any split of the output into reads, the bytes a client reconstructs from its events (resuming at any event id) equal the output suffix from that id | RG-ST51-3.1 |
| PROP-ST51-2 | The ring keeps exactly the last `min(produced, RING_MAX)` bytes under any push sizes | RG-ST51-2.3 |

## Error ids added (refusals, add-only)
`terminal_session_invalid`, `terminal_exists`, `terminal_limit`, `terminal_size_invalid`, `terminal_input_invalid`, `terminal_unknown` (six). Reused: `presence_required`, `not_pilot_action`. `terminal_stuck` is a log word, not an id.

## Actions and routes added
`pilot_only` actions: `agents.terminal.open {session}`, `agents.terminal.close {id, reason}` (both called by `serve`). Record `agents/terminal/<id>`. Routes: the five of RG-ST51-2.1. If A-3 (b) is chosen: `agents.session.tail {id}` (`pilot_only`).
