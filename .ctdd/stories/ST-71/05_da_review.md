# Devil's Advocate review: ST-71, My agent: the cross-project chat

Phase 5 applied as a separate adversarial pass after the documents were written; the `devil-advocate` skill returned instructions only, its 7 axes and severities were followed. The pass was done by the same session that wrote the documents (no second agent was available for this task), so it leans on the code, not on the author's memory: every claim below was checked against the files at `8b3341d`.

## Iteration 1 (specs v1, plan v1): BLOCKED

### [BLOCKING] F-1 : "Writes none" is false: four memory writes take no scope
- **Axis**: Security. **Source**: `crates/cli/src/wiring/arbitre_memory_vocab.rs` `execute` (482-505): `vocabulary.set`, `vocabulary.remove`, `answer` and `seen` call `answer::set_entry`, `answer::remove_entry`, `answer::answer`, `ops::seen` directly; none calls `project_of`. RG-ST71-2.1 and INV-ST71-1 said every write is refused through `project_of(.., Write)`. **Tasks**: T-2.
- **Description**: my agent, the one session that reads everything, could change the shared vocabulary, answer reconciliation questions and mark notes seen.
- **Proof**: `execute` has no scope read for those four arms; the memory spec rows 12 and 13 test assert, classify, withdraw only.
- **Fix applied**: RG-ST71-2.1 item (4) adds an explicit guard for my agent on the four actions; rows 60 and 61; INV-ST71-1 reworded; archi and plan name the guard (`my_agent_writes_nothing`) and its call in `arbitre_memory_vocab.rs`; the existing gap for other sessions is reported as `arbitrations.md` M8 (not fixed here).

### [BLOCKING] F-2 : PR 1 would not compile on its own
- **Axis**: Regressions, Coherence. **Source**: `validate_say(text, doing)` is called at `crates/cli/src/wiring/agents_orchestrator.rs:390`; plan T-1 changed its signature in `crates/agents` while PR 1 touches no `crates/cli` file. **Tasks**: T-1, T-3.
- **Proof**: a signature change in `arbitre-agents` breaks the `arbitre` crate; the plan's own "each PR green by itself" fails.
- **Fix applied**: `validate_say` and `Say` keep their signatures; new pure functions `validate_cites` and `validate_relay` (specs RG-ST71-3.1 and 4.1, archi interfaces, plan T-1).

### [MAJOR] F-3 : The my agent prompt may be cut by `PROMPT_MAX`
- **Axis**: Edge cases. **Source**: `orchestrator.rs` `prompt` takes the first 1000 characters; the my agent text carries many instructions, the last one being the never-merge rule. **Task**: T-1.
- **Fix applied**: row 8 and T-1 assert the text is not cut (its last sentence is present).

### [MAJOR] F-4 : `cites` sent as a non-list is silently dropped
- **Axis**: Error cases. **Source**: `strings(input, key)` returns an empty list for any non-list value (`arbitre_memory.rs:296-312`, same helper pattern as `agents.rs:249`). **Task**: T-3.
- **Fix applied**: plan T-3 under-engineering list: verify whether the schema layer refuses it, else `say_invalid`.

### [MAJOR] F-5 : Raising `arbitre_memory.rs` to Full is a cost nobody wrote down
- **Axis**: Over/Under-engineering. **Source**: `zones.toml` of ST-41, 42, 49, 55 list it Std; CONTRIBUTING: the strictest declaration wins. **Task**: T-2.
- **Fix applied**: plan risk R-9 and `arbitrations.md` M8.

### [MINOR] F-6 : Consumers of `agents.orchestrator.list`
- **Source**: `useOrchestrators` is used by Overview and Project only, both read `byProject.get(<declared name>)`; a `my:agent` row cannot reach a project card (checked in `orchestrator.ts`, `Orchestrator.tsx`, `Overview.tsx`). **Fix applied**: noted in T-6.

## Claims checked and found true
- `ops.rs:115` refuses a project name containing `:` (`memory_invalid`); the label cannot be declared.
- `reach.rs:15-34`: a bound caller passes only for its own scope, or a read of its environment's global scope (line 23); `project_of` (`arbitre_memory.rs:384-449`) derives `own` from the session repository and refuses `memory_no_project`; the `allowed` call is at 445.
- `trace_action` (824-850) reaches `project_of(.., Write)` when `session(env)` is `Some`: withdraw, restore and withdraw-edge are covered by the amendment.
- `project_list` (853-870) narrows a bound session to its own project.
- `freshness` (551-581) already reads a note's files in the caller's copy only for the same repository, else the default branch: no change needed.
- `caller()` returns a released record (`recs` does not filter), so `reads_all` needs `!released`.
- `session_send` is `pilot_only` and writes through `new_push` (file-private, `agents_wake.rs:856`).
- `project.set` is the only `pilot_only` memory action (test at `arbitre_memory.rs:928`).
- Line numbers in the specs come from `sed` and `grep` at `8b3341d`; they may drift by a few lines.

## Iteration 2 (specs v2, plan v2): PASSES WITH RESERVATIONS

No blocking or major finding left. Reservations, all for Quentin and stated in `arbitrations.md`: A-1 (the amendment is a security decision), A-2 (direct pass), M8 (four scope-less writes open to every session today, to schedule as a separate security fix). Not verified without running code: that note ids contain no `@` (R-2: T-3 asserts it on a real note id) and that MCP list-typed inputs are schema-checked (F-4).
