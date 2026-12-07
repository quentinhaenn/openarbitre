# Architectural framing: ST-71, My agent: the cross-project chat

Sources: `02_specs.md` (RG-ST71-*), ST-50 (`03_archi.md`, `docs/decisions/ST-50-orchestrator.md`), ST-55 (`docs/decisions/ST-55-global-memory.md`), ST-38b decision (`docs/decisions/ST-38b-resume-push.md`). Code read at `8b3341d`. Descriptive: the plan decides the how. Phase 3 applied by hand: the `architecte` skill was not run as a separate pass.

## Facts that shape the design

| Fact | Where | Consequence |
|---|---|---|
| `orchestrates` is a free label written by the pilot-only start; `check_unique`, `chantier_of`, the merge refusal, `say`, `list`, `thread`, `retire` all key on it | `agents_session.rs:690-745`, `agents_orchestrator.rs` | My agent is "the orchestrator of the label `my:agent`": every ST-50 mechanism applies with no new start, list, thread or retire action |
| A project name cannot contain `:` | `crates/memory/src/ops.rs:115` | The label cannot collide with a declared project, so a project card or `byProject.get(name)` never meets it |
| Every proven launched session is "bound": `reach::allowed` limits it to its own scope for read and write, plus its environment's global for read | `crates/memory/src/reach.rs:15-34`, `arbitre_memory.rs:384-449`, ST-55 decision "Read rule" | A my agent session as ST-55 stands reads one project and the global scope only; "the pilot's agent" of RG-ST55-2.1 has no way to exist. One amendment is needed (A-1) |
| `project_of` is the single choke point of every scope-taking memory action, with `Access` passed by each caller; by-id withdraw, restore and withdraw-edge go through it when a session is present | `arbitre_memory.rs:637,679,695,814,827`, `arbitre_memory_vocab.rs:428,457,471` | One edit there, plus `project_list`, covers every read and every write path; no action is edited |
| Four write actions (`vocabulary.set`, `vocabulary.remove`, `answer`, `seen`) take no scope and never call `project_of` | `arbitre_memory_vocab.rs:482-505` | the choke point does not cover them: my agent needs one explicit guard in `execute`; other sessions' access is an existing gap, left (arbitrations M8) |
| `Proven` is built in one place from the session record | `agents_session.rs:421-438` | `reads_all` is derived from `orchestrates` and `released` at each call, not stored |
| A released session is still found by `caller` (token digest kept; copy and its token config kept by retire) | `agents_session.rs:404-418`; ST-50 RG-ST50-1.6 | `reads_all` must require `!released`, else a retired my agent's token reads everything |
| `session_send` is `pilot_only`; the push it writes is built by `new_push` (file-private) | `agents_wake.rs:502-539,856` | `pass` reuses `new_push` and `push_text` (one visibility edit); no second message path |
| `say` already writes the chat record and the caller's own fields in one `apply`; the record fields are plain text | `agents_orchestrator.rs:371-404` | `cites` and the relay fields are three more text fields of the chat record |
| The `agents` module cannot read memory (namespace-bound store view) | `crates/core/src/module.rs`; ST-50 archi fact 15 | Cites are checked for shape only; the interface reads the note |
| List inputs are lists of strings (`strings(input, "object")` for a gesture's objects) | `agents.rs:249` | `cites` is a list of strings `<id>@<scope>`, not of objects |
| The interface reads any scope through the open route `GET /api/arbitre.memory.read` as an unbound caller (Knowledge screen) | `Knowledge.tsx`, ST-55 | A chip needs no new read action |
| ST-50's `MessageBox`, `Bubble`, `deliveryWords(r, who)`, `lineOf`, `useOrchestrators`, `needsWindow` are generic over the session | `orchestrator.ts`, `Orchestrator.tsx` | The panel is these pieces plus chips, a relay card and a start; `Bubble` gains a name prop |
| The launch needs a repository copy; the first instruction ends with the memory line the launch adds | `agents_session.rs:598-649`, `make_copy` | My agent works in a copy of a repository chosen at the start (A-3); nothing in its read reach depends on that repository once RG-ST71-2.1 holds |

## Codebase scope

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/agents/src/orchestrator.rs` | pure ST-50 rules | `MY_AGENT`, `CITES_MAX`, `CITE_ID_MAX`, `RELAY_MAX`; `prompt` branch for `MY_AGENT`; new pure `validate_cites`, `validate_relay`, `split_cite`, `relay_body` (`validate_say` and `Say` keep their signatures: its caller `agents_orchestrator.rs:390` is in `crates/cli`, so a signature change would break PR 1 alone) | modification (Core, Full) |
| `crates/agents/src/refusal.rs` | ids | `relay_unknown`, `relay_done` | two lines |
| `crates/memory/src/reach.rs` | the read rule | `everywhere(requested, access)`, pure | addition (Full) |
| `crates/cli/src/wiring/agents_session.rs` | sessions, `Proven` | `Proven.reads_all` (`orchestrates == MY_AGENT && !released`) | one field, one line in `proven()` |
| `crates/cli/src/wiring/arbitre_memory.rs` | memory wiring | `project_of`: no own project for `reads_all`, then `everywhere`; `project_list`: no narrowing; a `pub(super)` guard `my_agent_writes_nothing(env)` for scope-less writes; the one test constructor of `Proven` | modification (Full: scope rule) |
| `crates/cli/src/wiring/arbitre_memory_vocab.rs` | vocabulary and question actions | `execute`: one call to the guard before `vocabulary.set`, `.remove`, `.answer`, `.seen` | one line per arm (Std) |
| `crates/cli/src/wiring/agents_orchestrator.rs` | ST-50 actions | `say` inputs and chat fields; `thread` rows (cites, relay, relay state); `pass`; descriptors | modification |
| `crates/cli/src/wiring/agents.rs` | descriptors, dispatch | descriptor `pass` (`pilot_only`), dispatch | small |
| `crates/cli/src/wiring/agents_wake.rs` | pushes | `new_push` visibility only | one word |
| `crates/cli/tests/agents_orchestrator.rs`, `memory_global.rs` | binary tests | new tests (my agent end to end, read rule rows) | additions |
| `crates/web/ui/src/{orchestrator,greyed}.ts`, `screens/{Orchestrator,Overview}.tsx`, `screens/MyAgent.tsx` (new) | ST-50 UI | cite and relay mappers; panel; two-column overview; `Bubble` name prop; `greyed.ts` loses `overview` | modification and one new file |
| `crates/web/dist/` | committed build | rebuilt | regenerated |
| `crates/core`, `crates/cli/src/serve/` | frozen contract, routes | none | none |

### Targeted tree
```
crates/agents/src/{orchestrator.rs, refusal.rs}                 edits
crates/agents/tests/orchestrator.rs                             additions
crates/memory/src/reach.rs                                      addition (+ unit tests in the file)
crates/cli/src/wiring/{agents_session, arbitre_memory, agents_orchestrator, agents, agents_wake}.rs   edits
crates/cli/tests/{agents_orchestrator, memory_global}.rs        additions
crates/web/ui/src/{orchestrator.ts, greyed.ts, (+ tests)}       edits
crates/web/ui/src/screens/{MyAgent.tsx (new), Orchestrator.tsx, Overview.tsx}
crates/web/dist/**                                              rebuilt
docs/decisions/ST-71-my-agent.md                                the why (with the code)
CONTRIBUTING.md                                                 ids, records, action, glossary
```

## Existing patterns to follow

| Pattern | Where | Follow? | Notes |
|---|---|---|---|
| One designation field written by one pilot action | ST-50 decision 1 | Yes | the label `my:agent` is a value of it |
| Pure rules in the crate, thin wiring | ST-50 `orchestrator.rs` | Yes | `split_cite`, `relay_body`, `everywhere` are pure |
| One choke point for a rule | ST-55 `project_of` | Yes | the amendment is inside it, plus `project_list` |
| `pilot_only` action absent from sessions' catalogue | ST-38b, ST-50 | Yes | `pass` |
| Derived pilot side, no copy of a message | ST-50 decision 4 | Yes | the passed push is the orchestrator-side message; `agents/relay` holds only the link |
| Launch lock around check and insert | `agents_session.rs` `lock` | Yes | `pass` once-only |
| Add-only record fields; ids in CONTRIBUTING | ST-38b, ST-50 | Yes | |
| Pure mappers tested by `node --test`; greyed with its story | ST-45 | Yes | |
| Committed build = sources | ST-45 | Yes | dist in the UI PR |

## Interfaces to define

### New (pure)
```
// orchestrator.rs
pub const MY_AGENT: &str = "my:agent"; CITES_MAX = 5; CITE_ID_MAX = 128; RELAY_MAX = 900;
pub struct Relay { project: String, text: String }
pub fn validate_cites(cites: &[String], has_text: bool) -> Result<Vec<String>, Refused>   // dedup, bounds, shape
pub fn validate_relay(project: Option<&str>, text: Option<&str>, has_text: bool, my_agent: bool) -> Result<Option<Relay>, Refused>
// validate_say(text, doing) and Say are unchanged
pub fn split_cite(entry: &str) -> Option<(&str, &str)>                            // first '@'
pub fn relay_body(text: &str) -> String                                            // "via my agent: " + text
pub fn prompt(project: &str) -> String                                             // branch on MY_AGENT
// reach.rs
pub fn everywhere(requested: &Scope, access: Access) -> Result<(), ActionError>   // Read ok, Write forbidden
```
### Existing, extended
- `Proven { repo, copy, reads_all }`; `project_of`: `let reads_all = session(env)?.is_some_and(|m| m.reads_all)`; when set, `own = None` (the unbound resolution of names) and after the target is resolved, `everywhere(&target.scope(), access)?` replaces `allowed`.
- `agents.orchestrator.say`: inputs `cites` (list of strings), `relay_project`, `relay_text`; `thread` row fields (RG-ST71-4.3); `pass {message}` (`pilot_only`).
- `agents_wake.rs`: `new_push` becomes `pub(super)`.
### Interface (TypeScript)
```
Cite = { id, scope }                       splitCite(entry): Cite | null
NoteCard = { label, statement, kinds, attested: {author, at}[], available }        toNoteCard(readResult): NoteCard
Relay = { project, text, push, state, waitingOn }                                  extended ThreadRow: cites: string[], relay?: Relay
relayWords(r): string                      seven sentences of RG-ST71-5.3 (shares deliveryWords)
suggestions(projectsWithOrchestrator: string[]): string[]
```

## Store layout (the contract later stories read)

| Record | Id | Fields |
|---|---|---|
| `agents/session/<id>` | `s-…` | `orchestrates = my:agent` for my agent (ST-50 field) |
| `agents/chat/<id>` (ST-50) | `m-<13-digit ms>-<6 hex>` | add-only: `cites` (entries joined by `\n`), `relay_project`, `relay_text` |
| `agents/relay/<chat id>` (new) | the chat message id | `push` (the push key), `at` |
| pilot messages | `agents/push/<key>` | the passed relay is origin `pilot`, text prefixed `via my agent: ` |

## Constraints and limits

- **Frozen contract**: no change to `arbitre-core`. One action name, two error ids, one record category, three chat fields and the thread row fields are add-only and go to CONTRIBUTING. `arbitre-memory` `reach.rs` is not in the frozen contract list but is zone Full (security).
- **No new dependency.**
- **Concurrency**: `pass` takes the launch lock around check and write (the relay record is the once-only mark); `say` is ST-50's single apply without lock; the read rule is stateless per call.
- **The read reach is derived at each call** from the stored record (`orchestrates`, `released`): retiring my agent ends it at once; nothing is cached.
- **Cards cost one memory read per chip.** `ponytail:` worst case 5 cites x 200 rows; the interface reads chips as the thread is shown. Upgrade path: read only the chips of the latest 30 messages and the rest on click (T-6 measures with a seeded thread).
- **A relay is data until passed.** A prompt-injected my agent can propose, never send; the card shows the exact text; the pilot's click is the only way out (INV-ST71-3).
- **Same transport ceiling as ST-50**: a message to my agent that is working waits for its turn (ST-50 A-1); the panel says so.
- **Cross-environment**: my agent reads the scopes of both environments (one per call), as RG-ST55-2.1 gives "the pilot's agent" (A-4).

## Decisions

1. **My agent is an orchestrator of a reserved label, not a new kind of session.** `orchestrates` is already the pilot-designation, the one-per-label rule, the pseudo work item outside cap and phases, the `say` identity, the thread and the retire. A label that no project name can take (`:`) reuses all of it; the cost is one branch in `prompt` and a few new fields of the chat record. A second chat, a `kind` field or a new start action would each duplicate ST-50.
2. **The read amendment lives in `project_of`, keyed on the designation.** `reads_all` is true only for a proven, non-released session with `orchestrates = my:agent`; the pilot made that designation with a Touch-ID-gated start. Reads are the unbound caller's (one scope per call), writes none. The alternatives: keep the ST-55 rule and let my agent see one project (fails the frame); give it no memory and feed it server-side searches (a retrieval layer, a new surface); let every orchestrator read everywhere (widens AC-10.5 to eight more agents without need).
3. **A message to an orchestrator is a proposal until the pilot passes it.** `say` stores the proposal; `pass` (`pilot_only`) writes the push from the stored text. This keeps ST-38b's decision (messages to sessions are the pilot's) and ST-50's A-7 (the window guards them), costs the pilot one click, and makes "direct" an explicit later decision (A-2) rather than a side effect.
4. **Cards are references; the text is memory's.** `cites` are ids and scopes the agent chose; the interface reads each note itself, so an agent can point at the wrong note but not misquote the right one, and an invented id shows "not available".
5. **`agents/relay/<chat id>` holds the link to the push, nothing else.** Writing it on the chat record would break "no step edits a chat record" (PROP-ST50-1); deriving "passed" from the pushes alone cannot tell which message a push came from.
6. **Three PRs, the first tiny.** PR 1 is the only one that touches `crates/agents/` and the only one that touches `crates/memory/` (pure rules and `reach::everywhere`, no wiring); PR 2 is the wiring in `crates/cli` (no `crates/agents`); PR 3 is the interface (lane U). This keeps the lock on `crates/agents/` as short as possible. If the crate is free, PR 1 and PR 2 can be one.

## Anti-patterns detected (existing debt that touches the story)

| Anti-pattern | Where | Impact | Recommendation |
|---|---|---|---|
| "The pilot's agent" is named in RG-ST55-2.1 and AC-10.5 but no code or doc says which session it is | ST-55 specs, `reach.rs` | the rule reads as if it were enforced for it | this story names it (the label) and amends the rule in one place; ST-55 decision file gets a pointer |
| `agents_orchestrator.rs` at 417 lines plus 1173 of tests; `say` takes the raw input | wiring | the new inputs grow `say` | extract the input read into one small function; keep the logic in `orchestrator.rs` |
| `Orchestrator.tsx` mixes the line, the chat and the box | UI | the panel reuses `Bubble` and `MessageBox` | export them (already exported); the new file `MyAgent.tsx` holds only the panel, chips and relay card |
| ST-50 spec says the work item hash is sha256, the code is FNV-1a (`key::id`) | `orchestrator.rs:chantier_of` | none for this story | noted, not touched |
