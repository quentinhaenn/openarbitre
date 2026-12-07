# Implementation plan: ST-51, Terminals (v2)

Phase 4 applied by hand: format and rules of ST-50's plan. The transport spike the sheet asks for is **done** (result in `01_story.md`); this plan starts with what it could not measure (`claude attach` under a pty, a browser on the upgraded stream, xterm.js under the CSP). **v2 after the devil's advocate review (`05_da_review.md`, F-1 to F-16).**

## Traceability
- Inputs: `01_story.md`, `02_specs.md` (RG-ST51-*, INV-ST51-*, PROP-ST51-*), `03_archi.md` (threat model T1 to T9); frame `.ctdd/cadre/04_plan.md` v4.3 epic 2, sheet ST-51 (M, strong, ≈ 3 h) and PL-17 (settled: own story).
- **Defaults hold until Quentin answers `arbitrations.md`**: A-1 (a) xterm.js, A-2 (a) `claude attach` only, A-3 (b) a raw "Recent output" as a last, cuttable PR, A-4 (a) the window closing ends the terminal, A-5 (a) a terminal ends when its session is stopped under it, A-6 (a) the terminal's authority is the pilot's, once T-1 (f) shows the session's rules still bind. **A-1 and A-6 are answered before PR 1 opens** (PR 1 and PR 2 serve no purpose under A-1 (b) or (c)). Tasks that depend on an answer say so.
- **Start condition**: T-1 and the answers to A-1 and A-6 first. PR 1 and PR 2 then need only `main`. **PR 3 needs ST-50 PR 2 on `main`** (the Sessions message box, `Orchestrator.tsx`, the reworded `greyed.ts` entry; `Orchestrator.tsx` is not on `main` at `a4f0152`): both edit `Sessions.tsx` and `greyed.ts`. If ST-50 PR 2 is late, PR 3's Sessions and project-home entry points wait; the panel itself does not. **PR 3 merges after PR 2** (the catalogue offers the terminal only from PR 2).
- **One writer at a time on `crates/agents/` and `wiring/agents*.rs`**: **PR 1 and the optional PR 4 touch `crates/agents/`** (PR 1: `terminal.rs`, `adapters/claude_code.rs`, `launcher.rs` and its simulator, `lib.rs`, `refusal.rs`; PR 4: `launcher.rs`, the adapter and the simulator again); **PR 2 edits `wiring/agents.rs` (two descriptors and a dispatch arm) and PR 1 adds `wiring/agents_terminal.rs`**. No other lane-A story may hold those files while one of them is open. PR 2 otherwise touches only `crates/cli/src/serve/`, the new in-crate test file and `agents.rs`. PR 3 touches only `crates/web` (lane U).
- Mutation testing is **suspended this sprint** (`AGENTS.md`): no task runs it; the catch-up covers `crates/agents/src/terminal.rs` and `crates/cli/src/wiring/agents_terminal.rs`. Every test asserts literal values and boundaries; each is tried against one broken variant and the PR says so ("wrong case tried"). Never run the whole `scripts/ci.sh` locally: run the touched crates' tests and `cargo clippy` for them, CI runs the rest.
- Estimates are human-scale. Sum of tasks PR 1 to PR 3: **815 min** (PR 4: 90 more). Divided as agents work (at least 3) it is about 4.5 h against the ≈ 3 h of the sheet: **the sheet under-counts** (a transport, a threat model and a third-party emulator are not an M). The cuts, in order: PR 4 (last steps, A-3), then the project-home and request-panel entry points of T-11 (keep the Sessions row), never the gate or the end rules.
- **Task status**: `state.json` holds the `tasks` map; the implementing agent updates it at the start and end of each task (`AGENTS.md`).
- Four PRs, each green by itself (`scripts/ci.sh` in CI): **PR 1** the agents side (pure rules, adapter and `Launcher::attach`, the open and close functions and their record; **nothing is registered in the catalogue yet, so nothing can call them**), **PR 2** the transport in `serve` (pty, registry, supervisor, five routes, the two descriptors, in-crate tests with a fake `claude`), **PR 3** the interface (+ the dependency amendment if A-1 (a)), **PR 4** optional. PR 3 is green without PR 2 (the catalogue lacks `agents.terminal.open`, every entry is greyed) but **merges after it**; PR 2 is green without PR 3.

## Technical context
- **Codebase**: `arbitre-agents` (`terminal.rs`, `attach_args`), wiring (`agents_terminal.rs`), `serve/terminal.rs` and the `terminal/` branch of `routes.rs`, UI (`terminal.ts`, `screens/Terminal.tsx`), `crates/web/dist` rebuilt.
- **Stack**: Rust 2024, `tiny_http` 0.12.0, `libc` (already a dependency of `crates/cli`), `getrandom`, `proptest`; React 19, TypeScript, Tailwind, `node --test`. **New: `@xterm/xterm` (npm, UI only) if A-1 (a); no new Rust dependency, no new crate.**
- **Patterns**: pure rules plus thin wiring; pilot actions as `UiUser`; window first; add-only ids and routes (`03_archi.md`).

## Pre-plan analysis

### Over-engineering detected
- A hand-written WebSocket (SHA-1, framing, masking, ping, close): not built; it is half-duplex on `tiny_http` anyway (spike row 3).
- A separate stream ticket or token: not built; the window and the origin rules are the gate (`03_archi.md`, Decisions).
- A `Launcher` trait method for the pty, a `terminal` crate, a resolver of terminal kinds: not built; `serve` owns the child, the adapter says what to run.
- Recording output or keystrokes, replay, several viewers, sharing: not built (secrets, scope).
- A shell in the copy: not built unless A-2 (b).
- A poll set or async runtime for many terminals: not built; two terminals, one thread each (`ponytail:`).
- Heartbeat configuration, per-terminal sizes in settings, themes: not built; constants.
- A server-side terminal emulator (a `vt100` crate) to send text: not built; a new Rust dependency to avoid a new npm one, with the same amendment.
- Semantic "last steps" written by sessions: not built (A-3 (c)).

### Under-engineering detected
- Order and loss: input posted in parallel by a browser can reorder keystrokes; the client rule (RG-ST51-3.2) and the binary test (case 30) pin it.
- The first output byte stalling in `tiny_http`'s buffers: case 36 pins a flush within 250 ms; a test that sends one byte and waits.
- A terminal outliving its window or the server: cases 20, 27, 28 and a no-orphan check on the child's pid.
- `idle_threads` (Linux only) cannot see macOS: case 34 counts threads named `terminal` through the registry in a unit test, and the Linux CI run covers the real set.
- The child inheriting the session's token: case 16 reads the child's environment.
- A leaked terminal id or byte in the refusal log: case 33 greps the log and the store directory.
- The CSP and the emulator, and a browser on the upgraded stream: T-1 loads a throwaway page in a real browser (manual, recorded) before PR 1; nothing in the repo asserts it.
- A terminal that outlives its window with no stream, a stalled client, a recycled pid, a leaked master, a worker blocked in a pty write, a lock held across a subprocess: rows 51 to 54, 58 and the review's F-1, F-7, F-8; each has a named test in T-5 to T-7.

### Risks
| # | Risk | Probability | Impact | Mitigation |
|---|------|-------------|--------|------------|
| R-1 | `claude attach` misbehaves under a pty of ours (no resize, exits at once, needs a real login shell) | Medium | the story's core | T-1 first, on a live session, with a script outside the repo; stop and re-arbitrate (A-1 (b) native terminal) if it fails |
| R-2 | xterm.js needs a looser CSP (injected `<style>`) | Medium | amendment of ST-35 3.x | T-9 checks in a browser; a loosened CSP is Quentin's call, not a quiet edit of `expose.rs` |
| R-3 | A-1 refused (no new dependency) | Medium | PR 3 shrinks | A-1 (c): a read-only text panel from PR 4's tail, no emulator; PR 2 then has no consumer and is postponed, not built for nothing |
| R-4 | `openpty` link or behaviour differs on the Linux runner | Low | PR 2 red on CI | PR 2 runs the process tests on Linux in CI; `posix_openpt` fallback in the same task |
| R-5 | A stream thread leaks on a half-closed socket | Medium | threads accumulate (max 2 anyway) | write errors end the thread; heartbeat every 15 s detects a dead client; case 41 |
| R-6 | `serve` killed with SIGKILL leaves `attach` children | Low | stray processes until the pty closes | children get `SIGHUP` when the master closes (process exit closes it); documented, not engineered |
| R-7 | ST-50 PR 2 not merged when PR 3 is ready | Medium | rebase on `Sessions.tsx`, `greyed.ts` | start-condition above; PR 3 split by file (panel first, entry points last) |
| R-8 | `agents_session.rs` or `agents.rs` edited by another lane-A story | Medium | conflict in PR 1 | one-writer rule; PR 1's edits to `agents.rs` are descriptors and one dispatch arm |
| R-9 | A browser refuses the upgraded `200` (`Connection: upgrade`) or xterm.js is blocked by the CSP | Medium | PR 2 built for nothing | T-1 (b), (c) before any code; failing ends the story at A-1 |
| R-10 | The attach client gives the pilot more than a message (permission prompts, mode keys, `!`, slash commands) outside the session's sandbox | Medium | the terminal widens a session | T-1 (f); A-6 |
| R-11 | A pilot message delivered by ST-38b stops then resumes an idle session under an open terminal | Medium | the terminal ends `exited` unexplained | row 55, reason words, A-5 |
| R-12 | No window can be opened on Linux CI through the real route | Certain | no binary test of the gated routes | in-crate tests with an injected `Presence` (T-7) |

## Tasks

### T-1 : Live probes: `claude attach` under a pty, a browser on the stream, xterm.js under the CSP · PR 1 (first, before any code)
- **Zone**: Generic (a note, throwaway code outside the repo). **Refs**: hypotheses of `01_story.md`; R-1, R-9, R-10.
- **Dependencies**: A-1 answered (a) for (c) only. Needs Quentin's go for **one** short real session (a throwaway `claude --bg` in a temporary directory, stopped after).
- **Deliverable**: throwaway programs in `$(mktemp -d)` (the spike's `openpty` code is the base; the page built with a pinned `@xterm/xterm` in its own directory, never in the repo). **Claude**: runs `claude attach <ref>` in a pty of 100 x 30, with the environment `serve` has under launchd (`HOME`, a minimal `PATH`, `ARBITRE_CLAUDE` set to the absolute path) and records: (a) it draws and accepts typed text; (b) `TIOCSWINSZ` to 120 x 40 redraws it; (c) what Ctrl+Z, Ctrl+C and Esc do and the exit code on detach; (d) the session still runs after the client is killed (`SIGHUP` to the group); (e) the startup delay; (f) **what the attach client accepts that a message does not**: answering a permission prompt, the permission-mode key, `!` and slash commands, and whether the session's sandbox and `settings_file` still bind them. **Browser (b)**: the spike's `Request::upgrade` server with a `200`, `text/event-stream`, flush per event and the headers `tiny_http` adds (`Connection: upgrade`, `Upgrade`), read by a real `EventSource` in Chrome and Safari: events arrive per flush, `Last-Event-ID` is sent on its own reconnect, and `Sec-Fetch-Site`/`Origin` are as RG-ST51-2.1 assumes (no `Origin` on the same-origin `GET`). **xterm (c)**: the same page, served with the real CSP (`expose::security_headers`), draws colours and a resize with no violation. The result goes in `docs/decisions/ST-51-terminals.md` ("Live probes") in PR 1.
- **Completion**: the answers (a) to (f), the browser result and the CSP result are written with the command, the browser versions and the date; if (a), (b), (d), the browser or the CSP check is false, the task ends with "stop" in `state.json` and a message to Quentin, nothing else starts; if (f) shows the session's rules do not bind, A-6 goes back to Quentin before PR 1 opens.
- **Effort**: M (45).

### T-2 : The pure rules · PR 1
- **Zone**: Core / Full. **Refs**: RG-ST51-1.1 (`validate_size`, `check_caps`, `attach_ok`), 2.3 (`Ring`, bounds), 1.3 (`EndReason`, `Timing`); INV-ST51-3; PROP-ST51-2; matrix rows 3 to 10, 12, 29, 31.
- **Dependencies**: none.
- **Deliverable**: `crates/agents/src/terminal.rs` and `crates/agents/tests/terminal.rs`; `mod terminal;` in `lib.rs`; the four ids in `refusal.rs`.
- **Completion**: literal tests: `validate_size` at 19, 20, 400, 401 columns and 4, 5, 200, 201 rows (`terminal_input_invalid`); `check_caps` with one terminal on the session (`terminal_limit`), with two in all (`terminal_limit`, a different message), with one on another session (ok); `attach_ok` for each of the six states, no attach offered, a missing `tool_ref` and a `tool_ref` starting with `-`; `Ring`: pushes of 1, 262 143, 262 144, 262 145 bytes keep exactly the last 262 144 and absolute offsets (a proptest over random push sizes: the kept bytes equal the suffix of the concatenation, PROP-ST51-2); `from(offset)`: inside the ring, at the end, beyond the end, below the start (`reset`, start = ring start), at 0 of an empty ring; `EndReason::as_str` for the six words; `Timing::default()` has the spec's values. Wrong case tried: `RING_MAX - 1`, `<=` for `<` in caps.
- **Effort**: M (60).

### T-3 : The adapter command and the two actions · PR 1
- **Zone**: Core / Full (`open` is an authorization boundary). **Refs**: RG-ST51-1.1 (3), 1.2 (the environment rule is `serve`'s, pinned here by the output only), 2.4 (the record); INV-ST51-1, 4, 5; matrix rows 1, 2, 3 to 6, 13.
- **Dependencies**: T-2.
- **Deliverable**: `attach_args` in `adapters/claude_code.rs` (+ its literal test: `["attach", "<ref>"]`, the reference never on a shell line); `Launcher::attach(tool_ref) -> Option<(String, Vec<String>)>` in `launcher.rs` (default `None`; the adapter returns its executable and `attach_args`; the simulator returns a scripted command in its tests); `crates/cli/src/wiring/agents_terminal.rs` (`open`, `close` as functions of the module; the record `agents/terminal/<id>`; the session read and state words reused from `agents_session.rs`). **No descriptor and no dispatch arm in this PR** (PR 2, T-6): nothing can call them from outside the crate's tests.
- **Completion**: against a real store with `SimLauncher` (scripted attach): an `active`, `inactive` and `waiting_permission` session each opens and the output is `{terminal, session, program, args, cwd}` with the literal args; the record has `session` and `opened_at` byte for byte; `stopped`, `not_found`, `unknown`, released, absent, a launcher without attach and a `tool_ref` starting with `-` are `terminal_session_invalid` with no record (rows 3 to 6); `close` writes `closed_at` and `reason` (an enum value; anything else is refused) and a second `close` of the same id is `terminal_unknown`; the output carries no token. The catalogue and `not_pilot_action` rows (13) are tested in T-6 where the descriptors land. Wrong case tried: accept `stopped`.
- **Effort**: L (75).

### T-4 : The documents · PR 1
- **Zone**: Generic (docs). **Refs**: all of PR 1.
- **Dependencies**: T-1, T-3.
- **Deliverable**: `docs/decisions/ST-51-terminals.md` (shape, the spike table and numbers, the live probe, the threat model summary and pointers, the why of `serve` owning the child); `CONTRIBUTING.md` add-only rows (ids, record, the two actions, glossary: terminal, ring, offset); the PR body states the trade-offs and where they sit.
- **Completion**: each id, record and action of `02_specs.md` has its row; `grep` finds no `ST-51` placeholder; the PR body says "wrong case tried" per task and lists the one-writer note.
- **Effort**: S (25).

### T-5 : pty, registry, end rules · PR 2
- **Zone**: Std (I/O; the rules it applies are Full in `terminal.rs`). **Refs**: RG-ST51-1.2, 1.3, 2.2, 2.3; INV-ST51-2, 3, 4, 7; matrix rows 14 to 21, 30, 34, 51 to 55, 58.
- **Dependencies**: PR 1 merged (T-2 and T-3).
- **Deliverable**: `crates/cli/src/serve/terminal.rs`: `Registry` (a `Mutex`, held only to check caps and insert a reserved `opening` entry or to remove one; never across a spawn, a record write, a kill or a pty write), `open` (`openpty`, **master `FD_CLOEXEC`, slave closed in the parent after the spawn**, `TIOCSWINSZ`, spawn with `setsid` and `TIOCSCTTY` in `pre_exec`, the environment rebuilt without any `ARBITRE_*`, `TERM=xterm-256color`), **the supervisor thread** (named `terminal`; `poll` on the master with `POLL_SECS`: reads into the `Ring` and wakes a `Condvar`, reads the window, the idle time and the child's exit; it owns every end rule, so none depends on a stream), `input` (non-blocking master, a write with no progress for `INPUT_WAIT_SECS` is refused), `resize`, `close` and the end (entry removed first, then `SIGHUP` to the group, `SIGKILL` after `KILL_GRACE_SECS`, reap; **signals only while the child is unreaped, under one lock shared by reaper and killer**; record via `agents.terminal.close`), `shutdown` (every terminal, called by the signal thread); every `unsafe` with a `// SAFETY:` line; `ponytail:` on the thread per terminal and on the stalled-client stream thread; all delays from `Timing`.
- **Completion**: process-level tests with real children (`cat`, `sh -c 'stty size'`, `sh -c env`, `sleep 60`, a child that ignores `SIGHUP`): the child sees a pty of the asked size and the resized one (rows 14, 15); its environment has no `ARBITRE_*` variable (row 16); close ends the child (its pid is gone), empties the registry and writes `closed` (row 17); a child that exits ends the entry with `exited` (row 18) and the master is not held by a second terminal's child (row 52); no stream attached for `idle` (injected) ends with `idle` (row 19); a closed window ends it with no stream attached (row 51); 200 sequential inputs arrive in order (row 30); a child that never reads makes an input call return within about `INPUT_WAIT_SECS` while the registry stays usable (row 58); a late close after the reap sends no signal (row 53); `shutdown` leaves no child, including the one ignoring `SIGHUP` (row 20); no thread named `terminal` remains after each end (row 34, counted through `/proc` on Linux and through the registry elsewhere). Wrong case tried: skip `setsid`, forget the reap, hold the lock across the spawn, leave the master inheritable.
- **Effort**: L (120).

### T-6 : Routes, gate, stream · PR 2
- **Zone**: Std (the order of checks is the security rule; each branch tested). **Refs**: RG-ST51-1.1 (1, 2), 2.1, 2.2, 3.1; INV-ST51-1, 2, 5, 6; matrix rows 13, 22 to 28, 32, 33, 35, 36, 38 to 41, 56, 57, 59.
- **Dependencies**: T-5.
- **Deliverable**: `expose::stream_origin_ok` (pure, with its rows: no `Origin` plus `same-origin` accepted; no `Sec-Fetch-Site`, `none`, `cross-site` and a foreign `Origin` refused); the `terminal/` branch in `routes.rs` (host, fetch-site and origin as for every route, the route's own origin rule, then the window, then the id, then the route's own checks; `open` placed after the catalogue is built, `in`, `resize`, `close`, `out` before the store is opened; `out` is `GET` only; a new `Handled::Stream { id, from }` with `from` read from `Last-Event-ID` only); `serve_one` (`mod.rs`) hands the upgraded socket to `terminal::stream` on a new thread named `terminal`, with `expose::security_headers(Kind::Read)` on the response; the stream writes with `Request::upgrade` and a flush per event, sends `: hb` each `HEARTBEAT_SECS`, ends with `event: closed`, never decides an end; the signal thread calls `Registry::shutdown` before `exit`; the two descriptors and the dispatch arm in `agents.rs`; the open route runs `validate_size`, `check_caps`, then `agents.terminal.open` outside the registry lock; the refusal log gets the rule and never a byte.
- **Completion**: tests through `routes::handle` for the order of checks (a terminal route with a foreign origin and the window closed is refused by the origin rule; with the window closed and a good origin, `presence_required`; with both fine and an unknown id, `terminal_unknown`) for each of the five routes, `HEAD`, `POST out` and `GET in` answering `405` (row 57); the catalogue lists both actions and a proven session's catalogue lacks them (`not_pilot_action`, row 13); a spy confirms `agents.terminal.open` is called after the caps and never when they fail; stream framing against a fake socket with a short `Timing` (`id:` after its bytes, `data:` base64url, flush after each event, heartbeat, `closed` words, resume inside the ring, at the end, below the start with `reset`, an overrun while running with `reset`, row 59); a second `out` replaces the first (row 32). Wrong case tried: window check after the id, no flush on the last event, `pilot_origin_ok` on the stream.
- **Effort**: L (110).

### T-7 : The in-crate stream tests with a fake `claude` · PR 2
- **Zone**: Generic (tests). **Refs**: INV-ST51-1, 2, 5; PROP-ST51-1; matrix rows 22, 27, 28, 33 to 37, 38, 41, 54.
- **Dependencies**: T-6.
- **Deliverable**: `crates/cli/src/serve/tests_terminal.rs`, **in the crate (like `tests_go.rs`), not a binary test: `presence::open` needs `Lock::Unlocked`, which only macOS reads, and no existing serve test opens a window**. A real `tiny_http` server on `127.0.0.1:0` running `serve_one`, a `Ctx` whose `Presence` has an injected clock and lock reader (the window opened directly), a fake `claude` script (`ARBITRE_CLAUDE`) whose `attach` is `exec cat` (and a variant that prints a known secret), a session record made as `tests_go.rs` does, a raw-socket client as in the spike.
- **Completion**: echo of `hi\n` decodes to `hi\r\nhi\r\n` with increasing ids (35); one byte of output arrives within 250 ms (36); 100 keystroke round trips have p95 under 20 ms (37); a dropped stream resumed with `Last-Event-ID` loses and repeats nothing, also with output produced while it was down (38, PROP-ST51-1 as a loop over cut points); the window closed mid-stream gives `closed`/`window` within 2 s and the fake child's pid is gone (27); the same with the client not reading (54); a reused id after reopen is `terminal_unknown` (28); the secret appears in no store file and no log line (33); `idle_threads` unchanged at rest (the existing binary test passes untouched). The binary's SIGTERM path is not tested (no window in a binary): `Registry::shutdown` is tested in T-5 and the signal thread's call is read in review. Wrong case tried: drop `Last-Event-ID` handling.
- **Effort**: L (120).

### T-8 : Measures and the ST-35 addendum · PR 2
- **Zone**: Generic (docs). **Refs**: spike numbers; ST-35 decision.
- **Dependencies**: T-7.
- **Deliverable**: in `docs/decisions/ST-51-terminals.md` the numbers measured on the real binary (echo latency p50 and p95, 8 MB burst, threads and memory with two terminals open); `docs/decisions/ST-35-serve.md` addendum: streams go through `Request::upgrade` with an explicit flush because of the 1 024 and 8 192 byte buffers; `CONTRIBUTING.md` route rows; the PR body.
- **Completion**: the numbers are from the test's own output, not copied from the spike; the five routes are listed with their checks.
- **Effort**: S (30).

### T-9 : The emulator, its amendment and the CSP check · PR 3 (only if A-1 (a))
- **Zone**: Generic. **Refs**: A-1; R-2; threat T5.
- **Dependencies**: A-1 answered (a).
- **Deliverable**: `@xterm/xterm` added to `crates/web/ui/package.json` and the lockfile at an **exact** version (as the others), no add-on (no clipboard, no links, no image); an amendment paragraph in `docs/decisions/ST-45-interface-stack.md` (what, licence, size of `dist` before and after, why no add-on, why not a Rust emulator); the CSP result of T-1 (c) repeated on the built page and recorded in the decision file.
- **Completion**: `npm ci --ignore-scripts && npm run build` passes; the size added to `dist` is stated from the build, not estimated; if the emulator's injected `<style>` is blocked by the CSP the task stops with "CSP" in `state.json` and a message to Quentin (a looser `style-src` is a change to ST-35's exposure rule, not made here; T-1 (c) should have said so already).
- **Effort**: M (45).

### T-10 : The pure client · PR 3
- **Zone**: Generic (not Rust; no zone). **Refs**: RG-ST51-3.2, 3.4; PROP-ST51-1 (client half); matrix rows 42 to 44, 50.
- **Dependencies**: none (pure); written against `02_specs.md`.
- **Deliverable**: `crates/web/ui/src/terminal.ts` and `terminal.test.ts`: the base64url decode of an event, the input queue (serial, coalescing to `INPUT_MAX`, stops on a failed call), the stream-error rule (reconnecting: "Reconnecting"; closed: ask `GET /api/presence` once, the window sentence or "connection lost"; `closed` event: close the `EventSource` and say the reason), the sentences for every id and end reason, the `pagehide` beacon body.
- **Completion**: `node --test` with literal values: keys typed during an in-flight call leave as one body in order and never exceed 16 384 bytes; a failure stops the queue; events decode `aGk` to `hi`; a stream error while reconnecting says "Reconnecting" and one with the connection closed and the window closed says the window sentence (rows 43, 44); a `closed` event closes the source (row 44); each of the eleven sentences of RG-ST51-3.4 (row 50). Wrong case tried: send in parallel, keep the `EventSource` open after `closed`.
- **Effort**: M (65).

### T-11 : The panel and the three entry points · PR 3
- **Zone**: Generic. **Refs**: RG-ST51-3.3; AC-3.1 to AC-3.4; matrix rows 45 to 49; wireframes 03a, 01b.1, 01c.7.
- **Dependencies**: T-10; T-9 (A-1 (a)); ST-50 PR 2 on `main`; PR 2 only for the live run.
- **Deliverable**: `screens/Terminal.tsx` (the emulator at the panel's size, a native `EventSource` with the handling of `terminal.ts`, input and resize calls, a `close` beacon on `pagehide`, Close before the terminal in tab order, the line about Shift+Esc, the Touch ID prompt first as `Send` does and the typed text kept); a **Terminal** button on each live Sessions row (03a); the orchestrator line's entry next to "Talk to it" (01b.1); **Enter the session** in the request panel (01c.7, live originating session only); `greyed.ts`: `messages` loses "terminal" and `answerText` loses ST-51 only if the entry point is real, no new entry; screens grey the entries when the catalogue lacks `agents.terminal.open`.
- **Completion**: against the real server of PR 2 with the fake `claude`: open from a row, type, see the echo, resize the panel, leave by keyboard (Shift+Esc to Close), close; the three entry points reach the same panel; stopped sessions show no button; the greyed state with the story when the catalogue lacks the action; keyboard walk through the three entry points; `npm run build` and the tests pass.
- **Effort**: L (90).

### T-12 : Dist and wording · PR 3
- **Zone**: Generic. **Refs**: RG-ST51-3.3, 3.4.
- **Dependencies**: T-11.
- **Deliverable**: `crates/web/dist` rebuilt (`npm ci && npm run build`), the committed-build check green; the PR body (trade-offs and where to review: the gate in `routes.rs`, the queue in `terminal.ts`).
- **Completion**: `63-st46-web-build` passes in CI; the diff of `dist` is only the build.
- **Effort**: S (30).

### T-13 : Recent output (the last steps, 03a.3) · PR 4 (optional, only if A-3 (b))
- **Zone**: Core / Full for the validation; Generic for the screen. **Refs**: A-3; wireframe 03a.3; AC-3.5.
- **Dependencies**: PR 1 merged; **touches `crates/agents/`**: no other lane-A story may hold it; PR 3 for the screen.
- **Deliverable**: `Launcher::logs(tool_ref)` (the Claude Code adapter runs `claude logs <ref>` under the same timeout rule as `read`; the simulator returns a scripted text; a launcher without it answers a capability refusal), `agents.session.tail {id}` (`pilot_only`; the last 20 lines, ANSI and control characters removed, at most 4 000 characters; never stored), and the dark "Recent output" box under the row.
- **Completion**: literal tests: an escape sequence, a bidi override and a 5 000-character line are removed or cut; a stopped session answers with what the tool returns or a refusal in words; the action is absent from a session's catalogue; the output is not written to the store (compared byte for byte). Wrong case tried: keep the escape.
- **Effort**: M (90).

## Order and dependencies
```
T-1 -> T-2 -> T-3 -> T-4          PR 1 (agents)        touches crates/agents; T-1 and A-1, A-6 answered first
                      |
                      v
        T-5 -> T-6 -> T-7 -> T-8  PR 2 (serve)         crates/cli only; edits wiring/agents.rs (descriptors)
T-9 (A-1 a) -> T-10 -> T-11 -> T-12   PR 3 (interface)  crates/web only; needs ST-50 PR 2; merges after PR 2
PR 1 -> T-13                      PR 4 (optional)      touches crates/agents
```
T-10 can be written while PR 1 and PR 2 are reviewed; T-9 needs the answer to A-1.
