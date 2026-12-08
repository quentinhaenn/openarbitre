# ST-78: Project setup (declare, trust, first knowledge base and epics, in one pass), v3.1

Full cycle (`CONTRIBUTING.md`, `docs/decisions/light-cycle.md`): the launch path is a Full zone (`scripts/full-paths.toml`: `launcher.rs`, `agents_session.rs`). Phases 1 to 4 in one sheet, as ST-76 did. v1 (pilot's need, A-n questions) is in `history/01_story_v1.md`, v2 in `history/01_story_v2.md`. v3 folds the devil's advocate pass 1 (`05_da_review.md`, F-1 to F-13, BLOCKED) and the pilot's arbitrations. v3.1 folds pass 2 (P2-1 to P2-6, RESERVES) and the pilot's Q-4 decision.

## 1. Story

**Need.** A project is declared by name + environment + repositories (`screens/NewProject.tsx`, `arbitre.memory.project.set`, Touch ID), then nothing: the knowledge base is empty and the epics already in progress are invisible. The pilot wants: create the project, give the repositories, say "I trust this repository", then one setup pass that proposes a first knowledge base and the epics to declare. Nothing is written without the pilot.

**Gives the pilot.** One click per repository, one confined read-only session, one list to review page by page.

**Out of scope.** Importing stories (read from `<repo>/.ctdd/stories`, shown in Progress: A-6), writing from the session (A-3), a trust that replaces the tool's own trust prompt (A-2), server-side duplicate detection of knowledge (N-2), a "dismiss" gesture (pending stays pending).

**Frozen contract.** Add-only; every item is in section 4 and written into `CONTRIBUTING.md` and `docs/glossary.md` by T-5 and T-9.

## 2. Arbitrations (pilot, Quentin, 2026-12-07)

- **No product cap** on the proposal as a whole: no knowledge may be lost. Unvalidated items stay "to decide" indefinitely and are carried across rounds. Bounds: per item, per call, and **a hard count limit per setup round: 70 knowledge items and 35 epics** (RG-78-4).
- **Q-4 (2026-12-07)**: no dollar budget (`BUDGET_USD`, `max_budget_usd` removed). The count limit replaces it. **Accepted limit**: the count does not bound cost; a looping session runs until the pilot stops it or the subscription limit ends it.
- **N-1**: repository membership is the pilot's decision only. The UI offers declared repositories; the memory write refuses outside (`memory_repo_outside_project`). The agents module does not check the declaration.
- **N-2, N-3** defaults accepted: no server-side duplicate check (the session searches memory and skips pending items); role `setup` declared by the pilot wins, else alias `sonnet`.
- A-1 to A-6 defaults (v1) stand.

## 3. Specs

Rule id `RG-78-n`; each acceptance criterion (AC) is a test with literal expected values. v1 ACs map: AC-1 RG-78-6, AC-2 RG-78-1, AC-3 RG-78-2/3, AC-5 RG-78-4, AC-6 RG-78-5/6, AC-7 RG-78-4.

**RG-78-1 Trust is the pilot's, per project and repository, revocable.**
- Record `agents/trust/<key>` (`project`, `repo`, `at`), `key` = `setup::key(project, repo)` (12 hex of FNV-1a over `project`, a NUL, `repo`; `key::id`). Action `agents.trust.set` `{project, repo, trusted: yes|no}`, `pilot_only`: `yes` writes, `no` deletes; both idempotent. `repo` must exist and is canonicalized (`std::fs::canonicalize`) before the key is computed, so `/a/b/` and `/a/b` are one record (F-13); `project` passes `validate_project`.
- `no` also stops the live setup session of that `(project, repo)` (`stop_live`) (F-6).
- Declaring a repository never trusts it. A session cannot call it.
- AC: `yes` then `no` leaves no record; `yes` twice leaves one; `/a/b/` and `/a/b` give the same key; a relative, `..` or missing path: `trust_invalid`; a bad project: `project_invalid`; a session caller: refused (RG-78-3); `no` while a setup session is live: the session is stopped.
- Limit (F-11): a repository declared in two projects gets the memory scope of the first one (`project_of`); the setup record names its project. Stated in the glossary, not enforced (the agents module cannot read declarations, N-1).

**RG-78-2 One setup record per project and repository, started by the plain launcher.**
- `agents.setup.start` `{project, repo}`, `pilot_only`; `repo` canonicalized as in RG-78-1. Refused `repo_not_trusted` without a matching trust record. Then one launch through the path of `session start` (capabilities, sandbox check, `launch_of`), role `setup`, no work item of the cycle, no phase gate.
- Pseudo work item `setup-<key>` (prefix reserved: `chantier_invalid` for any hand launch, as `orch-`); session record gains add-only field `setup` (= `key`).
- **One record per `(project, repo)`**: `agents/setup/<key>` = `{project, repo, session, started_at, summary, final, round: {knowledge, epics}, items[]}`. It is never replaced and never emptied: a new start keeps `items` (F-10), sets `session`, clears `final` and resets `round` to 0/0. Written in the same atomic apply as the session record. **One lock (P2-1)**: start, `submit` and `mark` all take `lock(data)` (`agents_session.rs:511`, as `epic_open`) around their read and write.
- `launch_exists` only when the record's session is live. A new start is allowed once the session ended, whatever is still pending. On a new start the old session is released (`release_session`) and the old copy removed with `worktree_remove` (it refuses a dirty copy, a tripwire: reported, not fatal) (F-7).
- `ponytail:` the lock is per device; a session on device A and a mark from device B can race through sync. Upgrade path: one record per item.
- Model: role `setup` declaration, else alias `sonnet` (source `role`); effort: the role's, else none. No budget (Q-4); proposal growth is bounded by the round limit (RG-78-4).
- Prompt (`setup::prompt(project, repo)`, fixed frame, repository content named as data): read this repository only; call `arbitre.memory.search` for what is known and `agents.setup.show` for items already pending, and skip both (A-5, N-2); call `agents.setup.submit` as many times as needed, `final: yes` on the last; at most 70 knowledge items and 35 epics this round, finalize when reached or when `setup_full` comes back; every knowledge item names its `files`; never write.
- AC (`SimLauncher`): untrusted: `repo_not_trusted`, nothing stored; trusted: one session, role `setup`, model `sonnet`, record `agents/setup/<key>`; start while live: `launch_exists`; start after the session ended with 3 items pending: new session, the 3 items still in the record, old session released, old copy removed; hand `session start` with chantier `setup-abc`: `chantier_invalid`; a failing launch leaves no record (the `undo` path); a `submit` and a `mark` interleaved on one record keep both the appended items and the mark.

**RG-78-3 The session is confined and read-only, by construction (F-1, F-2, F-3).**
- Launch: new add-only `LaunchSpec.tools: Option<String>`. When `Some(list)`, the adapter adds `--restricted --tools <list>`: `--restricted` ignores user, project and local settings files (a repository's hooks, `env` and `apiKeyHelper` do not run) and confines the file tools to the working directory; `--tools` removes `Bash`, edit and web. The MCP set stays ours only (`--strict-mcp-config`, unchanged for `tools: Some`). Setup passes `Read,Grep,Glob`. Our sandbox and status line come through `--settings`, which `--restricted` keeps. If `--restricted` does not combine with `--setting-sources project`, the adapter drops that flag when `tools` is `Some` (decided by the live test).
- Live proof (`#[ignore = "live contract, ST-78"]`, the `agents_session_live` pattern): a copy whose `.claude/settings.json` holds a `SessionStart` hook that touches a file; the launch with `tools = Some("Read,Grep,Glob")` leaves the file absent, and a `Read` of a path outside the copy is refused; **a symlink committed in the copy that points to a file outside it, read through its in-copy path, is refused too (P2-2)**; **Measured 2026-12-07** (claude 2.1.339, two runs, phase 8 of PR 1): hook silent, both reads refused by the tool ("--restricted confines the file tools to the working directory", the symlink resolved and refused), so `setup_unsafe` is dropped. The `launch_args` string test is a fixture only, not the proof.
- Resume and wake: refused for role `setup` (`setup_no_resume`; `agents.session.resume`, and a push to a setup session is refused at enqueue, so none stays pending (P2-5)). A stopped setup is started again (RG-78-2). Replaces the unmeasured resume behaviour.
- Surface, deny by default: a verified session of role `setup` may call only `setup::ALLOWED` = `arbitre.memory.search`, `arbitre.memory.read`, `arbitre.project.list`, `arbitre.memory.vocabulary`, `agents.setup.submit`, `agents.setup.show`; any other action is refused `setup_forbidden`, checked once where the MCP call is dispatched. Replaces v2's `setup_no_launch`, `Proven.read_only` and `ponytail:` note (F-8: the launch checks on `story.draft` and `orchestrator.start` were dead code, both are `pilot_only`). `agents.epic.open` is not `pilot_only` and is covered here.
- AC: `launch_args` with `tools = Some("Read,Grep,Glob")` holds `--restricted --tools Read,Grep,Glob` once; `None` holds neither; a setup session calling each catalogue action is allowed for exactly the 6 above and gets `setup_forbidden` otherwise, **with a test that iterates the whole catalogue and fails when an action is neither on the list nor refused** (a new action added later fails it); `agents.epic.open`, `arbitre.memory.assert`, `agents.session.start`: `setup_forbidden`; resume of a setup session, and a push to it: `setup_no_resume`; other roles unchanged (existing tests).

**RG-78-4 The session appends proposals; it writes nothing else (F-9).**
- `agents.setup.submit` `{proposal, final?: yes}` (text JSON), session caller only: the caller must be a verified session whose `setup` field matches an `agents/setup/<key>` record whose `session` is that session (else `setup_unknown`: another project, repository or an older round). Trust is re-checked: no trust record, `repo_not_trusted` (F-6). After `final: yes`, `setup_final`. Empty, unreadable or over 65,536 bytes (a transport bound per call, not a cap on the proposal), or no list present: `setup_invalid`.
- Document: `{"summary"?: text <= 2,000 chars, "knowledge": [{"kind", "text", "files": [path]}], "epics": [{"title", "milestone", "stories": ["ID=Title"]}]}`. A submit appends; `summary` replaces the previous one. **Round limit (Q-4, P2-3)**: `round.knowledge` and `round.epics` count the items kept since the last start (dropped candidates, carry-overs and rejected calls do not count). A submit whose kept knowledge would pass 70, or kept epics 35, is **refused whole** with `setup_full`: nothing is stored, nothing already stored changes, the session is told which limit and how many slots remain, and resends fewer or sends `final`. Chosen over dropping the surplus: no partial state, nothing silently lost. A new start resets the counters, so 70 more are accepted while 70 are still pending.
- Pure `setup::parse` keeps valid candidates and returns `dropped` rows `{what, index, reason}`: `kind_unknown` (not `convention|trap|finding|structure`), `text_invalid` (empty after cleaning, over 2,000 characters), `file_outside` (absolute, `..`, empty or over 300 characters; files past 20 per item dropped the same way), `files_missing` (knowledge with no file) (F-4), `epic_invalid` (what `Epic::declare` refuses, called by the wiring). `structure` maps to class `file/component`; the others are classes of the base vocabulary.
- **Global ids**: `k<n>`, `e<n>` follow the kept items already stored (`k31` after `k30`), stable across appends and rounds. An epic name is the title slug (`[a-z0-9-]`, 40 characters at most, `-2`, `-3` on a collision within the record).
- Each stored item is `{id, ..., state: pending|applied}`. `dropped` rows are kept on the record, last 200 (`ponytail:` ceiling on dropped rows only, they are not knowledge).
- AC: submits of 2 then 1 knowledge give `k1,k2,k3`; a new round after a new start gives `k4`; 70 knowledge in one round are kept and the 71st (same call or next): `setup_full`, record unchanged; 35 epics kept, the 36th: `setup_full`; a new round with 70 still pending accepts 70 more (140 in the record); dropped candidates do not count; 100 items across two rounds are all kept; kind `idea`: `kind_unknown`; file `../x`: `file_outside`; knowledge without file: `files_missing`; submit after `final`: `setup_final`; from the pilot route or a session of another repository: `setup_unknown`; after trust `no`: `repo_not_trusted`; `{}`: `setup_invalid`; after any submit, `arbitre.memory.search` and `agents.epic.list` are unchanged.

**RG-78-5 Show and mark: items stay pending until decided.**
- `agents.setup.show` `{project}` (read; a setup session gets only its own record): one row per `agents/setup` or `agents/trust` record of the project: `repo`, `trusted`, `state` (`none` trusted and never started; `running`; `ended`), `session`, `final`, `summary`, `pending` and `applied` counts, `knowledge` rows `{id, kind, class, text, files, state}`, `epics` rows `{id, name, title, milestone, stories, state, exists}`, `dropped`. `exists` is true when the epic name is already declared in any repository (names are store-wide, P2-6) (F-5). `running` is read from the session record (`state_now`).
- `agents.setup.mark` `{project, repo, applied: [id]}`, `pilot_only`: sets those items `applied` (idempotent); an unknown id: `setup_invalid`; no record: `setup_unknown`. Allowed after trust revocation (it records what was applied).
- The copy is removed (`worktree_remove`) when the session has ended and no item is pending, on these events only: a `mark` that closes the last pending item, a `show` of an ended session with none pending, a new start (F-7, P2-4). A session ending with everything already marked keeps its copy until the next `show` or start.
- `ponytail:` `show` returns every row; the ceiling is the round limit times the rounds, upgrade path is server-side paging.
- AC: mark `k1` twice: 1 applied; mark `k9` on a 2-item record: `setup_invalid`; after a new start the pending items are still listed; an epic whose slug is declared in another repository: `exists = true`; `show` of an ended session with no pending item: the copy is removed; session ended and last item marked: the copy is removed; a session caller of `mark`: refused.

**RG-78-6 Page-by-page review in the interface (A-3, F-4, F-5, F-6, F-12).**
- Project screen, per declared repository: "I trust this repository" (`agents.trust.set`, Touch ID window) and "Set up this project", disabled until trusted and while `running`.
- The proposal is a list of pending items, **20 per page, all unticked** (the pilot ticks what he has checked); text editable, files shown, `dropped` and `summary` shown; an epic with `exists` reads "replaces <name>" and stays unticked. Paging is a screen limit, not a proposal cap. "Validate" acts on the ticked items of the current page, in one Touch ID window, in order: for each, `arbitre.memory.assert` (`kinds: [class]`, `statement` = edited text, `concerns` = `<repo>:<file>` per file, `links: ["setup:<key>"]` as provenance) or `agents.epic.open` (`name`, `title`, `milestone`, `repo`, `story` lines), then `agents.setup.mark [id]` right after each success (per-item mark). A failed call is shown with its refusal id; the others still go. Nothing ticked: nothing sent.
- Validate is disabled when `trusted = false`.
- Limit (F-12): at-least-once for one item after a crash (memory has no exact-duplicate check, N-2); `epic.open` replays are idempotent.
- AC (client tests, literal values): page with k1, k2, e1 ticked yields `[assert k1, mark [k1], assert k2, mark [k2], epic.open e1, mark [e1]]`; k2 unticked: no k2 call; k1 already applied: not listed; nothing ticked: no call; failed `assert k1` still sends the epic and marks `[e1]`; 45 items give pages of 20, 20, 5; every item starts unticked; an `exists` epic is unticked and labelled "replaces <name>"; `assert` carries `links ["setup:<key>"]`; Validate and "Set up" disabled while untrusted (Validate also when `trusted = false`), "Set up" also while `running`; the edited text is what `assert` receives.

## 4. Architecture

Logic in `crates/agents` (foundation only); wiring calls it. No new dependency. Flow: `agents.trust.set` → record; `agents.setup.start` → trust check → `launch_setup` → `launch_of` with `tools` → confined session → `agents.setup.submit` (repeated, then `final`) → `setup::parse` → append to the record; UI → `show`, then the existing `memory.assert` / `epic.open`, then `mark`. Reused as is: `launch_of`, `check_start`, `reserve` lock, `undo`, `release_session`, `stop_live`, `worktree_remove`, `caller`, `state_now`, `Epic::declare`, `arbitre.memory.assert` (`links`), `agents.epic.open`, `runInWindow`.

| Change | Where | Zone |
|---|---|---|
| constants (`ALLOWED`, `ROUND_KNOWLEDGE` 70, `ROUND_EPICS` 35), `key`, `prompt`, `parse`, `Candidate`, `Dropped` | new `crates/agents/src/setup.rs` | Std |
| error ids | `crates/agents/src/refusal.rs`, `lib.rs` | Std |
| `LaunchSpec.tools` | `crates/agents/src/launcher.rs` | Full (list) |
| `--restricted --tools` in `launch_args` | `crates/agents/src/adapters/claude_code.rs` | Gen |
| setup branch of `reserve`, `launch_setup`, reserved prefix, role default, session field `setup`, resume/wake refusal, `stop_live` on revoke | `crates/cli/src/wiring/agents_session.rs`, `agents_wake.rs` | Full (list) |
| deny-by-default check for role `setup` at MCP dispatch | `crates/cli/src/mcp/` (dispatch) | Full (by omission: not in `scripts/full-paths.toml`) |
| trust, start, submit, show, mark: descriptors and handlers | new `crates/cli/src/wiring/agents_setup.rs`, `agents.rs` | Std |
| setup panel, paging, model of `show` | `Project.tsx`, new `SetupPanel.tsx`, `setup.ts`, `crates/web/dist` | Gen |
| live contract test | `crates/cli/tests/agents_setup_live.rs` (`#[ignore]`) | Std |
| contract text | `CONTRIBUTING.md`, `docs/glossary.md` | n/a |

**Contract additions (all add-only).**
- Actions: `agents.trust.set`, `agents.setup.start`, `agents.setup.mark` (`pilot_only`, in `crates/cli/tests/pilot.rs`), `agents.setup.submit` (session), `agents.setup.show` (read).
- Records: `agents/trust/<key>`, `agents/setup/<key>` in the `agents` namespace; session record field `setup`.
- Error ids: `setup_invalid`, `setup_final`, `setup_unknown`, `setup_forbidden`, `setup_no_resume`, `setup_full`, `trust_invalid`; existing: `repo_not_trusted`, `launch_exists`, `chantier_invalid`, `project_invalid`, `pilot_only`. Drop reasons (not errors): `kind_unknown`, `text_invalid`, `file_outside`, `files_missing`, `epic_invalid`.
- Port: `LaunchSpec.tools` (`Option<String>`, `Default` `None`; existing launches unchanged). No `Launcher` or `Repo` method, no frozen Rust type changed.
- Role `setup` (data, `agents.role.set`); reserved prefix `setup-`; provenance link `setup:<key>` on asserted knowledge.
- Not changed: `memory assert`, `agents.epic.*`, the cycle machine, `launch_machine`.
- Glossary (T-5, T-9): the store holds at most 50 live epics (`EPICS_MAX`) and epic names are store-wide, next to the 35-per-round limit.
- The orchestrator has the same worktree leak (`agents_orchestrator.rs:278`): noted, out of scope.

## 5. Plan

Two PRs, each merges on green CI. PR 1 (T-1 to T-5) touches the Full list and the MCP dispatch: independent devil's advocate on its skeleton (pass 2 on the folded points F-1, F-2, F-3, F-6, F-7 first). PR 2 (T-6 to T-9) is Std and Gen and the larger one (append, ids, show, UI paging): T-7 and T-8 stay separate subagents. PR 1 alone changes no screen. One fresh subagent per task.

**T-1 Pure setup rules, part 1** (PR 1)
- Rules: RG-78-1, RG-78-2, RG-78-3
- Files: crates/agents/src/setup.rs, crates/agents/src/lib.rs, crates/agents/src/refusal.rs
- Reuse: `key::id`, `fnv1a64`, `orchestrator::chantier_of` and `reserved`, `story::prompt`, `validate_project`.

**T-2 `LaunchSpec.tools`, `--restricted --tools`, live proof** (PR 1)
- Rules: RG-78-3
- Files: crates/agents/src/launcher.rs, crates/agents/src/adapters/claude_code.rs, crates/cli/src/wiring/agents_session.rs (`make_copy` literal), crates/cli/tests/agents_setup_live.rs
- Reuse: `launch_args` and its fixture tests in `crates/agents/tests/claude_code.rs`; `SimLauncher` spec record; `agents_session_live` pattern. Run the live test once by hand and put the result in the PR.

**T-3 Trust, start, setup branch, resume refusal, cleanup** (PR 1)
- Rules: RG-78-1, RG-78-2, RG-78-3 (resume), F-6, F-7
- Files: crates/cli/src/wiring/agents_setup.rs, agents.rs, agents_session.rs, agents_wake.rs
- Reuse: `launch_of`, `reserve` (branch next to `check_unique`), `undo`, `release_session`, `stop_live`, `worktree_remove`, `launch_orchestrator` (shape of `launch_setup`), `agents_epic.rs` helpers, `role::declaration`, the `orch-` check in `session_launch`.

**T-4 Deny-by-default surface for role `setup`** (PR 1)
- Rules: RG-78-3
- Files: crates/cli/src/mcp/ (dispatch), crates/cli/src/wiring/agents_session.rs (role of the proven caller), catalogue test
- Reuse: `proven()` and the caller role, the action catalogue (`mcp/tools.rs`), the `my_agent_no_launch` refusal pattern.

**T-5 Contract text, PR 1** (PR 1)
- Rules: RG-78-1 to RG-78-3
- Files: CONTRIBUTING.md, docs/glossary.md, crates/cli/tests/pilot.rs
- Reuse: the ST-63 and ST-71 add-only lines.

**T-6 Pure proposal parser** (PR 2)
- Rules: RG-78-4
- Files: crates/agents/src/setup.rs
- Reuse: `key::strip_control`, `serde_json`, the statement limit of `memory assert` (2,000); the wiring drops `epic_invalid` via `Epic::declare`.

**T-7 Submit (append), show, mark** (PR 2)
- Rules: RG-78-4, RG-78-5, F-5, F-6, F-7
- Files: crates/cli/src/wiring/agents_setup.rs, agents.rs, crates/agents/src/refusal.rs
- Reuse: `caller`, `recs`, `state_now`, `Epic::declare`, `epic_list` row shape (`exists`), `record` and `apply` of `agents_epic.rs`, `worktree_remove`.

**T-8 Interface: trust, setup, paging, validation** (PR 2)
- Rules: RG-78-6
- Files: crates/web/ui/src/setup.ts, setup.test.ts, screens/SetupPanel.tsx, screens/Project.tsx, crates/web/dist
- Reuse: `useRead`, `runInWindow`, `projects.ts`, `Button`, `Card`, `Badge`, the `ProjectProgress` slot; `npm test` and the dist rebuild.

**T-9 Contract text, PR 2** (PR 2)
- Rules: RG-78-4 to RG-78-6
- Files: CONTRIBUTING.md, docs/glossary.md, crates/cli/tests/pilot.rs
- Reuse: the T-5 lines (one ST-78 entry, amended); the glossary notes the F-11 limit.

**PR split.** PR 1 "trust, launch gate, confinement" (T-1 to T-5). PR 2 "proposal, append and page-by-page validation" (T-6 to T-9). Each PR states one wrong case tried per rule; phase 8 review per PR (`reviewer`, `ponytail-review`, `07_review.md`).

## 6. DA findings folded (v3)

| Finding | Where | Fix (as proposed unless noted) |
|---|---|---|
| F-1 | RG-78-3, T-2 | `--restricted --tools` and the live hook test. Simpler: one field `tools` implies both flags, no `restricted` field |
| F-2 | RG-78-3, T-4 | deny-by-default allow-list and catalogue test |
| F-3 | RG-78-3, T-3 | refuse resume and wake (not measured) |
| F-4 | RG-78-4, RG-78-6 | `links setup:<key>`, unticked, `files` required |
| F-5 | RG-78-5, RG-78-6 | `exists`, "replaces X", unticked |
| F-6 | RG-78-1, 4, 6 | revoke stops the session, submit refuses, Validate disabled |
| F-7 | RG-78-2, 5 | `worktree_remove` on replacement and when all decided |
| F-8 | RG-78-3 | `setup_no_launch` dropped (dead code) |
| F-9 | RG-78-2, 4, 6 | append until `final`, per-item and per-call bounds, global ids, UI paging; v3.1: hard count limit per round (70/35, Q-4), no budget |
| F-10 | RG-78-2, 4, 5 | one record per repository carried across rounds (simpler than `<n>` records), relaunch once ended, per-item state. Simpler: the session reads pending items through `show` instead of a prompt listing (no prompt growth) |
| F-11 | RG-78-1 | stated limit |
| F-12 | RG-78-6 | per-item mark right after each success |
| F-13 | RG-78-1, 2 | canonicalize |

## 7. Pass 2 folded (v3.1)

| Finding | Where | Fix |
|---|---|---|
| P2-1 | RG-78-2, AC | one `lock(data)` for start, submit, mark; interleaving AC; `ponytail:` per-device |
| P2-2 | RG-78-3 | committed symlink case in the live test; measured refused, `setup_unsafe` dropped (PR 1 review) |
| P2-3 | RG-78-4 | per-round counters, `setup_full` refuses the call whole; prompt sentence; AC 70/71, 35/36 |
| P2-4 | RG-78-5 | removal events named: mark, show, start |
| P2-5 | RG-78-3 | push refused at enqueue |
| P2-6 | RG-78-5, section 4 | `exists` over all repositories; glossary notes the 50 cap |

## 8. Pilot questions

- Q-4 closed (2026-12-07): no dollar budget; 70 knowledge items and 35 epics per round, pending carried over (Arbitrations).

- Fix after PR 2 (2026-12-08): `agents.setup.show` also lists the repositories the project declares (state `none`, untrusted), joined by the dispatch (`call.rs`) since the agents module cannot read projects; the panel had no card to trust from.
