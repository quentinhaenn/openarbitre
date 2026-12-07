# Implementation plan: ST-71, My agent: the cross-project chat (v1)

Phase 4 applied by hand: the `planner` skill was not run as a separate pass; its format and rules were followed.

## Traceability
- Inputs: `01_story.md`, `02_specs.md` (RG-ST71-*, INV-ST71-*, PROP-ST71-*), `03_archi.md`; issue #198; ST-50 plan as the format model.
- **Start condition**: ST-50 (PR #217 merged, `8b3341d`), ST-55 and ST-38b are on `main`. Nothing waits for another story. A-1 (the read rule) and A-2 (pass) must be answered by Quentin before T-2 and T-3 start; the defaults in `arbitrations.md` hold until then. T-1 and the interface mappers of T-5 do not depend on them.
- **Which PRs touch `crates/agents/`**: **PR 1 only** (T-1: `crates/agents/src/orchestrator.rs`, `crates/agents/src/refusal.rs`, `crates/agents/tests/orchestrator.rs`). PR 1 also touches `crates/memory/src/reach.rs`. PR 2 is `crates/cli` only; PR 3 is `crates/web` only. If another session holds `crates/agents/`, PR 2 and PR 3 can still proceed once PR 1 is merged; PR 1 is small (about 45 min) to keep the hold short.
- Mutation testing is **suspended this sprint** (`AGENTS.md`): no task runs it; the catch-up covers `orchestrator.rs` and `reach.rs`. Every test asserts literal values and boundaries; each is tried against one broken variant and the PR says so ("wrong case tried").
- Estimates are human-scale. Sum: 405 min; divided as agents work (at least 3) about 2 h 15. Zone `Full` for the read rule, the designation and `pass`: the full cycle applies (not the light cycle: it touches authorization).
- **Task status**: `state.json` holds the `tasks` map; the implementing agent updates it at the start and end of each task (`AGENTS.md`).
- Three PRs, each green by itself: **PR 1** (T-1), **PR 2** (T-2 to T-4), **PR 3** (T-5 to T-7).

## Technical context
- **Codebase**: `arbitre-agents` (`orchestrator.rs`, `refusal.rs`), `arbitre-memory` (`reach.rs`), wiring (`agents_session.rs`, `arbitre_memory.rs`, `agents_orchestrator.rs`, `agents.rs`, `agents_wake.rs`), UI (`crates/web/ui/src`), `crates/web/dist`.
- **Stack**: Rust 2024, `proptest`, `SimLauncher`, `SimRepo`; React 19, TypeScript, Tailwind (no new package); `node --test` for pure mappers. **No new dependency, no new crate.**

## Pre-plan analysis

### Over-engineering detected
- A second chat, a `kind` field, a new start, list, thread or retire action for my agent: not built; the label `my:agent` reuses ST-50 (decision 1).
- A retrieval layer (server-side search feeding the model) or a cross-scope search action: not built; my agent calls the existing memory actions scope by scope (ST-55 keeps one scope per call).
- A verified-cite check in `say` (the `agents` module cannot read memory) or a cite store: not built; the card reads the note.
- An action for the agent to send a message itself, a queue of proposals, an approval inbox: not built; the relay is two chat fields and one pilot action (A-2 puts the direct variant to Quentin).
- A generic "rights" table for sessions (read all, read own, write own): not built; one boolean computed from the designation, in one function.
- A `reads_all` stored on the session record: not built; derived from `orchestrates` and `released` at each call.
- Reading project threads, requests or sessions for my agent: not built (out of scope).
- Markdown or rich text in chips: not built; plain label and a card.

### Under-engineering detected
- A released my agent keeps a token in its kept copy: `reads_all` must require `!released` (RG-ST71-2.1, row 20).
- A my agent whose repository is in no declared project must not fail with `memory_no_project` (row 17).
- Withdraw, restore and withdraw-edge are write paths reached only when `session(env)` is `Some`: the test must cover all three (row 13) because the guard is in `trace_action`, not in `project_of` alone.
- `pass` must not trust any input but the message id (row 45); once only under the lock (rows 39, 40).
- `project_list` narrows a bound session to its own project: my agent needs all (row 16), a story session must still get one (row 18).
- `cites` must be declared a **required** list (`catalog.rs:200` refuses an optional list input and the catalogue would not build); a non-list is then refused by `conforms` (`input_invalid`): T-3 asserts both, no `say` fallback needed (DA F-7, closes F-4).
- A story orchestrator must not be able to set a relay (row 35).
- The UI must not call `pass` with the window closed (A-7: it says why, never prompts).

### Risks
| # | Risk | Probability | Impact | Mitigation |
|---|------|-------------|--------|------------|
| R-1 | The amendment is read as widening AC-10.5 | Medium | a security objection at review | A-1 puts it to Quentin; the rule is the one ST-55 already wrote for "the pilot's agent"; INV-ST71-1 and 2 pin both sides with literal rows |
| R-2 | A cite id contains `@` | Low | a cite splits wrong | split at the first `@`; memory ids are generated hashes; T-3 asserts one real note id against `split_cite` |
| R-3 | My agent does not call `say` with cites or a relay (prompt not followed, token lost after a resume) | Medium | plain answers, no cards | ST-50 R-2 applies; row 8 pins the prompt; the panel still works as a chat |
| R-4 | Many chips make many memory reads | Low | slow thread | `ponytail:` in `03_archi.md`; T-6 measures a seeded thread of 200 rows with 5 cites |
| R-5 | A message to a busy my agent waits long | High | chat feels slow | stated property (ST-50 A-1), the panel says why |
| R-6 | Another session holds `crates/agents/` | Medium | PR 1 waits | PR 1 is one small task; PR 2 and 3 do not touch the crate |
| R-7 | The `reads_all` edit breaks a story session's rule | Low | the isolation of projects breaks | rows 18, 19, 20 against a real store, each tried against the broken variant |
| R-10 | A process of the same OS user reads my agent's token file and calls memory as it | Low | cross-project and personal read (INV-ST55-4 broken for that token) | A-1 states it; T-2 checks the sandbox; same boundary as ST-38a for every token, but this one is worth more |
| R-9 | Raising `arbitre_memory.rs` to Full in `zones.toml` brings it into the mutation catch-up | Medium | catch-up cost | stated here; the scope rule lives in this file |
| R-8 | Dist drift | Low | CI red | `npm ci && npm run build` in T-7, dist in the same PR |

## Tasks

### T-1 : The pure rules · PR 1
- **Zone**: Core / Full. **Refs**: RG-ST71-1.2, 2.2, 3.1, 4.1 (validation), 4.2 (`relay_body`); INV-ST71-1 (pure part), INV-ST71-5; matrix rows 8, 22, 24 to 31 (pure part), 33 to 36 (pure part), 49 (the Rust twin `split_cite`).
- **Dependencies**: none.
- **Deliverable**: `crates/agents/src/orchestrator.rs`: constants `MY_AGENT`, `CITES_MAX`, `CITE_ID_MAX`, `RELAY_MAX`; `prompt` branch; new `validate_cites`, `validate_relay`, `split_cite`, `relay_body` (`validate_say` and `Say` unchanged, so PR 1 compiles with `crates/cli` untouched); `crates/agents/src/refusal.rs`: `relay_unknown`, `relay_done`, `my_agent_no_launch`; tests in `crates/agents/tests/orchestrator.rs`. `crates/memory/src/reach.rs`: `everywhere` and its unit tests.
- **Completion**: literal tests: `prompt("my:agent")` is the literal text (value written in the test), at most 1000 characters and not cut (the test asserts its last sentence is present), not starting with `-`; `prompt("acme")` byte for byte as before; `validate_cites` at 5 and 6 cites, id 128 and 129, scope 64 and 65, empty id, empty scope, no `@`, control character, newline, duplicates dropped keeping the first, cites without text refused, `@` inside the scope; `validate_relay` at 899, 900, 901, project 64 and 65 characters, `my:agent` refused, half a relay refused, relay without text refused, relay when `my_agent` is false refused, control stripping, lines kept; `split_cite` on the five inputs of row 49; `relay_body("x")` is `via my agent: x`; `everywhere` over three scopes and both accesses; the **wrong cases**: let `everywhere` allow `Write`, row 22 fails; accept a relay when `my_agent` is false, row 35 (pure) fails; split at the last `@`, row 28 fails. `scripts/ci.sh` scoped to `arbitre-agents` and `arbitre-memory` green.
- **Effort**: M (45).

### T-2 : The read rule in the memory wiring · PR 2
- **Zone**: Core / Full (a scope rule). **Refs**: RG-ST71-2.1; INV-ST71-1, 2, 4; matrix rows 7, 9 to 21, 23, 62; RG-ST71-2.3.
- **Dependencies**: T-1 (`everywhere`); A-1 answered.
- **Deliverable**: `agents_session.rs`: `Proven.reads_all` (true when the record has `orchestrates == MY_AGENT` and is not released), set in `proven()`; `session_launch` refuses a proven non-released my agent (`my_agent_no_launch`, row 62); `arbitre_memory.rs`: `project_of` (when `reads_all`, no own-project lookup, unbound name resolution, then `everywhere`), `project_list` (no narrowing for `reads_all`), the test constructor of `Proven` (line 1026); tests added to `crates/cli/tests/memory_global.rs` (or a new `memory_my_agent.rs` if the file grows past review size) using the existing fixture that launches a session (`f.launch`).
- **Completion**: rows 9 to 21 and 23 against a real store: my agent started with `agents.orchestrator.start` as the pilot, then the proven calls through the real binary (as `memory_global.rs` does): search project A then B then both globals, each scope's own notes only; every write action (assert, classify, answer, vocabulary set, withdraw, restore, withdraw-edge) refused with `memory_scope_forbidden` and the store unchanged (compared byte for byte); no scope, `global` alone, unknown project; project list shows every project; a repository in no project; a story session and a non-my-agent orchestrator unchanged (rows 18, 19: the exact refusals of ST-55 today); a retired my agent is bound as a plain session (row 20); row 62: launch by my agent refused, by a story session accepted; **verify and write in the decision file** whether the sandbox of a session denies reading `<data>/sessions/<id>/` (DA F-10); the unbound caller unchanged (row 23); the **wrong cases**: drop the `!released` check, row 20 fails; let `everywhere` ignore access (T-1 reverted in a scratch copy), row 12 and 13 fail; derive `reads_all` from the role word instead of the label, row 19 fails (an orchestrator of A reads B). `scripts/ci.sh` scoped to `arbitre` green.
- **Effort**: M (60).

### T-3 : Say, thread and pass · PR 2
- **Zone**: Core / Full (`pass` writes a message to a session). **Refs**: RG-ST71-1.1, 3.1, 3.2, 4.1 to 4.3; INV-ST71-3, 4, 5; matrix rows 1 to 6, 24 to 48.
- **Dependencies**: T-1; A-2 answered (default: pilot-gated `pass`).
- **Deliverable**: `agents_orchestrator.rs`: `say` reads `cites`, `relay_project`, `relay_text` (one small input reader), validates with T-1, writes the chat fields; `thread` rows gain `cites`, `relay_project`, `relay_text`, `relay_push`, `relay_state`, `relay_waiting_on` (reads the `relay` category and the pushes already read; the target session's `state_now` from the states of all non-released sessions); `pass` under the launch lock (checks in the order of RG-ST71-4.2, one apply: `new_push` and the `agents/relay/<id>` record); `agents.rs`: descriptor (`pilot_only`) and dispatch, the new `say` inputs and `thread` output fields in the descriptors; `agents_wake.rs`: `new_push` `pub(super)`.
- **Completion**: rows 1 to 6 and 24 to 48 against a real store with `SimLauncher`: start `my:agent` (no `agents/chantier` record, second start refused, restart after retire, a story at its cap, no merge deposit, a repository outside every project); say with text, cites and relay stored field by field; every bound of rows 26 and 36; malformed cites; the project orchestrator's relay refused; `thread` rows carry the fields and an unpassed relay has empty `relay_push`; `pass` writes exactly one push (origin `pilot`, the stored text prefixed, state `pending`) and one relay record in the same apply; the tick delivers and the row says `delivered`; the second pass is `relay_done` and a pass racing another (two threads) leaves one push (the lock covers check and write; the test kills a missing check); an unknown message, no orchestrator (and no relay record written), no push capability, a call from a proven session refused (`pilot_only` catalogue test); extra input `text` ignored; a pass from a released my agent's message accepted; the restart property (PROP-ST71-1): rebuild the store, stop and wake, retire and restart, the rows read back byte for byte; a thread of 200 rows with 5 cites and a relay each is timed (R-4) and the figure goes to the decision file; the **wrong cases**: let `pass` take the text from the input, row 45 fails; drop the `relay_done` check, row 39 fails; let `say` write the push itself, INV-ST71-5 test fails; let a project orchestrator set a relay, row 35 fails. `scripts/ci.sh` scoped to `arbitre` green.
- **Effort**: L (90).

### T-4 : End to end, documents · PR 2
- **Zone**: Generic (tests, docs). **Refs**: all of PR 2; PROP-ST71-1.
- **Dependencies**: T-2, T-3.
- **Deliverable**: `crates/cli/tests/agents_orchestrator.rs`: one scenario through the binary: the pilot starts my agent; sends a message; the tick delivers; my agent (proven caller) lists projects, searches a scope, says text with a cite and a relay; the thread reads it; the pilot passes; the project orchestrator's thread shows `via my agent: ...`; a write attempt by my agent is refused. `docs/decisions/ST-71-my-agent.md` (the why: the label, the amendment and its alternatives, the proposal then pass, cards as references, the relay record, the PL note that A-1 and A-2 answers are recorded); `docs/decisions/ST-55-global-memory.md`: a pointer line to the amendment; `CONTRIBUTING.md`: ids, record `agents/relay`, chat fields, action `pass` (`pilot_only`), glossary (`my agent`, `cite`, `relay`, `pass`, `reads everywhere`).
- **Completion**: `scripts/ci.sh` green; the PR body states the wrong cases tried, the answers of A-1 and A-2, and where the trade-offs are in the code; draft PR, marked ready when green.
- **Effort**: M (50).

### T-5 : Read model and words (UI, pure) · PR 3
- **Zone**: not Rust. **Refs**: RG-ST71-5.1 to 5.3; PROP-ST71-2; matrix rows 49 to 54, 57, 59.
- **Dependencies**: none to write; **PR 2 merged** to ship (the action and the thread fields must be in the catalogue; the screens grey them otherwise).
- **Deliverable**: `orchestrator.ts`: `ThreadRow` gains `cites` and `relay`; `toThread` reads them (a malformed cite kept as `null`-able entry, not thrown); `splitCite`, `toNoteCard`, `relayWords`, `suggestions`; constants `MY_AGENT`, `PASS`; `greyed.ts`: remove `overview`; tests in `orchestrator.test.ts` and `greyed.test.ts`.
- **Completion**: `npm test` (node --test) with literal strings: the seven relay sentences, the five cite splits, the 60-character label with ellipsis, unavailable note for a refusal and for `withdrawn`, suggestions with zero and two orchestrator rows, the "my agent is working" words; a malformed row is dropped or kept as documented; the **wrong case**: swap two relay sentences, the test fails.
- **Effort**: S (40).

### T-6 : The My agent panel · PR 3
- **Zone**: not Rust. **Refs**: RG-ST71-5.1 to 5.3; matrix rows 50 to 58.
- **Dependencies**: T-5.
- **Deliverable**: `screens/MyAgent.tsx` (panel header, state line, thread with `Bubble` named "My agent", chips and cards, relay card with **Pass it**, suggestion chips, `MessageBox`, Start my agent with the repository select, Retire with confirmation); `screens/Orchestrator.tsx`: `Bubble` gains a name prop (default "Orchestrator"); `screens/Overview.tsx` (the only consumers of `useOrchestrators` are Overview and Project, both read `byProject.get(<declared name>)`, so the `my:agent` row cannot reach a project card): two columns (panel left, Projects right), the `my:agent` row kept out of the project cards, the greyed `overview` stub removed; every action greyed with its story when the catalogue lacks it; chips read `arbitre.memory.read` as the thread is shown.
- **Completion**: `npm run build` (typecheck included) clean; by hand against `arbitre serve` on a scratch store: start my agent, send, see delivery words, an answer from a scripted `say` with two cites (one global, one unavailable) and a relay, open a chip, pass the relay with the window open, see it delivered; window closed: Pass it and Send say why, nothing prompts; keyboard: Tab, Enter on chip, suggestion, Pass it; a seeded thread of 200 rows with 5 cites each is opened and the load time written in the PR (R-4). Screenshot of 01a in the PR body next to the frame.
- **Under-engineering (DA F-11)**: a cite is the agent's text: the chip builds the read call with the store's existing call helper or `URLSearchParams`, never by concatenation (an id `x&project=y` must not add a parameter); a `node --test` row with `&`, `#`, a space and `/` in id and scope.
- **Effort**: L (90).

### T-7 : Rebuild, documents · PR 3
- **Zone**: not Rust. **Refs**: all of PR 3.
- **Dependencies**: T-6.
- **Deliverable**: `npm ci && npm run build`; `crates/web/dist` committed; the line for the interface fiche in `docs/decisions/ST-71-my-agent.md`; `.ctdd/stories/ST-45/wireframe/README.md` item 2 of 01a: the "Stub" note replaced by "Real (ST-71)".
- **Completion**: `scripts/ci.sh` green (the "committed build = sources" check passes); the PR body states the wrong cases tried and the open arbitrations; draft PR, ready when green.
- **Effort**: S (30).

## Execution order

```
PR 1:  T-1                                  (crates/agents + crates/memory, pure; merge first)
PR 2:  T-2 ──→ T-3 ──→ T-4                  (crates/cli; after PR 1; A-1 and A-2 answered)
PR 3:  T-5 (parallel to PR 2) ──→ T-6 ──→ T-7   (crates/web; merge after PR 2)
```

## C-TDD invariants to verify after implementation

| Invariant / Property | Tasks | Verification |
|---|---|---|
| INV-ST71-1 | T-1, T-2 | rows 9 to 13, 20, 22; wrong cases: `everywhere` allows write, drop `!released` |
| INV-ST71-2 | T-2 | rows 18, 19, 23; wrong case: reads_all from the role word |
| INV-ST71-3 | T-3 | rows 37 to 45; wrong cases: text from input, drop `relay_done` |
| INV-ST71-4 | T-3 | rows 1, 2, 7: start, label cannot be a project |
| INV-ST71-5 | T-3 | `say` writes no push and no note: store compared before and after |
| INV-ST71-6 | T-5, T-6 | row 51: the card shows memory's text; an invented id shows "not available" |
| PROP-ST71-1 | T-3, T-4 | rebuild, stop and wake, retire and restart |
| PROP-ST71-2 | T-5, T-6 | `node --test` of every sentence; the build |
