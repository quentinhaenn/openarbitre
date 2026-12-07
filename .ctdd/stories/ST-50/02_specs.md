# Functional specifications: ST-50, Orchestrator per project and its chat

## Traceability
- Source: `01_story.md` (this folder); plan v4.3 epic 2; ST-38b specs (`origin/st-38b/story`, `02_specs.md`: RG-ST38b-3.3 `send`, 3.4 push text, 3.5 delivery, 3.6 outcome; `agents.push.list`; roles; `parent`); ST-39 (RG-ST39-1.4 phase gate: a work item with no record is not gated; cap per work item); ST-49 (project at reading); ST-45 wireframe 01a, 01b, 03a.
- Code read at `368db29`: `crates/agents/src/{session,launcher,reply,report,chantier,refusal}.rs`; `crates/cli/src/wiring/{agents,agents_session,agents_chantier,agents_reply,arbitre_project}.rs`; `crates/core/src/module.rs` (a module's store view is bound to its namespace); `crates/web/ui/src/{App,store,model,greyed,projects}.ts(x)`, `screens/{Project,Sessions,Overview}.tsx`.
- Rule ids are `RG-ST50-n.m`; the frame words are `session`, `role`, `work item` (code: `chantier`).
- Status: DRAFT v1 (phases 1 to 4 written; phase 5 pending). Phase 2 applied by hand: the `specificateur` skill returned instructions only; its format and the invariant/property rule were followed.
- **ST-38b dependence**: every rule below that says "ST-38b" refers to the behaviour of that story as written in its specs; it is read from the branch until merged.

## Glossary

| Term | Definition |
|---|---|
| orchestrator | A started session whose record has `orchestrates = <project>` (non-empty). Role word `orchestrator` (`ROLE`). |
| project (here) | The name the pilot declared (ST-41, ST-49), 1 to `PROJECT_MAX` (64) characters, no control character, trimmed. Used as a label: the agents module cannot read project records (namespace), see `arbitrations.md` A-3. |
| orchestrator work item | The pseudo work item `orch-<12 hex of sha256(project)>` (`chantier_of`). It has **no** `agents/chantier` record: never gated, never ended. |
| say | `agents.orchestrator.say`: the orchestrator's one write, a thread message and/or its activity line. |
| doing | The orchestrator's own one-line statement of what it does now, ≤ `DOING_MAX` (140) characters; fields `doing`, `doing_at` (ms) of its session record. |
| thread | The pilot's messages to the orchestrator (ST-38b push records with origin `pilot`) and the orchestrator's messages (`agents/chat/<id>`), merged by time at reading. |
| `SAY_MAX` | 4000 characters. `THREAD_DEFAULT` 50, `THREAD_MAX` 200 messages. |

## Specifications by user story

### SPEC-US-1 : One orchestrator per project
**Ref:** US-1, RG-26.5 (cap), RG-32.2 (phase gate), RG-25.6.

**RG-ST50-1.1 : Designation** `@Invariant`
- **AC:** AC-1.1. **Expression:** `agents.orchestrator.start {project, repo}` is `pilot_only` (absent from the CLI and the tool server for a session; INV-ST50-1). Checks, first failure wins: (1) `project` valid (`project_invalid`); (2) the launcher can launch and the sandbox rules hold (as a launch: `check_start`, `sandbox_unsupported`); (3) the repository head is readable (`copy_failed`, as a launch); (4) under the launch lock, RG-ST50-1.2. The session is then created exactly as a launch (RG-ST50-1.4) with `role = orchestrator`, `chantier = chantier_of(project)` and the new record field `orchestrates = project`. `orchestrates` is written by this action only. The plain `agents.session.launch` refuses `role = orchestrator` with `use_orchestrator_start` (no session is created, nothing is read from the role table).
- **Output:** `{result: started, session, project, chantier, copy, branch, tool_ref, sandbox, memory}` (the launch output plus `project`).

**RG-ST50-1.2 : At most one** `@Invariant`
- **AC:** AC-1.2. **Expression:** under the launch lock, if some session record has `orchestrates = project` and is not `released` (ST-39), whatever its state, the start is refused: `orchestrator_exists`, message naming the session id and its `state_now`. A `released` one does not count. Two starts racing leave one session.
- **Why a stopped one counts:** a message to it wakes it (ST-38b, RG-ST38b-3.5); starting another would split the thread.

**RG-ST50-1.3 : Outside the cap and the cycle** `@Invariant`
- **AC:** AC-1.3. **Expression:** the start does not call `launch_gate` (so no `agents/chantier` record is created, no phase role check) and does not apply `check_cap`; the one-per-project rule (1.2) replaces the cap. Its work item name is its own (`chantier_of`), so no other work item's live count includes it. A message to it (ST-38b `send`) and a wake obey the stored-record gates of ST-38b: with no `agents/chantier` record they are not phase-gated, and the cap counts the sessions of its own pseudo work item (one). A launch of another role under the name `chantier_of(project)` is not prevented (not needed: a pilot error, not a threat).
- **Stated limit:** if a future story gives every work item a record at creation, the exemption must be re-checked (`docs/decisions/ST-50-orchestrator.md`).

**RG-ST50-1.4 : Same start as a session** `@Invariant`
- **AC:** AC-1.4. **Expression:** the copy of `repo` at its head, the private files, the token, the sandbox choice (ST-38b: input, else the pilot's default), `model` and `effort` from the declaration of the role `orchestrator` (ST-38b: undeclared = tool default and the alert `role undeclared`), the memory capability line, and `parent` empty. The first instruction is `prompt(project)`: pure, starts with `You are the orchestrator of the project <project>` (the name with control characters removed), says in a few lines that the pilot's messages arrive as `OpenArbitre: message from the pilot: …`, that it answers and states what it is doing with `agents.orchestrator.say`, that it asks the pilot through gestures and never merges or authorizes, and ends with the memory line a launch adds. At most 1000 characters; never starts with `-`.

#### Case matrix: US-1

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 1 | Start | Nominal | start acme, repo r1 | none | session `s-…`, role orchestrator, `orchestrates = acme`, chantier `orch-<12 hex>`, no `agents/chantier` record | 1.1, 1.3 |
| 2 | Second start, first live | Error | start acme | one `active` | `orchestrator_exists` naming it and `active`; nothing created | 1.2 |
| 3 | Second start, first stopped | Error | start acme | one `stopped` | `orchestrator_exists` (stopped); no new session | 1.2 |
| 4 | First released | Nominal | start acme | one `released` | a new session | 1.2 |
| 5 | Another project | Nominal | start beta | acme has one | accepted | 1.2 |
| 6 | Two starts at once | Edge | two calls | none | one wins, one `orchestrator_exists` | 1.2 |
| 7 | A session calls start | Error | session catalogue | — | action not offered (`pilot_only`) | 1.1 |
| 8 | Plain launch with the role | Error | `launch` role orchestrator | — | `use_orchestrator_start`, no record | 1.1 |
| 9 | Project name | Edge | `""`, 64 characters, 65 characters, `a\u0007b` | — | refused, accepted, refused, refused (`project_invalid`) | 1.1 |
| 10 | No phase, no cap | Edge | start | a story at `N_sessions` live; a record whose phase has no `orchestrator` role | accepted; no `phase_role_refused`, no `session_cap_reached` | 1.3 |
| 11 | Other work items unaffected | Nominal | start, then launch a story session | story at `N - 1` live | the orchestrator is not in the story's count: accepted | 1.3 |
| 12 | Role declared | Nominal | start | role declared `sonnet, high` | spec `model sonnet`, `effort high` | 1.4 |
| 13 | Role undeclared | Edge | start | no declaration | tool default, alert `role undeclared`, accepted | 1.4 |
| 14 | Prompt | Nominal | `prompt("acme")` | — | literal text; ≤ 1000 characters; not starting with `-`; control characters of the name removed | 1.4 |
| 15 | Untrusted repository | Error | start | tool refuses | `repo_not_trusted`; no record, no copy (launch's undo) | 1.4 |
| 16 | Launcher cannot launch | Error | start | no `Launch` | refused as a launch | 1.1 |

### SPEC-US-2 : What it does now, in one line
**Ref:** US-2, RG-26.5, RG-21.8.

**RG-ST50-2.1 : The list** `@Invariant`
- **AC:** AC-2.1, AC-2.3. **Expression:** `agents.orchestrator.list` is open and read-only. One row per session with `orchestrates` non-empty and not `released`, sorted by project then session id: `{project, session, state, doing, doing_age_secs, pending_messages, alert, role_gap}`. `state` is `state_now` (the words of `session list`, ST-38a). `alert` is the last alert text of the session record (as `session list`). `role_gap` is `yes` or `no` (ST-38b `gap`, so the line shows a wrong model). `pending_messages` is the number of push records of origin `pilot`, state `pending`, whose `session` is this one (ST-38b layout; zero when the launcher has no push capability). A project with no such session has no row (the screens offer the start).

**RG-ST50-2.2 : The activity line is the orchestrator's** `@Invariant`
- **AC:** AC-2.2. **Expression:** `doing` and `doing_at` are written by `say` (RG-ST50-3.2) on the caller's own record and by nothing else (no poll, no start). `list` returns `doing` only when `state` is live (`State::live`: not stopped, not found) **and** the stored `doing` is non-empty, else the empty string; `doing_age_secs = (now - doing_at) / 1000`, absent when `doing` is empty. A stopped session keeps the stored value untouched (it shows again when the session lives and says nothing new: the age tells how old it is).

#### Case matrix: US-2

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 17 | Row | Nominal | list | acme orchestrator `active`, doing "reviewing ST-39", 120 s ago | one row with `state active`, `doing`, `doing_age_secs 120`, `pending_messages 0` | 2.1, 2.2 |
| 18 | Stopped | Edge | list | `stopped`, stored doing | `doing` empty, no age | 2.2 |
| 19 | Never said | Edge | list | `active`, no doing | `doing` empty, no age | 2.2 |
| 20 | Pending messages | Nominal | list | two pilot pushes `pending`, one `delivered`, one `pending` to another session | `pending_messages 2` | 2.1 |
| 21 | Released and none | Edge | list | a released orchestrator; project beta without | no row for either | 2.1 |
| 22 | Order | Nominal | list | projects `b`, `a` | rows `a`, `b` | 2.1 |
| 23 | Aged state | Edge | list | stored `active`, last good read older than `a_session_ms` | `state unknown`; `doing` still returned (`unknown` counts as live) | 2.1, 2.2 |
| 24 | Gap | Edge | list | assigned `sonnet`, effective `claude-opus-5-1` | `role_gap yes` | 2.1 |
| 25 | No push capability | Edge | list | launcher without `SendReply` | `pending_messages 0` | 2.1 |

### SPEC-US-3 : A thread with the orchestrator
**Ref:** US-3, RG-25.6, RG-25.12 (ST-38b A-1), RG-ST38b-3.3 to 3.6.

**RG-ST50-3.1 : The pilot's side is ST-38b's** `@Invariant`
- **AC:** AC-3.1, AC-3.5. **Expression:** the pilot writes with `agents.session.send {id, text}` (ST-38b, `pilot_only`) where `id` is the orchestrator session of the row. Nothing new is written for the pilot's message: the push record is the message (`text`, `created_at`, `state`, `attempts`, `error`, `session`, `origin = pilot`). The delivery rules (idle or stopped only, the checks, the tries, the alerts after 10 minutes) are ST-38b's and unchanged.

**RG-ST50-3.2 : Say** `@Invariant` (refines RG-25.6: the session writes to the pilot, not to another session)
- **AC:** AC-3.2. **Expression:** `agents.orchestrator.say {text?, doing?}` is open (offered to sessions). The caller must be a **proven session** whose record has `orchestrates` non-empty: otherwise `not_orchestrator` (the pilot, an unproven caller, any other session). At least one of `text`, `doing` (`say_empty`). `text`: 1 to `SAY_MAX` characters after control stripping (newlines and tabs kept), else `say_invalid`. `doing`: 1 to `DOING_MAX` characters after control stripping and collapsing every whitespace run to one space, else `doing_invalid`. One atomic write: with `text`, the record `agents/chat/m-<13-digit ms>-<6 hex>` (`project`, `session`, `text`, `at`); with `doing`, the fields `doing`, `doing_at` of the caller's own session record. The project is the caller's own `orchestrates`, never an input. Output: `{message, doing}` (`message` = the new id or empty). No lock is needed (new record, own fields).
- **Stated limit:** no rate limit and no size cap on the number of messages (a session is semi-trusted; the whole category is read, `ponytail:` upgrade path in `03_archi.md`).

**RG-ST50-3.3 : Thread** `@Invariant`
- **AC:** AC-3.3, AC-3.4. **Expression:** `agents.orchestrator.thread {project, limit?}` is open and refused to a **proven session** (`thread_forbidden`; the pilot, the interface and an unproven CLI caller read). `limit` is 1 to `THREAD_MAX` (default `THREAD_DEFAULT`, else `limit_invalid`). The rows are the last `limit` messages of two sources, merged and sorted by `(at, id)` ascending:
  - pilot rows: push records with origin `pilot` whose `session` has `orchestrates = project` (released sessions included, so a restarted orchestrator keeps the thread); `at = created_at`; fields `{from: pilot, text, state, attempts, error, waiting_on}` where `state` is the push state (`pending`, `delivered`, `failed`, `skipped`) and `waiting_on` is the session's `state_now` word while the push is `pending`, else empty;
  - orchestrator rows: `agents/chat` records with `project`; `{from: orchestrator, text, session}`; `state`, `attempts`, `error`, `waiting_on` empty.
  An unknown project gives an empty list (not an error: the project may have no orchestrator yet). The action never writes.
- **Order:** deterministic: equal `at` sorts by id, the pilot's push before the orchestrator's message when the ids tie on time.

**RG-ST50-3.4 : Kept** `@Property`
- **AC:** AC-3.3. **State required:** the store file. **Simulator:** process dropped and rebuilt on the same store; orchestrator stopped, woken by a push, then another start after a release. **Expression:** after any of these, `thread` returns the same rows as before for the messages already there, plus the new ones; no step deletes or rewrites an `agents/chat` record or a push of the thread.

**RG-ST50-3.5 : Waiting is shown, not hidden** `@Invariant`
- **AC:** AC-3.5. **Expression:** a pilot row in state `pending` carries `waiting_on` = the orchestrator's `state_now` word (`active`, `waiting_permission`, `unknown`, `not_found` explain a wait; `inactive` and `stopped` mean it is being delivered by the next tick, the push's `error` carries a refused check's id). The interface turns these into plain words; the server states them.

#### Case matrix: US-3

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 26 | Say text | Nominal | say text "Plan ready" | orchestrator of acme, proven | record `agents/chat/m-…` with `project acme`, session id, text; `doing` untouched | 3.2 |
| 27 | Say doing | Nominal | say doing "reviewing ST-39" | same | session fields `doing`, `doing_at`; no chat record | 3.2 |
| 28 | Say both | Nominal | text and doing | same | both, one apply (a failing apply writes neither) | 3.2 |
| 29 | Say nothing | Error | `{}` | same | `say_empty` | 3.2 |
| 30 | Text bounds | Edge | 0, 1, 4000, 4001 characters | same | `say_invalid`, accepted, accepted, `say_invalid` | 3.2 |
| 31 | Doing bounds and whitespace | Edge | 140, 141 characters; `"a\n  b"` | same | accepted, `doing_invalid`; stored `a b` | 3.2 |
| 32 | Control characters | Edge | text `a\u0007b\nc` | same | stored `ab\nc` | 3.2 |
| 33 | Not the orchestrator | Error | say by a story session; by the pilot; unproven | — | `not_orchestrator`, nothing written | 3.2 |
| 34 | Wrong claim | Error | token of session A, claim of B | — | `identity_mismatch` (existing) | 3.2 |
| 35 | Project is the caller's | Edge | orchestrators of acme and beta | each says | each message carries its own project | 3.2 |
| 36 | Thread | Nominal | thread acme | pilot push t=1, say t=2, pilot push t=3 | three rows in that order, `from` pilot, orchestrator, pilot | 3.3 |
| 37 | Delivery state | Nominal | thread | push `pending` to an `active` session; push `delivered` | `state pending`, `waiting_on active`; `delivered`, `waiting_on` empty | 3.3, 3.5 |
| 38 | Failed | Edge | thread | push `failed`, 5 attempts, error text | row with `failed`, `attempts 5`, the error | 3.3 |
| 39 | Limit | Edge | thread limit 2; 0; 201; absent | 5 messages | the last two oldest first; `limit_invalid`; `limit_invalid`; five (default 50) | 3.3 |
| 40 | Other project and other session | Edge | thread acme | pushes to a story session, a beta orchestrator, an acme orchestrator | only the acme orchestrator's | 3.3 |
| 41 | Released then restarted | Nominal | thread | old orchestrator released, new started | rows of both sessions | 3.3 |
| 42 | A session reads | Error | thread by a proven session | — | `thread_forbidden` | 3.3 |
| 43 | Unknown project | Edge | thread nobody | — | empty list | 3.3 |
| 44 | Tie on time | Edge | push and message at the same ms | — | the push first, then by id | 3.3 |
| 45 | Restart and wake | Property | rebuild; stop; push wakes | thread of 6 | same six rows plus the new | 3.4 |
| 46 | Pilot sends | Nominal | `session.send` to the orchestrator | stopped | push `pending` with origin pilot; the thread shows it; the tick wakes it (ST-38b) | 3.1 |
| 47 | Send to a working orchestrator | Edge | `session.send` | `active` | `pending`, `waiting_on active`, tool not stopped (ST-38b) | 3.1, 3.5 |
| 48 | Send without capability | Error | `session.send` | launcher without push | `launcher_cannot_push` (ST-38b); the screen shows it | 3.1 |

### SPEC-US-4 : The screens
**Ref:** US-4, ST-45 `completion` (keyboard, greyed with a story, nothing derived by the client), wireframe 01a, 01b, 03a.

**RG-ST50-4.1 : Project home orchestrator line (01b section 1)** `@Invariant`
- **AC:** AC-4.1, AC-4.4. **Expression:** with a row from `agents.orchestrator.list` for the project: a status dot and the label of `state` (the session words of ST-45 `STATE`), then `doing` when present with its age when over two minutes (`2 h ago` form), `N message(s) not received yet` when `pending_messages > 0`, the alert when present, a warning when `role_gap = yes`. "Talk to it" is a button (`aria-expanded`) that unfolds the thread. Without a row: "No orchestrator for this project" and a **Start it** button calling `agents.orchestrator.start {project, repo}` with the first repository of the project (`arbitre.project.list`); disabled with its reason when the project has no repository or the catalogue lacks the action. A start refusal is shown in words with its id.

**RG-ST50-4.2 : The chat** `@Invariant`
- **AC:** AC-3.1, AC-4.1. **Expression:** the unfolded panel shows the rows of `agents.orchestrator.thread {project}` oldest first, the pilot's on one side, the orchestrator's on the other, each with its time; a pilot row also shows its delivery in words: pending with `waiting_on` `active` → "Waiting: the orchestrator is working"; `waiting_on` `waiting_permission` → "Waiting: it needs your permission (see its request)"; `unknown` or `not_found` → "Waiting: the session is not reachable"; `pending` otherwise → "Sending"; `delivered` → "Delivered"; `failed` → "Not delivered after N tries" with the error; `skipped` is never a pilot row. A text box and **Send** (Ctrl or Cmd with Enter sends) call `agents.session.send {id, text}` with the orchestrator's session id; the box empties on success, keeps its text with the refusal in words otherwise. The thread is re-read at each store generation (the existing long poll), so an answer and a delivery change appear without a click. With no `agents.session.send` in the catalogue the box is greyed with the story that makes it real.

**RG-ST50-4.3 : Sessions of the project (01b section 2)** `@Invariant`
- **AC:** AC-4.1. **Expression:** the project's sessions are ordered: the orchestrator (`orchestrates` = the project), then the sessions whose `parent` is the orchestrator's id, then the others, each group by the order of `session list`. The orchestrator row says "orchestrator". The grouping uses fields the server states (`orchestrates`, `parent` in `session list`); the client does not infer parents.

**RG-ST50-4.4 : Overview cards (01a section 3)** `@Invariant`
- **AC:** AC-4.2. **Expression:** a project card shows the same line (state label, `doing`, pending count) from one `agents.orchestrator.list` read shared by all cards; a project without row shows nothing (no placeholder per card).

**RG-ST50-4.5 : Message box on the Sessions screen (03a)** `@Invariant`
- **AC:** AC-4.3. **Expression:** each session row has a **Message** toggle opening a one-line box and the delivery rows of that session from `agents.push.list {session}` (ST-38b: for the pilot, text included); Send calls `agents.session.send`. The **Terminal** part stays greyed with ST-51 (the `messages` entry of `greyed.ts` becomes `terminal`); the greyed `orchestrator` entry is removed. `answerText` stays greyed (out of scope).

#### Case matrix: US-4 (interface; pure mappers tested by `node --test`, screens by the committed build)

| # | Case | Type | Input | Expected | Rule |
|---|------|------|-------|----------|------|
| 49 | Line text | Nominal | row `active`, doing, age 90 s | label "Working", doing, no age | 4.1 |
| 50 | Age shown | Edge | age 7200 s | "2 h ago" | 4.1 |
| 51 | Pending | Edge | `pending_messages 2` | "2 messages not received yet"; 1 gives the singular | 4.1 |
| 52 | No orchestrator | Nominal | no row | "No orchestrator for this project" and Start it | 4.1 |
| 53 | No repository | Edge | project with zero repos | Start disabled with the reason | 4.1 |
| 54 | Action missing | Edge | catalogue without the action | greyed with the story, nothing fetched | 4.1, 4.2 |
| 55 | Delivery words | Nominal | each of `pending`+`active`, `pending`+`waiting_permission`, `pending`+`unknown`, `pending`+`inactive`, `delivered`, `failed` | the six literal sentences above | 4.2 |
| 56 | Send | Nominal | text, Ctrl+Enter | one `session.send` with the orchestrator id; box emptied | 4.2 |
| 57 | Refusal kept | Error | `launcher_cannot_push` | text kept, refusal shown in words | 4.2 |
| 58 | Order | Nominal | sessions: story A, orchestrator, child of it, story B | orchestrator, child, A, B | 4.3 |
| 59 | Card | Nominal | rows for acme only | acme card has the line; beta card none | 4.4 |
| 60 | Sessions message box | Nominal | Message on a row | one box; `push list` rows of that session | 4.5 |
| 61 | Greyed entries | Nominal | `greyed.ts` | no `orchestrator` entry; `terminal` entry with ST-51; `answerText` unchanged | 4.5 |
| 62 | Keyboard | Nominal | Tab, Enter on Talk to it, Send | reachable, toggles, sends | 4.1, 4.2 |

## Invariants and properties

| Id | Statement | Source |
|---|---|---|
| INV-ST50-1 | Only the pilot starts an orchestrator (`pilot_only`, absent from sessions' catalogue); no plain launch can take the role | RG-ST50-1.1 |
| INV-ST50-2 | A project has at most one non-released orchestrator session, under concurrent starts | RG-ST50-1.2 |
| INV-ST50-3 | An orchestrator start creates no work item record and is not counted by or against any work item's cap or phase gate | RG-ST50-1.3 |
| INV-ST50-4 | Only the orchestrator of project P, proven, writes the thread and the activity line of P; the project is never an input of `say` | RG-ST50-3.2 |
| INV-ST50-5 | No session reads the thread | RG-ST50-3.3 |
| INV-ST50-6 | A stopped session never shows a stale activity | RG-ST50-2.2 |
| INV-ST50-7 | The thread of P holds exactly the pilot's pushes to and the messages of the orchestrators of P, in `(at, id)` order, at most `limit` | RG-ST50-3.3 |
| PROP-ST50-1 | The thread and the activity line survive a restart, a stop and wake, and a release followed by a new start; no step edits or deletes a message | RG-ST50-3.4 |
| PROP-ST50-2 | The client derives no state: every word on the line and every delivery sentence is a function of fields the server returned | RG-ST50-4.1, 4.2 |

## Error ids added (refusals, add-only)
`project_invalid`, `orchestrator_exists`, `use_orchestrator_start`, `not_orchestrator`, `say_empty`, `say_invalid`, `doing_invalid`, `thread_forbidden`, `limit_invalid`. Reused: `repo_not_trusted`, `copy_failed`, `launch_failed`, `sandbox_unsupported`, `identity_mismatch`, `launcher_cannot_push`, `role_invalid`.

## Actions added
Open: `agents.orchestrator.list`, `agents.orchestrator.say` (effective only for the orchestrator), `agents.orchestrator.thread` (refused to a session). `pilot_only`: `agents.orchestrator.start`. Changed (add-only): `agents.session.list` rows gain `orchestrates`; `agents.session.launch` refuses the role `orchestrator`. Records: `agents/chat/<id>` (new); session fields `orchestrates`, `doing`, `doing_at` (add-only).
