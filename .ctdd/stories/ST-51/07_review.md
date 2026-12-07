# Review: ST-51 part 1 (the attach terminal)

Mode of 2026-12-07: quota nearly gone, "usable this morning". One short review pass by the implementing agent against the checklist below; the `reviewer` and `ponytail:ponytail-review` skills were **not** invoked, no mutation run (suspended anyway), no devil's advocate run on the amendment.

## Checked

- Every terminal route runs: host, fetch-site and origin rules of ST-35, the route's own origin rule, the open window, the id, then its own checks (`routes.rs` `terminal_gate`, `terminal_route`, `terminal_open`; tests in `serve/tests_terminal.rs`). A refused request calls no action (spy).
- No input route exists; the only write to the pty is `TIOCSWINSZ` (`terminal::resize`). The session name reaches nothing but `agents.terminal.open`, which looks it up in the store; program, args and cwd come from the launcher and the record, never from the request.
- The child has no `ARBITRE_*` variable; a signal is sent only while the child is unreaped; no lock is held across I/O; `Registry::shutdown` is called by the signal thread before exit.
- No terminal byte is stored or logged: the record has `session`, `opened_at`, `closed_at`, `reason` only.
- Pure client rules in `terminal.ts` with literal tests (`node --test`).

## Debts

- debt (berzerk 2026-12-07): the devil's-advocate review of the amendment (read-only, three routes less, CSP shim) was skipped.
- debt (berzerk 2026-12-07): `reviewer` and `ponytail-review` not invoked; this file is the whole phase 8.
- debt (berzerk 2026-12-07): the A-6 probe ran once, on one session and one `!` command (plus a path outside the copy); permission-mode keys, slash commands and prompt answers were not probed (read-only makes them moot).
- debt (berzerk 2026-12-07): xterm.js under the CSP works through `xtermCsp.ts` (a global patch of `document.createElement('style')`); measured in headless Chrome only (colours and row height right), Chrome still logs a few `style-src-elem` violations, Safari and Firefox not tried. Remedy if it bites: a looser `style-src` (the pilot's call).
- debt (berzerk 2026-12-07): the page was not driven end to end in a browser against `arbitre serve`: no window can be opened without Touch ID. The stream, the gate and the child are covered by in-crate tests; the browser by a throwaway page (EventSource on the `Request::upgrade` headers, xterm colours). Nothing in the repo asserts the browser part.
- debt (berzerk 2026-12-07): the page sizes the terminal by an estimated cell width (`0.62 x font size`) instead of measuring it; a wrong estimate gives a few columns too many or too few (no fit add-on, by the dependency rule).
- debt (berzerk 2026-12-07): no latency or burst measure was taken on the real binary (the spike's numbers stand); no test counts threads per terminal (the registry empties and the child goes; `idle_threads` unchanged).
- debt (berzerk 2026-12-07): a client that stops reading holds its stream thread until it reads or closes (`ponytail:` in `terminal.rs`); the terminal still ends on time.
- debt (berzerk 2026-12-07): an end writes its record through a fresh store open and `modules::all()` on the supervisor thread; a failure there is silent (a record without `closed_at`, read as ended).
- debt (berzerk 2026-12-07): Windows is not supported (`unix` APIs in `serve/terminal.rs`); the crate only targets macOS and Linux.
- debt (berzerk 2026-12-07): mutation catch-up files: `crates/cli/src/wiring/agents_terminal.rs`, `crates/cli/src/serve/terminal.rs`, the terminal arms of `crates/cli/src/serve/routes.rs`, `crates/cli/src/serve/expose.rs` (`stream_origin_ok`), `crates/web/ui/src/terminal.ts`.
- debt (berzerk 2026-12-07): the CI runner is Linux: `libc::openpty` link and the `EIO` end of output were not run there; first CI run decides.
