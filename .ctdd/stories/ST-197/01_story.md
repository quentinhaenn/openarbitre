# ST-197 — Work state and cycle documents in the store, no more state.json (full cycle)

Full cycle: touches `chantier.rs`, `agents_chantier.rs` (both `Full` by `scripts/full-paths.toml`), the submit gate (`precheck.rs`), and the read path of the story's documents. Contract thawed (`docs/decisions/engine-first-refonte.md`): changes state themselves and need no migration (nothing to preserve before users, memory `feedback_rien_a_sauver_avant_utilisateurs`).

## Origin

Component interaction pass (2026-12-12/13). Today every story's work state is a JSON file in the repository (`.ctdd/stories/ST-xx/state.json`) and its documents are markdown files in the same folder. Consequences met in the pass: a story's progress is invisible until its branch is pushed and a copy is read; the app reads the newest copy by mtime across checkout, worktrees and session copies (`agents_progress.rs` `repo_rows`, `store_copy_of`; `agents_phase_docs.rs` `newest`), so two copies disagree (`disagree[]`); a pilot reading a sheet needs a PR; the agent edits JSON by hand (a malformed file turns a row `unreadable`); `state.json` also carries the skeleton lock. The work item record (`agents/chantier/<name>`) already holds the phases and history in the store, so the file duplicates half of it.

## Pilot decisions (chat, 2026-12-12/13, fixed)

- D-1 All work state **and** cycle documents live in the Anvil store, typed, not in repository files. `state.json` disappears.
- D-2 In the store: phases, tasks (status, started, note, pr, at), plan meta (effort, delivery, watch), verdicts, questions. Cycle documents (story, specs, plan, devil's advocate review, review) are **revisions** (author, time, text), readable in the app as soon as an agent submits them, with no PR.
- D-3 Stay in the repository: code, tests, `laws/*.law` and `.spec` (the compiler and the test tags live with the code), `docs/decisions/`.
- D-4 No migration of the ~171 existing `.ctdd/stories`: kept as a read-only archive in the repository.
- D-5 Store backup: a dated copy of the store file made by Anvil (simple).
- D-6 Closing at merge: when the PR of a work item merges, Anvil closes its own record (no commit).
- D-7 The tool opens one PR per story at the end of the cycle (a later story implements the action; section "What this story needs from the PR action").
- D-8 Preversion: nothing to preserve, no compatibility.

## Need

An agent writes its documents and task progress through Anvil actions into the store; the pilot reads them in the app at once, with no branch, no PR and no JSON file; the gates (prechecks, merge) read the same store.

## Terms

- **Revision**: one immutable submission of a document: `{story, kind, n, author, role, at, text, digest}`. `n` counts from 1 per `(story, kind)`.
- **Document kind**: one of `story` (the sheet of `01_story.md`: need, criteria, specs, architecture, plan, in one text), `specs`, `architecture`, `plan` (optional splits of the sheet), `da` (devil's advocate review), `review` (phase 8 review), `arbitrations` (the pilot's answers). The `sheet` text read by the prechecks is the latest revisions of `story`, `specs`, `architecture`, `plan`, in that order, joined by a blank line.
- **Document state**: `absent`, `open`, `waiting`, `approved` (derived, never stored; section "State machine of a document").
- **Task**: a plan task `T-n` of a story: `{id, status, note, at, started, pr}`; **plan meta**: `{effort, delivery, watch}`.
- **Story key**: the work item name (`st-197`), lowercase, as the record id convention `<story>.<x>` of `phase_verdict` today.

## Acceptance criteria

- AC-1 An agent session of a work item submits a document with one MCP action (`agents.story.doc.submit`); the revision is in the store at once; the app's Story page shows the latest revision and the list of revisions with author and time, with no PR and no file.
- AC-2 A revision is never changed or deleted; a new submission appends `n+1`. A document in `waiting` or `approved` takes no revision until its phase is reopened.
- AC-3 The planner writes the tasks and plan meta (`agents.story.plan.set`); the implementing agent moves a task with `agents.story.task.set` along the task machine; `started` is written when a task first goes `in_progress` and never overwritten; an illegal move is refused `task_transition_refused`.
- AC-4 `agents.progress.list` and the Story page read steps, tasks and plan meta from the store only: no repository scan, no `state.json` read, no worktree walk. Output shape unchanged except the removed `repo`-source rows; `at` and `started` stay ISO-8601 text (the forecast reads them).
- AC-5 The `code` precheck `tasks_not_done` reads the story's tasks from the store (at least one task, every one `done`). The sheet, skeleton and code prechecks read the sheet text from the latest revisions, not from a git blob.
- AC-6 The skeleton lock (`skeleton_lock`, ST-163) lives in the store (`agents/story_lock/<key>`); the lock check at `code` submit and `law status` read it from there.
- AC-7 `agents.story.documents` and `agents.story.verdict(s)` read the store: no `repo` input, no `disagree[]`; a verdict is bound to the digest of the latest revisions of the story's documents.
- AC-8 A launch's change of a file under `.ctdd/stories/<story>/` (other than `zones.toml` and `mutants_equivalents.toml`) is refused at submit: `cycle_doc_in_repo` (the documents go through the store).
- AC-9 Closing at merge: when `prs.merge` merges the PR of a work item (head branch = the work item's branch), Anvil sets the work item `ended` through the existing end path, in the same call, with no commit. A merge of any other PR changes nothing.
- AC-10 `anvil store backup` (pilot CLI/action) writes a dated copy of the store file, `<store>.<YYYY-MM-DD>.bak`, refusing an existing name; Anvil makes one at start when the newest copy is older than 24 hours.
- AC-11 No code path reads or writes a story's `state.json`: the readers and writers listed in "Traced facts" are deleted; the 171 archived stories stay on disk untouched and are not listed by the app.
- AC-12 Two laws, `laws/task.law` and `laws/document.law`, compiled to `.spec`; every rule tagged by a test; `anvil law verify` passes.
- AC-13 `AGENTS.md`, `docs/decisions/light-cycle.md`, the glossary and the agents' instructions say where the state lives (list in "Doc edits").

## Out of scope

- The action that opens the story's PR (D-7): a later story; this one states what it needs.
- Migrating or listing archived stories; editing a revision in the app; diffing two revisions.
- Moving `zones.toml` or the judge's inputs out of the repository (Q-1).
- Cross-device sync of the store (the store already syncs its records).

## Traced facts

- **Work item record**: `Chantier { phases, history, review, end, alert }` in `crates/agents/src/chantier.rs` (pure; `State` closed, in_progress, to_validate, validated); stored as `agents/chantier/<name>` by `agents_chantier.rs` (`read_stored`, `write_stored`, `transition`). Phases are therefore **already** in the store; the `phases` map of `state.json` (`1_story`..`8_review`) is a second copy of the old 8-step model and is read only by `agents_progress::read_state` (steps) and `agents_phase_docs::read_copy` (phase states). Both can read `Chantier.phases`.
- **`state.json` readers** (production): `agents_progress.rs` (`read_state`, `story_row`, `store_copy_of`, `repo_rows`, `rows` takes `repos`), `agents_phase_docs.rs` (`read_copy`, `newest`, digest over `state.json` + files), `agents_chantier.rs` (`reads_of` l.816 and `check_submit` l.1818, 1838: blobs at a commit; `lock_from_json`, `store_lock` l.980-1030: the skeleton lock), `precheck.rs` `precheck_code` l.107 (`tasks_not_done`, finding path `.ctdd/stories/<id>/state.json#T-n`), `law.rs` `locked_by` l.394 (stories whose lock holds a law file), `agents_epic.rs` l.749 (calls `progress::rows`). UI: `progress.ts` (`toStories`, `groups`, `taskCounts`), `screens/Story.tsx` l.308 ("The agent writes them in the story's state.json"). Forecast reads `tasks[].started/at` from the progress row (`anvil_forecast.rs` l.301): text, so the progress row keeps text times.
- **Documents read as files**: `agents_phase_docs.rs` `FILES` (8 names), the sheet `01_story.md` read at a commit by `reads_of` (router facts, `parse_sheet`) and by `check_submit` (`precheck_sheet`, `law_findings`, skeleton cited rules); `zones.toml` of the head copy read by the sheet precheck.
- **Verdicts already in the store**: category `phase_verdict`, name `<story>.<phase>`, field `verdict`, bound to a digest (`agents_phase_docs.rs` `CAT`). **Questions already in the store**: gesture records (`agents/gesture/<id>`, `agents.gesture.decide`, `agents.reply`); nothing to move, only the digest input changes.
- **Store API**: `ModuleStore::{state, records, writes_of, apply}`; one atomic `apply` of `(category, id, Change)` triples; `scope::rows(view, projects, who, CAT)` lists a category with project scoping (`agents_progress::store_rows`). Records are append-only writes projected to fields: a revision is one record written once.
- **Submit today** takes only the work item name (`agents.chantier.submit {chantier}`); the session's copy head is read from git. A revision therefore is a new input path, not a change to submit.
- **Frozen/Full paths** touched: `chantier.rs`, `agents_chantier.rs`, `agents_session.rs` (Full by `scripts/full-paths.toml`).
- **Judge and CI read `zones.toml` and `mutants_equivalents.toml` from the repository** (`CONTRIBUTING.md`, "Zones", "Equivalent mutants"): they cannot leave git (Q-1).
- CI and the judge do not read `state.json` (no match in `scripts/` or `.github/`); only the Rust readers above.
- Tools: see the report (`anvil code`, `kg search`).

## Specs

### State machine of a task

States: `todo`, `in_progress`, `done`, `blocked`. A task is created by `agents.story.plan.set` in `todo`. Transition table (the only legal moves; `\to` same state = a note update, allowed, advances `at`):

| From \ To | todo | in_progress | done | blocked |
|---|---|---|---|---|
| todo | (note) | yes: sets `started` if empty | **refused** (REF-02) | yes |
| in_progress | no | (note) | yes | yes |
| done | no | yes (review sent it back) | (note) | no |
| blocked | no | yes | no | (note) |

- A move not in the table is refused `task_transition_refused`. `started` is set on the first move to `in_progress` and kept; `at` is the time of the last write. INV-02: a task `in_progress` or `done` has `started > 0`.
- Only a session whose work item is in phase `skeleton` or `code` (state `in_progress`) of a role allowed in that phase moves a task (`task_phase_refused`); the planner defines tasks in `sheet` through `plan.set`; the pilot may move any task through the pilot route in any phase.
- `plan.set` replaces the whole task list and plan meta while every task is `todo` (replan); once a task has left `todo` it is refused `plan_locked` (the pilot may unlock by sending the sheet back: the phase `sheet` reopens the list).

### State machine of a document revision

A revision is immutable. The **document** `(story, kind)` has a derived state, from its latest revision and the phase that owns the kind (`story/specs/architecture/plan` → `sheet`; `da` → `da`; `review` → `review`; `arbitrations` → any):

```
absent --submit rev 1 (role of the owner phase, phase in_progress)--> open
open   --submit rev n+1 (same condition)-----------------------------> open
open   --owner phase handed over (chantier.submit)-------------------> waiting
waiting--pilot validate----------------------------------------------> approved(n)   n = latest revision, recorded in the history entry
waiting--pilot resume / back-<phase>----------------------------------> open          (next revision is n+1)
approved--pilot reopen of the owner phase----------------------------> open
```

- A revision submitted while the document is `waiting` or `approved` is refused `doc_not_open`. `arbitrations` has no owner phase: always open to the pilot only.
- A pilot verdict (`agents.story.verdict`) is bound to the digest of the latest revisions; a new revision after the verdict makes it stale (`gesture_changed`-style, as ST-88: `verdict_stale`, existing id reused).
- Reading is allowed in every state, any revision.

### Rules (each is tested; error ids are refusals, add-only; `R` = `RG-197-`)

- **RG-197-1** Records (category in the `agents` namespace, project-scoped as `phase_verdict`): `story_doc/<key>` (id `<story>.<kind>.<n>`; fields `story`, `kind`, `n`, `author` (session id or `pilot`), `role`, `at` (ms), `text`, `digest` = sha256 hex of `text`), `story_task/<key>` (id `<story>.<T-n>`; `story`, `task`, `status`, `note`, `at`, `started` (ms; 0 = not started), `pr`, `order`), `story_plan/<key>` (id `<story>`; `effort`, `delivery`, `watch`), `story_lock/<key>` (id `<story>`; `lock` = the JSON of `{tests, files}` as `lock_from_json` reads it). (AC-1, 3, 6)
- **RG-197-2** `agents.story.doc.submit` (session caller of the work item; inputs `kind`, `text`): kind in the list else `doc_kind_invalid`; the role of the caller must be a role of the phase that owns the kind and the phase `in_progress`, else `phase_role_refused` (reused); the document must be `absent` or `open` else `doc_not_open`; text non-blank after trim else `doc_empty`, at most 262144 bytes else `doc_too_large`, control characters other than `\n`, `\t` removed. Output `{story, kind, n, digest}`. Writes one `story_doc` record. A caller that is not a proven session of a story work item: `phase_transition_refused` (as `submit`). (AC-1, 2)
- **RG-197-3** `n` is `1 + the greatest n of (story, kind)`, read and written in one `apply`; two racing submissions never share an `n` (the second is refused `doc_changed` and retried by the caller). (AC-2, law INV-02 of document)
- **RG-197-4** `agents.story.doc.show` (read; inputs `story`, optional `kind`, optional `n`): without `kind`, the latest revision of every kind; with `kind`, the list of its revisions (`n`, `author`, `role`, `at`, `digest`, `text`), latest first, or the single `n`. Unknown story or kind with no revision: empty list, not an error; unknown `n`: `doc_unknown`. `agents.story.documents` is `doc.show` of the latest revisions plus `phases` and `digest` (RG-197-9), kept as the app's one call. (AC-1, 7)
- **RG-197-5** `agents.story.plan.set` (planner session; inputs `task` repeated `T-n=<note>[|pr=<k>]`, `effort`, `delivery`, `watch`): `T-n` ids `T-<digits>` unique (`task_invalid`), 1 to 60 tasks, notes cut refused at 200 characters (`task_invalid`), effort/delivery/watch at most 200 characters each (`plan_invalid`); replaces the task list and meta when every existing task is `todo`, else `plan_locked`; only in phase `sheet` `in_progress`. (AC-3)
- **RG-197-6** `agents.story.task.set` (inputs `task`, `status`, optional `note`, optional `pr`): the table above; unknown task `task_unknown`; status outside the four words `task_invalid`; illegal move `task_transition_refused`; phase/role `task_phase_refused`; writes `at` = now, `started` when first `in_progress`. (AC-3, law TR-01, INV-01, REF-01)
- **RG-197-7** Pilot route: `agents.story.task.set` and `plan.set` have pilot twins by the existing pilot route (`/api/pilot/<action>` behind presence) with input `story` explicit; the pilot ignores the phase/role rule. A session never names a story: it is its own work item's. (AC-3)
- **RG-197-8** `agents.progress.list` reads: steps from `Chantier.phases` of every work item of the caller's scope (`closed`, `in_progress`, `to_validate`, `validated`; no `skipped`: the cycle lists its own phases), tasks and plan meta from RG-197-1 records, `kind` (zone) from `story_plan.kind`, set by `plan.set` from its optional input `zones` (the text of the story's `zones.toml`, read by `zone_kind`; absent: empty), `title` is the first heading of the latest `story` revision, empty when none. Input `repo` and the output `source` value `repo` are removed. `unreadable` stays for an undecodable record. (AC-4)
- **RG-197-9** Digest: `digest` of `agents.story.documents` = sha256 over, for each kind in the fixed order of Terms, `kind \0 latest-digest \0`; a verdict stores it (existing field). (AC-7)
- **RG-197-10** Prechecks: `precheck_code` takes the tasks as input (`CodeInput.tasks: &[(id, status)]` replaces `state_json`): none, or one not `done` → `tasks_not_done` with file `story_task:<id>` (line 0). `precheck_sheet`, `check_submit` for skeleton and code, `reads_of`, `law_findings` take the sheet text from the latest revisions; an absent sheet is `sheet_missing` (existing). `zones.toml` is still read from the head copy. (AC-5)
- **RG-197-11** Lock: `store_lock` writes `story_lock` (same bytes through `lock_from_json`'s shape); `check_submit` code reads it; `law::locked_by` lists stories whose `story_lock` holds a file of the domain. (AC-6)
- **RG-197-12** `cycle_doc_in_repo`: in `precheck_sheet` and `precheck_code`, a changed path matching `.ctdd/stories/<story>/*` other than `zones.toml`, `mutants_equivalents.toml` is a finding (the old `excluded()` exemption of that folder is removed). (AC-8)
- **RG-197-13** Closing at merge: `prs.merge` success (`merge_sha` recorded) calls `agents_end::close_merged(head_branch)`: finds the work item whose copy branch is the PR head branch in its project, and applies the existing end (`End::Ended`, as `agents.chantier.end` with the merge fact); none found: nothing; already ended: nothing. No git write, no commit. The whole is one call: a failure of the close does not undo the merge and is returned as the warning `close_failed` on the merge output. (AC-9)
- **RG-197-14** Backup: `anvil.store.backup` (pilot-only action, also the CLI word `store backup`) copies the store file to `<store>.<YYYY-MM-DD>.bak` with the SQLite online-backup (`VACUUM INTO`) so a store in use is consistent; existing name `backup_exists`; unreadable store `backup_failed` (tool error). At start the binary calls it when no `.bak` newer than 24 h exists, and keeps the 14 newest (deletes older `.bak`). (AC-10)
- **RG-197-15** Deletions: `read_state`, `repo_rows`, `story_row`, `store_copy_of`, `read_copy`, `newest`, `own_root`, `roots_of`, `stories_of` (only if no other user), `lock_from_json` over JSON text of a file, `precheck_code`'s `state_json`, the `repo` inputs of `agents.progress.list`, `agents.story.documents`, `agents.story.verdict`, `agents.story.verdicts` and the callers' arguments (`agents_epic`). A source scan test asserts no `state.json` string in `crates/**/src` outside `#[cfg(test)]` and docs. (AC-11)
- **RG-197-16** Role cards (ST-192, if merged; else its sheet gets the lines): each cycle role's visible actions add `agents_story_doc_show`; `story-writer`, `specificateur`, `architecte`, `planner`, `devil-advocate`, `reviewer` add `agents_story_doc_submit`; `planner` adds `agents_story_plan_set`; `skeleton`, `codeur` add `agents_story_task_set`. Their first instruction (RG-192-12) says which kind each submits (below). (AC-1, 3)
- **RG-197-17** Laws: `laws/task.law` TR-01, INV-01, REF-01 and `laws/document.law` TR-02, INV-02, REF-02 (ids are global across domains) each tagged by a test; `anvil law verify` passes. (AC-12)

Error ids added (refusals): `doc_kind_invalid`, `doc_not_open`, `doc_empty`, `doc_too_large`, `doc_changed`, `doc_unknown`, `task_invalid`, `task_unknown`, `task_transition_refused`, `task_phase_refused`, `plan_invalid`, `plan_locked`, `cycle_doc_in_repo` (precheck rule id), `backup_exists`; tool errors `backup_failed`. Reused: `phase_role_refused`, `phase_transition_refused`, `verdict_stale`/`gesture_changed`, `precheck_failed`, `pilot_only`.

## Architecture

- **Rules**: new `crates/agents/src/work.rs`, pure: `Task`, `TaskStatus`, `task_move(from, to) -> Result<…, Refusal>`, `Kind`, `kind_owner(kind) -> &str` (phase), `doc_state(latest, phase_state, approved_n)`, `sheet_text(latest: &[(Kind, &str)]) -> String`, `digest`. DRY with `chantier.rs`, which is **not** edited except that the `submitted`/`validated` history entries gain nothing (the approved revision is derived: the latest revision at the `validated` entry's time; no new field). `refusal.rs` gains the ids.
- **Wiring**: new `crates/cli/src/wiring/agents_work.rs` (`Module` actions `agents.story.doc.submit`, `.doc.show`, `agents.story.plan.set`, `agents.story.task.set`; registered in `agents.rs`; pilot twins listed in `crates/cli/tests/pilot_only/ST-197.txt`). Reads/writes through `ModuleStore` like `agents_phase_docs.rs`.
- **Replaced**: `agents_progress.rs` becomes store-only (`store_rows` builds rows from `Chantier` + tasks + plan; ~250 lines deleted); `agents_phase_docs.rs` keeps verdict code and drops the file reading (`Copy`, `newest`, `FILES`); `agents_chantier.rs` `reads_of`/`check_submit` read revisions through `agents_work::sheet_of(view, story)`; `precheck.rs` `CodeInput` gains `tasks`; `law.rs` `locked_by` reads `story_lock` (its call site already holds the db path; it opens the store read-only, as `status` does for verdicts, else Q-4).
- **Frozen-contract additions** (`docs/contract/ST-197.md`; thawed: the doc states the change, no migration): actions `agents.story.doc.submit`, `agents.story.doc.show`, `agents.story.plan.set`, `agents.story.task.set` (mutating; `plan.set` and `task.set` also on the pilot route), `anvil.store.backup` (`pilot_only`); records `agents/story_doc`, `story_task`, `story_plan`, `story_lock`; removed: inputs `repo` of four actions, output values `source: repo`, `disagree[]`, `sheet_commit`; error ids above; `CodeInput.state_json` → `tasks`; the doc-kind and task-status words.
- **What each agent role calls**:
  - `story-writer`: `agents_story_doc_submit {kind: story}` (the sheet, again for each revision); out-of-cycle `agents.story.draft` keeps `agents_report` (ST-192 Q-2).
  - `specificateur`, `architecte`: `doc.submit {kind: specs | architecture}` or fold into `story`.
  - `planner`: `doc.submit {kind: plan}` then `plan.set` (tasks, effort, delivery, watch, zones) then `agents.chantier.submit`.
  - `devil-advocate`: `doc.submit {kind: da}`; `reviewer`: `doc.submit {kind: review}`.
  - `skeleton`: seals the lock at submit (server side, `story_lock`) and may call `task.set` on its tasks; `codeur`: `task.set` at the start and end of each task, then `chantier.submit`.
  - Questions: unchanged (`agents_gesture_decide`).
  - Each launch message's first lines (RG-192-12) name the kind and the actions; no prompt writes a `.ctdd` file any more.
- **Closing at merge**: `prs.merge` (`crates/prs`, wiring `pulls.rs`) gets one hook after a recorded merge, calling `agents_end::close_merged`; the `prs` module must not depend on `agents` (CADRAGE: modules depend on the foundation only): the call is made in the **cli wiring** that sequences both (`wiring/pulls.rs` or a small `wiring/merge_close.rs` running after the action), never inside `anvil-prs`.
- **Backup**: `crates/sqlite` (`SqliteStore::backup_to(path)` using `VACUUM INTO`), action in the foundation wiring (`anvil.store.backup`), start-up call in `crates/cli/src/main.rs` guarded to run once per start.
- **UI**: `progress.ts` (`toStories`: drop repo source, `at`/`started` as before), `screens/Story.tsx`: documents block reads `agents.story.documents`, revision picker (latest, previous) with author and time; empty-tasks text becomes "The planner writes them with the plan."; the repo-input plumbing removed.
- **What this story needs from the PR action (D-7)**: a later `agents.story.pr.open` must (1) take the work item's copy branch, push it through the existing `push` path, (2) open the PR as a draft on the project's forge account (`prs.account`), (3) build the PR body from the store: latest `story` revision (need, criteria), `plan.effort/delivery/watch`, tasks with `pr` grouping, `review` revision, verdict/history lines; no file of `.ctdd/stories` is created, (4) record the PR locator and head branch in the work item (`agents/chantier/<name>.pr`) so RG-197-13 can match a merge to the work item. This story adds **only** the lookup `close_merged(head_branch)` (matching on the copy's branch); the missing `pr` field is why the match is by branch.
- **Deleted old paths**: listed in RG-197-15; tests that write a `state.json` fixture (`agents_progress_tests`, `agents_phase_docs_tests`, `agents_chantier_tests` `state_json`, `agents_scope_tests`, `agents_epic_tests`, `agents_roadmap_tests`, `anvil_forecast_tests`, `agents_triage_tests`, `law_tests`, `crates/cli/tests/agents_progress.rs`) move to store fixtures; each keeps what it asserts.
- **Doc edits** (AC-13): `AGENTS.md` ("Task status as you go": the `tasks` map and plan meta are written through `agents.story.task.set` / `plan.set`, not `state.json`; "Phases are closed in `state.json` in the PR that merges the story" removed: Anvil closes the record at merge; the `01_story.md`/sheet wording of "Light cycle" says "one sheet submitted to the store"; the "work item named after its story id" sentence stays); `docs/decisions/light-cycle.md` (the `tasks` map line, the `01_story.md`/`07_review.md` file names); `docs/glossary.md` (revision, document state, task, plan meta, backup); `CONTRIBUTING.md` unchanged (zones and the judge stay file based) except a contract pointer line to `docs/contract/ST-197.md`; `docs/decisions/ST-197-work-state-in-store.md` new (why, and the archive rule); the agent instructions/skills that say "write `01_story.md`" or "update `state.json`" (`.claude/` skills of the orchestrator and story roles outside the repository; list in the PR body for the pilot); the Story page help text. `.ctdd/stories/ST-197/*` for this story stays in the repository (the new mechanism does not exist yet).

## Plan

Three PRs, each mergeable alone. `TF` = tests-first (story session writes skeleton + red tests; fresh Haiku coder makes green without touching a test). Because the zones are `Full` for the gates, DA on this plan is required before the skeleton (phase 4).

**PR 1 — Work state in the store: tasks, plan meta, lock, progress (T-1..T-7)**

- **T-1 Rules and laws (TF)**: `work.rs` task machine, `Task`, `plan` validation, ids in `refusal.rs`; `laws/task.law` tags. Rules RG-197-5, 6, 17(task). Files: crates/agents/src/work.rs, crates/agents/src/lib.rs, crates/agents/src/refusal.rs, laws/task.law. Reuse: `chantier::word`, `Refusal`, `strip_control`, `wake::NOTE_MAX`.
- **T-2 Records and actions (TF)**: `agents_work.rs` `plan.set`, `task.set` (+ pilot twins), records `story_task`, `story_plan`; registered. Rules RG-197-1, 5, 6, 7. Files: crates/cli/src/wiring/agents_work.rs, crates/cli/src/wiring/agents.rs, crates/cli/tests/pilot_only/ST-197.txt. Reuse: `scope::rows`, `phase_verdict` record code, `caller`.
- **T-3 Progress from the store (TF)**: `progress.list` store-only; drop `repo` input; epic caller; keep ISO times. Rules RG-197-8, 15 (progress part). Files: crates/cli/src/wiring/agents_progress.rs, crates/cli/src/wiring/agents_epic.rs. Reuse: `store_rows`, `row`.
- **T-4 Precheck tasks (TF)**: `CodeInput.tasks`, `check_submit` reads tasks from the store. Rule RG-197-10 (code part). Files: crates/agents/src/precheck.rs, crates/cli/src/wiring/agents_chantier.rs. Reuse: `found`, `precheck_code`.
- **T-5 Lock in the store (TF)**: `story_lock`, `store_lock`, `reads_of` lock, `locked_by`. Rule RG-197-11. Files: crates/cli/src/wiring/agents_chantier.rs, crates/cli/src/wiring/law.rs. Reuse: `lock_from_json` shape.
- **T-6 Interface (Gen)**: tasks and plan meta in Story/progress, empty-state text. Files: crates/web/ui/src/progress.ts (+test), crates/web/ui/src/screens/Story.tsx, crates/web/ui/src/inputs.cases.ts. Reuse: `groups`, `taskCounts`.
- **T-7 Contract, docs, fixtures**: `docs/contract/ST-197.md` (PR 1 part), AGENTS.md task paragraph and light-cycle.md, glossary rows, test fixtures moved from `state.json` to the store. Files: docs/contract/ST-197.md, AGENTS.md, docs/decisions/light-cycle.md, docs/glossary.md, the `*_tests.rs` of "Deleted old paths".

**PR 2 — Cycle documents as revisions (T-8..T-13)**

- **T-8 Document rules (TF)**: `Kind`, `doc_state`, `sheet_text`, digest; `laws/document.law`. Rules RG-197-2(rules), 3, 9, 17(doc). Files: crates/agents/src/work.rs, laws/document.law. Reuse: `chantier::State`, sha2.
- **T-9 Doc actions (TF)**: `doc.submit`, `doc.show`, optimistic `n`. Rules RG-197-2, 3, 4. Files: crates/cli/src/wiring/agents_work.rs. Reuse: `apply` of `ModuleStore`, `caller`.
- **T-10 Documents and verdicts from the store (TF)**: `agents.story.documents`, verdict digest; delete file reading and `repo` inputs. Rules RG-197-4, 9, 15 (phase docs part). Files: crates/cli/src/wiring/agents_phase_docs.rs. Reuse: verdict code unchanged.
- **T-11 Prechecks read revisions (TF)**: sheet/skeleton/code prechecks and `reads_of` from the store; `cycle_doc_in_repo`. Rules RG-197-10 (sheet part), 12. Files: crates/agents/src/precheck.rs, crates/cli/src/wiring/agents_chantier.rs. Reuse: `parse_sheet`, `precheck_sheet`.
- **T-12 Role cards and launch lines**: cards add the actions; launch message names the kinds. Rule RG-197-16. Files: crates/agents/src/card.rs (ST-192), crates/cli/src/wiring/agents_session.rs. Reuse: card table.
- **T-13 Interface and docs (Gen)**: documents block with revision list; AGENTS.md sheet wording; decision record; source scan test RG-197-15. Files: crates/web/ui/src/progress.ts, crates/web/ui/src/screens/Story.tsx, AGENTS.md, docs/decisions/ST-197-work-state-in-store.md.

**PR 3 — Close at merge and backup (T-14..T-16)**

- **T-14 Backup (TF)**: `SqliteStore::backup_to`, `anvil.store.backup`, start-up guard and pruning. Rule RG-197-14. Files: crates/sqlite/src/lib.rs, crates/cli/src/wiring/anvil.rs, crates/cli/src/main.rs.
- **T-15 Close at merge (TF)**: `close_merged`, hook after `prs.merge`. Rule RG-197-13. Files: crates/cli/src/wiring/agents_end.rs, crates/cli/src/wiring/pulls.rs.
- **T-16 Contract final, glossary, law verify**: finish `docs/contract/ST-197.md`; `anvil law compile --check`, `verify`; ignored live check by hand (a real session submits a document, the app shows it; ignored test with reason and `ST-197`). Files: docs/contract/ST-197.md, docs/glossary.md, crates/cli/tests/agents_work_live.rs.

Order: PR 1 first (the task state is the smallest and moves the gate), PR 2 on it, PR 3 independent (could go first). Checks before each push: `cargo fmt --check`, `cargo clippy -p anvil-agents -p anvil --all-targets --all-features -- -D warnings`, `cargo test -p anvil-agents -p anvil --all-features` (and `-p anvil-sqlite` for PR 3), `npm test` in `crates/web/ui`, `anvil law compile --check`, `anvil law verify`. Mutation suspended (sprint v4.1). A story already in flight when PR 1 merges finishes with the old files (Q-6).

## Open questions (recommendations)

- **Q-1** `zones.toml` and `mutants_equivalents.toml` are read by the judge and CI from the repository. Recommendation: they stay in `.ctdd/stories/ST-xx/` in the story's PR (committed by the sheet role); only the markdown documents and state move. The planner passes the zones text as input of `plan.set` only for the `kind` display.
- **Q-2** Document kinds: one sheet (`story`) or four split kinds. Recommendation: allow both (`sheet_text` joins them); the story-writer submits `story`; splitting is the roles' choice, no machinery beyond the join.
- **Q-3** Revision size and count caps. Recommendation: 256 KiB per revision, no count cap (revisions are the history); revisit if the store file grows (the backup copies it whole).
- **Q-4** `law status` and `locked_by` run from a CLI that today needs no store. Recommendation: open the store read-only as `status` already does for verdicts; if it is absent, no story is locked.
- **Q-5** Archived stories (171) invisible in the app. Recommendation: accept (D-4); a read-only "Archive" listing is a later story if the pilot misses it.
- **Q-6** Stories in flight (ST-192 and others) when PR 1 merges. Recommendation: they finish on `state.json` by hand; the tool ignores the file, so their progress is blank until their next phase hand-over; or run PR 1 between stories. No compatibility code (D-8).
- **Q-7** Role cards (ST-192) not merged yet. Recommendation: land ST-192 first; T-12 then only edits its table; if not, T-12 waits.
- **Q-8** Matching a merge to a work item by head branch (RG-197-13) is weak if two work items share a name prefix. Recommendation: match on the exact copy branch recorded at launch (session record `branch`); the later PR action adds the PR locator to the work item and RG-197-13 matches on it first.
- **Q-9** `at`/`started` stored as ms, rendered ISO. Recommendation: yes (no change for the forecast); store the ISO text instead only if jiff formatting in the wiring is unwanted.
