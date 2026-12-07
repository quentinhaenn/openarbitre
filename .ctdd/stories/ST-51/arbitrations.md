# ST-51: arbitrations for Quentin

Defaults (the recommendation) hold in specs and plan until you answer. Nothing below blocks phases 1 to 5. **A-1 and A-6 must be answered before PR 1 opens** (after the live probes of T-1): under A-1 (b) or (c), PR 1 and PR 2 serve no purpose, and A-6 may change what the terminal is allowed to be. A-1 decides whether the page gets a terminal at all; A-2 changes the threat model; A-3 adds or drops PR 4; A-4 and A-5 are defaults. A-5 and A-6 come from the devil's advocate review (`05_da_review.md`).

## Decisions

### A-1 : How the terminal is drawn (a new dependency, or not)
- **Question**: the output of `claude attach` is a full-screen program (cursor moves, alternate screen, colours). The page needs a terminal emulator to show it; none is installed. The transport (spike, `01_story.md`) is decided and needs no dependency; the **drawing** does.
- **Options**:
  - (a) **`@xterm/xterm`** (npm, MIT, the emulator VS Code uses), core only, no add-on (no clipboard, no links, no images), exact version pin, bundled into `dist`. A **dependency amendment** (`CONTRIBUTING.md`, "Dependencies"; paragraph in `docs/decisions/ST-45-interface-stack.md`). Size not measured (not installed; usually a few hundred KB minified, to be stated from the build in T-9). Risk: it injects `<style>` elements and ST-35's CSP is `default-src 'self'`; T-9 checks it in a browser, and a looser CSP comes back to you.
  - (b) **Open the pilot's own terminal app** on `claude attach <id>` (the server runs `osascript` to Terminal.app). No emulator, no transport, no byte of the session through HTTP, no new dependency; macOS only, and not "in the interface" (the wireframe's panel becomes a button that opens a window).
  - (c) **No terminal in the page**: a read-only text panel (A-3 (b)) plus the message box of ST-50. No dependency, no interactivity; the Terminal button stays greyed or becomes "Recent output".
- **Recommendation**: (a).
- **Why**: the sheet and the frame (03a, 01b.1, 01c.7) ask for a terminal from the interface, and (a) is the only option that delivers it. The cost is one pinned npm package that runs in the page only (no Rust dependency, no server-side parse of terminal data), with the add-ons that widen the attack surface left out (threat T5). (b) is the honest fallback if the amendment is refused or the CSP check fails: smaller, safer, macOS only. (c) delivers little of the story.
- **If you choose (b) or (c)**: PR 1 (an attach command and the authorization) shrinks to what (b) needs and PR 2 (the transport) is not built; PR 3 shrinks to a button; the spike result stays in the story as the record of why.
- **When**: before PR 1, not before PR 3: PR 2 is about 380 min whose only consumer is PR 3. The probe T-1 (b), (c) (a real browser on the upgraded stream, xterm.js under the CSP) comes first so that you answer with a measurement.

### A-2 : What the terminal runs
- **Question**: "a terminal on a session's copy" can mean the session itself (`claude attach`) or a shell in the session's worktree (to run tests, `git status`). A shell in a browser tab is a shell on the machine: the sandbox rules of ST-38b apply to sessions, not to this.
- **Options**: (a) `claude attach` only: the pilot types into the session; (b) (a) plus a shell in the copy (`$SHELL`, a second button); (c) a shell only.
- **Recommendation**: (a).
- **Why**: the wireframe's terminal is "Enter the session" (03a, 01c.7); nothing in the frame asks for a shell. With (a) the worst case of a hijacked terminal is typing into an agent session **as the attach client allows**: more than a message (a message is text the session reads; the client also answers permission prompts and has mode keys and slash commands), which is A-6; with (b) it is arbitrary commands as the pilot's user. (b) is one more `Spawn` source in `serve/terminal.rs` and one more threat row; it can be a later story on its own gate.

### A-3 : "Its last steps" of a session (wireframe 03a.3, the drift item)
- **Question**: 03a shows, under each session, three lines of what it did ("Reproduced the login loop", "Fix verified on preprod"). Nothing in OpenArbitre provides them: they are semantic steps. The tool only gives terminal text (`claude logs <id>`, "recent terminal output").
- **Options**: (a) leave it greyed with its story (the drift stays, named); (b) a **"Recent output"** box: the last 20 lines of `claude logs`, ANSI removed, read-only, pilot-only action `agents.session.tail`, not stored; PR 4, **touches `crates/agents/`** (a `Launcher::logs` capability); (c) sessions report their steps through an action like ST-50's `say` (a new story: sessions must be told to call it).
- **Recommendation**: (b), as PR 4, after the rest.
- **Why**: it is the cheapest honest content for that part of the frame (raw lines, labelled as such, never presented as steps), it reuses the same stripping rules, and it is cuttable without touching PR 1 to PR 3. (c) is the real answer and its own story; (a) is fine if you would rather not show raw output. It does not depend on A-1 (it is also the fallback body of A-1 (c)).

### A-4 : When the window closes with a terminal open
- **Question**: the Touch ID window is the authority for the terminal. When it closes or expires while a terminal is open, what happens?
- **Options**: (a) the terminal is closed (the `attach` client is ended, the session keeps running); (b) the output keeps streaming and only input is refused; (c) nothing: the terminal stays usable until closed.
- **Recommendation**: (a).
- **Why**: a terminal's output is as sensitive as its input (secrets a session printed), and "the window is the authority" is the rule everywhere else (ST-36); (c) would make a terminal tab an unattended door. Cost: a re-touch and a fresh `attach` when the window expires mid-task (the window lasts 15 minutes by default, 1 to 480; the terminal also ends 2 minutes after its page is gone); the screen says so in words and the session is untouched. (b) leaves a read-only door that the story has no use for.

### A-5 : A session stopped or resumed under an open terminal
- **Question**: a message from the pilot to an idle session is delivered by ST-38b as stop then resume (`plan_delivery`: `Inactive` gives `StopThenWake`). If a terminal is attached to that session, the stop ends the `attach` client under the pilot's hands (and a resume may give a new `tool_ref`).
- **Options**: (a) accept: the terminal ends with reason `exited` and says so in words, the pilot opens a new one; (b) hold the delivery while a terminal is open on that session (the delivery waits like it does for a working session): touches the wake wiring and `plan_delivery`, so `crates/agents/` and ST-38b's files; (c) refuse to open a terminal on a session with a pending push.
- **Recommendation**: (a).
- **Why**: a pilot who types in a terminal and also sends a message is rare and sees the result at once; (b) couples two stories' state machines for it. Row 55 and the sentence "The program in the terminal ended." cover it. Revisit if it bites in use.

### A-6 : What the attach client lets the pilot do that a message does not
- **Question**: a message reaches a session as text. `claude attach` is the client of the session: it answers permission prompts (state `waiting_permission`), has permission-mode keys, slash commands and `!` commands. If any of these lifts the session's sandbox or its `settings_file` rules (ST-38b), the terminal is a way around the limits OpenArbitre set at launch, for whoever reaches the window (RG-ST51-2.1, threat T3). Not measured: T-1 (f) does.
- **Options**: (a) the terminal is the pilot's authority over the session, no more: accept, **if T-1 (f) shows the session's sandbox and rules still bind whatever is typed**; (b) accept anyway and say in the decision file and the panel that a terminal can lift the session's limits; (c) a read-only terminal (no input route; the screen only), the pilot answers by message and gesture.
- **Recommendation**: (a), conditional on T-1 (f); if (f) shows the limits do not bind, (c) (it keeps the live screen the wireframe wants and drops `in`, `resize`'s input risk and half of PR 2's gate).
- **Why**: the story's business rule is "the pilot's authority over the session and no more", and the specs claimed a message already gives it; the review found a message does not give prompt answers or mode keys. (a) keeps the rule only if measured; (c) is the smaller terminal when it is not.

## Not asked, decided in the specs
- Transport: SSE-style stream over `Request::upgrade` with an explicit flush + `POST` input (spike). No WebSocket.
- Limits: 2 terminals, one per session, 16 KiB per input, 256 KiB replay, 2 min without a page (constants, one `Timing` value, no setting).
- Four error ids (review F-15: size and input share one, exists and limit share one).
- Record: only open and close facts (`agents/terminal/<id>`); no keystroke or output record.
- PL-17: ST-51 stays its own story (ST-50 A-1); nothing to record.

## Answers (Quentin, 2026-12-07, "ok pour tout"; mode "usable this morning" the same day)

- **A-1: decided (a)**, `@xterm/xterm` 6.0.0 pinned, core only. Amendment in `CONTRIBUTING.md`, Dependencies. The CSP check (Chrome, 2026-12-07) shows the page's `default-src 'self'` drops xterm's colours and sizes; remedy without touching the CSP: `src/xtermCsp.ts` (constructable stylesheets). A looser `style-src` stays Quentin's call.
- **A-2: decided**: `claude attach` first, "Enter the session". A shell in the session's copy behind the Touch ID window is **part 2, next, not started**.
- **A-3: decided (b)**: "Recent output" from `claude logs` is the last, cuttable part (**part 3, next, not started**; touches `crates/agents`).
- **A-4: decided (a)**: the terminal closes when the window closes; the session keeps running.
- **A-5: decided (a)**: a pushed reply that stops and wakes a session ends the terminal `exited`, said in words.
- **A-6: decided (a) then (c), measured 2026-12-07**: the probe shows the attach client runs `!` commands in the pilot's own shell, outside the sandbox and the deny rules of the session's settings (`docs/decisions/ST-51-terminals.md`). The limits do not bind, so the terminal is **read-only**: no input route.
- Process: the devil's advocate run on this amendment is skipped (quota); every shortcut is a "debt (berzerk 2026-12-07)" line in `07_review.md`. Re-slice: one PR for the attach terminal (transport, xterm.js, entry points); parts 2 and 3 later.
