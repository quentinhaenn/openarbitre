# Architectural framing: ST-50, Orchestrator per project and its chat

Sources: `02_specs.md` (RG-ST50-*), ST-38b `03_archi.md` ("For the next readers: ST-50", store layout) and its code on `origin/st-38b/pr1..pr3` (unmerged), `docs/decisions/ST-39-chantier.md`, `docs/decisions/ST-49-project.md`, `docs/decisions/ST-45-interface-stack.md`, frame `.ctdd/cadre/03_archi.md`. Code read at `368db29` (main) plus the stacked ST-38b branches. Descriptive: the plan decides the how. Phase 3 applied by hand: the `architecte` skill returned instructions only. v2 after the devil's advocate (`05_da_review.md` iteration 1).

## Facts that shape the design

| Fact | Where | Consequence |
|---|---|---|
| `session_launch` reads the work item name from its input whoever calls it (`by` gives `parent` and the sandbox only), and a launch creates the work item record | `agents_session.rs` `session_launch`, `launch_gate`; ST-39 decision ("creation is open to every session") | The hash of `chantier_of` is public: a launch under `orch-<hash>` would give the pseudo work item a record. The name prefix `orch-` is reserved (refused by the plain launch). |
| `end`, `abandon`, `resources`, `settle` load the work item record and answer `unknown_chantier` without one; a session is returned only inside them | `agents_end.rs` `end_run`, `release` | An orchestrator is never released by them: the pilot action `agents.orchestrator.retire` is its exit (A-6 (b), answered 2026-12-07). |
| The deposit's depositor is the only unforgeable tie of a merge go; the orchestrator's work item has no record | `agents_chantier.rs` `tied`, `merge_gate`; ST-39 decision | A merge gesture deposited by the orchestrator is not gated: refused at the deposit (`orchestrator_no_merge`). |
| The push record stores the wrapped line `OpenArbitre: message from the pilot: <text> [<id>]`, not the pilot's text; `pushes`, `Push`, `PUSH` are private to `agents_wake.rs` | `agents_wake.rs` `session_send`, `push_text`, `pushes` | The thread unwraps the text (`pilot_text`) and the wake file gets `pub(super)` on the reader. |
| `pilot_only` actions need the Touch ID window: the open route refuses them (`presence_required`), `/api/pilot/<action>` runs `window(ctx)` first; the interface opens the prompt before (`store.setting`) | `serve/routes.rs`, `serve/gate.rs` `go`, `store.tsx` | `Start it` and `Send` take the window-first path. |
| `session list` shows `alert` from the state only (`waiting for permission`, `session introuvable`) and the stored alerts as a count | `agents_session.rs` `session_list` | `orchestrator.list` reuses that rule, not a "last alert". |
| A module's store view is bound to its namespace (`ModuleStore::records` reads `self.module` only); project records live in the foundation namespace | `crates/core/src/module.rs`; `arbitre_project.rs` reads sessions through `agents::session_facts`, never the reverse | The `agents` module cannot read `arbitre/project`. The start takes `{project, repo}` from the interface; the project is a label (A-3). |
| `session_launch` always runs `launch_gate` (creates an `agents/chantier` record with the cycle's phases and checks the role against the current phase) and `check_cap` per work item name | `agents_session.rs` `reserve`; `agents_chantier.rs` `launch_gate` | A role outside every phase (`orchestrator`) would be refused. The start skips both and runs its own one-per-project check under the same lock. |
| ST-38b wake and resume check phase only for a work item *with* a record, and count the cap over the work item's own live sessions | ST-38b specs RG-ST38b-2.2, 3.5 | A pseudo work item with no record is free of both (ST-38b `03_archi.md` says the same). |
| ST-38b records each pilot message as a push record with `text`, `created_at`, `state`, `attempts`, `error`, `session`, `origin = pilot`; `agents.push.list` returns the text to non-proven callers only | ST-38b layout | The pilot's side of the thread already exists: derive it, do not store it twice (DRY). |
| Nothing returns what a session *says*. The tool offers `claude logs` (terminal text, unstructured), the transcript file (undocumented format, already read fail-soft for the model), and the session's own calls to OpenArbitre | ST-38b `03_archi.md`; `claude logs --help` (2.1.337) | The orchestrator reports through an action of the module: durable, structured, no parse of an undocumented file (A-2). |
| Session records accept partial field writes (`record(CAT, id, fields)`): a session writes its own fields without the launch lock | `agents_session.rs` `started` | `say` needs no lock. The start does (it reads all sessions). |
| `serve` re-reads on a store generation (`/api/changes` long poll) and runs `agents.session.refresh` every 10 s, which runs the ST-38b delivery tick | `serve/refresh.rs`, ST-38b | The chat and the line update without a new timer or route. |
| The UI reads open actions with `GET /api/<action>` and runs `pilot_only` ones with `POST /api/pilot/<action>`; the catalogue (`GET /api/actions`) says what is offered | `crates/cli/src/serve/routes.rs`, `api.ts`, `store.tsx` | New actions need no route; the screens grey what the catalogue lacks (ST-45 `availability`). |

## Codebase scope

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/agents/src/orchestrator.rs` (new) | — | pure rules: `ROLE`, bounds, `chantier_of`, `validate_project`, `validate_say` (text and doing, one id), `reserved`, `pilot_text`, `doing_shown`, `prompt`, `check_unique`, `thread` (merge, order, last 200) | creation (Core) |
| `crates/agents/src/{lib,refusal}.rs` | module list, ids | one `mod` line, eight ids | one line each |
| `crates/cli/src/wiring/agents_orchestrator.rs` (new child) | — | `start`, `retire`, `say`, `list`, `thread`; reads sessions, push and chat records | creation |
| `crates/cli/src/wiring/agents_session.rs` | launch, list, stop, refresh | the core of `session_stop` and the session release of `agents_end.rs` become callable by `retire` (`pub(super)`, no behaviour change); `Start` gains `orchestrates`; `reserve` takes the orchestrator branch (no gate, no cap, one-per-project); `Rec` gains `orchestrates`, `doing`, `doing_at`; `list_rows` gains `orchestrates`; plain launch refuses the role and the names `orch-…` | modification (moderate: field additions and one branch in `reserve`) |
| `crates/cli/src/wiring/agents.rs` | descriptors, dispatch, deposit | `mod` line, five descriptors, dispatch; `deposit`: refuse scope `merge` from a proven orchestrator | modification (small) |
| `crates/cli/src/wiring/agents_wake.rs` (ST-38b) | send, push records | `pub(super)` on `pushes`, `Push`, the `PUSH` constant | one-word edits |
| `crates/cli/tests/agents_orchestrator.rs` (new) | — | store-level tests with `SimLauncher` (start, say, list, thread, restart) | creation |
| `crates/web/ui/src/{model,greyed,projects}.ts` | read model, greyed list | `toOrchestrator`, `toThread`, `deliveryWords`, `lineOf`, `groupSessions`; `greyed.ts`: remove `orchestrator`, reword `messages` (still used by `Panel.tsx`) | modification |
| `crates/web/ui/src/screens/{Project,Overview,Sessions}.tsx` | screens | orchestrator line and chat, card line, message box; `Project.tsx` placeholder part `orchestrator` becomes `projects` | modification |
| `crates/web/ui/src/screens/Orchestrator.tsx` (new) | — | the line and the chat panel, shared by Project and Overview | creation |
| `crates/web/dist/` | committed build | rebuilt | regenerated |
| `crates/core`, `crates/cli/src/serve/` | frozen contract, routes | none | none |

### Targeted tree
```
crates/agents/src/orchestrator.rs                       new (pure)
crates/agents/src/{lib.rs, refusal.rs}                  one line each
crates/agents/tests/orchestrator.rs                     new
crates/cli/src/wiring/agents_orchestrator.rs            new
crates/cli/src/wiring/{agents, agents_session, agents_wake}.rs  edits (agents_wake: visibility only)
crates/cli/tests/agents_orchestrator.rs                 new
crates/web/ui/src/{model,greyed,projects}.ts            edits (+ tests)
crates/web/ui/src/screens/{Orchestrator.tsx (new, the line, the chat panel and the message box), Project.tsx, Overview.tsx, Sessions.tsx}
crates/web/dist/**                                      rebuilt
docs/decisions/ST-50-orchestrator.md                    the why (written with the code)
CONTRIBUTING.md                                         ids, records, actions, glossary
```

## Existing patterns to follow

| Pattern | Where | Follow? | Notes |
|---|---|---|---|
| Pure rules in `arbitre-agents`, wiring reads facts and writes | `session.rs`, `chantier.rs`, ST-38b `role.rs`, `wake.rs` | Yes | `orchestrator.rs` takes plain values (strings, states, numbers) |
| Launch lock around read, check, write; record first, tool second, undo on failure | `agents_session.rs` `reserve`/`undo` | Yes | the start is `session_launch` with one more input, not a second launcher |
| New logic in a child file, edits to the big files limited to fields | ST-38b archi anti-pattern note (`agents_session.rs` 916 lines) | Yes | `agents_orchestrator.rs`; `agents_session.rs` gets fields and one branch |
| `pilot_only` actions absent from sessions' catalogue | `agents_pilot.rs`, ST-39, ST-38b | Yes | `start`, `retire` |
| Add-only record fields, error ids listed in CONTRIBUTING | ST-38b | Yes | fields `orchestrates`, `doing`, `doing_at`; category `chat` |
| Pilot-facing text is the server's, client maps words | ST-45 (`STATE` map), `outcomeLine` | Yes | `deliveryWords` is a pure function of server fields |
| Pure mappers tested with `node --test`, no DOM | `model.test.ts`, `projects.test.ts` | Yes | |
| Greyed with its story when the catalogue lacks the action | `greyed.ts`, `availability` | Yes | |
| Build committed, "committed build = sources" check | ST-45 | Yes | `npm run build` in the UI task, dist in the same PR |

## Interfaces to define

### New (pure, `orchestrator.rs`)
```
pub const ROLE: &str = "orchestrator";
pub const PROJECT_MAX: usize = 64; SAY_MAX = 4000; DOING_MAX = 140; THREAD_LAST = 200; PREFIX = "orch-";
pub fn chantier_of(project: &str) -> String;                        // "orch-" + first 12 hex of sha256
pub fn validate_project(&str) -> Result<String, Refusal>;           // trimmed, 1..=64, no control char
pub fn validate_say(text: Option<&str>, doing: Option<&str>) -> Result<Said, Refusal>;   // one id, `say_invalid`
pub fn reserved(chantier: &str) -> bool;                            // starts with PREFIX
pub fn pilot_text(stored: &str, push_id: &str) -> String;           // unwrap ST-38b push_text, whole line if no match
Said { text: Option<String>, doing: Option<String> }                // text: control stripped, newline kept; doing: one line
pub fn doing_shown(state: State, doing: &str, doing_at: Option<u64>, now: u64) -> (String, Option<u64>);
pub fn prompt(project: &str) -> String;
pub fn check_unique(existing: &[(String, State)]) -> Result<(), Refusal>;   // (session id, state_now) of non-released orchestrators of the project
pub fn thread(pushes: Vec<Said2>, says: Vec<Said3>) -> Vec<Row>;   // names in the code; sorted by (at, source, id), last THREAD_LAST
```
`Row { at, id, from, text, state, attempts, error, waiting_on, session }`. `waiting_on` is passed in by the wiring (the session's `state_now` word) so `thread` stays free of the store.

### Existing, extended
- `Start` (private in `agents_session.rs`): `orchestrates: String` (empty for a plain launch). `reserve`: `if !ask.orchestrates.is_empty()` skip `launch_gate` and `check_cap`, run `check_unique` on the sessions with the same `orchestrates` and not `released`; write the field `orchestrates`. `launch`: `if ask.role == ROLE` refuse `use_orchestrator_start`; `if reserved(&ask.chantier)` refuse `chantier_invalid`. `deposit`: a proven caller whose record has `orchestrates` and `scope == merge` is refused (`orchestrator_no_merge`).
- `Rec`: `orchestrates`, `doing`, `doing_at` (empty = absent; sessions of ST-38a/38b read unchanged).
- `session list` rows: `orchestrates` (add-only).
- ST-38b `send` and `push list` are used as they are; if the interface needs the delivery of one session, `push list {session}` is the read.

### Interface (TypeScript)
```
Orchestrator = { project, session, state, doing, doingAgeSecs, pending, alert, gap }       // toOrchestrator(o)
ThreadRow    = { at, from: 'pilot'|'orchestrator', text, state, attempts, error, waitingOn } // toThread(o)
lineOf(o: Orchestrator): { label, doing, age?, pending?, alert?, warn? }
deliveryWords(r: ThreadRow): string        // the six sentences of RG-ST50-4.2
groupSessions(sessions, orchestratorId): Session[]    // RG-ST50-4.3
```

## Store layout (the contract ST-52, ST-55, ST-63 read)

| Record | Id | Fields |
|---|---|---|
| `agents/session/<id>` (add-only) | `s-…` | `orchestrates` (project label, empty = not an orchestrator), `doing`, `doing_at` (ms) |
| `agents/chat/<id>` (new) | `m-<13-digit ms>-<6 hex>` | `project`, `session`, `text`, `at` |
| pilot messages | ST-38b `agents/push/<key>` | origin `pilot`, read through the thread |

ST-55 ("my agent" cross-project) will pass a message to a project orchestrator with `agents.session.send` and read this thread; it never reads raw fields.

## Constraints and limits

- **Frozen contract**: no change to `arbitre-core`. New action names (five, `agents.orchestrator.retire` among them), error ids (eight), one record category and three session fields are add-only and go to CONTRIBUTING.
- **No new dependency.** `sha2` is already used by the agents wiring; the UI adds no package (the build and the lockfile stay as they are).
- **Concurrency**: `start` holds the launch lock for the check and the reservation like a launch (two starts racing: the second reads the first's reserved record and is refused; a start that fails after the reservation is undone, and a start refused meanwhile can be retried); `say` writes a new record and the caller's own fields in one `apply`, no lock; `list` and `thread` only read.
- **Chat read cost**: `thread` reads the whole `chat` category and every push record (the reader of `agents_wake.rs` has no filter), keeps those of the orchestrator sessions of the project, then cuts to the last 200. `ponytail:` fine for hundreds of messages; upgrade path: an id prefix per project, or a cut by date, if the read ever shows in a profile (ST-49 measured 50 ms for 300 requests and 50 sessions with the same shape of read).
- **Stale base**: the orchestrator's copy starts at the repository head at start time and is not refreshed. `ponytail:` it reads the project through OpenArbitre tools and `git fetch`, not through its copy's working tree; upgrade path: a pilot "refresh copy" gesture if it hurts.
- **A chat message to a working orchestrator waits** (ST-38b A-2, stop then resume, idle only). The interface says so. This is the transport's ceiling, see `arbitrations.md` A-1.

## Decisions

1. **The designation is a field on the session record, set by one pilot action.** A role word alone cannot say "of which project"; a work item name can be forged by anyone who launches under it. `orchestrates` is written by `start` only, and the plain launch refuses the role, so the field cannot be forged by a session.
2. **A pseudo work item with no record, not an exemption flag in the cap code.** ST-39's cap and gate are per work item; an orchestrator in its own work item is outside every other work item's cap by construction and outside the phases because the gate only enforces a stored record. The only new code in the launch path is one branch (no gate, no cap, one-per-project) and one refusal (the name prefix `orch-` is reserved, since anyone can pass a work item name to a launch). The costs: if work items ever get a record at creation, this must be re-checked (stated in the decision file); `end` never returns an orchestrator (no record), so `retire` is its exit (A-6 (b), answered 2026-12-07): under the launch lock it stops a live session as `session_stop` does, then releases the record as the session kind of `end` does (private files removed, `released = 1`); the copy and the chat are kept (RG-ST50-1.6). No `agents/chantier` record is created or read for it.

2b. **No merge deposit from the orchestrator.** ST-39 trusts only the verified depositor's work item for the merge gate; the orchestrator's has no record. One refusal in `deposit` keeps the cycle whole without giving the pseudo work item a record.
3. **The orchestrator's words are a record it writes (`say`), not a read of the tool's output.** The transcript is undocumented and noisy (tool calls, sidechains), `claude logs` is terminal text, both would need parsing and would break silently. A `say` action is structured, durable, and testable with the simulator; the orchestrator is told to use it by its first instruction. Cost: an orchestrator that forgets to call `say` is silent in the thread (the pilot still sees its state and can read the session).
4. **The pilot's half of the thread is derived from ST-38b's push records.** One source of truth for a message and its delivery; no copy to keep in step, nothing for `send` to change. The thread merges at reading and unwraps the stored line (`pilot_text`). Nothing else in OpenArbitre stores the orchestrator's words (`agents.report` carries items, a push is the pilot-to-session delivery machine), so `agents/chat` is the one new record category.
5. **The thread belongs to the pilot.** `thread` refuses proven sessions. A session writes only through `say`, and only the orchestrator, only its own project, so the orchestrator cannot post as another project or as the pilot. The refusal rests on the proof of the token (`caller`): an unproven caller reads, as with ST-38b's `push list`; semi-trusted agents.
6. **The state line is the session's state plus a statement the orchestrator makes.** The state is ST-38a's `state_now` (nothing new to poll); the statement is its own field. Nothing infers "what it does" from its transcript.
6b. **Retire is a pilot action beside `start`, not a record for the pseudo work item.** Giving the work item a record so `end` works would undo decision 2 (A-6 option (c), rejected). `retire` reuses the stop and the session release already in the wiring and keeps the copy: ST-39's copy-return rules judge a copy against a work item's review and head, which an orchestrator has not; keeping is the safe floor (a session's data is kept on release anyway). Cost: copies stay on disk until the pilot removes them (`ponytail:` in the code).
7. **Start from the pilot's gesture, not at server start.** Starting a model session costs money and a copy; the pilot decides per project. Wake after a stop is the push's job (ST-38b), so `start` never needs a "resume" mode.
8. **Two PRs: server first, interface second.** (PR 1 is the only one that touches `crates/agents/`; its one-word edits to ST-38b's `agents_wake.rs` are visibility only.) All work in `crates/agents/` and `agents_session.rs` is one PR (one writer at a time across the lane), the interface is another (lane U owns `crates/web`), so the interface PR can overlap with another lane-A story.

## Anti-patterns detected (existing debt that touches the story)

| Anti-pattern | Where | Impact | Recommendation |
|---|---|---|---|
| `agents_session.rs` at 916 lines (more after ST-38b), `Rec` private | wiring | the new child needs `Rec` | `pub(super)` fields as ST-39 and ST-38b did; all new logic in `agents_orchestrator.rs` |
| Project is a label the agents module cannot verify | namespace boundary | a wrong repo or name pairing is possible from a buggy client | A-3: the pilot's interface is the only caller; a server check needs a resolver injected into `Agents`, deferred |
| ST-38a/38b contract run (A-6 of ST-38b) not done | adapter proven by fixtures | the push that wakes the orchestrator is proven by simulator only | ST-50 PR 1 merges after the ST-38b live run is answered; its own end-to-end test uses `SimLauncher` |
| `Sessions.tsx` and `Project.tsx` own their rows and the stop action | UI | two screens will show an orchestrator row | one `Orchestrator.tsx` panel and one `groupSessions`, no per-screen copy |
