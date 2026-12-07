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

## Correction to iteration 1 (coordinator check, before iteration 3)

F-1 above is **withdrawn**. `vocabulary.set`, `.vocabulary.remove`, `.answer`, `.seen`, `question.list` and `question.show` are `pilot_only` (`arbitre_memory_vocab.rs:706-722`, test `the_action_lists_name_exactly_the_pilot_only_ones`); `check_pilot` refuses them to the CLI and the tool server (`main.rs:115`, `mcp/call.rs:109`), so no session reaches them. The guard `my_agent_writes_nothing`, rows 60 and 61 and arbitration M8 are removed; INV-ST71-1 rests on `reach::everywhere` refusing `Write` for every scope-taking action. Applied below: every "writes" claim is checked against `pilot_only` first.

## Iteration 3 (independent pass by a second agent; specs v2, plan v2): PASSES WITH RESERVATIONS

Method: code read on `origin/st-71/story`; each claim traced to a file and line. Checked true and not repeated: `orchestrates` has one write site (`reserve`, `agents_session.rs:734`, fed by `launch_orchestrator` only; `start_of` sets it empty, so `agents.session.launch` cannot forge it); `agents.orchestrator.start` and `retire` are `pilot_only`, and `validate_project` (`orchestrator.rs:23`) accepts `my:agent` (trimmed; no `:` rule there), so the label starts through the existing action and a session cannot call it; `check_unique` keys on the label and ignores released records (`agents_session.rs:710`); a released record still verifies its token (`caller_with`), so `!released` is needed and sufficient; `say` already refuses a released caller (`agents_orchestrator.rs:373`); `thread` is refused to any proven session (`:289`); `pass` gets the window from `pilot_only` (`gate.rs:88,207`); note ids are hashes (`memory/key.rs:93`), so splitting at the first `@` holds; the my agent prompt is about 600 characters, far under `PROMPT_MAX` (the test pins it).

### [BLOCKING] F-7 : `cites` cannot be declared as written
- **Axis**: Coherence. **Source**: `crates/core/src/catalog.rs:200` (an optional list input is refused) vs RG-ST71-3.1 "optional input `cites`, a list". **Task**: T-3.
- **Proof**: a catalogue with that descriptor fails to build, so every binary test fails, not only `say`. The same line closes F-4: with the list required, `conforms` refuses a non-list (`input_invalid`) on the tool server (`mcp/call.rs:59`) and the serve route (`routes.rs:285`), and an absent list is filled with `[]`.
- **Fix applied**: specs 3.1, archi interfaces, plan T-3 (required list; F-4 closed by verification, no fallback).

### [MAJOR] F-8 : "writes none" is bypassed by a launched child
- **Axis**: Security. **Source**: `agents.session.launch` is not `pilot_only`; `session_launch` (`agents_session.rs:571`) takes `repo` from input whoever calls (ST-50 spec 1.3). A child on a repository of project B is proven and bound to B (`project_of`), so it asserts and withdraws in B. **Task**: T-2.
- **Fix applied**: RG-ST71-2.3, row 62, error id `my_agent_no_launch` (PR 1 already touches `refusal.rs`), INV-ST71-1 reworded, arbitration A-5 (default: refuse). Other sessions keep launching anywhere (existing, ST-38).

### [MAJOR] F-9 : The pushed text is not the text on the card
- **Axis**: Edge cases, security. **Source**: RG-ST71-4.1 "lines kept"; `push_text` calls `strip_control` (`wake.rs:105-131`; `key.rs:59` drops every `is_control` char, newline included), so `"a\nb"` arrives `"ab"`. INV-ST71-3 and row 45 say the stored text is what is sent. **Tasks**: T-1, T-3.
- **Fix applied**: `relay_text` is one line (collapsed like `doing`); row 45 asserts the push body contains the stored text verbatim.

### [MAJOR] F-10 : A bigger prize behind an unchanged token boundary
- **Axis**: Security. **Source**: `docs/decisions/ST-38a-launcher.md:16` (token in `<data>/sessions/<id>`, 0600, same OS user). Today a stolen session token gives one project; my agent's gives every project and both globals, breaking INV-ST55-4 for that token. **Tasks**: T-2, A-1.
- **Fix applied**: stated in A-1, risk R-10; T-2 checks whether the session sandbox denies reading that directory and records the result in the decision file. Not closable inside this story.

### [MINOR] F-11 : Cite and relay strings are the agent's, trusted in two places
- `relay_project` is compared after trim (`" my:agent"` refused): spec 4.1 and a test case. The chip's read call must not be built by string concatenation (an id `x&project=y` adds a parameter; `validate_cites` allows `&`, `#`, spaces): T-6 line and a test row.

### [MINOR] F-12 : `agents/relay` may be avoidable
- A push key derived from the message (`push-relay-<message id>`) makes "passed" the existence of that push: no category, no record. Rows 39 and 40 hold either way. Left to T-3 (arbitration M9), not imposed.

### [MINOR] F-13 : Row 45 and a failed push
- Row 45's "extra input `text`" is refused by `conforms` before dispatch; reworded. A passed relay whose push `failed` or `skipped` cannot be passed again (`relay_done`); stated in row 39, the pilot writes it in the box.

### Axes without a finding
- Completeness: every RG has a row and a task. Regressions: `Proven` test constructors and `project_list` are listed, `allowed` is untouched. PR self-containment: each PR builds alone (`validate_say` unchanged); only PR 1 touches `crates/agents/` (plus the new id, same PR). Over-engineering: reusing the label is right; the only simplification offered is F-12.

### Verdict
PASSES WITH RESERVATIONS: no blocking finding left after F-7. A-1, A-2 and the new A-5 are for Quentin before T-2 and T-3.

## Iteration 4 (2026-12-07): amendment only

Scope: the answers A-1 to A-5 (all option (a), the written defaults), R-10 as a stated limit, and the merge of plan PR 1 and PR 2 into one server PR. Nothing else re-read.

### [MINOR] F-14 : The stated limit must be in the decision record, not only in the specs
- **Axis**: Completeness. **Source**: `arbitrations.md` A-1, plan T-2 and T-4. **Tasks**: T-2, T-4.
- **Description**: R-10 is written in specs and arbitrations, but the decision file is produced in T-4 and the sandbox check result is an output of T-2; if the check is skipped the limit is stated without its measured part.
- **Fix applied**: T-2 writes the sandbox result into `docs/decisions/ST-71-my-agent.md` as found (the file is created in the server PR).

### [MINOR] F-15 : One PR holds `crates/agents`, `crates/memory` and `crates/cli`
- **Axis**: Regressions. **Source**: plan "Which PRs touch `crates/agents/`", `03_archi.md` decision 6. **Tasks**: T-1 to T-4.
- **Description**: the merge lengthens the review, not the `crates/agents/` diff (T-1's three files); a second writer of that crate merges main in.
- **Fix applied**: none needed; the agents diff stays at `orchestrator.rs`, `refusal.rs` and their test.

### [MINOR] F-16 : "Never a direct send" has no negative test on pushes
- **Axis**: Security. **Source**: INV-ST71-3, rows 44 and 45. **Task**: T-3.
- **Description**: rows 44, 45 cover `pass` being `pilot_only`; INV-ST71-5 covers `say` only. Nothing else asserts that my agent's calls leave the push category unchanged.
- **Fix applied**: the planned INV-ST71-5 test (store compared before and after `say` with a relay) covers it; the end-to-end test also compares pushes before and after my agent's calls.

### Axes without a finding
- Security: A-1 (read only, one scope per call, `!released`), A-2 and A-5 close F-8 and F-10 as designed; R-10 is residual and now explicit, not widened.
- Over/under-engineering, Coherence, Edge cases, Error cases: no finding, the answers equal the written defaults so no row changes.

### Verdict
PASSES WITH RESERVATIONS: no blocking or major finding; F-14 to F-16 applied or covered.
