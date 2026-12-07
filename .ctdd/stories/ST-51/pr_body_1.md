## Changes

Part 1 of 3 of ST-51 (terminals): the attach terminal, **read-only**. A Terminal button on a live session row, next to "Talk to it" on the project home, and "Enter the session" in the request panel open `claude attach` in a pty owned by `arbitre serve`, drawn by xterm.js. Parts 2 (a shell in the session's copy behind the Touch ID window) and 3 (recent output from `claude logs`) are next, not started.

- `crates/cli/src/serve/terminal.rs`: pty (`libc::openpty`, already a dependency), registry, one supervisor thread per terminal, ring, server-sent events over `Request::upgrade` with a flush per event.
- `crates/cli/src/serve/routes.rs`, `mod.rs`, `expose.rs`: `POST /api/terminal/open`, `.../<id>/resize`, `.../<id>/close`, `GET .../<id>/out`; `stream_origin_ok`; the signal thread ends every terminal.
- `crates/cli/src/wiring/agents_terminal.rs`: `agents.terminal.open` and `.close` (`pilot_only`), record `agents/terminal/<id>`.
- UI: `Terminal.tsx`, `terminal.ts`, `xtermCsp.ts`, entry points in `Sessions.tsx`, `Orchestrator.tsx`, `Panel.tsx`; `crates/web/dist` rebuilt.
- Docs: `docs/decisions/ST-51-terminals.md`, `CONTRIBUTING.md` rows, `.ctdd/stories/ST-51/` (arbitrations answered, specs amendment, `07_review.md`).

## Trade-offs (where to review)

- **Read-only (A-6 probe)**: the attach client runs `!` commands in the pilot's own shell, outside the session's sandbox and deny rules (measured, `docs/decisions/ST-51-terminals.md`). So there is no input route at all; the only write to the pty is its size (`terminal::resize`). Review the gate: `routes.rs` `terminal_gate`, `terminal_route`, `terminal_open`.
- **Gate order** for every route: ST-35 host/fetch-site/origin, the route's own origin rule, the open window, the id. The session name reaches only `agents.terminal.open`, which reads the store; program, args and cwd come from the launcher and the record.
- **Ends**: Close, program exit, window closed (read every second by the terminal's own thread, stream or not), 2 min without a stream, `serve` stopping. The session keeps running. A pushed reply that wakes a session ends the terminal `exited` (A-5).
- **CSP unchanged** (`default-src 'self'`). xterm needs inline `<style>`; measured in Chrome that without a remedy colours are lost. `xtermCsp.ts` feeds constructable stylesheets instead. A looser `style-src` is the alternative and your call.
- Pure rules are in `serve/terminal.rs`, not `crates/agents`, to keep the agents diff small.

## Dependency amendment (`@xterm/xterm` 6.0.0)

npm, MIT, exact pin, core only (no add-on: no clipboard, links, images, WebGL), imported by `Terminal.tsx` only. It draws the output of `claude attach`, a full-screen program (cursor moves, alternate screen, colours) that plain text cannot show. Cost: about 336 kB of JavaScript (373 to 709 kB, 197 kB gzipped) and 4 kB of CSS in `dist`. No Rust dependency. Place: `CONTRIBUTING.md`, Dependencies.

## crates/agents files touched

`crates/agents/src/launcher.rs` (`Launcher::attach`, default `None`; `SimLauncher::set_attach`), `crates/agents/src/adapters/claude_code.rs` (`attach_args`, `attach`), tests `crates/agents/tests/launcher.rs` and `claude_code.rs`. Nothing else; `crates/cli/src/wiring/agents.rs` gets a `mod` line, descriptors and two dispatch arms.

## Wrong cases tried

Each broken once by hand, the named tests failed, code restored:
- accept a `stopped` session in `attach_ok`: `agents_terminal_tests` fail
- skip the window check in `terminal_gate`: `tests_terminal` fail
- drop the `same-origin` requirement in `stream_origin_ok`: `stream_origin_rows` fails
- pass `ARBITRE_*` variables to the child: `the_child_has_a_terminal_and_no_arbitre_variable` fails
- no `reset` below the ring; ignore `Last-Event-ID`; ring one byte too big: `serve::terminal` tests fail
- supervisor not reading the window: `a_closed_window_ends_the_terminal_even_with_no_stream` fails

## Mutation catch-up files

`crates/cli/src/wiring/agents_terminal.rs`, `crates/cli/src/serve/terminal.rs`, the terminal arms of `crates/cli/src/serve/routes.rs`, `crates/cli/src/serve/expose.rs` (`stream_origin_ok`), `crates/web/ui/src/terminal.ts`.

## Debts

Listed as "debt (berzerk 2026-12-07)" in `.ctdd/stories/ST-51/07_review.md` (no devil's advocate run, short review, browser part checked by a throwaway page only).

🤖 Generated with [Claude Code](https://claude.com/claude-code)
