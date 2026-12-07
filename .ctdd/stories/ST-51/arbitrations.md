# ST-51: arbitrations for Quentin

Defaults (the recommendation) hold in specs and plan until you answer. Nothing below blocks phases 1 to 5 or PR 1 and PR 2. A-1 decides whether PR 3 builds a terminal in the page; A-2 changes the threat model; A-3 adds or drops PR 4; A-4 is a default.

## Decisions

### A-1 : How the terminal is drawn (a new dependency, or not)
- **Question**: the output of `claude attach` is a full-screen program (cursor moves, alternate screen, colours). The page needs a terminal emulator to show it; none is installed. The transport (spike, `01_story.md`) is decided and needs no dependency; the **drawing** does.
- **Options**:
  - (a) **`@xterm/xterm`** (npm, MIT, the emulator VS Code uses), core only, no add-on (no clipboard, no links, no images), exact version pin, bundled into `dist`. A **dependency amendment** (`CONTRIBUTING.md`, "Dependencies"; paragraph in `docs/decisions/ST-45-interface-stack.md`). Size not measured (not installed; usually a few hundred KB minified, to be stated from the build in T-9). Risk: it injects `<style>` elements and ST-35's CSP is `default-src 'self'`; T-9 checks it in a browser, and a looser CSP comes back to you.
  - (b) **Open the pilot's own terminal app** on `claude attach <id>` (the server runs `osascript` to Terminal.app). No emulator, no transport, no byte of the session through HTTP, no new dependency; macOS only, and not "in the interface" (the wireframe's panel becomes a button that opens a window).
  - (c) **No terminal in the page**: a read-only text panel (A-3 (b)) plus the message box of ST-50. No dependency, no interactivity; the Terminal button stays greyed or becomes "Recent output".
- **Recommendation**: (a).
- **Why**: the sheet and the frame (03a, 01b.1, 01c.7) ask for a terminal from the interface, and (a) is the only option that delivers it. The cost is one pinned npm package that runs in the page only (no Rust dependency, no server-side parse of terminal data), with the add-ons that widen the attack surface left out (threat T5). (b) is the honest fallback if the amendment is refused or the CSP check fails: smaller, safer, macOS only. (c) delivers little of the story.
- **If you choose (b) or (c)**: PR 2 (the transport) is not built or is cut to what (b) needs (nothing); PR 3 shrinks to a button; the spike result stays in the story as the record of why.

### A-2 : What the terminal runs
- **Question**: "a terminal on a session's copy" can mean the session itself (`claude attach`) or a shell in the session's worktree (to run tests, `git status`). A shell in a browser tab is a shell on the machine: the sandbox rules of ST-38b apply to sessions, not to this.
- **Options**: (a) `claude attach` only: the pilot types into the session; (b) (a) plus a shell in the copy (`$SHELL`, a second button); (c) a shell only.
- **Recommendation**: (a).
- **Why**: the wireframe's terminal is "Enter the session" (03a, 01c.7); nothing in the frame asks for a shell. With (a) the worst case of a hijacked terminal is typing into an agent session (which the pilot can already do by message); with (b) it is arbitrary commands as the pilot's user. (b) is one more `Spawn` source in `serve/terminal.rs` and one more threat row; it can be a later story on its own gate.

### A-3 : "Its last steps" of a session (wireframe 03a.3, the drift item)
- **Question**: 03a shows, under each session, three lines of what it did ("Reproduced the login loop", "Fix verified on preprod"). Nothing in OpenArbitre provides them: they are semantic steps. The tool only gives terminal text (`claude logs <id>`, "recent terminal output").
- **Options**: (a) leave it greyed with its story (the drift stays, named); (b) a **"Recent output"** box: the last 20 lines of `claude logs`, ANSI removed, read-only, pilot-only action `agents.session.tail`, not stored; PR 4, **touches `crates/agents/`** (a `Launcher::logs` capability); (c) sessions report their steps through an action like ST-50's `say` (a new story: sessions must be told to call it).
- **Recommendation**: (b), as PR 4, after the rest.
- **Why**: it is the cheapest honest content for that part of the frame (raw lines, labelled as such, never presented as steps), it reuses the same stripping rules, and it is cuttable without touching PR 1 to PR 3. (c) is the real answer and its own story; (a) is fine if you would rather not show raw output. It does not depend on A-1 (it is also the fallback body of A-1 (c)).

### A-4 : When the window closes with a terminal open
- **Question**: the Touch ID window is the authority for the terminal. When it closes or expires while a terminal is open, what happens?
- **Options**: (a) the terminal is closed (the `attach` client is ended, the session keeps running); (b) the output keeps streaming and only input is refused; (c) nothing: the terminal stays usable until closed.
- **Recommendation**: (a).
- **Why**: a terminal's output is as sensitive as its input (secrets a session printed), and "the window is the authority" is the rule everywhere else (ST-36); (c) would make a terminal tab an unattended door. Cost: a re-touch and a fresh `attach` when the window expires mid-task; the screen says so in words and the session is untouched. (b) leaves a read-only door that the story has no use for.

## Not asked, decided in the specs
- Transport: SSE-style stream over `Request::upgrade` with an explicit flush + `POST` input (spike). No WebSocket.
- Limits: 2 terminals, one per session, 16 KiB per input, 256 KiB replay, 30 min idle (constants, no setting).
- Record: only open and close facts (`agents/terminal/<id>`); no keystroke or output record.
- PL-17: ST-51 stays its own story (ST-50 A-1); nothing to record.
