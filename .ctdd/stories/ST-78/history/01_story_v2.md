# ST-78: Project setup (declare, trust, first knowledge base and epics, in one pass), v2

Full cycle (`CONTRIBUTING.md`, `docs/decisions/light-cycle.md`): the launch path is a Full zone (`scripts/full-paths.toml`: `launcher.rs`, `agents_session.rs`). Phases 1 to 4 in one sheet (story, specs, architecture, plan), as ST-76 did. v1 (phase 1, pilot's need and A-n questions) is in `history/01_story_v1.md`. Pilot, 2026-12-07: all A-n defaults accepted.

## 1. Story

**Need.** A project is declared by name + environment + repositories (`screens/NewProject.tsx`, `arbitre.memory.project.set`, Touch ID), then nothing: the knowledge base is empty and the epics already in progress are invisible. The pilot wants: create the project, give the repositories, say "I trust this repository", then one setup pass that proposes a first knowledge base and the epics to declare. Nothing is written without the pilot.

**Gives the pilot.** One click per repository, one read-only session, one list to tick and validate.

**Out of scope.** Importing stories (already read from `<repo>/.ctdd/stories`, shown in Progress: A-6), writing from the session (A-3), a trust that replaces the tool's own trust prompt (A-2), server-side duplicate detection (N-2), removing the copy.

**Frozen contract.** Add-only; every item is in section 3 and written into `CONTRIBUTING.md` and `docs/glossary.md` by T-5 and T-9.

## 2. Specs

Rule id `RG-78-n`; each acceptance criterion (AC) is a test with literal expected values. Acceptance criteria of v1 (AC-1 to AC-7) map as: AC-1 RG-78-6, AC-2 RG-78-1, AC-3 RG-78-2 and RG-78-3, AC-5 RG-78-4, AC-6 RG-78-5 and RG-78-6, AC-7 RG-78-4.

**RG-78-1 Trust is the pilot's, per project and repository, revocable.**
- Record `agents/trust/<key>` (fields `project`, `repo`, `at`), `key` = `setup::key(project, repo)` (12 hex of FNV-1a over `project`, a NUL, `repo`; `key::id`). Action `agents.trust.set` `{project, repo, trusted: yes|no}`, `pilot_only` (GUI, presence): `yes` writes, `no` deletes; both idempotent. `repo` is an absolute path with no `..`; `project` passes `validate_project`.
- Declaring a repository never trusts it. A session cannot call it (`pilot_only`).
- N-1 (new, default below): the agents module reads only its own namespace, so it cannot check the repository against the project declaration. The check is made where the declaration is readable: the UI offers only declared repositories, and the apply step is refused by the existing `memory_repo_outside_project` when a locator leaves the project. This replaces v1 AC-2's "a path not declared on the project is refused" at the trust step.
- AC: `yes` then `no` leaves no record; `yes` twice leaves one; a relative path, a `..` path or a bad project: refused `trust_invalid`, a bad project `project_invalid`; a session caller: `pilot_only`.

**RG-78-2 One setup session per project and repository, launched by the plain launcher.**
- `agents.setup.start` `{project, repo}`, `pilot_only`. Refused `repo_not_trusted` when no trust record matches `(project, repo)` exactly (path compared as stored). Then one launch through the same path as `session start` (capabilities, sandbox check, `launch_of`), role `setup` (A-1), no work item of the cycle, no phase gate.
- Pseudo work item `setup-<key>` (prefix reserved: `chantier_invalid` for any hand launch, as `orch-`); session record gains add-only field `setup` (= `key`); record `agents/setup/<key>` (`project`, `repo`, `session`, `started_at`) is written in the same atomic apply as the session record, under the launch lock.
- Key `(project, repo, "setup")` = `key`. Refused `launch_exists` when the record's session is live, or when it has a proposal not fully applied (RG-78-5). A session ended without a proposal, or a fully applied proposal, allows a new launch (A-5); the new record replaces the old one; the old session is released (`release_session`).
- Model: the declaration of role `setup` (`agents.role.set`), else the alias `sonnet` with source `role` (N-3). Effort: the role's, else none.
- Message (`setup::prompt(project, repo)`, fixed frame, repository content named as data): read this repository only, call `arbitre.memory.search` for what is already known and skip it (A-5, N-2), then call `agents.setup.submit` once with the document of RG-78-4; never write.
- AC (`SimLauncher`): untrusted: `repo_not_trusted`, nothing stored; trusted: one session, role `setup`, model `sonnet`, record `agents/setup/<key>`; second start while live: `launch_exists`; second start after the proposal was submitted and not applied: `launch_exists`; after full apply, or after the session stopped with no proposal: a new session, the old one released; a hand `session start` with chantier `setup-abc`: `chantier_invalid`; a failing launch leaves no record (the `undo` path).

**RG-78-3 The session is read-only (A-3), by construction, not by the prompt.**
- Tools: new add-only `LaunchSpec.tools` (`Option<String>`), the adapter adds `--tools <list>` (the tool's own help: "Built-in tools to make available"; MCP tools come from `--mcp-config` and are unchanged). Setup passes `Read,Grep,Glob`: no `Bash`, no edit, no web, so no write, no network, no `gh`. Sandbox as the launch settings give it.
- Memory: a proven session of role `setup` reads its project's scope and writes none: `project_of` with `Access::Write` refuses `memory_scope_forbidden` (the ST-71 `reads_all` precedent, one new flag `Proven.read_only`).
- Launches: a session of role `setup` calling `agents.session.start`, `agents.story.draft` or `agents.orchestrator.start` is refused `setup_no_launch` (the `my_agent_no_launch` pattern).
- Epics: `agents.epic.open` is already `pilot_only`, so a session is refused.
- AC: `launch_args` of a spec with `tools = Some("Read,Grep,Glob")` holds `--tools Read,Grep,Glob` once and a spec without holds none; a setup session's `arbitre.memory.assert` is refused `memory_scope_forbidden` while its `arbitre.memory.search` works; its `session start` is refused `setup_no_launch`; a session of another role is unchanged (existing tests).
- `ponytail:` other session-callable actions that deposit requests for the pilot (gestures, push) stay open: they queue, they write no record the pilot did not see. Review point for the devil's advocate.

**RG-78-4 The session submits one proposal; it writes nothing else.**
- `agents.setup.submit` `{proposal}` (text, JSON, at most 65,536 bytes), session caller only: the caller must be a verified session whose `setup` field matches an `agents/setup/<key>` record whose `session` is that session (else `setup_unknown`; this is the scope rule: a session of another project, another repository or an older round is refused). A record that already holds a proposal: `setup_submitted`. Empty, unreadable or over-size text, or neither list present: `setup_invalid`.
- Document: `{"summary": text, "knowledge": [{"kind", "text", "files": [path]}], "epics": [{"title", "milestone", "stories": ["ID=Title"]}]}`. `summary` optional, at most 2,000 characters, lists the stories already in progress (A-6).
- Pure `setup::parse` keeps valid candidates and returns `dropped` rows `{what, index, reason}`: `kind_unknown` (not `convention|trap|finding|structure`), `text_invalid` (empty after cleaning, over 2,000 characters), `file_outside` (a file absolute, with `..`, or empty), `too_many` (knowledge past 30, epics past 10, in order), `epic_invalid` (what `Epic::declare` refuses: title, milestone, stories 1 to 30). Candidates get ids `k1…`, `e1…` by position among the kept ones; an epic name is the title slug (`[a-z0-9-]`, 40 characters at most, `-2`, `-3` on a collision within the proposal). `structure` maps to the class `file/component`; the other three are classes of the base vocabulary.
- The proposal (cleaned candidates, `dropped`, `summary`) is stored on `agents/setup/<key>`. Nothing is written to memory or to epics.
- AC: a document with 31 knowledge items keeps 30 and drops one `too_many`; kind `idea`: `kind_unknown`; file `../x`: `file_outside`; second submit: `setup_submitted`; submit from the pilot route or from a session of another repository: `setup_unknown`; `{}`: `setup_invalid`; after any submit, `arbitre.memory.search` of the project and `agents.epic.list` are unchanged.

**RG-78-5 Show and mark: the batch is idempotent.**
- `agents.setup.show` `{project}` (read): one row per `agents/setup` record or `agents/trust` record of the project: `repo`, `trusted` (bool), `state` (`none` trusted and never started, `running`, `ended` session over with no proposal, `proposed`, `applied`), `session`, `summary`, `knowledge` rows `{id, kind, class, text, files}`, `epics` rows `{id, name, title, milestone, stories}`, `dropped`, `applied` (ids). `running` is read from the session record the way `session list` does (`state_now`).
- `agents.setup.mark` `{project, repo, applied: [id]}`, `pilot_only`: adds the ids to the record's `applied` set (union, so a repeat changes nothing); an id the proposal lacks: `setup_invalid`; no record: `setup_unknown`. `state` is `applied` when every id is in the set (a proposal with no candidate is `applied` at once).
- AC: mark `k1` twice: `applied = [k1]`; mark `k9` on a proposal with 2 items: `setup_invalid`; all ids marked: `state = applied` and a new start is allowed (RG-78-2); a session caller: `pilot_only`.

**RG-78-6 Batch validation in the interface (A-3).**
- Project screen, per declared repository: "I trust this repository" (calls `agents.trust.set`, Touch ID window) and "Set up this project", disabled until trusted, and while `state` is `running`.
- A proposal is one list: knowledge and epics, all ticked, text editable, files shown, `dropped` and `summary` shown. One "Validate" in one Touch ID window sends, in order, `arbitre.memory.assert` for each ticked unapplied knowledge (`kinds: [class]`, `statement` = the edited text, `concerns` = `<repo>:<file>` per file) and `agents.epic.open` for each ticked unapplied epic (`name`, `title`, `milestone`, `repo`, `story` lines), then one `agents.setup.mark` with the ids whose call succeeded, even when a later one failed. Nothing ticked: nothing sent. A failed call is shown with its refusal id and the others still go.
- Ticks and edits are local state; the proposal on screen is the server's `show`.
- AC (client tests, literal values): a proposal of 2 knowledge and 1 epic, all ticked, yields calls `[assert k1, assert k2, epic.open e1, mark [k1,k2,e1]]`; with `k2` unticked: `[assert k1, epic.open e1, mark [k1,e1]]`; with `k1` already applied: it is not sent; nothing ticked: no call; a failed `assert k1` still sends the epic and marks `[e1]`; the button is disabled while untrusted and while `running`; the edited text is what `assert` receives.

## 3. Architecture

Logic in `crates/agents` (foundation only); wiring calls it. No new dependency. Flow: `agents.trust.set` (pilot) → record; `agents.setup.start` (pilot) → trust check → `launch_setup` → `launch_of` (setup branch of `reserve`) → `Launcher` with `tools`; session → `agents.setup.submit` → `setup::parse` → record; UI → `show`, then the existing `memory.assert` and `epic.open`, then `mark`. Reused as is: `launch_of`, `check_start`, `reserve` lock, `undo`, `release_session`, `caller`, `state_now`, `Epic::declare`, `arbitre.memory.assert`, `agents.epic.open`, `runInWindow`.

| Change | Where | Zone |
|---|---|---|
| constants, `key`, `prompt`, `parse`, `Candidate`, `Dropped` | new `crates/agents/src/setup.rs` | Std |
| error ids | `crates/agents/src/refusal.rs`, `lib.rs` | Std |
| `LaunchSpec.tools` | `crates/agents/src/launcher.rs` | Full (list) |
| `--tools` in `launch_args` | `crates/agents/src/adapters/claude_code.rs` | Gen |
| setup branch of `reserve`, `Start.setup`, reserved prefix, `launch_setup`, role default, session field `setup`, `setup_no_launch`, `Proven.read_only` | `crates/cli/src/wiring/agents_session.rs` | Full (list) |
| memory write refusal for a read-only session | `crates/cli/src/wiring/arbitre_memory.rs` | Full (ST-41) |
| trust, start, submit, show, mark: descriptors and handlers | new `crates/cli/src/wiring/agents_setup.rs`, `agents.rs` | Std |
| setup panel, model of `show` | `Project.tsx`, new `SetupPanel.tsx`, `setup.ts`, `crates/web/dist` | Gen |
| contract text | `CONTRIBUTING.md`, `docs/glossary.md` | n/a |

**Contract additions (all add-only).**
- Actions: `agents.trust.set`, `agents.setup.start`, `agents.setup.mark` (`pilot_only`, added to the pilot action list: `crates/cli/tests/pilot.rs`), `agents.setup.submit` (session), `agents.setup.show` (read).
- Records: `agents/trust/<key>`, `agents/setup/<key>` in the `agents` namespace; session record field `setup`.
- Error ids: `setup_invalid`, `setup_submitted`, `setup_unknown`, `setup_no_launch`, `trust_invalid` (refusals); `repo_not_trusted`, `launch_exists`, `chantier_invalid`, `memory_scope_forbidden`, `project_invalid`, `pilot_only` exist. Drop reasons (not errors): `kind_unknown`, `text_invalid`, `file_outside`, `too_many`, `epic_invalid`.
- Port: `LaunchSpec.tools` (`Option<String>`; `Default` is `None`, so existing launches are unchanged). No `Launcher` method, no `Repo` method, no frozen Rust type changed.
- Role `setup` (data, declarable by `agents.role.set`); reserved work item prefix `setup-`.
- Not changed: `memory assert`, `agents.epic.*`, the cycle machine, `launch_machine`.

## 4. Plan

Two PRs, each merges on green CI. PR 1 (T-1 to T-5) touches the Full list (`launcher.rs`, `agents_session.rs`) and `arbitre_memory.rs`: it gets the independent devil's advocate on its skeleton. PR 2 (T-6 to T-9) is Std and Gen only. Nothing is exposed in the interface before PR 2, so PR 1 alone changes no screen. One fresh subagent per task.

**T-1 Pure setup rules, part 1** (PR 1)
- Rules: RG-78-1, RG-78-2
- Files: crates/agents/src/setup.rs, crates/agents/src/lib.rs, crates/agents/src/refusal.rs
- Reuse: `key::id` and `fnv1a64`, `orchestrator::chantier_of` and `reserved` (same shape), `story::prompt` (fixed frame, data markers), `validate_project`.

**T-2 `LaunchSpec.tools` and `--tools`** (PR 1)
- Rules: RG-78-3
- Files: crates/agents/src/launcher.rs, crates/agents/src/adapters/claude_code.rs, crates/cli/src/wiring/agents_session.rs (the one `LaunchSpec` literal in `make_copy`)
- Reuse: `launch_args` and its fixture tests in `crates/agents/tests/claude_code.rs`; `SimLauncher` records the spec it launched (check; add the field to its record if not); `Default` derive of `LaunchSpec`.

**T-3 Trust, start, setup branch of the launch** (PR 1)
- Rules: RG-78-1, RG-78-2
- Files: crates/cli/src/wiring/agents_setup.rs, crates/cli/src/wiring/agents.rs, crates/cli/src/wiring/agents_session.rs
- Reuse: `launch_of`, `reserve` (third branch next to the orchestrator's `check_unique`), `undo`, `forget_chantier` not needed (no gate record), `release_session`, `launch_orchestrator` (shape of `launch_setup`), `agents_epic.rs` descriptors helpers (`named`, `lines`, `pilot`), `role::declaration` and `assigned`, the `orch-` check in `session_launch`.

**T-4 Read-only session** (PR 1)
- Rules: RG-78-3
- Files: crates/cli/src/wiring/agents_session.rs, crates/cli/src/wiring/arbitre_memory.rs
- Reuse: `Proven` and `proven()`, `reads_all` branch of `project_of`, `MY_AGENT_NO_LAUNCH` check in `session_launch` and the two other launching actions.

**T-5 Contract text, PR 1** (PR 1)
- Rules: RG-78-1, RG-78-2, RG-78-3
- Files: CONTRIBUTING.md, docs/glossary.md, crates/cli/tests/pilot.rs
- Reuse: the ST-63 and ST-71 add-only lines of the frozen-contract section.

**T-6 Pure proposal parser** (PR 2)
- Rules: RG-78-4
- Files: crates/agents/src/setup.rs
- Reuse: `key::strip_control`, `serde_json` (already a dependency), the limits of `Epic::declare` (`agents_epic.rs`: wiring, so the parser only checks shape and the wiring drops `epic_invalid` by calling `Epic::declare`), the statement limit of `memory assert` (2,000).

**T-7 Submit, show, mark** (PR 2)
- Rules: RG-78-4, RG-78-5
- Files: crates/cli/src/wiring/agents_setup.rs, crates/cli/src/wiring/agents.rs, crates/agents/src/refusal.rs
- Reuse: `caller` (verified session), `recs`, `state_now`, `Epic::declare`, `epic_list` row shape, `record` and `apply` helpers of `agents_epic.rs`.

**T-8 Interface: trust, setup, batch validation** (PR 2)
- Rules: RG-78-6
- Files: crates/web/ui/src/setup.ts, crates/web/ui/src/setup.test.ts, crates/web/ui/src/screens/SetupPanel.tsx, crates/web/ui/src/screens/Project.tsx, crates/web/dist
- Reuse: `useRead`, `runInWindow`, `projects.ts` (repos of a project), `Button`, `Card`, `Badge` of `ui.tsx`; the `ProjectProgress` slot in `Project.tsx`; `npm test` and the dist rebuild (`CONTRIBUTING.md`).

**T-9 Contract text, PR 2** (PR 2)
- Rules: RG-78-4, RG-78-5, RG-78-6
- Files: CONTRIBUTING.md, docs/glossary.md, crates/cli/tests/pilot.rs
- Reuse: the T-5 lines (one ST-78 entry, amended).

**PR split.** PR 1: T-1 to T-5, "trust and launch gate" (a pilot can trust and start a read-only session whose result nothing reads yet). PR 2: T-6 to T-9, "proposal and batch validation". Each PR states one wrong case tried per rule; phase 8 review per PR (`reviewer`, `ponytail-review`, `07_review.md`).

## 5. Pilot questions (new, defaults apply unless you say otherwise)

- N-1 Declared-repository check. The agents module cannot read the project declaration (own namespace only). Default: not checked at trust or start; the UI offers only declared repositories and the apply step is refused by `memory_repo_outside_project`. Alternative: move trust into the foundation (`arbitre.project.trust`, record `arbitre/trust`) and give the agents module a read port: a frozen-contract amendment, not worth it.
- N-2 Duplicates (A-5). Default: the session is told to search memory and skip known statements; no server-side exact-text check (it would need the agents module to read memory). The pilot unticks what is repeated.
- N-3 Model. Default: role `setup` declared by the pilot wins, else the alias `sonnet`.
