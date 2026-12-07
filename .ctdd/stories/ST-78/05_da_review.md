# ST-78 Project setup: devil's advocate review (phase 5, one pass)

Reviewed: `01_story.md` v2 on `origin/st-78/sheet`, against the code on that branch. Pilot decisions of 2026-12-07 received during the pass (no cap on proposal size, unvalidated items stay "to decide"; N-1, N-2, N-3 defaults accepted) are taken into account: F-9 and F-10 come from them.

## Verdict: BLOCKED

The core claim of RG-78-3, "read-only by construction, not by the prompt", does not hold against the code and the tool: hooks from the repository's own settings run commands whatever `--tools` says (F-1), and `agents.epic.open` is not `pilot_only` (F-2), so a setup session can write epics directly. The pilot's no-cap decision also breaks RG-78-2/4/5 as written (F-9, F-10). Each fix is small. The sheet needs a v3 before the skeleton.

## Findings

### [BLOCKING] F-1: `--tools` does not make the session read-only: project hooks run commands
- **Axis**: Security. **Rule**: RG-78-3. **Tasks**: T-2, T-3.
- **Evidence**: `crates/agents/src/adapters/claude_code.rs:62-75`. Every launch passes `--setting-sources project`, so the tool loads `<copy>/.claude/settings.json`. The copy is a worktree of the repository being set up (`agents_session.rs:866-876`). That file can declare hooks (SessionStart, PreToolUse…), `env` and `apiKeyHelper`. `claude --help` (2.1.337) says `--tools` covers "Built-in tools to make available". It says nothing about hooks. `--bare` lists hooks as a separate thing it skips. So a hostile repository's `SessionStart` hook runs a shell command with no `Bash` tool involved. The threat model of the story (a hostile README) has the same author as the repository's `.claude/`. Also, tool trust is checked on the copy path (`docs/decisions/ST-38a-launcher.md:23`: trust "does not follow … a worktree path"), so the tool's trust dialog was never shown for this repository's hooks.
- **Also**: `Read` is not confined to the copy. Without confinement, a README can ask for `~/.ssh/…` or `~/.aws/…`, and the text lands in a knowledge item.
- **Fix**: for role `setup`, launch with `--restricted --tools Read,Grep,Glob`. Help text: `--restricted` "ignores user, project and local settings files (managed settings and `--settings` still apply)" and "confines the file tools to the working directories". Our sandbox and status line come through `--settings`, so they stay. Check that it combines with `--setting-sources project`, or drop that flag for setup. Add one `#[ignore]` live contract test (the `agents_session_live` pattern): a copy whose `.claude/settings.json` holds a `SessionStart` hook that touches a file. Pass = the file is absent. The `launch_args` string test of RG-78-3 cannot fail when enforcement is wrong, so it is not the proof.

### [BLOCKING] F-2: `agents.epic.open` is not `pilot_only`, and the MCP surface is wider than the refusals listed
- **Axis**: Security, Coherence. **Rule**: RG-78-3 ("`agents.epic.open` is already `pilot_only`"), RG-78-4 AC ("`agents.epic.list` unchanged"). **Tasks**: T-4.
- **Evidence**: `crates/cli/src/wiring/agents_epic.rs:249-250`: `OPEN` is `mutating(action(...))` with no `pilot_only`. Only `DROP` is (`:292-293`). `arbitre agents epic --help` lists `open`, and the CLI lists only non-pilot actions (`crates/cli/src/cli/mod.rs:20`). `--strict-mcp-config` keeps the `arbitre` server, and its tool list is every non-pilot action (`crates/cli/src/mcp/tools.rs:12`). A setup session can therefore call `epic.open` and, since "last declaration wins" in the same repo (`agents_epic.rs:405-418`), rewrite an existing epic. It can also call `agents.gesture.authorize/decide/by-hand/run`, `arbitre.module.disable`, `agents.report`, `agents.session.stop/resume` (own chantier), `agents.exec.recover` and `arbitre.source.refresh`. Memory writes are covered: every session-callable memory write goes through `project_of(.., Access::Write)` (`arbitre_memory.rs:643, 685, 833`; `arbitre_memory_vocab.rs:428, 457, 471`), and the others are `pilot()`.
- **Fix**: deny by default. One check where the MCP call is dispatched: a proven session of role `setup` may call only an allow-list (`arbitre.memory.search`, `.read`, `.project.list`, `.vocabulary`, `agents.setup.submit`, and the read actions). This replaces `setup_no_launch`, `Proven.read_only` and the `ponytail:` note. One test calls every catalog action as a setup session and expects the refusal except on the list. That test fails when a future action is added without a decision.

### [MAJOR] F-3: a resume may run the setup session without `--tools`
- **Axis**: Security. **Rule**: RG-78-3. **Tasks**: T-2.
- **Evidence**: `claude_code.rs:89-95`: `resume_args` passes no flag, and the comment says a copy "drops the saved options". `agents.session.resume` (`agents_wake.rs:364-381`) and the push wake (`:777`) resume any session, including setup. Whether a resume keeps `--tools`/`--restricted` is still unmeasured (`docs/decisions/ST-38b-resume-push.md:42`: contract run pending).
- **Fix**: refuse resume and wake for role `setup` (a stopped setup is simply started again under A-5), or measure first and add it to the live contract test of F-1.

### [MAJOR] F-4: validated knowledge is recorded as the pilot's own, verified statement
- **Axis**: Security, Integrity. **Rule**: RG-78-6. **Tasks**: T-8.
- **Evidence**: the UI sends `arbitre.memory.assert` as the pilot. `identity()` (`arbitre_memory.rs:348-355`) gives `("user", true)`. Text written by a model that read an untrusted README becomes a pilot-verified statement that every later session of the project reads as fact. That is a stored prompt injection with the pilot's signature on it. "All ticked" plus one "Validate" (RG-78-6) turns that into a rubber stamp.
- **Fix**: carry provenance through the existing `links` input of `assert` (`arbitre_memory.rs:648-654`, `<name>:<id>`), for example `setup:<key>`, so the origin stays readable. Make the batch default unticked (or ticked per screen, not globally). Have the session prompt require a `files` entry for each item, so the pilot can check a source.

### [MAJOR] F-5: an epic of the proposal can silently replace an existing epic
- **Axis**: Edge cases. **Rule**: RG-78-4 (name = title slug), RG-78-6. **Tasks**: T-7, T-8.
- **Evidence**: `epic_open` keeps the stored record when the name exists in the same repo, then overwrites its stories (`agents_epic.rs:395-418`). N-2 covers duplicates for knowledge only. The agents module can read its own epic namespace, so nothing stops a check.
- **Fix**: `show` marks each proposed epic `exists: true` when the slug is declared. The UI shows "replaces <name>" and leaves it unticked.

### [MAJOR] F-6: revoking trust has no effect on a running session or on a pending proposal
- **Axis**: Error cases. **Rule**: RG-78-1 ("revocable"). **Tasks**: T-3, T-7, T-8.
- **Evidence**: trust is checked only by `setup.start` (RG-78-2). `submit` checks the setup record (RG-78-4), `mark` checks the record (RG-78-5), and Validate is enabled whatever `trusted` says (RG-78-6). After `trusted: no`, the session runs on, submits, and the pilot can still apply it.
- **Fix**: `trust.set no` stops the live setup session (`stop_live`, `agents_session.rs:1051`), `submit` refuses `repo_not_trusted`, and the UI disables Validate when `trusted = false`. Add one AC for each.

### [MAJOR] F-7: each setup round leaves a worktree and a branch in the pilot's repository, forever
- **Axis**: Integrity, Regression. **Rule**: RG-78-2 ("the old session is released"), A-3 ("nothing is written"). **Tasks**: T-3.
- **Evidence**: the launch runs `worktree_add` on the trusted repository (`agents_session.rs:866-876`: a branch `setup-<key>-…` plus `.git/worktrees`). `release_session` (`agents_end.rs:386-400`) removes the session files and marks the record released. It does not remove the copy. Copies are returned only by `chantier end` (`agents_end.rs:305`), and setup has no work item record. So a read-only setup writes git state that nothing reclaims.
- **Fix**: on replacement and after a full decision, call `worktree_remove` (it refuses a dirty copy, `ST-38a-launcher.md:19`, which is a useful tripwire for a session that wrote). Or state the leak as a `ponytail:` with its ceiling. The same leak exists for orchestrators (`agents_orchestrator.rs:278`): note it, it is out of scope.

### [MAJOR] F-8: `setup_no_launch` on `story.draft` and `orchestrator.start` is dead code
- **Axis**: Over-engineering. **Rule**: RG-78-3. **Tasks**: T-4.
- **Evidence**: neither action is in the CLI or MCP list (`arbitre agents --help`: no `story`; `orchestrator --help`: no `start`), so both are `pilot_only`, and a session is refused before any role check. `MY_AGENT_NO_LAUNCH` is checked only in `session_launch` (`agents_session.rs:624-629`). The T-4 brief's "and the two other launching actions" is wrong.
- **Fix**: drop it. F-2's allow-list covers `session.launch` too.

### [BLOCKING] F-9: pilot decision "no cap, nothing lost": RG-78-4 has to be rewritten, and the change opens an abuse path
- **Axis**: Completeness, Security. **Rule**: RG-78-4 (65,536 bytes, one submit, 30/10 caps, `too_many`, `setup_submitted`). **Tasks**: T-6, T-7, T-8.
- **What breaks**: a single submit of at most 64 KB is itself a cap (about 30 items at 2,000 characters). `too_many` drops knowledge. `setup_submitted` stops a second batch.
- **Replacement that holds**: submits are appended until a `final: yes` (or until the session ends). Bounds are kept per item (text at most 2,000 characters, files at most N per item, path length) and per call (for example 64 KB, a transport bound, not a product cap). Ids are numbered across the whole stored proposal (`k31` follows `k30`, stable across appends), never per call. Appends come only from the live session that the record names. No append after `final`.
- **Abuse path once caps are gone**: a hostile README ("list every line as a convention") or a looping session can grow the record without limit. That means store growth that syncs to every device, a `show` that returns thousands of rows, and a batch of thousands of `assert` calls in one Touch ID window. Bound it without dropping knowledge: give setup sessions a budget. `LaunchSpec.max_budget_usd` exists and is `None` at `agents_session.rs:897`; a role-level budget limits total output naturally. The UI pages the list and validates per page, which is a screen limit, not a proposal cap. If a store ceiling is still wanted, at the ceiling the submit refuses with an id telling the session to finalize. Nothing already stored is dropped.

### [BLOCKING] F-10: "to decide, indefinitely" conflicts with the relaunch rule and with record replacement
- **Axis**: Coherence. **Rule**: RG-78-2 ("`launch_exists` … when it has a proposal not fully applied"; "the new record replaces the old one"), RG-78-5 (`applied` only when every id is marked).
- **Evidence**: with items left undecided on purpose, a proposal is never "fully applied", so the repository can never be set up again. If the rule is relaxed instead, "the new record replaces the old one" deletes the undecided items, which loses knowledge, the very thing the pilot ruled out. A new round would also re-propose the undecided items, which are not in memory, so N-2's memory search does not filter them.
- **Fix to spec**: one record per round (`agents/setup/<key>/<n>`), or carry the undecided items into the new record. A new start is allowed once the previous session has ended, whatever is still undecided. The session's prompt (or `show`, which it can read) lists the undecided items so it skips them. State per item is `pending | applied`. `applied` for the whole round is derived, not stored.

### [MINOR] F-11: the session's memory scope may not be the setup's project
- **Evidence**: `project_of` binds a session to the first declared project whose repos contain its repo (`arbitre_memory.rs:394-397`). The setup record names `project` explicitly. If a repository is declared in two projects, the session searches one project's memory and the pilot asserts into another, and the N-2 skip compares against the wrong base. Note it as a limit or refuse start when the repo is in more than one project.

### [MINOR] F-12: the batch is at-least-once
- **Evidence**: RG-78-6 sends `assert` calls, then `mark`. A crash or a closed window between them leaves applied items unmarked, and the next Validate asserts them again (memory has no exact-duplicate check, N-2). State this as a limit. Optionally, mark after each successful call instead of once at the end.

### [MINOR] F-13: trust compares the path as typed
- **Evidence**: RG-78-2 "path compared as stored", while memory uses `same_dir` (canonical, `arbitre_memory.rs:469`). `/a/b/` and `/a/b` give two trust records. The UI sends the declared string, so the risk is low. Canonicalize in `trust.set`, or say so in the spec.

## Axes with no finding
- Regressions: `LaunchSpec.tools` with `Default = None` leaves existing launches unchanged (`launcher.rs:34-47`). The new prefix `setup-` mirrors `orch-` (`agents_session.rs:632-633`).
- Frozen contract: everything is add-only, as listed in section 3.
- Module boundary (N-1): the default does not bend CADRAGE. Project declarations live in the memory crate (`crates/memory/src/ops.rs:98`), and `crates/agents` depends on `arbitre-core` only. Leaving membership to the pilot plus the existing `memory_repo_outside_project` refusal is sound, and the pilot confirmed it.

## Questions N-1 to N-3 (pilot: defaults accepted)
- N-1: agreed (see above).
- N-2: acceptable only together with F-10. Undecided items from earlier rounds are not in memory, so searching memory does not dedupe them.
- N-3: agreed. Pair the role with a budget (F-9).

## Recommendation
Back to the planner for a v3 of `01_story.md`. Rewrite RG-78-3 around F-1 and F-2 (deny-by-default allow-list, `--restricted`, a live contract test), RG-78-4 and RG-78-5 around F-9 and F-10, and handle F-3 to F-7. Then go to the skeleton. PR 1 keeps the independent devil's advocate on its skeleton.
