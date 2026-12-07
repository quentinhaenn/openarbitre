## ST-52: C-TDD progress and task status, the reader (PR 1 of 2: T-1 to T-4, server)

Branch `st-52/pr1` (carries phases 1 to 5). Plan: `.ctdd/stories/ST-52/04_plan.md`. PR 2 (the interface, T-5 to T-7) starts from this one merged.

### What changes
- **T-1, T-2** `crates/cli/src/wiring/agents_progress.rs`: new open read `agents.progress.list` (add-only). Pure `read_state` (steps, tasks), store reader (`Chantier::decode`), copies' `state.json` for tasks, repository reader, merge (store wins). Registered in `wiring/agents.rs` (descriptor and dispatch, 3 lines).
- **T-3** `crates/cli/tests/agents_progress.rs` (binary, `list`) and `wiring/agents_progress_tests.rs` (in-process: parser, readers, `decide validate|resume|refusal`). `crates/cli/Cargo.toml`: `[[test]]` entry with `test-actions`, as the other agents tests.
- **T-4** `AGENTS.md`: optional `pr` on a task, `to_validate`, work item named after the story id lowercased.
- `crates/agents/` untouched.

### Trade-offs and where to find them
- `repo` is a **required list that may be empty** (the catalog refuses optional lists, `core/src/catalog.rs`); the CLI accepts zero `--repo`. Spec said optional.
- Parser lives in the CLI wiring (`read_state`, `ponytail:` in archi decision 2). Hardening of the `repo` input: `agents_progress.rs` `check`, `regular`, `stories_of`, `story_row`, caps `MAX_*`.
- Rows core for in-process callers (ST-63): `agents_progress::rows(view, data, repos: &[PathBuf]) -> Result<Vec<Row>, ActionError>` (`pub(super)`), `Row { key, value }` (`key` = lowercase story name). The action is a thin wrapper. `ponytail:` at the merge: store rows match `state.json` rows by story name only, not by repo (archi decision 11).
- A step state `skipped` with a `reason` (frame 09.2), requested by the coordinator: a status starting with `skipped` gives `skipped`, the reason is the text after it without `():-` and spaces; `current` ignores skipped steps. Row step shape is `{name, state, reason}`.
- The `decision` of an ended story is read from the store as written (the end already clears it, `agents_end.rs`); case 23 asserts the empty value on a record with no decision field.

### Scope addition decided by Quentin (2026-12-07, epics A-7)
The repo source also scans `<repo>/.claude/worktrees/*/.ctdd/stories/*/state.json`: latest mtime wins per story (an unreadable file loses), store rows win over all. Same bounds as the checkout (`symlink_metadata`, regular files, 1 MiB); a symlinked worktree is skipped (max 200 worktrees); **one cap of 200 story directories per repo, worktrees counted in it, checkout first**. Specs AC-1.5, cases 24 to 27; archi decisions 12, 13; plan amended.

### Arbitrations answered
- **A-6 answered 2026-12-07 by Quentin, option (a)**: the presence window stays, no go gesture; the buttons (PR 2) are disabled while it is closed. Nothing in this PR depends on it beyond using `decide` as is.
- A-1 to A-5: defaults assumed (tasks from the copy's `state.json`; repo-only stories read-only; no note on "Request changes"; `resume` only; optional `pr`).

### Wrong cases tried
Each broken once, a named test fails: pending current step read as closed; other statuses read as not validated; task sort by text (`T-10` before `T-2`); unknown task status kept; note not cut; regular-file check dropped (symlink followed); size cap dropped; size cap off by one (exact 1 MiB test added after it survived); story-dir cap dropped; checkout/worktree mtime rule inverted; store not winning; merge case-sensitive; repo cap 21; `..` accepted; relative path accepted; `.ctdd` symlink followed; story-dir symlink not flagged; copy mtime rule inverted; copy lookup by "any directory" instead of the work item name; worktree root symlink not checked; cap not shared with worktrees; `waiting` ignoring the step name (test added after it survived); `skipped` folded into validated; skipped holding `current`; skipped reason not trimmed. The `decide` tests (cases 10 to 12) cover existing code; not broken here.

### Mutation catch-up (suspended this sprint)
`crates/cli/src/wiring/agents_progress.rs`.

### Checks
`scripts/ci.sh` green locally; phase 8 review to be run before merge.

### Phase 8 review (PR 1)
`07_review.md`. One fix: tasks of a store story were read through a symlinked session directory or story directory inside a work copy (agent-writable), against RG-ST52-1; `store_tasks` now checks both (`a_copy_reached_through_a_symlink_gives_no_tasks_case_18`). Wrong cases tried: story-dir check removed, session-dir check removed, the test fails each time. Ponytail: `object_of` wrapper removed.
