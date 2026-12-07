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

## Pass 2 (folded points only, `01_story.md` v3)

Reviewed: v3 sections 3, 4 and 6 against the code on `origin/st-78/sheet` and `claude --help` (2.1.337). Takes into account the pilot's Q-4 decision of 2026-12-07, received during the pass: **no dollar budget for role `setup`; a hard count limit per round of 70 knowledge items and 35 epics, pending items carried across rounds; the per-item and per-call bounds stay.** That decision supersedes RG-78-2 "Budget" and the F-9 line "the budget is the bound".

### Verdict: RESERVES

The four blocking findings of pass 1 are folded in a way that holds against the code. F-1: `--restricted` exists and does what v3 says. F-2: the dispatch point is real and only the MCP door reaches a setup session. F-9 and F-10: the approach is sound. Three new majors come from the folds themselves: a lost update between `submit` and `mark` (P2-1), a symlink escape the live proof does not test (P2-2), and the per-round count limit that is not specified yet (P2-3). They are spec text and one test case, not a redesign, so the skeleton can start once the planner folds them.

### Folds checked

- **F-1 (holds, plus P2-2).** `claude --help` 2.1.337: `--restricted` "removes the built-in tools that run commands or code … and WebFetch unless --tools names them, and ignores user, project and local settings files (managed settings and --settings still apply; add --strict-mcp-config to skip MCP servers too)… confines the file tools to the working directories". Our sandbox, status line and `env` come from `--settings` (`agents_session.rs:594-596`), so they stay. MCP: every launch already passes `--strict-mcp-config --mcp-config <ours>` (`claude_code.rs:64-66`), so the user's MCP servers and the repository's `.mcp.json` are not reachable, only `arbitre`. That must stay true for `tools: Some`. Combining `--restricted` with `--setting-sources project` is left to the live test, which is acceptable (`--restricted` drops project settings anyway). Not covered by `--restricted`: the repository's `CLAUDE.md` still loads as instructions. It is the same injection class as a README, with no code execution. `--tools Read,Grep,Glob` removes `Skill` and `Agent`, so `.claude/skills` and `.claude/agents` cannot run.
- **F-2 (holds; zone settled).** The dispatch is `mcp/call.rs:98-124` (`run`, then `crate::call::call`, Author `Assistant`). The caller is the process env (`call.rs:16`, `ARBITRE_SESSION`) proven by the token digest (`agents_session.rs:435-463`). `crates/cli/src/mcp/` is not in `scripts/full-paths.toml` and not in `zones.toml`, so it is **Full by omission** (`zones.toml:1`). The table line "to confirm" becomes Full. HTTP: `arbitre serve` dispatches through `crate::call::call` with its own process env, which has no session (`serve/` holds no caller handling). A setup session has no `Bash` or `WebFetch` (P2-2's flags), so it cannot reach HTTP or the CLI. The MCP child is its only door, and one check there is enough. Noted: `tools/list` still advertises every non-pilot action to a setup session (`mcp/call.rs:68-83`). That is harmless (refused on call) and costs some tokens.
- **F-3 (holds).** The only two resume sites are `agents_wake.rs:381` (`session_resume`) and `:777` (push wake). Both are covered. See P2-5 for the push itself.
- **F-6 (holds).** `stop_live` (`agents_session.rs:1051-1066`) only checks gestures holding the copy (none for setup) and stores `stopped`. If the stop fails, `submit` re-checks trust anyway, so the revocation is still effective.
- **F-7 (holds, plus P2-4).** `worktree_remove` refuses a modified copy and deletes the branch only when merged (`sources/src/git.rs:231-251`). An unmerged branch is left behind silently (`let _ = git(... "-d")`). For a read-only session the branch sits at base, so it is fine.
- **F-9 (holds with the Q-4 decision, plus P2-3).** The dropped budget was not a bound anyway: `claude --help` says `--max-budget-usd` "only works with --print", our launches are `--bg` (`claude_code.rs:53`), and ST-38a still lists "whether `--max-budget-usd` is accepted with `--bg`" as unmeasured (`docs/decisions/ST-38a-launcher.md:27`). S7 measured a 2x overshoot even with `--print` (`.ctdd/spikes/S7.md:50`). A count limit is enforced by our code and testable, so it is better. Store bound per round with the v3 per-item bounds: knowledge 70 × (2,000 chars + 20 × 300 chars of files) ≈ 560 KB worst case. Epics 35 × (120 + 80 + 30 stories, `agents_epic.rs:20-24`) is small. Dropped rows are capped at 200. Rounds need a `pilot_only` start, so total growth is pilot-gated. That is enough. What the count does **not** bound is cost: a looping session can keep reading after hitting the limit, and only the pilot's stop or the subscription limit ends it. Accepted as a stated limit.
- **F-10 (approach holds, plus P2-1).** One record carried across rounds, relaunch once ended, `setup_unknown` for an older session. Correct.

### Findings

#### [MAJOR] P2-1: `submit` and `mark` update the same `items` list without a shared lock: knowledge or marks are lost
- **Rule**: RG-78-2 (one record, `items[]`), RG-78-4 (append), RG-78-5 (mark), RG-78-6 (Validate while the session runs).
- **Evidence**: v3 puts only the start "under the launch lock" (RG-78-2). `submit` (append) and `mark` (state change) are both read-modify-write of the same stored list. Nothing in RG-78-6 disables Validate while `running`, so the pilot validating page 1 while the session submits page 3 is the normal flow. If `mark k1` reads, then `submit` appends k41..k60, then `mark` writes, k41..k60 are lost: exactly what the pilot ruled out. The other order loses the mark, and the item gets asserted again. `apply` is atomic per write, not across a read and a write. The existing pattern is `agents_session.rs:511` `lock(data)` (used by `epic_open`, `agents_epic.rs:393`).
- **Fix**: `submit`, `mark` and the setup branch of start take the same lock around their read and write. Add one AC: an interleaved submit and mark keep both. Ceiling: the file lock is per device. A session on device A and a mark from device B can still race through sync. State it as a `ponytail:`, or store one record per item.

#### [MAJOR] P2-2: the live proof does not test a symlink out of the copy
- **Rule**: RG-78-3 live proof ("a `Read` of a path outside the copy is refused").
- **Evidence**: the hostile repository is the threat model, and it can commit a symlink (`notes -> ~/.ssh/id_ed25519`). `worktree_add` checks it out as a symlink in the copy (`agents_session.rs:872-878`). The help text promises confinement "to the working directories". Whether that compares the resolved path or the path as written is not stated. Read through an in-copy path, the secret lands in a knowledge item, then in memory once validated, and memory syncs.
- **Fix**: add one case to the `#[ignore]` live test: a committed symlink to a file outside the copy, read through its in-copy path, must be refused. If it is not refused, refuse the launch (or skip such paths) before going further.

#### [MAJOR] P2-3: the per-round count limit (Q-4 decision) needs exact semantics before the skeleton
- **Rule**: RG-78-4 ("No count cap", superseded), RG-78-2 (Budget, superseded).
- **What is missing**: (a) what "per round" counts: items appended since the last start, not pending items carried over (otherwise 70 carried items block every later round). (b) The behaviour of a submit that crosses the limit: refuse the whole call with an id that tells the session to finalize (`setup_full`, say), or keep up to the limit and drop the rest with a `round_full` reason. Either way, nothing already stored is dropped. (c) Whether dropped candidates count (they should not). (d) The new error or drop id in the contract list (section 4) and in the prompt ("at most 70 knowledge items and 35 epics this round; finalize when reached").
- **Also**: remove `BUDGET_USD`, `max_budget_usd = 2.0` from RG-78-2 and its AC, the F-9 row of section 6, and Q-4. The adapter's `ARBITRE_CLAUDE_BUDGET_USD` fallback (`claude_code.rs:320`) still applies to setup launches. That is harmless (a local test knob).
- **AC to add**: 70 knowledge in one round are kept and the 71st is refused or dropped with the literal id. A new round after a start accepts 70 more while 70 are still pending. 35 and 36 epics, same.

#### [MINOR] P2-4: the copy is removed only when a `mark` closes the last pending item
- **Rule**: RG-78-5 ("When the session has ended and no item is pending, the copy is removed").
- **Evidence**: there is no hook on session end. A session that ends after everything was marked, or that ends with zero items, keeps its copy until the next start (RG-78-2 removes it there). Bounded at one copy per `(project, repo)`, so acceptable. Say which events trigger the removal (mark, start, `show` on an ended session) so the test is literal.

#### [MINOR] P2-5: a push to a setup session
- **Rule**: RG-78-3 ("resume and wake refused").
- **Evidence**: the push wake (`agents_wake.rs:777`) refusing for role `setup` leaves the push undelivered. Say whether `agents.push` (or whatever queues it) refuses at enqueue with `setup_no_resume`, so no push stays pending forever.

#### [MINOR] P2-6: epic names are store-wide, and the store holds at most 50 live epics
- **Rule**: RG-78-5 (`exists` "declared in the repo"), RG-78-6, Q-4 decision (35 epics per round).
- **Evidence**: `epic_open` refuses a name declared for another repository (`agents_epic.rs:406-412`) and refuses past `EPICS_MAX = 50` live epics in the store (`agents_epic.rs:25, 397-404`). Two repositories at 35 epics each cannot all be validated. A slug already used by another repository is not `exists` (it is checked in the repo only) and fails at Validate with `epic_invalid`. Nothing is lost (the item stays pending, the refusal is shown, RG-78-6), so this is minor. `exists` should look at every repository, and the glossary should state the 50 ceiling next to the 35-per-round limit.

### Axes with no new finding
- Regressions: `tools: None` keeps every existing launch byte-identical (`claude_code.rs:52-79`). The resume refusal touches role `setup` only.
- Frozen contract: still add-only, plus one id for P2-3.
