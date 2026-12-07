# Functional specifications: ST-71, My agent: the cross-project chat

## Traceability
- Source: `01_story.md` (this folder); ST-50 specs (RG-ST50-1.1 to 1.6, 3.2, 3.3: start, one per label, `say`, `thread`, `retire`); ST-55 specs (`.ctdd/stories/ST-55/02_specs.md` RG-ST55-2.1, the read rule, lines 20 to 25; INV-ST55-1); ST-38b (`agents.session.send`, push records); frame `.ctdd/cadre/02_specs.md` RG-26.7, AC-10.5; ST-45 wireframe 01a.
- Code read at `8b3341d`: `crates/memory/src/reach.rs` (13 to 34), `crates/cli/src/wiring/arbitre_memory.rs` (`session` 332 to 345, `project_of` 380 to 450, `freshness` 551, `trace_action` 824 to 850, `project_list` 853 to 870), `crates/cli/src/wiring/agents_session.rs` (`Proven` 421 to 438, `launch_orchestrator` 581 to 596, `reserve` 690 to 745), `crates/cli/src/wiring/agents_orchestrator.rs` (`orchestrator_of` 158 to 164, `thread` 290 to 367, `say` 371 to 404), `crates/cli/src/wiring/agents_wake.rs` (`session_send` 502 to 539, `new_push` 856), `crates/agents/src/orchestrator.rs`, `crates/memory/src/ops.rs` (`set_project` 107 to 123), `crates/web/ui/src/{orchestrator.ts,screens/Orchestrator.tsx,screens/Overview.tsx,screens/Knowledge.tsx,greyed.ts}`.
- Rule ids are `RG-ST71-n.m`. Words on screen: `jargon.md` (Knowledge, Global, orchestrator, session).
- Status: DRAFT v1 (phase 5 follows, `05_da_review.md`). Phase 2 applied by hand: the `specificateur` skill was not run as a separate pass; the format and the invariant/property rule were followed.

## Glossary

| Term | Definition |
|---|---|
| my agent | The orchestrator session whose record has `orchestrates = MY_AGENT`. Started by the pilot with `agents.orchestrator.start {project: "my:agent", repo}` (ST-50, unchanged action). |
| `MY_AGENT` | The reserved label `my:agent`. A declared project cannot carry it: `set_project` refuses a name with `:` (`crates/memory/src/ops.rs:115`). |
| reads everywhere | The memory reach of my agent: any one scope per call, read only (RG-ST71-2.1). |
| cite | A reference `<id>@<scope>` to a memory note, split at the first `@`. `scope` is a declared project name, `global:employer` or `global:personal`. |
| relay | One proposed message for one project's orchestrator, attached to a chat message of my agent: `relay_project`, `relay_text`. Sent only by `agents.orchestrator.pass`. |
| pass | `agents.orchestrator.pass {message}`, `pilot_only`: queues the relay as a pilot push to the project's orchestrator, once. |
| `CITES_MAX` | 5. `RELAY_MAX` 900 characters (the push body is cut at 1000, `MSG_MAX`, and the text gains the prefix `via my agent: `). `CITE_ID_MAX` 128. |

## Specifications by user story

### SPEC-US-1 : One agent that belongs to no project
**Ref:** US-1, ST-50 RG-ST50-1.1 to 1.6.

**RG-ST71-1.1 : Designation is ST-50's, with a reserved label** `@Invariant`
- **AC:** AC-1.1, AC-1.2. **Expression:** my agent is started by the existing `agents.orchestrator.start {project, repo}` with `project = MY_AGENT`: `validate_project` accepts it (1 to 64 characters, no control character); nothing else changes: `pilot_only`, one non-released session per label (`check_unique`), pseudo work item `chantier_of(MY_AGENT)` with no `agents/chantier` record, no phase gate, no cap, `orchestrates` written by the start only, deposit of scope `merge` refused for it (`orchestrator_no_merge`), retire by `agents.orchestrator.retire {project: "my:agent"}`. No new start action. `repo` is any repository the launcher can copy (A-3); it need not belong to a declared project.
- **Why a label and not a flag:** `orchestrates` already says "this session is the pilot-designated session of X" and is written by one pilot action (ST-50 decision 1); a second designation field would be a second place to forge.

**RG-ST71-1.2 : The first instruction** `@Invariant`
- **AC:** AC-1.3. **Expression:** `orchestrator::prompt(project)` returns the my agent text when `project == MY_AGENT`, else ST-50's text unchanged. The my agent text: starts `You are the pilot's agent: you belong to no project`; says the pilot's messages arrive as `OpenArbitre: message from the pilot: ...`; says to read the memory one scope at a time (`arbitre.memory.project.list`, then search or read with `project` set to a name, `global:employer` or `global:personal`), to answer with `agents.orchestrator.say` (`text`, `doing`, `cites` as `<id>@<scope>`, and at most one `relay_project` with `relay_text`), that a relay is only a proposal the pilot passes, that it asks decisions through gestures and never merges or authorizes, that it writes no note. At most 1000 characters; never starts with `-`; control characters of the label are not in it (the label is a constant).

#### Case matrix: US-1

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 1 | Start | Nominal | start `my:agent`, repo r1 | none | session with `orchestrates = my:agent`, role orchestrator, no `agents/chantier` record, memory tools | 1.1 |
| 2 | Second start | Error | start `my:agent` | one `active`; one `stopped` | `orchestrator_exists` naming it, both times | 1.1 |
| 3 | Start after retire | Nominal | retire, start | one `released` | accepted, new session; the thread shows both | 1.1 |
| 4 | A story at its cap | Edge | start | a work item at `N_sessions` | accepted | 1.1 |
| 5 | No merge | Error | deposit scope `merge` by proven my agent | — | `orchestrator_no_merge`, nothing stored | 1.1 |
| 6 | Repository outside any project | Edge | start with a repo no project declares | — | accepted | 1.1 |
| 7 | Label cannot be a project | Error | `arbitre.memory.project.set name=my:agent` | — | refused (`memory_invalid`), as today | 1.1 |
| 8 | Prompt | Nominal | `prompt("my:agent")`; `prompt("acme")` | — | the literal my agent text, 1000 characters at most **and not cut** (it ends with its last sentence, which holds the never-merge rule; `prompt` truncates at `PROMPT_MAX`), not starting with `-`; the second equals ST-50's text byte for byte | 1.2 |

### SPEC-US-2 : It reads every project's knowledge, and writes none
**Ref:** US-2, RG-ST55-2.1, INV-ST55-1, RG-26.7, AC-10.5.

**RG-ST71-2.1 : The read rule, and its one amendment** `@Invariant`
- **AC:** AC-2.1 to AC-2.4. **State of the rule today** (ST-55): `reach::allowed(bound, requested, access)` (`crates/memory/src/reach.rs:15-34`): with no bound scope everything is allowed; with a bound scope `own`, the request passes only if `requested == own`, or `access == Read` and `requested == global(own.environment)` (line 23); else `memory_scope_forbidden`. `project_of` (`arbitre_memory.rs:384-449`) makes a caller *bound* when `session(env)` returns a proven session (`332-345`), derives `own` from the session's repository (`391-406`, `memory_no_project` when none) and calls `allowed` (`445-449`). The ST-55 specs say the same (RG-ST55-2.1, `02_specs.md:22`): a bound caller reads its project and its environment's global scope and writes only its project; "any other caller (the pilot's interface, the pilot's agent, an unproven CLI) reaches any project scope and the global scope of either environment, one scope per call".
- **Gap found:** the rule names "the pilot's agent" among the unrestricted callers, but nothing makes a session the pilot's agent: every launched, proven session is bound (`reach.rs:13-14`; decision `ST-55-global-memory.md`: "AC-10.5 is enforced on the callers OpenArbitre can identify"). A my agent started as a session would therefore read its own repository's project and the global scope only, and `memory_no_project` if its repository is in no project.
- **Amendment (arbitration A-1, recommended):** one more class of caller. `Proven` gains `reads_all: bool`, true exactly when the proven session's record has `orchestrates = MY_AGENT` and is not `released` (a released session's token must not keep reading: its copy, with the token, is kept by retire, ST-50 RG-ST50-1.6). For a caller with `reads_all`: (1) `project_of` does not derive an own project (no `memory_no_project`) and resolves names exactly as for an unbound caller (a project name, `global:employer`, `global:personal`; one scope per call; `memory_scope_required` and `memory_project_unknown` as today; plain `global` is `memory_invalid`); (2) then `reach::everywhere(requested, access)`: `Read` is allowed for every scope; `Write` is refused with `memory_scope_forbidden`, message "my agent reads every scope and writes none". `access` is the one every action already passes to `project_of`: `Write` for assert, classify, vocabulary and question actions (`arbitre_memory_vocab.rs:428,457,471`; `arbitre_memory.rs:637,679`) and for withdraw, restore and withdraw-edge (`trace_action`, `827`, taken because `session(env)` is `Some`); `Read` for search and read (`695`, `814`). (3) `arbitre.memory.project.list` returns every declared project to it (`project_list`, `853-870`, today narrows a bound session to its own). (4) The actions that take no scope (`vocabulary.set`, `.vocabulary.remove`, `.answer`, `.seen`, `question.list`, `question.show`) are `pilot_only` (`arbitre_memory_vocab.rs:706-722`, test `the_action_lists_name_exactly_the_pilot_only_ones`): `check_pilot` refuses them to the CLI and the tool server (`main.rs:115`, `mcp/call.rs:109`), so a session never reaches them; nothing to guard.
- **Stated limit (R-10, decided 2026-12-07, A-1)**: my agent's token file is readable by any process of the same OS user (ST-38a); with this amendment that token reads every project and both globals, so the employer and personal partitions meet for it. The token boundary is not changed here; the decision record states it and what the sandbox check found.
- **Unchanged, exactly:** a proven session without `reads_all` is bound as today (own project read and write, global of its environment read, nothing else, INV-ST55-1); the unbound caller; one scope per call and no mixing in a result; the employer and personal partitions (`Scope` equality); `memory_scope_forbidden` as the one refusal id; the two by-id write paths scoped by `ops::in_scope`.
- **Not changed:** `freshness` already reads a note's files in the caller's copy only when `same_dir(me.repo, repo)`, else at the default branch (`arbitre_memory.rs:561-564`): nothing to do for my agent. `arbitre.project.list` (`arbitre_project.rs:155`) still narrows a bound session to its own project: my agent does not read requests or sessions of other projects (out of scope).

**RG-ST71-2.3 : My agent launches nothing** `@Invariant`
- **AC:** AC-2.2. **Expression:** `agents.session.launch` is open to every proven session and takes any `repo` (`agents_session.rs` `session_launch`; ST-50 spec 1.3: the caller gives only `parent` and the sandbox). A child of my agent launched on a repository of project B is a proven session bound to B: it reads and **writes** B's memory, so "my agent writes none" would hold for its own token only. `session_launch` refuses a proven caller with `orchestrates = MY_AGENT` (not released) with `my_agent_no_launch`, nothing created. Other sessions are unchanged (stated gap: any story session already launches anywhere, ST-38a/38b). Arbitration A-5.

**RG-ST71-2.2 : The reach is a pure function** `@Invariant`
- **AC:** AC-2.2. **Expression:** `reach::everywhere(requested: &Scope, access) -> Result<(), ActionError>`: `Ok` for `Read`, `memory_scope_forbidden` for `Write`, whatever `requested`. No store, no caller. `allowed` keeps its signature and behaviour.

#### Case matrix: US-2

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 9 | Read any project | Nominal | proven my agent: search `project A`, then `project B` | projects A (employer), B (employer) | each answered with its own notes only | 2.1 |
| 10 | Read both globals | Nominal | search `global:employer`, `global:personal` | notes in each | each answered; no note of one in the other | 2.1 |
| 11 | Other environment's project | Nominal | search project P (personal) | P declared personal | answered (ST-55 rule for the pilot's agent) | 2.1 |
| 12 | Write refused | Error | assert, classify, answer a question in project A and in `global:employer` | — | `memory_scope_forbidden`, nothing written | 2.1 |
| 13 | Withdraw refused | Error | `withdraw`, `restore`, `withdraw-edge` of a note of A | — | `memory_scope_forbidden`, note unchanged | 2.1 |
| 14 | No scope named | Error | search without `project`; `project: global` | — | `memory_scope_required` listing the scopes; `memory_invalid` | 2.1 |
| 15 | Unknown project | Error | search `project: nope` | — | `memory_project_unknown` | 2.1 |
| 16 | List projects | Nominal | `arbitre.memory.project.list` | A, B declared | both rows | 2.1 |
| 17 | Repository in no project | Edge | search A | my agent's repo is in no declared project | answered, no `memory_no_project` | 2.1 |
| 18 | Story session unchanged | Error | proven story session of A: search B; search `global:personal`; list projects | A, B employer | `memory_scope_forbidden` twice; the list holds A only | 2.1 |
| 19 | Orchestrator unchanged | Error | proven orchestrator of project A (not my agent): search B | — | `memory_scope_forbidden` | 2.1 |
| 20 | Released my agent | Error | retire my agent, then call with its token | released | bound as a plain session (own repo project or `memory_no_project`), never everywhere: search B refused | 2.1 |
| 21 | Wrong token | Error | token of another session, claim `my agent` | — | `identity_mismatch` (existing) | 2.1 |
| 22 | Pure reach | Property | `everywhere` over scopes and both accesses | — | `Read`: ok for all; `Write`: `memory_scope_forbidden` for all | 2.2 |
| 62 | My agent launches | Error | proven my agent: `agents.session.launch` with a repository of project B | — | `my_agent_no_launch`, no record, no copy; the same call by a story session is accepted as today | 2.3 |
| 23 | Unbound unchanged | Edge | no caller: search any scope, assert in any scope | — | accepted (ST-55 row 13) | 2.1 |

### SPEC-US-3 : Answers with cards
**Ref:** US-3, ST-50 RG-ST50-3.2, 3.3.

**RG-ST71-3.1 : Say carries cites** `@Invariant`
- **AC:** AC-3.1. **Expression:** `agents.orchestrator.say` gains the input `cites`, a list of strings `<id>@<scope>`, declared **required** (the catalogue refuses an optional list input, `crates/core/src/catalog.rs:200`; the CLI and tool server fill an absent list with `[]`, `mcp/call.rs`); a non-list is `input_invalid` before dispatch (`conforms`). Allowed to every proven orchestrator (a project orchestrator may cite too: no branch). Validation by a new pure function `validate_cites(cites, has_text)` (`validate_say` keeps its signature), one id `say_invalid` naming the field: `cites` requires `text` (a cite on a `doing`-only call is refused); at most `CITES_MAX` entries; each entry after control stripping splits at its first `@` into a non-empty `id` of at most `CITE_ID_MAX` characters and a non-empty `scope` of at most `PROJECT_MAX` characters, neither containing a control character or a newline; duplicate entries are dropped, the first kept. The chat record gains `cites`: the validated entries joined by `\n`, absent when none. Nothing checks that a note exists or that the scope is declared (the `agents` module cannot read memory, ST-50 archi fact 15); the card says so at reading (RG-ST71-5.2).

**RG-ST71-3.2 : Thread rows carry cites** `@Invariant`
- **AC:** AC-3.1. **Expression:** each row of `agents.orchestrator.thread` gains `cites`, the list of strings as stored (empty for the pilot's rows and for messages without any). Order, merge, `THREAD_LAST` and `thread_forbidden` are ST-50's.

#### Case matrix: US-3

| # | Case | Type | Input | Expected | Rule |
|---|------|------|-------|----------|------|
| 24 | Say with cites | Nominal | text and `cites ["k1@global:employer", "k2@acme"]` | chat record with `cites = "k1@global:employer\nk2@acme"`; thread row `cites` the two strings | 3.1, 3.2 |
| 25 | Cite without text | Error | `doing` and `cites` | `say_invalid`, nothing written | 3.1 |
| 26 | Bounds | Edge | 5 and 6 entries; id of 128 and 129 characters; scope of 64 and 65 | accepted, `say_invalid`, accepted, `say_invalid`, accepted, `say_invalid` | 3.1 |
| 27 | Malformed | Error | `"nobody"`, `"@acme"`, `"k1@"`, `"k\u0007@a"`, `"k1@a\nb"` | `say_invalid` each | 3.1 |
| 28 | `@` in the scope | Edge | `"k1@global:a@b"` | id `k1`, scope `global:a@b` | 3.1 |
| 29 | Duplicates | Edge | the same entry twice | stored once | 3.1 |
| 30 | No cites | Nominal | text only | no `cites` field; thread row `cites` empty | 3.1, 3.2 |
| 31 | Non-orchestrator | Error | `say` with cites by a story session; by the pilot | `not_orchestrator`, nothing written (ST-50) | 3.1 |

### SPEC-US-4 : Pass a message to a project's orchestrator, under the pilot's go
**Ref:** US-4, ST-50 A-7, ST-38b RG-ST38b-3.3.

**RG-ST71-4.1 : Say carries one relay** `@Invariant`
- **AC:** AC-4.1, AC-4.4. **Expression:** `say` gains the optional inputs `relay_project` and `relay_text`. Both or neither (`say_invalid`); a relay requires `text`; validated by a new pure function `validate_relay(project, text, has_text, my_agent)` (`validate_say` keeps its signature); only a my agent caller may set them (a project orchestrator gets `say_invalid`, message "only my agent proposes a relay"); validated by a new pure function `validate_relay(project, text, has_text, my_agent)` (`validate_say` keeps its signature); `relay_project` passes `validate_project` and its returned (trimmed) value is not `MY_AGENT` (`" my:agent"` refused); `relay_text` is one line like `doing` (whitespace runs collapsed, control characters removed), 1 to `RELAY_MAX` characters: the push strips every control character including newlines (`push_text`, `key.rs:59`), so a multi-line text would reach the orchestrator glued and differ from the card. The chat record gains `relay_project` and `relay_text`. `say` writes no push: the proposal is data, it reaches no session.

**RG-ST71-4.2 : Pass** `@Invariant`
- **AC:** AC-4.2, AC-4.3. **Expression:** `agents.orchestrator.pass {message}` is `pilot_only` (absent from the CLI and the tool server for a session; the interface runs it through the Touch ID window, as ST-50 `session.send`). Under the launch lock, checks in order, first failure wins: (1) the chat record `message` exists and has a `relay_project`, else `relay_unknown`; (2) no `agents/relay/<message>` record, else `relay_done` (message names the earlier push); (3) the launcher can push, else `launcher_cannot_push` (ST-38b's refusal); (4) a session with `orchestrates = relay_project` that is not `released` exists, else `orchestrator_unknown`. Then one apply: a push record to that session with origin `pilot`, body `push_text(Pilot { text: "via my agent: " + relay_text }, key)` and state `pending`, written by the same constructor as `agents.session.send` (`new_push`), and the record `agents/relay/<message>` (`push`, `at`). The text is the stored `relay_text`, never an input: what the card showed is what is sent. Output `{result: passed, push, project, session}`. The delivery rules (idle or stopped only, tries, alerts) are ST-38b's and unchanged.
- **Why `pilot_only` and a push of origin `pilot`:** ST-38b made a message to a session `pilot_only` on purpose (it is an instruction to a model session with the pilot's rights, ST-50 A-7); the click on the card is the pilot's act on exactly that text. The orchestrator reads it as a pilot message, marked in its own words, and the project thread shows it as the pilot's row.

**RG-ST71-4.3 : Thread rows carry the relay and its delivery** `@Invariant`
- **AC:** AC-4.3. **Expression:** each row of `thread` gains `relay_project`, `relay_text` (empty when none), `relay_push` (the push id from `agents/relay/<id>`, empty until passed), `relay_state` (the push's state: `pending`, `delivered`, `failed` or `skipped`; empty while not passed or if the push record is gone) and `relay_waiting_on` (the target session's `state_now` word while the push is `pending`, else empty). The words are the interface's (RG-ST71-5.3).

#### Case matrix: US-4

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 32 | Say with relay | Nominal | text, `relay_project acme`, `relay_text "3 points is fine"` | proven my agent | chat record with both; thread row with them, `relay_push` empty; no push written | 4.1, 4.3 |
| 33 | Half a relay | Error | `relay_project` only; `relay_text` only | my agent | `say_invalid` | 4.1 |
| 34 | Relay without text | Error | `doing` and a relay | my agent | `say_invalid` | 4.1 |
| 35 | Not my agent | Error | relay by the orchestrator of acme | — | `say_invalid`, nothing written; by a story session: `not_orchestrator` | 4.1 |
| 36 | Relay bounds | Edge | 899, 900, 901 characters; `relay_project` of 64 and 65 characters; `my:agent` | — | accepted, accepted, `say_invalid`; accepted, `say_invalid`; `say_invalid` | 4.1 |
| 37 | Pass | Nominal | pass the message | acme orchestrator `active` | push to it, origin `pilot`, state `pending`, stored text `OpenArbitre: message from the pilot: via my agent: 3 points is fine [<key>]`; record `agents/relay/<id>`; output `passed` | 4.2 |
| 38 | Delivered | Nominal | tick, then thread | stopped orchestrator, woken | `relay_state delivered`; thread of `acme` shows the pilot row `via my agent: 3 points is fine` | 4.2, 4.3 |
| 39 | Pass twice | Error | pass again | passed, push `delivered`, `failed` or `skipped` | `relay_done`, no second push, also after a failed push (stated: the pilot then writes the text in the box) | 4.2 |
| 40 | Two passes at once | Edge | two calls | not passed | one push, one `relay_done` | 4.2 |
| 41 | Unknown message | Error | `m-nope`; a chat message without relay | — | `relay_unknown`, nothing written | 4.2 |
| 42 | No orchestrator | Error | pass | acme has none; only a `released` one | `orchestrator_unknown`, no relay record (so a later pass works once acme has one) | 4.2 |
| 43 | Cannot push | Error | pass | launcher without push | `launcher_cannot_push`, nothing written | 4.2 |
| 44 | Not a pilot call | Error | session catalogue; the same call from a proven session | — | not offered (`pilot_only`); a call reaching the dispatch is refused as for `start`; nothing written | 4.2 |
| 45 | Text is the stored one | Property | the push body of a passed relay contains `relay_text` verbatim (a text with a newline and a double space is stored collapsed to one line and arrives equal to the card); an extra input `text` is refused `input_invalid` by the front doors (`conforms`) |  | the push carries the stored `relay_text` | 4.2 |
| 46 | Pending words | Edge | thread | push `pending` to an `active` session | `relay_state pending`, `relay_waiting_on active` | 4.3 |
| 47 | Passed from a released my agent | Edge | pass | my agent retired, its message kept | accepted (the message is data) | 4.2 |
| 48 | Relay to a story session's project label | Edge | `relay_project` naming a project with no orchestrator | — | `say` accepts, pass refuses (`orchestrator_unknown`) | 4.1, 4.2 |

### SPEC-US-5 : The panel (US-1, US-3, US-4)
**Ref:** US-1 AC-1.4, US-3, US-4; wireframe 01a item 2; ST-50 RG-ST50-4.1, 4.2 (the interface rules this one extends).

**RG-ST71-5.1 : The My agent panel (01a.2)** `@Invariant`
- **AC:** AC-1.4, AC-1.5. **Expression:** on the overview, a panel with: the title **My agent** and the header sentence of the frame ("Above the project orchestrators. Reads every project's knowledge and the global notes; can pass a message to an orchestrator."); the state line from the row of `agents.orchestrator.list` whose `project` is `MY_AGENT` (state label, `doing` with its age, messages not received, alert, `role_gap` warning: ST-50's `lineOf`); the thread of `agents.orchestrator.thread {project: "my:agent"}` oldest first; the three suggestion chips; the box "Ask across all projects..." and Send (Ctrl or Cmd with Enter), through ST-50's `MessageBox` (`agents.session.send {id: <my agent session>, text}`, A-7: no prompt, the button says why it waits); **Retire** with its confirmation. Without a row: "No agent started" and **Start my agent** with a select of the declared repositories that have an absolute path (default the first), calling `agents.orchestrator.start {project: "my:agent", repo}`; disabled with its reason when the catalogue lacks the action, no repository has an absolute path, or the Touch ID window is closed. The orchestrator list read is the one the cards already use; a row with `project = my:agent` is not a project card. Layout: two columns, My agent left, Projects right, as in the frame; the delivery words say "my agent" where ST-50's say "the orchestrator" (`deliveryWords(r, who)`).
- **Suggestions:** `What should I do first?`, `Can I deploy today?`, and, when at least one project has an orchestrator row, `Tell the <project> orchestrator: ` for the first such project in list order; a chip fills the box and focuses it, it never sends.

**RG-ST71-5.2 : Cards** `@Invariant`
- **AC:** AC-3.1 to AC-3.3. **Expression:** under a message with `cites`, one chip per entry (`<id>@<scope>` split at the first `@`), with an icon for `global:` scopes and one for projects and the scope name. The chip reads the note with `arbitre.memory.read {project: scope, id}` (open route; the interface is an unbound caller) when the thread is shown; while loading the chip shows the scope only; on success its label is the first 60 characters of the note's `statement` and a click (a button, `aria-expanded`) opens the card: the full statement, the kinds, "Last confirmed by" (author and time of each attestation), the scope. On a refusal or a note that is `withdrawn` the chip reads "Note not available" and opens a card saying so. The text on a card is memory's, never the agent's. A malformed entry (no `@`) is shown as "Note not available".

**RG-ST71-5.3 : The relay card** `@Invariant`
- **AC:** AC-4.1 to AC-4.3. **Expression:** under a message with `relay_project`, a card: "Proposed message for the `<project>` orchestrator", the `relay_text` verbatim, and **Pass it** (disabled with its words when the window is closed, the catalogue lacks `agents.orchestrator.pass`, or the project has no orchestrator row in the list; never prompts, as A-7). **Pass it** calls `agents.orchestrator.pass {message: <row id>}` once and the card re-reads. Once `relay_push` is set the button is replaced by the delivery words of `relay_state` and `relay_waiting_on`: `pending` + `active` "Waiting: the orchestrator is working", `pending` + `waiting_permission` "Waiting: it needs your permission (see its request)", `pending` + `unknown` or `not_found` "Waiting: the session is not reachable", `pending` otherwise "Sending", `delivered` "Delivered", `failed` "Not delivered", `skipped` "Not delivered: the session was returned"; the refusals `relay_done`, `orchestrator_unknown`, `launcher_cannot_push` are shown in words with their id.
- **Not derived by the client:** every sentence is a function of fields the server returned (PROP-ST71-2).

#### Case matrix: US-5 (pure mappers by `node --test`; screens by the committed build)

| # | Case | Type | Input | Expected | Rule |
|---|------|------|-------|----------|------|
| 49 | Split a cite | Nominal | `k1@global:employer`; `k1@a@b`; `k1`; `@a`; `k1@` | `{id k1, scope global:employer}`; `{k1, a@b}`; null; null; null | 5.2 |
| 50 | Chip label | Nominal | statement of 100 characters | first 60 characters; an ellipsis | 5.2 |
| 51 | Unavailable note | Edge | read refused; `withdrawn true` | "Note not available" both | 5.2 |
| 52 | Relay words | Nominal | each of `pending`+`active`, `pending`+`waiting_permission`, `pending`+`unknown`, `pending`+`inactive`, `delivered`, `failed`, `skipped` | the seven literal sentences | 5.3 |
| 53 | Pass it states | Edge | window closed; catalogue lacks pass; no orchestrator row for the project; already passed | disabled with the reason three times; the delivery words once | 5.3 |
| 54 | Suggestions | Nominal | no orchestrator rows; rows for `search-api` then `docs` | two chips; three chips, the third `Tell the search-api orchestrator: ` | 5.1 |
| 55 | Start disabled | Edge | no repository with an absolute path; window closed; catalogue lacks start | the reason each time | 5.1 |
| 56 | Panel rows | Nominal | list rows for `acme` and `my:agent` | the panel line from `my:agent`; the project card of `acme` only | 5.1 |
| 57 | Who in words | Edge | `deliveryWords` for my agent | "Waiting: my agent is working" | 5.1 |
| 58 | Keyboard | Nominal | Tab, Enter on a chip, on Pass it, on a suggestion; Ctrl+Enter in the box | reachable; chip toggles; suggestion fills the box; sends | 5.1 to 5.3 |
| 59 | Greyed entry | Nominal | `greyed.ts` | no `overview` entry; the Overview shows no "My agent" stub | 5.1 |

## Invariants and properties

| Id | Statement | Source |
|---|---|---|
| INV-ST71-1 | Only a proven, non-released session whose record has `orchestrates = my:agent` reads outside its own project; it reads any one scope per call and writes none, and launches no session (a child would be bound to a project and write it): every `Write` access of `project_of` is refused with `memory_scope_forbidden` (`reach::everywhere`), and the scope-less memory writes are `pilot_only` | RG-ST71-2.1, 2.2 |
| INV-ST71-2 | Every other caller's reach is unchanged: a proven session is bound to its own project and its environment's global scope (INV-ST55-1); an unbound caller reaches any one scope | RG-ST71-2.1 |
| INV-ST71-3 | A message reaches an orchestrator from my agent only through `pass`, a `pilot_only` action, with the stored `relay_text` and once per message | RG-ST71-4.2 |
| INV-ST71-4 | My agent is designated by the pilot's start alone (`orchestrates` written by `agents.orchestrator.start`, `pilot_only`); the label cannot be a declared project | RG-ST71-1.1 |
| INV-ST71-5 | `say` writes no push and no note: cites and relay are data in the chat record | RG-ST71-3.1, 4.1 |
| INV-ST71-6 | A card shows memory's text for a cite, never the agent's | RG-ST71-5.2 |
| PROP-ST71-1 | The thread, its cites and its relays survive a restart, a stop and wake, and a retire followed by a new start; no step edits or deletes a chat or relay record | ST-50 PROP-ST50-1, RG-ST71-3.2, 4.3 |
| PROP-ST71-2 | The client derives no state: every word of the panel, a chip and a relay card is a function of server fields | RG-ST71-5.1 to 5.3 |

## Error ids added (refusals, add-only)
`relay_unknown`, `relay_done`, `my_agent_no_launch` (three). Reused: `memory_scope_forbidden`, `memory_scope_required`, `memory_project_unknown`, `memory_invalid`, `identity_mismatch`, `say_invalid`, `not_orchestrator`, `orchestrator_exists`, `orchestrator_unknown`, `orchestrator_no_merge`, `launcher_cannot_push`, `presence_required`.

## Actions added
`pilot_only`: `agents.orchestrator.pass {message}`. Changed (add-only): `agents.orchestrator.say` inputs `cites`, `relay_project`, `relay_text`; `agents.orchestrator.thread` rows `cites`, `relay_project`, `relay_text`, `relay_push`, `relay_state`, `relay_waiting_on`; `arbitre.memory.project.list` returns every project to my agent; `arbitre.memory.*` scope check (RG-ST71-2.1). Records: `agents/chat/<id>` fields `cites`, `relay_project`, `relay_text` (add-only); `agents/relay/<chat id>` (new: `push`, `at`). Constants: `MY_AGENT`, `CITES_MAX`, `CITE_ID_MAX`, `RELAY_MAX`.
