# Devil's Advocate review: ST-51, Terminals

Phase 5 applied by an independent reader (not the author of the specs); the `devil-advocate` skill returned instructions only, its 7 axes and severities were followed. Code read to check the claims, at `a4f0152` (main): `crates/cli/src/serve/{mod,routes,gate,expose,presence,lock}.rs`, `crates/cli/tests/serve.rs` (`idle_threads`, the only window assertions), `crates/cli/src/wiring/{agents,agents_session}.rs`, `crates/agents/src/{launcher,session,wake}.rs`, `adapters/claude_code.rs`, `crates/web/ui/src/greyed.ts`, `CONTRIBUTING.md`, `docs/decisions/ST-35-serve.md`, `ST-45-interface-stack.md`; `tiny_http` 0.12.0 (`request.rs` `upgrade`, `response.rs` `raw_print`, `client.rs`, `lib.rs`, `util/task_pool.rs`, `util/refined_tcp_stream.rs`). Nothing was run: no browser, no live session (the probes are now T-1).

## Iteration 1 (specs v1, archi v1, plan v1): BLOCKED

### [BLOCKING] F-1 : Nothing ends a terminal that has no stream attached, and the end rules sit on a thread that can block
- **Axis**: Sécurité & intégrité, Complétude. **Source**: INV-ST51-2 ("never outlives the window that authorized its stream"); RG-ST51-2.2 ("while a stream is attached, the window is read..."); RG-ST51-1.3 (c), (d); archi "one thread per open terminal"; `tiny_http` `client.rs` / `refined_tcp_stream.rs` (the `Box<dyn ReadWrite>` of `upgrade` has no timeout and no handle on the socket). **Tasks**: T-5, T-6.
- **Description**: the window is polled by the stream writer only. A page that reloads, crashes or sits in a frozen background tab has no stream, so a terminal outlives a closed window (up to the idle time); and a client that stops reading blocks the writer in `write`, so the same thread never polls the window again. The plan also never says who runs the idle clock, who reads the pty when no stream is attached (the ring must fill for a later resume), or who reaps. A terminal costs three threads while streamed (reader, writer, plus the connection's `tiny_http` pool thread, `lib.rs` `for rq in client`), not one.
- **Proof**: rows 27 and 28 only test a window that closes under an attached, reading stream; the invariant fails for the other two states.
- **Fix applied**: one **supervisor** thread per terminal owns the pty read, the window poll, the idle clock and every end rule; the stream thread only writes (RG-ST51-1.3, 2.2, INV-ST51-2, archi facts and T2, T-5, T-6); rows 51 and 54; the unavoidable stalled-write thread is named with a `ponytail:` and a residual.

### [BLOCKING] F-2 : T-3 cannot produce `program`, and `tool_is_claude` and the simulator row cannot exist
- **Axis**: Cohérence. **Source**: RG-ST51-1.1 output (`program` = "the launcher's executable"), glossary (`ARBITRE_CLAUDE_BIN`), archi "No `Launcher` change", row 6; `adapters/claude_code.rs` (`bin` private, variable is `ARBITRE_CLAUDE`), `agents.rs:51,64` (`Box<dyn Launcher>`), `agents_session.rs:727` (`("tool", "claude")` for every session). **Tasks**: T-3.
- **Description**: the wiring holds a trait object with no accessor for its executable; the variable name in the specs does not exist; a session's `tool` is always `"claude"`, so `attach_ok(.., tool_is_claude, ..)` is always true and "a session of the simulator" (row 6) is unreachable. T-3's completion ("against `SimLauncher`: output `{program, args, cwd}`") cannot be met.
- **Fix applied**: `Launcher::attach(tool_ref) -> Option<(program, args)>`, default `None` (adapter implements it, simulator scripted); `attach_ok` takes `attach_offered`; row 6 reworded; the archi decision "no Launcher change" replaced; PR 1 touches `launcher.rs`; variable name corrected everywhere.

### [BLOCKING] F-3 : T-7 cannot be run: no window can be opened through the real binary on CI
- **Axis**: Cohérence, Edge cases. **Source**: plan T-7 ("a presence window opened as the other serve tests do"); `presence.rs:394-406` (`open` needs `lock_now() == Lock::Unlocked` and a verified proof), `lock.rs` (anything but macOS is `Unreadable`), `tests/serve.rs` (only `presence_required` is asserted, `:453`; no test opens a window), `tests_go.rs` (in-crate, injected `Presence`). **Tasks**: T-7, T-6.
- **Description**: on the Linux runner the window can never open through `POST /api/presence/open`, and there is no enrolled authenticator in a binary test; rows 22, 27, 28, 33 to 37, 38, 41 and 20 as written are untestable. "As the other serve tests do" names a practice that does not exist.
- **Fix applied**: T-7 becomes in-crate tests (`serve/tests_terminal.rs`: a real `tiny_http` server on port 0, injected `Presence`, fake `claude`, raw-socket client); row 20 tests `Registry::shutdown` and states that the binary's signal path is read, not run; archi fact on the lock; R-12.

### [MAJOR] F-4 : The stream gate in the archi refuses every real `EventSource`
- **Axis**: Cohérence, Sécurité. **Source**: archi fact "reuse `handle`'s prelude and `pilot_origin_ok`" against RG-ST51-2.1 ("an own `Origin` when sent"); `expose.rs:35-37` (`pilot_origin_ok` needs exactly one own `Origin`); the Fetch standard (no `Origin` on a same-origin `GET`); `ST-35-serve.md` (absent headers accepted on reads). **Tasks**: T-6.
- **Description**: the specs and the archi disagree; following the archi, the stream is refused for every browser. Following the specs, a browser that sends no `Sec-Fetch-Site` has no rule. `HEAD` is allowed by `method_allowed(Kind::Read)` and would start or take over a stream. The page cannot read why a refused `EventSource` failed.
- **Fix applied**: a pure `stream_origin_ok` (`Sec-Fetch-Site` required `same-origin`, any `Origin` own), rows 56, 57, `HEAD` is `405`, security headers from `expose`, the page asks `GET /api/presence` after a closed `EventSource` (RG-ST51-2.1, 3.2, T-6, T-10).

### [MAJOR] F-5 : Browser and CSP are the largest unmeasured risks and are probed last; A-1 gates the wrong PR
- **Axis**: Cohérence, Over/Under-engineering. **Source**: `01_story.md` spike (raw-socket client; "browser end to end not measured"); `tiny_http` `response.rs` `raw_print` (`upgrade` adds `Connection: upgrade` and `Upgrade` to the response); plan T-9 (CSP checked in PR 3), R-3; `arbitrations.md` line 3 ("nothing blocks PR 1 and PR 2") against R-3 ("PR 2 postponed, not built for nothing"). **Tasks**: T-1, T-9.
- **Description**: PR 1 and PR 2 (about 545 min) are built before the first browser ever reads the stream, and before xterm.js meets the CSP; the arbitration the whole transport depends on is said not to block them while the plan says it does.
- **Fix applied**: T-1 gains (b) a real `EventSource` on the upgraded `200` and (c) xterm.js under the real CSP, before any code; A-1 and A-6 are answered before PR 1 opens (arbitrations, plan start condition).

### [MAJOR] F-6 : Descriptor, pty and signal hygiene left to the implementer
- **Axis**: Sécurité & intégrité, Régressions. **Source**: RG-ST51-1.2, 1.3; `serve/mod.rs` (launcher and refresh subprocesses spawn from other threads); `libc::openpty` fds are not close-on-exec. **Tasks**: T-5.
- **Description**: (a) an inheritable master leaks into every other child (the second terminal's, `claude agents`, `git`), so closing the first terminal never hangs up its child and R-6's "children get SIGHUP when the master closes" is false; (b) the parent's copy of the slave must be closed or the child's exit is never seen (row 18); (c) the reaper and the killer are different threads: a `kill(-pgid)` after the child was reaped can hit a recycled id; (d) `tool_ref` is passed as an argument: one starting with `-` is read as an option.
- **Fix applied**: RG-ST51-1.2 (CLOEXEC, slave closed), RG-ST51-1.3 (signals under the child lock, only while unreaped), `attach_ok` refuses `-`; rows 52, 53; T-5 wrong cases.

### [MAJOR] F-7 : A blocked pty write or a lock across I/O stalls the whole interface
- **Axis**: Cas d'erreur, Sécurité. **Source**: RG-ST51-1.1 ("the registry lock is held from (2) to the entry", step (3) runs a launcher read and a record write), RG-ST51-2.3 ("written to the pty master"); `mod.rs` `WORKERS` = 4. **Tasks**: T-5, T-6.
- **Description**: the lock is held across `agents.terminal.open`, which reads the tool (a subprocess with a timeout) and writes the store: every `in`, `resize` and stream of the other terminal waits meanwhile. `write(2)` to a pty whose child does not read blocks forever (small kernel buffer) and pins one of four workers, then all.
- **Fix applied**: reserved `opening` entries (lock only to check and insert), the lock never across I/O, a non-blocking master with `INPUT_WAIT_SECS`, row 58, T-5 wrong cases.

### [MAJOR] F-8 : A reloaded or closed tab locks the session out and leaves the process
- **Axis**: Edge cases. **Source**: RG-ST51-1.1 (`terminal_exists`), RG-ST51-1.3 (d) (idle 30 min, "no input and no stream"), RG-ST51-3.2 (the id lives in the page). **Tasks**: T-5, T-10, T-11.
- **Description**: after a reload the page no longer has the terminal id, cannot close it, and opening again is `terminal_exists` for up to 30 minutes; the child keeps running; the cap of two blocks other sessions.
- **Fix applied**: `pagehide` beacon `close`, `IDLE_SECS` 1800 to 120 and defined as "no stream attached", the `terminal_limit` sentence tells the pilot to close one, row 60 (specs 1.3, 3.2, 3.4, T-10, T-11).

### [MAJOR] F-9 : A-2 and the business rule claim a terminal is no more than a message
- **Axis**: Sécurité & intégrité. **Source**: `arbitrations.md` A-2 ("typing into an agent session, which the pilot can already do by message"), `01_story.md` business rules; ST-38b `restrict` (sandbox, `settings_file`); `claude attach` is the session's interactive client (permission prompts at `waiting_permission`, mode keys, slash commands). **Tasks**: T-1.
- **Description**: a message is text the session reads; the attach client can answer a permission prompt or change the permission mode. Whether the session's launch-time limits still bind is not measured, and the specs state the opposite as fact.
- **Fix applied**: T-1 (f), threat T3 and R-10, A-2's wording corrected, new **A-6** with a recommendation conditional on the probe.

### [MAJOR] F-10 : The split is not self-contained: PR 1 makes the action callable and the catalogue untrue
- **Axis**: Régressions, Cohérence. **Source**: plan "PR 1 ... two actions ... nothing calls them yet", T-3 (descriptors in PR 1); `routes.rs` `pilot_route` (any `pilot_only` action of the catalogue runs through `POST /api/pilot/<action>`); `greyed.ts` rule (the catalogue decides the button). **Tasks**: T-3, T-6, T-11.
- **Description**: once PR 1 is merged, `agents.terminal.open` is in `GET /api/actions` and callable with the window: it writes a record with no terminal and no cap, and PR 3, if merged before PR 2, shows buttons that fail. `close` with a free `reason` lets a record say what never happened.
- **Fix applied**: descriptors and dispatch arm move to PR 2 (the catalogue offers a terminal exactly when the routes exist), PR 3 merges after PR 2, `reason` is an enum, the direct-call limit is stated (RG-ST51-1.1); the one-writer note extended to `wiring/agents.rs`.

### [MAJOR] F-11 : ST-38b's delivery stops the session under an open terminal
- **Axis**: Cohérence, Régressions. **Source**: `wake.rs` `plan_delivery` (`Inactive` gives `StopThenWake`), ST-50 chat; RG-ST51-1.3 ("the session keeps running"). **Tasks**: none.
- **Description**: a message sent to an idle session while a terminal is attached ends the `attach` client; nothing in the specs says what the pilot sees or whether delivery should wait.
- **Fix applied**: row 55, the reason words, risk R-11 and **A-5** (accept, recommended; hold the delivery, refuse to open).

### [MAJOR] F-12 : The refusal log writes the path, which contains the id
- **Axis**: Cohérence. **Source**: INV-ST51-5, RG-ST51-2.4, anti-patterns ("a terminal id in a refusal line"); `serve/mod.rs` `log_refusal` (`req.url` path in `refusal_line`). **Tasks**: T-6.
- **Description**: every refusal of `/api/terminal/<id>/in` logs the id; the invariant as written fails by construction (the id opens nothing: the gate is the window and the origin rules).
- **Fix applied**: the claim is dropped (RG-ST51-2.4, INV-ST51-5, archi); row 33 still greps for terminal bytes.

### [MAJOR] F-13 : A stream slower than the child is never told it lost bytes
- **Axis**: Edge cases. **Source**: RG-ST51-3.1 (`reset` only when a *start* offset is out of the ring); rows 38 to 40. **Tasks**: T-6.
- **Description**: while running, a cursor that falls below the ring's start has no rule: bytes vanish silently or the writer sends a partial event.
- **Fix applied**: RG-ST51-3.1 sends `reset` and restarts at the ring start; rows 59.

### [MINOR] F-14 : Over-engineering
- Six error ids for one family each: size and input length fold into `terminal_input_invalid`, exists and limit into `terminal_limit` (four ids, as ST-50 F-7 did). The `from` query value and the 3-failure counter duplicate what a native `EventSource` does (it reconnects with `Last-Event-ID` by itself): dropped. `terminal_stuck` as a refusal-log word becomes a standard-error word. Kept as needed: the ring with offsets (the child draws before the stream connects, so a buffer exists anyway), resize (AC-1.2), the heartbeat (the only way to see a dead client), `replaced` (a reload must not wait 15 s), two terminals.

### [MINOR] F-15 : Testability
- Heartbeat, idle and kill delays had no injection point: one `Timing` value (archi, T-2, T-5). `Presence::is_open` is described as an in-memory read; it reads the lock each call (`presence.rs` `observe`): fact corrected, one read per terminal per second. The eleven sentences of T-10 were listed as eight: the list is now eleven (rows 50, T-10). `in`, `resize`, `close`, `out` must not open the store or build the catalogue per keystroke (`routes.rs` `api`): stated in RG-ST51-2.1.

### [MINOR] F-16 : Smaller points
- `claude attach` runs under launchd's environment in production (plist sets only `ARBITRE_STORE`): T-1 uses that environment. The client must close the `EventSource` on `closed` or it reconnects: RG-ST51-3.2 and a wrong case. A thread that fails to spawn after `upgrade` can only drop the socket: reason `failed`. `greyed.ts` `answerText` also names ST-51: T-11 mentions it. `01_story.md` still says "one thread per open terminal" in the spike record (history, left as measured).

## Claims checked and found right
- `tiny_http` buffers (1 024 `BufWriter`, 8 192 chunked) and the stall of a normal streamed response; `upgrade` returns one non-splittable `Box<dyn ReadWrite + Send>`; dropping it shuts the write half, so the stream body ends by close as an `EventSource` expects; a `Connection: upgrade` *request* is not needed (the data reader is kept anyway).
- Host check (DNS rebinding) applies before the route; `Sec-Fetch-Site: cross-site` is refused before the window; the window (`left`, `observe`) already closes on screen lock within the watcher's 2 s.
- `idle_threads` is Linux-only and asserts exact counts at rest: a terminal thread exists only while a terminal does, so the test stands untouched.
- No change to a frozen type; routes, ids, actions and the record are add-only rows. `libc` is already a dependency of `crates/cli`; no Rust dependency is added.
- The pty child receives the pilot's authority only through window-gated routes; no session can open one (actions `pilot_only`, routes are HTTP).

## Axes without flaw detected
- Over/Under-engineering (beyond F-14): the reuse of `webauthn::b64url_encode`, `getrandom` and the existing gate is right; no WebSocket, no recording, no shell are the right cuts.
- Régressions on the existing routes: add-only branch, `expose.rs` gains a function and rows, no behaviour change.

## Recommendation
Back to the Planner for F-1 to F-13 (specs, archi, plan and arbitrations amended together); F-14 to F-16 folded.

---

## Iteration 2 (specs v2, archi v2, plan v2): PASSES WITH RESERVATIONS

Changes re-read against the documents and the code above:
- F-1: RG-ST51-1.3 (c)(d)(e), 2.2, INV-ST51-2, glossary (supervisor), archi facts 11 and T2/T7, T-5 deliverable and completion (rows 19, 51, 54), T-6 ("never decides an end").
- F-2: glossary, RG-ST51-1.1, archi facts and decisions, scope table, T-3 (the accessor, no descriptors), T-2 (`attach_ok`), PR 1 files listed in the one-writer note.
- F-3: T-7 rewritten, row 20, R-12, archi fact on `Lock::Unreadable`.
- F-4: RG-ST51-2.1, rows 56 and 57, `expose.rs` in the scope table, T-6, T-10.
- F-5: T-1 (b) and (c), start condition, arbitrations intro and A-1 "When", R-9.
- F-6, F-7, F-8: RG-ST51-1.1 to 1.3, 2.3, 3.2, rows 52, 53, 58, 60, T-5, T-10, T-11.
- F-9, F-11: T-1 (f), A-2 text, new A-5 and A-6, R-10, R-11, threat T3.
- F-10: PR split in the plan header, T-3, T-6, specs "Actions and routes added".
- F-12, F-13, F-14, F-15, F-16: specs and plan as listed above; no leftover `terminal_exists`, `terminal_size_invalid`, `ARBITRE_CLAUDE_BIN`, `tool_is_claude` or "30 minutes" in the story folder (checked by search).
- Sizes: T-1 30 to 45, T-3 70 to 75, T-5 90 to 120, T-6 100 to 110, T-10 70 to 65; sum 760 to 815 min (PR 1 205, PR 2 380, PR 3 230). Task order and the three PRs unchanged; the optional PR 4 unchanged.

Remaining reservations (not blocking): **A-1 and A-6 await Quentin and are answered before PR 1** (after T-1's measurements); the browser and xterm.js results of T-1 may still end the story at A-1; A-5 (accept) is a default; the stalled-client stream thread is a stated residual.

Verdict: no blocking finding remains. Skeleton may start from specs v2 and plan v2 once T-1 and A-1, A-6 are settled.
