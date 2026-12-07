# ST-50: arbitrations for Quentin

Defaults (the recommendation) hold in specs and plan until you answer. Nothing below blocks phases 1 to 5. A-1 is the PL-17 question; A-2 and A-3 change code; A-4 and A-5 change a default.

## Decisions

### A-1 : Does the chat ride on a terminal transport? (PL-17)
- **Question**: the chat is turn based. The pilot's message is pushed by stop then resume (ST-38b A-2, checked on 2026-12-06: no supported way to put text in a running session), so a message to an orchestrator that is working **waits until its turn ends**, and each delivery costs a stop and a resume (up to 75 s). An interactive terminal on the session (ST-51) could reach a working session and show its output live. Fold ST-51 into this story, or not?
- **Options**: (a) turn-based chat now (push for the pilot's side, `say` for the orchestrator's), ST-51 stays its own story after this one; (b) fold ST-51 in: the chat is the terminal, the thread is its scrollback; (c) run ST-51's transport spike first, then decide.
- **Recommendation**: (a).
- **Why**: the thread must be a **record** whatever the transport (it has to survive a stop, a restart and a new orchestrator, and a terminal scrollback is not structured and not kept); `say` and the push records are that record, and a terminal would only change how the pilot's text arrives. (b) makes an L story an XL one on an unproven transport (`tiny_http` has no WebSocket; the spike is ST-51's first task). (c) delays the cockpit for a transport the thread does not need. The honest cost of (a): with a busy orchestrator the pilot waits; the screen says "Waiting: the orchestrator is working" instead of hiding it. Revisit if, in use, orchestrator turns are long enough to hurt; then ST-51 (or the day the tool documents a push to a running session) replaces the delivery only, not the thread.

### A-2 : Where the orchestrator's words come from
- **Question**: the sheet says the thread is "read from the session report". Nothing in OpenArbitre returns what a session says; the tool shows it in the conversation transcript (undocumented format, noisy), in `claude logs` (terminal text), or the session can tell OpenArbitre itself.
- **Options**: (a) the orchestrator calls an action, `agents.orchestrator.say {text?, doing?}`, which stores a thread message and its one-line activity; (b) read the last assistant text from the transcript tail (the way ST-38b reads the model); (c) read `claude logs <id>`.
- **Recommendation**: (a).
- **Why**: (a) is structured, kept, testable with the simulator and independent of any undocumented file. (b) and (c) need a parser that breaks silently when the tool changes, and cannot give a clean "what I am doing now" line. Cost of (a): an orchestrator that forgets or cannot call `say` (for example a resumed conversation that lost its token, ST-38b's "identity after a resume" rule) is silent in the thread; the line still shows its state and the pilot can read its session. The first instruction tells it to call `say`.

### A-3 : How the server knows which repository belongs to the project
- **Question**: the `agents` module cannot read project records (a module reads its own namespace only), so it cannot check that the repository passed to the start belongs to the project, nor pick the repository itself.
- **Options**: (a) the interface passes `{project, repo}` (the first repository of the project row from `arbitre.project.list`); the project is a label and the pilot is the only caller; (b) inject a project resolver into `Agents` (a port, as ST-49 declined to), so the server validates and chooses; (c) put `start` in the foundation (`arbitre.orchestrator.start`), which can read projects but cannot launch sessions without a bridge.
- **Recommendation**: (a).
- **Why**: the start is `pilot_only` and called by the interface from the project's own page; a wrong pairing is a client bug with no authorization consequence (attribution never feeds authorization, ST-49). (b) and (c) add a port or a cross-module bridge for a check nobody needs yet. Upgrade path named in `docs/decisions/ST-50-orchestrator.md`: (b) when a second caller (the CLI, ST-55) appears.

### A-4 : Where the orchestrator works
- **Question**: a session needs a working directory. The orchestrator is not tied to one story.
- **Options**: (a) its own copy (worktree) of the project's first repository at its head at start time, like every session; (b) the repository directory itself (no copy); (c) an empty scratch directory.
- **Recommendation**: (a).
- **Why**: (a) reuses every guard (private files, token, sandbox, memory binding to the project of the repository, release by ST-39) with no new launch path. (b) lets a model session edit the pilot's own checkout. (c) loses the repository binding the memory scope needs. Cost: the copy goes stale; the orchestrator reads the project through OpenArbitre tools and `git fetch`, a `ponytail:` names it.

### A-5 : Who starts an orchestrator, and when
- **Question**: starting costs a model session and a copy.
- **Options**: (a) the pilot only, by a button on the project home ("Start it"); (b) also automatically when `serve` starts, for every project; (c) also any proven session.
- **Recommendation**: (a).
- **Why**: money and an open copy per project are the pilot's call; (c) lets a session create standing sessions. Once started, a stop followed by a message wakes it (ST-38b), so the button is needed once per project.

## Minor points (grouped, defaults taken)
- **M1 Sessions message box in this story** (03a): the action exists after ST-38b, the work is one toggle per row; it is the cut if time is short (plan, T-8).
- **M2 "Answer with text" on a request** (01c, greyed `answerText`) stays greyed: it is a gesture-level choice (which session receives it, ST-44), not part of the orchestrator chat. A follow-up can route it through `agents.session.send` to the depositing session.
- **M3 The thread is refused to sessions** (`thread_forbidden`): the pilot's words are not for other sessions; the orchestrator already received them as pushes.
- **M4 Constants**: `SAY_MAX` 4000, `DOING_MAX` 140, `PROJECT_MAX` 64, thread default 50 and maximum 200.
- **M5 Slicing**: one story, two PRs (server T-1 to T-5, interface T-6 to T-8). Server work is one PR so a single writer holds `crates/agents/` and `agents_session.rs`; the interface PR is lane U and may overlap another lane-A story. The plan sums to 540 min human scale, about 3 h as agents work, against ≈ 4 h in the sheet.
- **M6 Order of the sessions on the project home**: the orchestrator, the sessions whose `parent` is its id (ST-38b `parent`), then the rest; no inference on the client.
- **M7 The cross-project "my agent"** (01a section 2) is ST-55; it will use `agents.session.send` and this thread.

## Quentin's answers

Pending.
