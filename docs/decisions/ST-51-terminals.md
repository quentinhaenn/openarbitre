# Decision ST-51: terminals

- Date: 2026-12-07 · Story: ST-51 (part 1 of 3: the attach terminal) · Sources: `.ctdd/stories/ST-51/` (specs, archi, plan, `arbitrations.md`, `07_review.md`).
- Code points here for the why.

## Shape

`arbitre serve` owns one pty and one child per open terminal (`crates/cli/src/serve/terminal.rs`). The child is the launcher's attach command (`claude attach <ref>`, `Launcher::attach`, the adapter being the only door to `claude`) run in the session's copy. Its output goes into a 256 KiB ring and out as server-sent events; the page draws it with xterm.js. `agents.terminal.open` and `.close` (`pilot_only`, `crates/cli/src/wiring/agents_terminal.rs`) decide whether a session may be entered and write the record; the pty is `serve`'s because it lives and dies with the window and the process.

## Transport (spike, 2026-12-07, release build, Apple Silicon)

| Option | Result |
|---|---|
| SSE on `tiny_http`'s normal response | stalls: a 1 024 byte `BufWriter` and an 8 192 byte chunk encoder are never flushed between reads |
| SSE on `Request::upgrade` (raw socket, explicit flush per event) + `POST` | **chosen**: one keystroke echo p50 0.15 ms, p95 0.27 ms; 8 MB in 0.05 s |
| WebSocket by hand | `upgrade` returns one `Box<dyn ReadWrite>`: no split, no timeout, so no duplex; rejected |
| `tmux`, `script`, `osascript` | not installed / 0x0 size / not in the page |

A real `EventSource` (Chrome 2026, headless) accepts the `200` with `Connection: upgrade` and `Upgrade` that `Request::upgrade` adds: events arrive per flush and the `closed` event is read. The stream thread is handed the socket so a worker is never pinned.

## A-6 probe: the attach client is not bound by the session's limits, so the terminal is read-only

2026-12-07, Claude Code 2.1.337. A throwaway session was started with the shape of ST-38b's launch (`--settings` with `sandbox.enabled` and a `permissions.deny` rule on one `touch` path, `--permission-mode default`), attached under a pty of ours.

- `claude attach` draws and takes the pty's size (`TIOCSWINSZ` redraws); killing the client with `SIGHUP` leaves the session `idle`, running.
- Typing `!touch /tmp/.../denied-bang` in the attach client **ran**, outside the sandbox and against the deny rule ("A `!` command runs in your own shell"); the same for a path outside the copy. So the client gives its user a shell as the pilot's user: the session's `settings_file` and sandbox do not bind it.
- Decision (A-6 option c, the pilot's rule "if the limits do not bind, read-only"): **there is no input route**. The page cannot type; the pilot answers by message (ST-50) and gesture. xterm.js runs with `disableStdin`, and what it would answer to terminal queries is not sent anywhere. A terminal with input comes back only with its own gate (the shell in the copy, part 2).

## Terminal ends (A-4, A-5)

The window is read every second by the terminal's own supervisor thread, stream or not: a closed window ends it (`window`). Also: Close or page exit (`closed`, `sendBeacon`), the program ending (`exited`), 2 minutes without a stream (`idle`), `serve` stopping (`shutdown`). The session is never stopped by an end. A pushed reply (ST-38b) stops then wakes an idle session under an open terminal: the terminal ends `exited` and says so in words (A-5).

## Page, CSP and the dependency (A-1)

`@xterm/xterm` 6.0.0, exact pin, core only. It adds about 336 kB of JavaScript (373 kB to 709 kB, 197 kB gzipped) and 4 kB of CSS to `dist`. The core writes its CSS into `<style>` elements; the page's CSP is `default-src 'self'`, so measured in Chrome: **without a remedy the colours and sizes are lost** (red text computed as black). `src/xtermCsp.ts` gives each `<style>` a `textContent` that feeds a constructable stylesheet, which the CSP does not block: red and row heights are then right. The CSP itself is unchanged (RG-ST35-3.x). Residue: Chrome still logs a few `style-src-elem` violations from xterm; nothing visible depends on them (debt in `07_review.md`). The alternative, `style-src 'self' 'unsafe-inline'`, is simpler and weaker and stays the pilot's call.

## Limits and bounds (constants, `Timing`)

2 terminals, one per session; size 20 to 400 columns by 5 to 200 rows; ring 256 KiB; events of 16 KiB; heartbeat 15 s; checks 1 s; idle 2 min; kill grace 2 s. The child's environment drops every `ARBITRE_*` variable (a session's token, the store path). A signal is sent only while the child is unreaped.

## Not here

Shell in the copy behind the window (part 2), recent output from `claude logs` (part 3): next, not started (`arbitrations.md`).
