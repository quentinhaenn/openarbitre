# Decision ST-51: terminals (a shell in a project copy)

- Date: 2026-12-07 · Story: ST-51, redone as a short cycle (`.ctdd/stories/ST-51/01_story.md`, "Redo 2026-12-07").
- Code points here for the why.

## Shape

`arbitre serve` owns one pty and one `$SHELL` per open tab (`crates/cli/src/serve/terminal.rs`). The directory is a repository of a declared project or the copy of a session; `serve` reads both from the catalogue it already has (`arbitre.project.list`, `agents.session.list`) and refuses any other path. The page (`TerminalDock.tsx`) draws the shell with xterm.js and sends keys.

## Why this surface and not an action

An action is in the catalogue an agent session is given over MCP; a shell is a hole in every limit set at launch (sandbox, deny rules). So the route is the interface's own (`pilot_origin_ok`: one own `Origin`, `Sec-Fetch-Site: same-origin`), like `project set`'s pilot route, and it is **not an action**: nothing for MCP to list or call. It also needs the open presence window (Touch ID), read at open and then every second by the shell's own supervisor thread: a closed window kills the shell. Closing a tab needs no window. `serve` listens on loopback only (ST-35). Nothing is recorded: no keystroke, no output, no open or close fact (YAGNI; the window is the audit trail).

## Transport: polling

`POST /out {from}` every 80 ms returns the bytes since `from` (ring of 256 KiB; `reset` when the page fell behind). Chosen over the server-sent events of the abandoned PR #275 (a raw socket taken with `Request::upgrade`, explicit flushes, resume ids, a stream thread per tab): polling needs no socket handling, goes through the same checks as any route, and costs one local request per tab per 80 ms. Ceiling: `ponytail:` upgrade to a stream if the latency or the request count ever matters.

## Dependency

- **Rust**: none. `libc` (`openpty`, `ioctl`, `kill`) and `getrandom` (the tab id) are already dependencies of `crates/cli`. Alternative `portable-pty`: Windows support and no `unsafe`, but a new dependency (pulls `nix`, `serial2`, `shared_library`...) for a macOS and Linux tool whose pty code is 40 lines.
- **npm**: `@xterm/xterm` 6.0.0, exact pin, core only (no add-on), imported by `TerminalDock.tsx` only (amendment A-1 of the first attempt, still granted). A shell's output has cursor moves, colours and full-screen programs that plain text cannot show; writing an emulator is not an option. Cost: about 336 kB of JavaScript (197 kB gzipped).

## CSP

Unchanged (`default-src 'self'`, answer (a) of the first attempt). xterm writes its CSS into `<style>` elements the CSP blocks; `xtermCsp.ts` gives each `<style>` a `textContent` that feeds a constructable stylesheet, which the CSP does not block. Measured in Chrome in the first attempt: without it colours are lost. The alternative, `style-src 'self' 'unsafe-inline'`, is simpler and weaker.

## Limits

6 shells; size 20 to 400 columns by 5 to 200 rows; ring 256 KiB; 2 minutes without a poll ends a shell (a closed page); 2 s from `SIGHUP` to `SIGKILL`. The shell's environment drops every `ARBITRE_*` variable (a session's token, the store path). Closing the master (a stopped `serve`) hangs up the shell by the kernel's own rule, so nothing outlives the server.

## Residual risk (pilot's call)

`Origin` and `Sec-Fetch-Site` are set by browsers but can be forged by any local process. While the Touch ID window is open, an agent that can reach loopback could open a shell with a forged request. The `pilot/` route has the same weakness (it runs gated actions, not arbitrary code). Fix if wanted: a random secret set in an `HttpOnly`, `SameSite=Strict` cookie when the window opens, required by the terminal routes. Not done: the story asked to reuse the existing check. A `nohup` child of a shell that exited on its own survives it (`ponytail:`); the kernel hangs it up when the server stops.
