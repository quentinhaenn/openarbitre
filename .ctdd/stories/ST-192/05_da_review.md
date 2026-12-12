# ST-192: Devil's advocate review

Read: `01_story.md` (pilot decisions D-1..D-3, Q-1..Q-6 settled, card amendments), `zones.toml`, `laws/agents.law` and `laws/agents.spec`, `AGENTS.md`, and the code it touches: `crates/agents/src/adapters/claude_code.rs`, `launcher.rs`, `session.rs`, `setup.rs`, `triage.rs`, `story.rs`, `machine.rs`, `chantier.rs`, `orchestrator.rs`; `crates/cli/src/dispatch.rs`, `call.rs`, `mcp/call.rs`, `mcp/tools.rs`, `serve/expose.rs`, `wiring/agents_session.rs`, `agents_setup.rs`, `agents_orchestrator.rs`, `agents_chantier.rs`, `agents_scope.rs`, `anvil_forecast.rs`. Measured: `tools/list` of the release binary on a scratch store (97 tools; 113 once `code`, `law`, `diff`, `prs` are enabled; every card action exists under its `_` name); `claude --help` for `--setting-sources` and `--permission-mode`. Pilot decisions are taken as given; where one rests on a fact the code contradicts, the finding is addressed to the pilot.

## Verdict: go with fixes

The core holds. Every launch goes through `launch_of` (`agents_session.rs:866`): session launch, orchestrator, setup, triage, story, machine (`agents_chantier.rs:1418`). The executor's `lease.launch` runs a pilot-authorized command, not a session. Resume and wake only call `launcher.resume` with the saved options (`claude_code.rs:137`). The MCP `tools/call` path reaches `Dispatcher::confined` (`mcp/call.rs:104` → `call.rs:56` → `dispatch.rs:157`), and so does a proven CLI session (`call.rs:27-34`). Sub-agents of a session share its MCP server, so they get the same identity and the same gate. Pilot-only stays sealed: `check_principal` refuses `pilot_only` to everyone but `Pilot` (`core/src/module.rs:227`), and `Pilot` on HTTP needs presence (`expose.rs:49`).

There are two blockers. Q-1 assumes Anvil opens pull requests, and it does not (DA-1). The tests-first plan cannot run, because the gate breaks dozens of existing launch tests that the fresh coder is not allowed to touch (DA-3). The important findings are fixes to the sheet.

## Findings

### DA-1 [blocking, to the pilot] No card can open a pull request; Q-1's premise does not hold
- **Where**: Q-1 amendment ("Anvil reads pull requests and opens them"), deny `Bash(gh:*)`, story-writer row.
- **Evidence**: the `prs` module has `prs.list`, `prs.refresh`, `prs.merge` (pilot), `prs.account.*` and `prs.version`, and nothing that opens a PR (`rg '"prs\.' crates/cli/src/wiring/prs*.rs pulls.rs`). The story-writer's first instruction says "in your own worktree, and open a pull request" (`story.rs:16`, `:50`). With `gh` denied and `agents_gesture_authorize` on no card, the only route to a PR is gone: the executor running a command the pilot authorized, scope `draft` (`gesture.rs:17`). `agents_gesture_by-hand` (a step only the pilot can do: secret, console) is also dropped from every card. The sheet says nothing about it, and "Changing which actions exist" is out of scope.
- **Fix to the sheet**: the pilot picks one. (a) Add `agents_gesture_authorize` to story-writer (and to codeur if a codeur is ever asked to open a PR): the pilot authorizes `gh pr create`, the executor runs it, and `gh` stays denied to the session. This is the smallest fix and is consistent with "never through gh". (b) Narrow the deny to `Bash(gh pr merge:*)` and let `auto` judge the rest. In both cases, say whether `by-hand` is dropped on purpose, and correct the Q-1 sentence.

### DA-2 [important] A resumed or restarted session gets a changed card without acceptance
- **Where**: RG-192-10, "A resume or a wake is not gated (it runs with the settings written at launch and adds no right)".
- **Evidence**: the MCP gate and `tools/list` read the card compiled into the binary (RG-192-6, 7; architecture: `card_of(view, caller)`). A resume starts a new `anvil mcp` process from the current binary, because `mcp.json` names `current_exe` (`agents_session.rs:657-662`). After a binary update, the resumed session sees and calls the new card's actions, while the project only accepted the old digest. So the sentence "adds no right" is false. The settings file keeps the old allow rules: in `auto`, an action the new card adds has no allow rule and is left to the classifier.
- **Fix**: stamp the launch's card digest on the session record (field `card`). `confined` and `list` compare it with the current card digest. On a mismatch they refuse every action with `permissions_not_accepted` (message: relaunch after accepting). Add one test: the record says digest A, the card says B, the call is refused.

### DA-3 [blocking, plan] The tests-first split cannot run: the gate breaks the existing launch tests
- **Where**: Plan T-3, T-4, T-6 (TF: "a fresh Haiku coder makes them green without touching a test"), Architecture "Fixtures".
- **Evidence**: once T-4 lands, every existing launch test without an acceptance record is refused `permissions_not_accepted`. Once T-6 lands, every seeded session whose role has no card (e.g. `developer`, `x` in the wiring tests) is refused every action `role_has_no_card`. Launches are in `crates/cli/tests/agents_session.rs` (71 matches of `launch`), `agents_chantier.rs`, `agents_wake.rs`, `agents_orchestrator.rs`, `agents_setup.rs`, `agents_triage.rs`, `serve_agent.rs`, `project.rs`, `item_project.rs`, and in `src/wiring/agents_chantier_tests.rs` (141), `agents_orchestrator_tests.rs`, `agents_wake_tests.rs`, `agents_story_tests.rs`, `agents_limit_events_tests.rs`. The "fixture of `agents_session_tests`" named in T-4 does not exist (`crates/cli/src/wiring/agents_session_tests.rs`: no such file). A coder who may not touch tests either stalls or edits them, and the `git diff --name-only` check then flags the run.
- **Fix**: add a task T-0 for the story session, before T-3. It adds a shared fixture helper `accept_cards(store, project)` (plus `unassigned`), calls it in every launching fixture, and moves ad hoc roles to card roles. Name the files above in its brief. The red tests of T-3/T-4/T-6 then fail only for the new rules. Fix the T-4 reuse pointer (`crates/cli/tests/agents_session.rs`).

### DA-4 [important] RG-192-14 hides behaviour changes
- **Where**: RG-192-14 ("every existing setup and triage test passes unchanged in what it asserts"), RG-192-7.
- **Evidence**:
  - `triage.rs` test `another_session_may_not_propose_but_keeps_its_other_actions` asserts that a story-writer may call `inbox.list`. The story-writer card does not list it, so the assertion must change.
  - `confined_roles_are_setup_and_the_triager_only` asserts `confined("story-writer") == None`. Every card now writes rules.
  - A non-triager calling `inbox.propose` gets `triage_forbidden` with "`<role> may not call <action>`" today (`triage.rs:62-68`); RG-192-7 gives it `role_forbidden`, a changed error id.
  - The orchestrator can call `agents.session.launch` today (only my-agent is refused, `agents_session.rs:737-742`), and its card drops it.
  - The memory-line exclusion is keyed on `triage::ROLE` (`agents_session.rs:926`).
- **Fix**: RG-192-14 lists these tests as rewritten and states the id change for other roles. The pilot confirms that the orchestrator no longer launches sessions.

### DA-5 [important] "The project of its repository" is wrong for three launches and ambiguous for a fourth
- **Where**: RG-192-10, Q-4.
- **Evidence**:
  - The orchestrator start takes `project` and `repo` separately (`agents_orchestrator.rs:229-236`), so an orchestrator of project A launched on a repository of B is checked against B.
  - My-agent belongs to no project (`orchestrates == "my:agent"`): its check falls to `unassigned`, or to the project of whatever repository it is given.
  - Setup carries its own `project` and runs before the repository is registered (`agents_setup.rs:347-360`), so it always needs `unassigned`.
  - `ProjectOf::of_repo` returns `None` for a repository in two projects (`agents_scope.rs:21`, `:33-44`). Its acceptance silently becomes `unassigned`, while Settings shows it under both projects.
  - Nothing refuses a real project named `unassigned`, which would share the pseudo-project's record key. `my:agent` uses `:` to avoid exactly this (`orchestrator.rs:21`).
- **Fix**: RG-192-10 resolves the project as follows. Orchestrator: `orchestrates`. My-agent: `unassigned`, stated. Setup: its `project`. Any other role: `of_repo`. A repository in two projects is refused `project_ambiguous` (or `unassigned`, stated). The pseudo-project gets a key no project can carry, or `accept` refuses a registry project named `unassigned`. Add one test per case.

### DA-6 [important, to the pilot] `auto` makes the ST-141 ceiling reachable, and `Bash(gh:*)` is a speed bump
- **Where**: D-3, Q-1 deny, AC-4 "the local CLI unchanged".
- **Evidence**:
  - Today a non-confined background session in `default` mode cannot run any Bash: it waits for a prompt nobody answers. In `auto`, the classifier decides instead.
  - From Bash, `env -u ANVIL_SESSION anvil …` is `LocalCli` (`call.rs:25-34`) and reaches every non-pilot-only action, 63 of them writing, past the card.
  - `ANVIL_SESSION=<unknown id> anvil …` is `Identity::Unstarted` and passes as an unproven caller (`session.rs:218-224`, `agents_session.rs:504`).
  - `curl` to `anvil serve` with copied headers is `LocalCli` (`expose.rs:49-60`, "every header is free for a local process").
  - The session's data directory holds the store and is not inside the copy, so only the sandbox stops a direct write.
  - `Bash(gh:*)` is a prefix rule on the command text: `command gh`, an absolute path, `sh -c 'gh …'` and a script are all outside it.
  - None of this is new code, but D-3 turns it from unreachable into a classifier call. The card confines Anvil's MCP surface, not the machine.
- **Smallest effective addition**: (1) In Architecture, a `ponytail:` ceiling: "cards confine Anvil actions through `anvil mcp` and a proven CLI; Bash, files and network are the classifier's and the sandbox's (ST-141)". Settings shows that sentence beside Accept, so the pilot knows what is being accepted. (2) Add `Bash(anvil:*)` to the deny rules of `auto` cards. The pre-push hook runs `anvil diff summarize` inside `git`, not as a Bash tool call, so it is unaffected. This blocks the plain path to `LocalCli` at no cost. (3) AC-9 gets a negative case: `gh --version` and `anvil kg search x` from Bash are refused. Closing ST-141 itself stays its own story.

### DA-7 [important] The repository's `.claude/settings.json` adds to the accepted card
- **Where**: RG-192-3 ("exactly one … nothing else"), the digest.
- **Evidence**: `launch_args` passes `--setting-sources project` (`claude_code.rs:102-104`), so the copy's committed `.claude/settings.json` is loaded with the `--settings` file. `claude --help` lists `--setting-sources` (user, project, local) and notes that `--restricted` alone ignores project settings. Its `permissions.allow`, deny rules and hooks add to the card and are not in the digest. This repository has none; other projects may.
- **Fix**: state it as a ceiling in RG-192-3. `agents.card.list` returns `repo_settings: bool` (the copy's base has `.claude/settings.json` with `permissions` or `hooks`), and Settings shows "plus the repository's own settings". Alternatively, verify by a live run whether project-level CLAUDE.md still loads without the `project` source, and drop the source if it does.

### DA-8 [important] Run AC-9 before the skeleton, not after
- **Where**: Origin ("MCP calls in auto were not tried"), AC-9, T-9.
- **Evidence**: the whole design rests on `auto` plus `mcp__anvil__*` allow rules running MCP calls without a prompt. The spike proved Bash only. If `auto` prompts or blocks MCP, D-3 changes (e.g. `dontAsk` for all cards plus built-in tool rules), and with it T-3 and the digest.
- **Fix**: move the AC-9 check, plus the deny check of DA-6 (3), to a spike before T-1: one `claude --bg` with a hand-written settings file. Record the result in the sheet.

### DA-9 [important] A cycle can still name roles that have no card
- **Where**: D-2, RG-192-5.
- **Evidence**: `validate_cycle` accepts any role word (`chantier.rs:120-135`), through `cycle_set` (`agents_chantier.rs:2073-2079`) and phase edits (`chantier.rs:612`). A plain `agents.session.launch` takes any word (`role.rs:54`). Under D-2 such a cycle is accepted, then every phase launch is refused, and the machine path only reports the id (DA-13).
- **Fix**: `validate_cycle` refuses a role word without a card (`role_has_no_card`) at declaration, with one test. Settings lists declared roles (`agents.role.*`) that have no card.

### DA-10 [important] The law will not resolve and two rules cannot fail as written
- **Where**: `laws/agents.law`, RG-192-15.
- **Evidence** (`laws/agents.spec`):
  - INV-01 compiles to `launch_spec.mode enum [Default]`, `\resolve launch_spec.mode - missing`. RG-192-2 forbids a `Default` variant, so the rule names a value that cannot exist, and a test tagged INV-01 cannot fail.
  - REF-01 and REF-02 resolve `launch_spec` to `LaunchSpec` (`launcher.rs:37`), which has no `role` and no card. The refusals happen in `launch_of` on the private `Start`, before any `LaunchSpec` exists.
  - REF-02 has no project, but acceptance is per project.
  - REF-03 rejects with `role_forbidden`, while setup and triage keep `setup_forbidden` and `triage_forbidden` (RG-192-7). It resolves `tool_call` to the MCP `Server::tool_call`, while the check is in `Dispatcher::confined` and also covers the CLI.
- **Fix**:
  - INV-01: `\ensure \not ("default" \in launch_args(launch_spec))`, or a mode in {auto, dontAsk}, tested over every card's argument vector.
  - REF-01 and REF-02: quantify over the launch request, with REF-02 as `card_accepted(project_of(launch), card)`.
  - REF-03: reject with the card's refusal id.
  - Recompile and check that `\resolve` lines are no longer `missing`, then commit `agents.spec`.

### DA-11 [minor] The memory line contradicts three cards
- **Evidence**: `MEMORY_LINE` (`session.rs:236`) tells every memory-capable session to "record findings … with `anvil kg node add`". The devil-advocate, orchestrator and my-agent cards lack it, and the wording invites the CLI form (DA-6).
- **Fix**: add the line only when the card lists `anvil.kg.node.add`, which replaces `ask.role != triage::ROLE` at `agents_session.rs:926`: one rule from the card, DRY. Alternatively, use a read-only variant.

### DA-12 [minor] No prompt means no lead
- **Evidence**: `launch_message` returns `None` for an empty prompt (`session.rs:239-245`), so a prompt-less `agents.session.launch` gets no lead, despite AC-7's "every card's first instruction".
- **Fix**: RG-192-12 states which applies: the lead is sent alone, or there is no message and no lead. Add a test for that case.

### DA-13 [minor] A refused machine launch loses its message
- **Evidence**: `launch_next` keeps only `e.id()` (`agents_chantier.rs:1406-1427`), so "accept them in Settings > Agents" never reaches the pilot after a validation.
- **Fix**: add a `launch_refused_message` field, or have the interface map `permissions_not_accepted` to its message. Name it in RG-192-10.

### DA-14 [minor] "Proven" must exclude an identity mismatch
- **Evidence**: on `agents.*` actions, `confined` lets `identity_mismatch` through to the handler (`dispatch.rs:185-187`), and read handlers such as `agents.epic.list` do not check the caller.
- **Fix**: RG-192-6 and 7 define three outcomes. Verified: the card applies. Unstarted or no session: unproven. Mismatch: refused `identity_mismatch` for any action outside the caller's claimed card. Add one test.

### DA-15 [minor] Card names and messages
- **Evidence**: my-agent's session role is `orchestrator` (RG-192-1), yet "roles are unique across cards" and the record key `scoped(project, role)` need a distinct name. "a <role> session" gives "a orchestrator session" and "a inbox-triager".
- **Fix**: `Card.role` is the card name (`my-agent`), used in the digest, the record key and the messages. Use the message `a session of role <role> may not call <action>`.

### DA-16 [minor] Digest tests
- **Evidence**: T-2's wrong case "drop one allow rule" cannot be built: allow rules are derived from the actions (RG-192-13), and `Card` has no allow field. "Two different cards differ" holds by the `role` line alone.
- **Fix**: wrong cases are an action dropped, a mode flipped, `tools` `None` vs `Some("")`, and a changed derivation prefix (the digest covers derived rules, so a change to the derivation code also changes it). This is the case to keep.

### DA-17 [minor] `tools/list` before the card check, and disabled modules
- **Evidence**: `run` checks module enabled, `pilot_only` and input before `confined` (`mcp/call.rs:91-104`). A forbidden call with bad input answers `invalid_value`, not `role_forbidden`. `code`, `law`, `diff` and `prs` are off in a fresh store (97 tools vs 113).
- **Fix**: the RG-192-7 tests send valid input. Settings marks card actions whose module is disabled. `diff_summarize` is absent from the story-writer and sheet roles, which also push: the hook's failure goes to the PR body (AGENTS.md); state it.

### DA-18 [minor] One PR for nine Full-zone tasks
- **Evidence**: launch, dispatch, MCP list, acceptance, interface, law, plus a fixture migration across about fifteen test files (DA-3). AGENTS.md: "A PR too complex to review is split." The pilot prefers one PR per story.
- **Fix**: keep one PR if the diff stays reviewable. Otherwise split after T-7 (cards, mode, gate, migration) and before T-5/T-8/T-9, keeping the acceptance gate in PR 1 so `auto` never ships unaccepted. The pilot decides.

### DA-19 [minor, YAGNI] `allow` in `agents.card.list`
- **Evidence**: each allow rule is `mcp__anvil__` plus the tool name of an action (RG-192-13), so `allow` repeats `actions`.
- **Fix**: drop `allow` from the output and derive it in the interface, or keep it if the pilot wants to read the exact strings. Nothing else in the cards goes beyond an AC. `Card.refusal` is needed for the setup and triage ids.

## Summary for the sheet

Blocking: DA-1 (pilot: how a card opens a PR; the fate of `by-hand`), DA-3 (task T-0, fixture migration by the story session). Important: DA-2, DA-4, DA-5, DA-6 (pilot: ceiling sentence, `Bash(anvil:*)` deny, negative live case), DA-7, DA-8, DA-9, DA-10. Minor: DA-11 to DA-19.
