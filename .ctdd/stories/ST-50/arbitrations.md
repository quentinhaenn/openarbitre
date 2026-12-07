# ST-50: arbitrations for Quentin

Defaults (the recommendation) hold in specs and plan until you answer. Nothing below blocks phases 1 to 5. A-1 is the PL-17 question; A-2, A-3 and A-6 change code; A-4, A-5 and A-7 change a default. A-6 (answered (b)) and A-7 (answered: keep) come from the devil's advocate review (`05_da_review.md`).

## Decisions

### A-1 : Does the chat ride on a terminal transport? (PL-17)
- **PL-17 as written** (`.ctdd/cadre/04_plan.md`): "ST-51 as its own story or inside ST-50. Its own story, after ST-50; fold it in only if the ST-50 cycle shows the terminal is the chat's transport." The plan table also makes ST-51 depend on ST-50. So (a) is already the plan's default; this question asks whether the ST-50 cycle gave the evidence PL-17 asks for.
- **Evidence the cycle produced**: ST-38b A-2 (checked 2026-12-06: no supported way to put text in a running session) fixes how the pilot's text *arrives*, not what the thread *is*; the thread had to be a record (it survives stop, restart and a new session), which a terminal scrollback is not. The cycle therefore does **not** show the terminal to be the chat's transport; PL-17's fold-in condition is not met.
- **Question**: the chat is turn based. The pilot's message is pushed by stop then resume (ST-38b A-2, checked on 2026-12-06: no supported way to put text in a running session), so a message to an orchestrator that is working **waits until its turn ends**, and each delivery costs a stop and a resume (up to 75 s). An interactive terminal on the session (ST-51) could reach a working session and show its output live. Fold ST-51 into this story, or not?
- **Options**: (a) turn-based chat now (push for the pilot's side, `say` for the orchestrator's), ST-51 stays its own story after this one; (b) fold ST-51 in: the chat is the terminal, the thread is its scrollback; (c) run ST-51's transport spike first, then decide.
- **Recommendation**: (a).
- **Answer to record in PL-17 if you agree**: "ST-51 stays its own story after ST-50; the ST-50 cycle showed a thread is a record whatever the transport."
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

### A-6 : How an orchestrator is retired (new, from the review)
- **Question**: nothing releases an orchestrator. `end`, `abandon`, `resources` and `settle` need a work item record, and the pseudo work item has none (`agents_end.rs` `end_run`: `unknown_chantier`); a session is returned only inside them. A started orchestrator counts for the one-per-project rule forever, so a lost one (tool conversation gone, copy deleted) blocks its project, and its copy and private files are never returned. A stopped one is fine: a message wakes it.
- **Options**: (a) nothing now: stated limit; a lost conversation is re-linked with `agents.session.attach` (ST-38b), anything else is a store edit; (b) a `pilot_only` `agents.orchestrator.retire {project}`: refused while the session is live, then returns it as `end` does (marks `released`, removes its private files, copy kept unless clean) and frees the project for a new start; about 40 min more in T-2 and one button; (c) give the pseudo work item a record so `end` works: reopens the exemption from the gate and the cap that this design avoids.
- **Recommendation**: (a) for this story, (b) as the first follow-up the day a project is stuck.
- **Answered 2026-12-07, by Quentin: (b).** Built in this story: `pilot_only` `agents.orchestrator.retire {project}` (`02_specs.md` RG-ST50-1.6, `04_plan.md` T-5b). Differences from the option text: it stops a live session itself (instead of being refused while live), and it keeps the copy (no ST-39 copy-return rules; the simplest safe choice). Chat history kept; a later start works.
- **Why**: (a) costs nothing, the failure is rare (the session has to be lost or its copy deleted by hand) and has a documented repair path for the likelier half; (b) is small but is a new pilot action, a new return path to test against the copy rules of ST-39, and nobody has needed it yet. (c) is rejected: it undoes decision 2 of `03_archi.md`. The cost of (a) is honest: until then, the released branches of the rule and the thread are tested with a seeded record.

### A-7 : Does each chat message need the Touch ID window? (new, from the review)
- **Question**: `agents.session.send` and `agents.orchestrator.start` are `pilot_only` (ST-38b, this story). The interface runs a `pilot_only` action only through the Touch ID window (`gate::go` refuses a closed window with `presence_required`; the open route refuses them). So every chat message, and the first Start, needs the window open, or a Touch ID prompt that opens it.
- **Options**: (a) keep: the window is normally open while the pilot works (15 minutes by default); a closed one costs one touch; (b) a window-free send for the orchestrator chat only: a new route and a new action beside ST-38b's `send`, so a local process could talk to the orchestrator without a touch; (c) keep for Start, window-free for Send.
- **Recommendation**: (a).
- **Answered 2026-12-07, by Quentin: (a), keep.** Chat messages need the Touch ID window open, with no prompt while it is open; no new window-free route.
- **Why**: a message to a session is an instruction that reaches a model session with the pilot's rights; ST-38b made it `pilot_only` on purpose, and the window is the product's one guard for that. (b) and (c) would reopen ST-38b's decision for comfort. The cost: a chat after the window closed asks for a touch first; the screen says so in words (row 69) and keeps the text.

## Minor points (grouped, defaults taken)
- **M1 Sessions message box in this story** (03a): the action exists after ST-38b; with the message box built once in T-7 for the chat, T-8 is a toggle per row and a `push list` read (45 min). It is the cut if time is short (plan, T-8); AC-4.3 then moves to ST-51, which owns the same row's terminal.
- **M2 "Answer with text" on a request** (01c, greyed `answerText`) stays greyed: it is a gesture-level choice (which session receives it, ST-44), not part of the orchestrator chat. A follow-up can route it through `agents.session.send` to the depositing session.
- **M3 The thread is refused to sessions** (`thread_forbidden`): the pilot's words are not for other sessions; the orchestrator already received them as pushes.
- **M4 Constants**: `SAY_MAX` 4000, `DOING_MAX` 140, `PROJECT_MAX` 64, thread default 50 and maximum 200.
- **M5 Slicing**: one story, two PRs (server T-1 to T-5, interface T-6 to T-8). Server work is one PR so a single writer holds `crates/agents/` and `agents_session.rs`; the interface PR is lane U and may overlap another lane-A story. The plan sums to 540 min human scale (v1: 540; T-2 and T-7 grew for the reserved name, the merge guard and the window-first path, T-3, T-4 and T-8 shrank), about 3 h as agents work, against ≈ 4 h in the sheet. If PR 1 is too heavy to review, it splits between T-3 and T-4.
- **M8 Cuts made by the review**: the thread `limit` input and its two constants, two of three `say` error ids (nine ids became seven, one new for the merge guard), the rename of the greyed `messages` entry (kept under its key: `Panel.tsx` uses it). Kept after a look: `doing` with its age (AC-2.1, AC-2.2 and the wireframe line need a one-line statement apart from long answers), the separate `agents/chat` record (nothing existing can hold it).
- **M6 Order of the sessions on the project home**: the orchestrator, the sessions whose `parent` is its id (ST-38b `parent`), then the rest; no inference on the client.
- **M7 The cross-project "my agent"** (01a section 2) is ST-55; it will use `agents.session.send` and this thread.

## Quentin's answers

Answered 2026-12-07 by Quentin: A-6 (b) retire built in this story; A-7 keep (the window for each message). Pending: A-1 to A-5 (defaults hold).
