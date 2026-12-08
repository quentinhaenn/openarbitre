# ST-88 specs: phase documents in the tool

Phase 2. Builds on `01_story.md` (RG-88-1 to RG-88-9 kept, one change in RG-88-3/4, four rules added). Delivery: ONE PR (pilot rule 2026-12-08), tasks in `04_plan.md`.

## What the code does today (verified 2026-12-08)

- `agents_progress.rs` reads `state.json` and `zones.toml` only, from the repository checkout, `.claude/worktrees/*` and the store copies (`worktrees/<name>/`); a repo story gets `source = "repo"`, no work item.
- `canReview(s)` (`progress.ts`) is true only for `source === 'store'` with an open decision; `PlanReview` otherwise says "answer in the orchestrator session". `decide` (`agents.chantier.decide`) needs the work item record (`load(&ctx.store, name)`).
- `sheet_view` reads `01_story.md` at the submitted head through `checkout::blob_at`; nothing else of `.ctdd/stories/<ID>/` is read.
- Agents write `state.json` themselves in the PR (`AGENTS.md`, "Task status as you go", `started`); phases are closed there in the merging PR; the judge and epic 8 read the files.

## Decision (open question B-1, default taken here)

Files stay the source of truth (git history, PR review, worktree isolation, merge, judge). The store gets only what is not a document: the pilot's gestures (answers, verdicts). The tool never writes the repository (RG-88-9). Migrating all `state.json` and documents into the store is rejected for this story: it breaks per-branch isolation and the "closed in the PR that merges" rule, forces every agent through MCP, and needs an ADR plus a migration of about 90 stories. Re-open as its own story if the pilot wants it (B-1 option B).

## Rules added or changed

**RG-88-1 (extended).** `agents.story.documents` takes `story` (lowercase name). Work item known: heads from the store, as in 01. No work item (repo story): the files are read from the newest copy of `.ctdd/stories/<ID>/` found by the ST-52 rule (checkout, `.claude/worktrees/*`), same size cap (1 MiB), no symlink, `path_refused` outside the story directory; `head` is the content digest of the file set, not a commit.
- AC: a repo story with `02_specs.md` returns its text and `source: "repo"`; a symlinked `02_specs.md` -> `not_written`; story name `../x` -> `path_refused`.

**RG-88-2.** As in 01 for work items. Repo stories: `changed` absent (no previous head), never an error.

**RG-88-3 (scope).** `parse_arbitrations` as in 01. `documents` also returns `questions` (parsed) and `unparsed` for any document, work item or repo.

**RG-88-4 (two targets).** `agents.chantier.answer` becomes `agents.story.answer` (`story`, `n`, `answer`, `digest`): pilot-only, presence-gated, same refusals as 01, with `gesture_changed` when `digest` is not the digest of the document now read. The answer is stored in the new category `agents.story`, keyed by the lowercase story name, add-only `answers` list (`n`, `text`, `at`), same `n` replaces. Works for work items and repo stories alike (A-6 of 01 is withdrawn: nothing needs a work item any more).

**RG-88-10 Verdict on a phase, pilot-only.** New `agents.story.verdict` (`story`, `phase`, `verdict`: `approve` or `changes`, `note`, `digest`). Pilot-only, presence-gated, mutating, no repository write. Refused: not pilot (`not_pilot_action`), no presence (`presence_required`), story has a work item (`has_work_item`: use `agents.chantier.decide`, one path per story), phase not `to_validate` in the story's `state.json` (`phase_not_waiting`), `digest` not the digest of that phase's document set (`gesture_changed`), `changes` with a blank note (`note_required`). Stored add-only in `agents.story` (`verdicts`: `phase`, `verdict`, `note`, `at`, `digest`).
- AC: `approve` on `2_specs` while `to_validate` -> one verdict stored; the same while `validated` -> `phase_not_waiting`; `changes` with note `"  "` -> `note_required`; a story that is a work item -> `has_work_item`; from a session -> `not_pilot_action`.

**RG-88-11 Delivery to the orchestrator.** A verdict or an answer is pushed to the live orchestrator of the story's project (same push as the note of `decide`, `note_push`); with none, nothing is pushed and the record waits. `agents.story.verdicts` (read-only) lists the unapplied verdicts and answers of one story or of all; a verdict is *applied* when its phase is no longer `to_validate` in `state.json`. The orchestrator session applies it in its own commit (`state.json`: phase validated, or back with the note). The orchestrator and story-writer briefs (`setup.rs`) say so.
- AC: verdict stored with a live orchestrator -> one `pending` push addressed to it, text with the phase and the verdict; no orchestrator -> no push, `verdicts` lists it; phase now `validated` -> `verdicts` omits it.

**RG-88-12 Interface for repo stories.** The waiting-phase card shows Approve / Request changes for a repo story whose phase waits (any phase, not only the plan), with the A-n answers and the documents panel, through the actions above; after a click it says "Sent to the orchestrator, waiting for it to apply" while the verdict is unapplied. Work items keep `agents.chantier.decide`. Buttons disabled without presence (`windowMessage`).
- AC (UI tests): repo story, plan waiting -> Approve calls `agents.story.verdict` with `{story, phase, verdict: "approve", digest}`; work item -> `agents.chantier.decide`; verdict pending -> no buttons, the waiting sentence.

**RG-88-5 to RG-88-9: as in `01_story.md`**, with: RG-88-5 reads `answers` from `agents.story`; RG-88-6 for a repo story sends a `changes` verdict with the same note text (no `back-<phase>`); RG-88-7 and RG-88-8 offer candidates when every phase of the story is validated (work item: last phase validated; repo: all phases of `state.json`). Diagrams and the per-project "Documents" tab (pilot decisions in 01): out of this PR, see B-4.

## Contract (add-only)

New actions `agents.story.documents`, `agents.story.answer`, `agents.story.verdict`, `agents.story.verdicts`, `agents.story.knowledge` (the `agents.chantier.*` names of 01 were never shipped). New error ids `path_refused`, `unknown_question`, `has_work_item`, `phase_not_waiting`, `note_required`. New category `agents.story`; no existing record changes. Written into `CONTRIBUTING.md` and `docs/glossary.md`.

## Open questions (defaults)

- B-1 Where do states and documents live? **Default: files stay the source; the store keeps only pilot gestures, delivered by push; sessions apply them.** Alternatives: (B) store as source, repository files as an export, agents write through MCP actions (gains indexing and transactions; costs per-branch isolation, a migration of about 90 stories, judge and compiler rewritten, an ADR: its own story); (C) the interface writes the verdict into `state.json` itself (no wait; costs dirty worktrees, races with agents, breaks RG-88-9); (D) adopt every repo story as a work item on first view and reuse `decide` (costs the launch machine and Full-zone records for stories no session runs).
- B-2 Apply latency. **Default: the orchestrator applies on push or at its next turn via `verdicts`; the card says "waiting".** Alternative: an `arbitre story apply` CLI editing `state.json` on the pilot's machine (a write outside the session's commit).
- B-3 Which phase can be answered for a repo story. **Default: only the one that is `to_validate`.** Alternative: any phase (stale verdicts).
- B-4 Diagrams, renderer and "Documents" tab (pilot decisions in 01). **Default: not in this PR**: it needs a renderer subprocess (executor zone, Full) and the story is already size L; own follow-up story opened with this PR. Alternative: include (about 2 more tasks, Full).
- B-5 Answers keyed by story name, not by work item (changes A-1 of 01). **Default: yes**, one place for both kinds. Alternative: two places (duplication).
