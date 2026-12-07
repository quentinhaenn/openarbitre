# ST-71: arbitrations for Quentin

Defaults (the recommendation) hold in specs and plan until you answer. Nothing below blocks phases 1 to 5. A-1 and A-2 are security decisions and block T-2 and T-3 (the code that depends on them); A-3 and A-4 only change a default.

## Decisions

### A-1 : Amend ST-55's read rule so my agent can read every project? (security)
- **Question**: ST-55's rule (`crates/memory/src/reach.rs:15-34`, `.ctdd/stories/ST-55/02_specs.md` RG-ST55-2.1) says a **proven launched session** reads its own project and its environment's global scope and writes only its own project, and that "the pilot's agent" is among the callers that reach any one scope per call. But every launched session is proven, so none can be "the pilot's agent": as the rule stands, a my agent session reads one project and the global notes, and fails with `memory_no_project` if its repository is in no project. The frame says it reads every project. Something has to give.
- **Options**:
  - (a) **Amend**: one more class of caller, keyed on the pilot's own designation: a proven, non-released session with `orchestrates = my:agent` reads any one scope per call (declared projects of either environment, both globals), and writes **nothing**, in any scope. Every other session is unchanged. One function (`project_of`) plus the project list change.
  - (b) **Keep the rule**: my agent reads its own project and the global notes only; the frame's "every project" stays a stub.
  - (c) **No read for the session**: the server searches the scopes and feeds the text to my agent: a retrieval layer and a new surface.
- **Recommendation**: (a).
- **Why**: (a) is exactly what RG-ST55-2.1 and AC-10.5 ("only the pilot's own agent reads across projects") already say for "the pilot's agent"; it only gives that class a name and a way to exist, designated by the pilot's Touch-ID-gated start. It is read-only, one scope per call, so no result mixes scopes and nothing can be changed. The risk to weigh: prompt-injected content in a note could steer my agent, which can read everything (never write, never send: A-2). (b) fails the wireframe; (c) is a new subsystem for a rule that fits in one function. Not widened: other orchestrators and story sessions stay as ST-55 left them.

- **Residual risk of (a) (DA F-10)**: my agent's token lives in `<data>/sessions/<id>` (0600, same OS user, ST-38a). Any process of that user able to read it calls memory as my agent: every project and both globals, so the employer and personal partitions meet for that token (today the same trick yields one project). The token boundary is ST-38a's and is not changed here; T-2 checks whether a session's sandbox denies that read and the decision file records the result.

### A-2 : How does my agent pass a message to a project's orchestrator: through the pilot, or directly? (authorization)
- **Question**: `agents.session.send` is `pilot_only` (ST-38b): only the pilot, through the Touch ID window, writes to a session. My agent is a session, so it cannot call it. The wireframe says it "can pass a message to a project's orchestrator". Two ways to give it that.
- **Options**:
  - (a) **Through the pilot (specified)**: my agent *proposes* (`say` with `relay_project` and `relay_text`); the panel shows a card with the exact text and **Pass it**; the click runs a `pilot_only` action that sends that stored text as a pilot message ("via my agent: ..."), once. No agent writes to another session.
  - (b) **Direct**: a new open action lets my agent queue the message to the orchestrator itself, no click and no Touch ID (the push would be marked as coming from my agent, not the pilot). Faster; the pilot sees it in the thread afterwards.
  - (c) **Direct to idle orchestrators only, proposal otherwise**: a hybrid that needs both mechanisms.
- **Recommendation**: (a).
- **Why**: ST-38b made messages to sessions `pilot_only` on purpose, and ST-50 A-7 kept the window for each chat message you send: a message to a session is an instruction to a model with your rights. With (b), my agent, which reads every note in every project, could steer other sessions on the strength of text it read, without you in the loop. (a) costs you one click and keeps the exact words in front of you. If, in use, the click is the friction, (b) can be added later as its own decision, with a rate limit and a mark in the orchestrator's thread.
- **If you choose (b)**: say so; T-3 changes (a `say`-side push with origin `agent`, a new origin word in ST-38b's push reader) and INV-ST71-3 is rewritten.

### A-3 : Which repository does my agent work in?
- **Question**: a session needs a working copy (ST-50 A-4). My agent belongs to no project. Under the amendment its memory reach does not depend on the repository.
- **Options**: (a) the pilot chooses a declared repository when starting it (a select, default the first with an absolute path); the copy is that repository's, as for any session; (b) a scratch directory (a new launch path); (c) always the first repository of the first project.
- **Recommendation**: (a).
- **Why**: reuses every launch guard (private files, token, sandbox, copy, release) with no new path (ST-50 decision 7); the repository only gives the session a place to run. (b) needs a second launch path, (c) hides a choice that has no right answer. Cost: the pilot picks once.

### A-4 : Does my agent read both environments, employer and personal?
- **Question**: ST-55 isolates `global:employer` from `global:personal` for a bound session (INV-ST55-4). The pilot's agent in RG-ST55-2.1 reaches both, one scope per call. My agent is one chat for one pilot.
- **Options**: (a) both, one scope per call, as ST-55 gives the pilot's agent; (b) the pilot fixes an environment at start and my agent reads that one only (a second "my agent" for the other).
- **Recommendation**: (a).
- **Why**: it is the rule ST-55 already wrote for this caller; (b) doubles the agent and the panel for a separation the pilot, a single person, already holds. The cost: an answer could cite a personal note and an employer one side by side; the card names each scope. Say (b) if employer and personal context must never meet in one conversation.

### A-5 : May my agent launch sessions? (authorization, default: no)
- **Question**: `agents.session.launch` is open to every proven session and takes any repository. A session launched by my agent on a repository of project B is bound to B and writes B's memory, which makes "my agent writes none" true of its own token only.
- **Options**: (a) **Refuse the launch for my agent** (`my_agent_no_launch`, one guard in `session_launch`, RG-ST71-2.3); (b) leave it: my agent can have project sessions run, as any session can today.
- **Recommendation**: (a). **Why**: the frame gives my agent read and a proposal, not work; the guard is one line, and (b) lets the one session that reads everything start writers in every project without the pilot. Say (b) if my agent should dispatch work.

## Minor points (grouped, defaults taken)
- **M1 Reserved label `my:agent`**: a `:` cannot be in a project name (`crates/memory/src/ops.rs:115`), so no project can take it; chosen over `*` (a legal project name today).
- **M2 Cites are references, not text**: the card shows what memory says; an invented or withdrawn id shows "Note not available".
- **M3 Suggestion chips**: the two fixed ones of the frame plus "Tell the `<project>` orchestrator: " built from the first project with an orchestrator; a chip fills the box and never sends.
- **M4 My agent does not read project threads** (`thread_forbidden` stays: the pilot's words are not for sessions); it reads memory and the orchestrator list.
- **M5 One relay per message**, 900 characters, one project; several proposals are several messages.
- **M6 Same transport ceiling as ST-50**: a message to a working my agent waits for its turn (ST-50 A-1); the panel says so.
- **M8 (withdrawn in phase 5, iteration 3)**: the earlier claim that four scope-less memory writes are open to every session was false: they are `pilot_only` (`arbitre_memory_vocab.rs:706-722`). Only the zone note stays: `zones.toml` raises `arbitre_memory.rs` to Full (it was Std), which adds it to the mutation catch-up.
- **M9 Simpler once-only for `pass` (DA F-12, left to T-3)**: the push key can be derived from the message (`push-relay-<message id>`) so "passed" is "that push exists", with no `agents/relay` category. Rows 39 and 40 hold either way; the planner of T-3 may take it if no reader of push ids objects.
- **M7 Slicing**: one story, three PRs; only PR 1 (45 min) touches `crates/agents/`; PR 2 is `crates/cli`, PR 3 is `crates/web`.

## Quentin's answers

All answered by Quentin on 2026-12-07 ("ok pour tout"):

- **A-1 decided (a), 2026-12-07**: the read rule is amended. The session the pilot starts as "my agent" reads every scope, one per call, and writes nothing. **R-10 is a stated limit**: its token file (`<data>/sessions/<id>`, 0600) is readable by any process of the same OS user, and with A-1 that token reads every project and both globals; written in `docs/decisions/ST-71-my-agent.md` and in RG-ST71-2.1.
- **A-2 decided (a), 2026-12-07**: my agent proposes the exact text to pass to a project's orchestrator; the pilot clicks **Pass it** behind the Touch ID window; never a direct send.
- **A-3 decided (a), 2026-12-07**: default as written; the pilot picks the repository at start.
- **A-4 decided (a), 2026-12-07**: default as written; both employer and personal scopes, one per call.
- **A-5 decided (a), 2026-12-07**: my agent launches nothing; `my_agent_no_launch` (contract amendment, add-only).

No answer changes a rule, only A-1's limit is added to the specs and the decision record. Amendment re-run through the devil's advocate: `05_da_review.md`, iteration 4.

Slicing decision (agent, 2026-12-07): PR 1 and PR 2 of the plan are one server PR (`03_archi.md` decision 6 allows it when the crate is free: PR 2 depends on PR 1, so a stack is avoided); the interface PR follows.
