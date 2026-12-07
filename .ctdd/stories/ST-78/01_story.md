# ST-78: Project setup (declare, trust, first knowledge base and epics, in one pass)

Full cycle (`CONTRIBUTING.md`, `docs/decisions/light-cycle.md`): it launches a session, and the launch path is a Full zone (`scripts/full-paths.toml`: `launcher.rs`, `agents_session.rs`). Phase 1 only: need, criteria, questions. Pilot's need, 2026-12-07.

## Need

Today a project is declared by name + environment + repositories (`screens/NewProject.tsx`, `arbitre.memory.project.set`, Touch ID), then nothing: the knowledge base is empty, the epics and stories already in progress are invisible. The pilot wants: create the project, give the repositories, say "I trust this repository", then one setup pass that proposes a first knowledge base and the work to import. Nothing is written without the pilot.

## What exists (reuse, no new store)

- Memory: `arbitre memory assert` (README "Shared memory"); a session launched by OpenArbitre is verified by its token and bound to the project of its repository. The pilot's validation calls it (A-3).
- Launch: `crates/agents/src/launcher.rs`, same gate as `session start`; ST-76 `machine::launch_machine` is per-phase and tied to a work item, so not reused as is (A-1). Repository trust today is the tool's own prompt (`LaunchError::Untrusted` -> `repo_not_trusted`, `agents_session.rs`), not an OpenArbitre record.
- Epics: `agents.epic.open|list|drop` (ST-63, `agents_epic.rs`). Stories: read from `<repo>/.ctdd/stories` by `agents_progress.rs` (read-only; they already show in Progress once the repository is declared, so nothing to import, A-6).

## Acceptance criteria

- AC-1 Declare then setup. After `memory project set`, the project screen offers "Set up this project" per repository. It is disabled until the repository is trusted (AC-2).
- AC-2 Trust. "I trust this repository" is a pilot-only action behind the Touch ID window; it stores `(project, repository path)` as trusted. Without it, a setup launch is refused `repo_not_trusted`; a path not declared on the project is refused. Declaring a repository never trusts it.
- AC-3 One read-only session. The setup launches exactly one session on Sonnet, in a throw-away copy, with a read-only tool set (no write, no network, no `gh` mutation). Key `(project, repository, "setup")`: a second launch while one is live or a result is pending is refused `launch_exists`. Launch caps and gate are the existing ones.
- AC-4 Inputs. The launch message lists what to read: `README*`, `AGENTS.md` / `CLAUDE.md`, the top two levels of the tree, open PRs and issues (read-only `gh`), `.ctdd/stories/*/state.json` with a phase not closed, epic status files if present (A-4).
- AC-5 Output is a proposal, not a write. The session submits one document: knowledge candidates (kind: convention | trap | finding | structure, text, files concerned, at most 30) and epic candidates (title, milestone, stories; at most 10). A candidate over its limit, an unknown kind or a file outside the repository is dropped with the reason shown. The submission writes nothing to memory or to epics.
- AC-6 Batch validation. The pilot sees the candidates in one list, all ticked by default, can untick or edit the text, and validates once (Touch ID window). Validation calls the existing `memory assert` for the knowledge ticked and `agents.epic.open` for the epics ticked, as the pilot (verified). Nothing ticked: nothing written. Re-validating the same proposal writes nothing twice.
- AC-7 Wrong case. A session that submits without a proposal, or twice, is refused; a proposal for a project the session is not bound to is refused (scope rule, `project_of`).

## Open questions for the pilot

- A-1 New role `setup` (Sonnet, read-only), launched by the plain launcher, no work item. Default: yes; the machine stays for C-TDD phases.
- A-2 Trust storage: a per-project, revocable list in the existing store. Default: yes (the tool's own trust prompt still applies on top).
- A-3 Who calls `memory assert`: the UI after validation (default), not the session, so the session needs no write at all.
- A-4 Epic status files: which paths? Default: the session looks for `**/ETAT.md` and `.claude/epics/*` and says what it found.
- A-5 Re-run later (repository added)? Default: allowed per repository, proposals de-duplicated by text against existing memory.
- A-6 Stories in progress: already in Progress; default: no import, only epics; the setup lists the stories in its summary.

## Size and zones

Size L, two PRs: (1) trust + launch gate; (2) proposal reader + batch UI. Zones: `Full` for `launcher.rs`, `agents_session.rs`, `role.rs` and the trust record; `Std` for the proposal parser and the memory / epic calls; the interface (`crates/web/ui`) is not Rust. Exact list in phase 4.

## Pilot decisions (2026-12-07)

All open questions A-n: the proposed defaults are accepted.
