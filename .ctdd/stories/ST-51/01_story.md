# Requirements: ST-51, Terminals

Sources: `.ctdd/cadre/04_plan.md` v4.3, epic 2, sheet "ST-51: terminals" (M, arbitration strong, ≈ 3 h; A, U; depends on ST-50) and PL-17; wireframe `.ctdd/stories/ST-45/wireframe/README.md` and PNGs: **03a** Sessions (message box and a **Terminal** button on each row, under "its last steps"), **01b.1** (the project home: "Talk to it" and the terminal next to it), **01c.7** ("Enter the session" in a request panel); `.ctdd/stories/ST-50/` (merged server; A-1: the chat is not a terminal transport) and `docs/decisions/ST-50-orchestrator.md`; `docs/decisions/ST-35-serve.md`, `ST-36-presence.md`, `ST-38a-launcher.md`.

## Context

Sessions run as `claude --bg` processes, one copy (worktree) each (ST-38a). The pilot can start, stop and message them (ST-38b `send`, ST-50 chat), but a message waits for the end of the session's turn and nothing shows what the session is doing. `claude attach <id>` opens a background session in a terminal; the wireframe puts that "Enter the session" behind a **Terminal** button on the session row, next to "Talk to it" on the project home, and in the request panel. Today these are greyed with story ST-51 (`crates/web/ui/src/greyed.ts`, `messages`).

`tiny_http` has no WebSocket and streams only through a blocking `Read`; the interface has no terminal emulator. The sheet therefore asks for a short transport spike first. Its result is below; the decision it supports is in `03_archi.md` and `arbitrations.md`.

PL-17 (its own story or inside ST-50) is settled by ST-50 A-1: ST-51 stays its own story; the chat's thread is a record whatever the transport.

## Spike result (transport, measured 2026-12-07)

Question: how does the interface get an interactive terminal on a session, without a new server framework? Throwaway code (outside the repo): a `tiny_http` 0.12.0 server on 127.0.0.1, a pty from `libc::openpty` + `setsid` + `TIOCSCTTY` running `cat` (echo) or `sh -c "head -c 6000000 /dev/urandom | base64"`, a raw-socket client. Release build, Apple Silicon, macOS.

| # | Option | Result | Verdict |
|---|---|---|---|
| 1 | SSE over `tiny_http`'s normal response (a `Read` that blocks for output) | **Stalls: the first byte never reaches the client.** `tiny_http` wraps the socket in a `BufWriter` of 1 024 bytes and its chunked encoder holds 8 192 bytes (`chunked_transfer` 1.5.0) and neither is flushed between reads. A keystroke echo (a few bytes) would arrive only when 8 KiB had piled up. Measured: headers not received after 3 s. | rejected as is |
| 2 | SSE or raw streaming over `Request::upgrade` (the raw socket, headers written and flushed, **explicit `flush` after each event**) + `POST` for input on a keep-alive connection | Echo round trip of one keystroke (POST sent, echo event received), 300 keystrokes: **p50 0.15 ms, p95 0.27 ms, max 0.40 ms** (server side, loopback). Burst: 8.0 MB of pty output as 2 672 SSE events (10.7 MB of base64 text) in 0.05 s. No new dependency: `libc` is already a workspace dependency of `crates/cli` (`serve/mod.rs` calls it), `webauthn::b64url_encode` is the base64 helper, `getrandom` makes ids. | **chosen** |
| 3 | WebSocket by hand on `Request::upgrade` | Feasible for the handshake (needs a SHA-1: none installed, `sha2` only; about 25 lines by hand plus base64 plus framing, masking, ping and close, about 120 lines to write and test). **But `upgrade` returns one `Box<dyn ReadWrite + Send>`**: it cannot be split into a reader and a writer half, there is no timeout or non-blocking mode, so one thread cannot wait for input and push output at once (the output thread would need unsafe aliasing of the same object, or a mutex that the blocked read holds). Not built. | rejected: half-duplex only, no safe way to get duplex |
| 4 | `tmux capture-pane` / `send-keys` | `tmux` is **not installed** here (`tmux not found`); sessions are not in tmux (`claude --bg` is its own daemon). A polling design would add 50 to 100 ms of latency and lose escape sequences. Not measured. | rejected |
| 5 | `script`/pty through the standard library | `std` has no pty. `/usr/bin/script -q /dev/null <cmd>` gives a pty through plain pipes but with a **0 x 0 window** (`stty size` printed `0 0`) and no way to resize. `libc::openpty` (already depended on) gives size and resize (`TIOCSWINSZ`) in about 15 lines of `unsafe`. | rejected for `libc::openpty` |
| 6 | The pilot's own terminal app: the server runs `osascript` to open Terminal.app on `claude attach <id>` | `/usr/bin/osascript` exists. No transport, no emulator, no shell reachable from the page; macOS only; not "in the interface". Not run (it would open a window). | alternative, see A-1 |

**Chosen transport: SSE-style output over `Request::upgrade` with an explicit flush, `POST` for input and resize, a pty from `libc::openpty`, one thread per open terminal.** Cost: a stream holds its thread for the life of the terminal (`tiny_http` has 4 workers; the stream is handed to its own thread so a worker is not pinned), and the serve process owns the child.

**What is installed**: `tiny_http` 0.12.0, `libc` 0.2.191, `getrandom` 0.4.3, `sha2` 0.11.3 (no SHA-1); in the UI `react`, `react-dom`, `lucide-react`, Tailwind, Vite, TypeScript. **No terminal emulator: `xterm.js` is not installed.** The browser has no terminal widget; the output of `claude attach` is a full-screen program (cursor moves, alternate screen, colours), unreadable as text. A terminal in the page therefore needs an emulator, and **adding `@xterm/xterm` is a dependency amendment** (`CONTRIBUTING.md`, "Dependencies"; the UI stack is `docs/decisions/ST-45-interface-stack.md`): question A-1.

**Not measured** (and why): the browser end to end (no browser in the spike; `EventSource` and `fetch` keep-alive add a few ms, not measured); `claude attach` itself under a pty (needs a live session; PR 1 T-1 runs it before any code depends on it); xterm.js size and its behaviour under the page's content-security policy (not installed; T-9).

## Target users

- **The pilot**: opens the terminal of a session from the Sessions row, from the project home next to "Talk to it", or from a request panel ("Enter the session"), types, reads the live screen, leaves.
- **The session**: unchanged; the pilot is just one more attached client.

## User Stories

### US-1 : Open a terminal on a session
**As** the pilot, **I want** to enter a session from the interface, **so that** I see what it does and answer it without leaving OpenArbitre.

**Acceptance Criteria:**
- [ ] AC-1.1 : From a live session (working, idle, waiting), the pilot opens a terminal; it shows the session as `claude attach` shows it, and typing reaches it.
- [ ] AC-1.2 : The terminal has the size of its panel and follows its resizing.
- [ ] AC-1.3 : One terminal per session, at most two open in all; a third or a second on the same session is refused with the reason in words.
- [ ] AC-1.4 : Leaving (Close, the program exiting, the window closing) ends the terminal and its process; the session itself keeps running.
- [ ] AC-1.5 : A refused or lost terminal says why in words (window closed, no such live session, too many terminals, connection lost).

**Cases:** nominal: open on an idle session, type, read, close; edge: resize; edge: reconnect after a dropped stream (no lost output); error: stopped session; error: third terminal; error: window closed.

### US-2 : Local only, behind the Touch ID window
**As** the pilot, **I want** the terminal to be reachable only from my own page while my window is open, **so that** a terminal in a browser tab is not a door to the machine.

**Acceptance Criteria:**
- [ ] AC-2.1 : Every terminal route (open, input, resize, close, output) is refused without the presence window (`presence_required`) and under the origin rules of the pilot route; the output stream ends within 2 seconds of the window closing and the process is ended.
- [ ] AC-2.2 : No session (MCP, token) can open or read a terminal: the actions are `pilot_only` and absent from a session's catalogue, the routes belong to the HTTP server.
- [ ] AC-2.3 : What a terminal shows or receives is never logged, stored or put in the refusal log; only that a terminal was opened and closed, on which session and when, is recorded.
- [ ] AC-2.4 : Resource bounds hold: terminals, input size, replay buffer, idle time.

**Cases:** error: foreign `Origin`; error: window closed mid-stream; error: a session calls the open action; edge: input of 16 KiB + 1; edge: server stopped with a terminal open (no orphan process).

### US-3 : Where the wireframe puts it
**As** the pilot, **I want** the terminal where the frame shows it, **so that** the greyed parts of 03a, 01b and 01c become real.

**Acceptance Criteria:**
- [ ] AC-3.1 : 03a Sessions: a **Terminal** button on each live session row opens the terminal in a panel under the row, next to the message box.
- [ ] AC-3.2 : 01b.1: the project home offers the terminal of the orchestrator next to "Talk to it".
- [ ] AC-3.3 : 01c.7: the request panel's "Enter the session" opens the terminal of the session that asked (when it is live).
- [ ] AC-3.4 : Reachable by keyboard, including leaving the terminal; an action the server does not offer is greyed with its story (ST-45 rule); the client derives nothing the server can state.
- [ ] AC-3.5 : "Its last steps" (03a.3): see A-3; in the default, the greyed part keeps its story and nothing is invented.

## Business rules

- A terminal is the pilot typing into the session: it has the pilot's authority over the session and no more. It is not a shell on the machine in the default scope (A-2).
- The pilot's go on a request is still a gesture (ST-39): typing "yes" in a session's terminal never authorizes a gesture of OpenArbitre.
- A terminal is not a record of anything: the thread (ST-50) and the reports stay the records.

## Out of scope

- A shell in the copy (a second kind of terminal): A-2.
- Terminals on a remote or exposed server: local only, `127.0.0.1`.
- Session recording, replay, sharing a terminal, several viewers of one session (one terminal per session).
- A better delivery for the chat (ST-50 A-1: a terminal does not replace the thread).
- Mobile and other layouts (the wireframe is desktop only).
- Semantic "last steps" written by sessions (A-3 (c)).

## Hypotheses

- [HYPOTHESIS] `claude attach <id>` works under a pty owned by another process (size, `SIGWINCH`, exit on detach); checked by PR 1 T-1 on a live session before code depends on it. If false, the story stops and goes back to A-1.
- [HYPOTHESIS] Detaching or killing the `claude attach` client leaves the background session running (the tool says "The session keeps running either way"); T-1 confirms.
- [HYPOTHESIS] The pilot's page may run an emulator without a looser content-security policy (xterm.js injects styles); T-9 checks it (T-1 (c) first, on a throwaway page, then on the build). If it needs `style-src 'unsafe-inline'`, that is a change to ST-35 RG-ST35-3.x and goes back to Quentin.
- [HYPOTHESIS] ST-50 PR 2 (the Sessions message box and `Orchestrator.tsx`) is on `main` before PR 3 of this story.

## Open questions

All in `arbitrations.md` (A-1 to A-4).

## Redo 2026-12-07 (light cycle)

The first attempt (PR #275, closed) built a read-only `claude attach` mirror. The pilot's need is different: the terminal is for **running commands**, not for watching or talking to a session (that is the chat). Light cycle (`docs/decisions/light-cycle.md`): the earlier specs, archi, plan and DA files describe the abandoned attach design and are kept as history only; this section rules.

**Need.** A terminal dock in the interface that opens an interactive shell (`$SHELL`) in a chosen directory, with several tabs; closing a tab kills its shell.

**Acceptance criteria.**
1. The pilot picks a directory among the declared project repositories and the copies of sessions and opens a shell there; keys typed reach it, its output is drawn (colours, cursor moves) in the tab. Any other directory is refused (`terminal_dir_invalid`).
2. Opening needs the open presence window (Touch ID), reusing the existing check; without it: `presence_required`, no shell. A window that closes kills every shell within a second.
3. The route is the interface's own (one own `Origin`, `Sec-Fetch-Site: same-origin`) and is **not an action**: absent from a session's catalogue and from MCP. Nothing is recorded.
4. At most 6 shells; a tab closed, a shell that exits, or a page gone for 2 minutes ends the shell and says why in words; the shell has no `ARBITRE_*` variable and `TERM=xterm-256color`.
5. Presence, authorization and the executor are not modified. No Rust dependency is added (`libc` already offers the pty); `@xterm/xterm` 6.0.0 is the amendment already granted (A-1), CSP unchanged (`xtermCsp.ts`).

**Tasks.**
- T-1: `serve/terminal.rs`: pty, ring, supervisor, registry (+ tests with a real `/bin/sh`).
- T-2: `serve/terminal_route.rs`: the route, the allowed directories, the gates (+ tests through `routes::handle`).
- T-3: UI: `terminal.ts` (pure), `TerminalDock.tsx`, sidebar entry, `xtermCsp.ts`, dist rebuilt.
- T-4: docs: `docs/decisions/ST-51-terminals.md`, `CONTRIBUTING.md` (amendment, error ids), `docs/glossary.md` (route row), `zones.toml`.

Dropped from the first attempt: `claude attach`, `Launcher::attach`, the actions and records, server-sent events, the arbitrations A-2 to A-6.
