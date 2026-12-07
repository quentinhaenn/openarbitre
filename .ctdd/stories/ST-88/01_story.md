# ST-88: Phase documents in the tool

Full cycle (`CONTRIBUTING.md`, `docs/decisions/light-cycle.md`): it touches the launch message (`machine.rs`, `agents_chantier.rs`, both in `scripts/full-paths.toml`) and presence-gated pilot actions. Phase 1 only: need, user stories, criteria, questions, split. Pilot's need, 2026-12-07: the phase documents ARE the specs, so they belong in the tool. Epic 8 (formal C-TDD compiler and Spec-NL `.law`), `.ctdd/cadre/04_plan.md`: it makes the documents the compiler will later read visible, arbitrated and absorbed, without orchestrating agents.

## Need

Verified in code: the tool reads only `01_story.md` (`sheet_view`, `check_submit`, `agents_chantier.rs`; prechecks of ST-76) and `state.json` (`agents_progress.rs`, ST-52). It shows neither the specs, the plan, the devil's advocate reviews (`05_da_review.md`), the review (`07_review.md`) nor `arbitrations.md`. The pilot cannot answer an A-n in the tool: the main session relays questions and answers in chat, so decisions live in a conversation and not next to the document. What the pilot validates never feeds the knowledge base (ST-41/42).

**Gives the pilot.** In Progress, per story: every phase document at the head that was submitted, with what changed since the previous round; A-n questions answered in place (Touch ID); a comment on a passage that sends the phase back; and, once a story is validated, a batch of proposed knowledge notes to accept.

**Out of scope.** Free editing of a document by the pilot (sessions write, git versions, the pilot arbitrates and annotates); LLM extraction of knowledge (no `Ai` port, RG-76-9); compiling rules (epic 8, later stories); write parts for repositories OpenArbitre does not run (read only).

## What exists (reuse, no new store)

- Read at a commit: `checkout::blob_at(root, sha, path)`; ST-76 stores each phase's submitted head (`base`, `Chantier::submitter`) and the sheet digest; `sheet_view` already reads `01_story.md` at that commit.
- Rounds: session fields `phase`, `round` and `Entry` history (ST-76 RG-76-6), so "previous round" = the previous stored head of the same phase.
- Send-back: `decide back-<phase>` with a `note` (ST-76 RG-76-3, pilot-only, presence); the launch message of `machine.rs` already lists `05_da_review.md` and `07_review.md` and carries the pilot's note.
- Memory: `arbitre memory assert` (kinds finding, decision, trap, convention; files concerned; links; verified author when the pilot calls it); the batch proposal UX of ST-78 (candidates ticked by default, untick or edit, one Touch ID validation, re-validation writes nothing twice).
- Screens: `screens/Progress.tsx`, `progress.ts` (ST-52, ST-63); presence header secret of ST-85.

## User stories

- US-88-1 As the pilot, I open a story in Progress and read each phase's document as submitted, and see what the last round changed.
- US-88-2 As the pilot, I see the open A-n questions with their proposed default and answer "default ok" or a correction, once, behind Touch ID, without going through the main session.
- US-88-3 As the pilot, I select a sentence of a document, write a note, and the phase goes back to its session with the quoted sentence.
- US-88-4 As the pilot, when a story is validated, I get its decisions, rules and conventions as proposed knowledge notes and accept them in one go.

## Acceptance criteria

Rule ids `RG-88-n`; criteria are tests with literal expected values.

**RG-88-1 Read each phase's document at its submitted head.** New read-only `agents.chantier.documents` (item) returns, per phase of the work item's cycle, the file(s) at the head stored for that phase, via `blob_at`: `sheet` -> `01_story.md` and `arbitrations.md`; `da` -> `05_da_review.md`; `review` -> `07_review.md`; `skeleton`, `code`: the task list of `state.json` (no prose document). A phase with no stored head or no file: `{"state": "not_written"}`, never an error. Read only, no presence.
- AC: a sheet submitted at commit `c1` containing `# ST-88` returns that text even after `c2` changed the file on the branch; `da` before its first submit: `not_written`; a path outside `.ctdd/stories/<ID>/` is never read (`path_refused`).

**RG-88-2 What changed since the previous round.** For a phase with at least two submitted heads, `documents` adds `changed`: the line diff of the file between the previous head and the current one (added and removed lines, 2 lines of context at most). Round 1: `changed` absent.
- AC: heads `c1` (3 lines) and `c2` (same 3 lines plus `- A-4 ...`): `changed` = one added line `- A-4 ...`; one head: no `changed`.

**RG-88-3 Strict A-n shape (new sheets); legacy read-only.** A question is one line of `arbitrations.md` under `## Open` (or of the sheet's `## Open questions`): `- A-<n> [open] <question> | default: <default>`. Closed: `- A-<n> [closed <YYYY-MM-DD>] <question> | answer: <answer>`. Parsed by a pure function `parse_arbitrations(text)` returning `(n, status, question, default|answer)`. A line that does not match is ignored (legacy sheets, prose), counted in `unparsed`; the document stays readable as text; no legacy file is rewritten.
- AC: `- A-3 [open] Where are answers stored? | default: the store` -> `(3, open, "Where are answers stored?", "the store")`; ST-76's `arbitrations.md` (legacy bold format) -> zero questions, `unparsed` > 0, no error; two lines with the same `n` -> the later wins and `duplicate` is reported.

**RG-88-4 Answer an A-n, pilot-only, behind Touch ID.** New `agents.chantier.answer` (item, `n`, `answer`: `default` or free text, `sheet_commit`), `pilot_only` with the presence gate. Refused: from a session (`not_pilot_action`), without presence (`presence_required`), when `n` is not open at that commit (`unknown_question`), when the commit is not the stored head of the phase (`gesture_changed`, the pilot re-reads). `default` resolves to the default text at that commit. One presence window covers several answers. The answer is stored on the work item (add-only list `answers`: `n`, `phase`, `text`, `at`, `commit`); re-answering the same `n` replaces it (history keeps the previous one).
- AC: answer `default` for A-3 -> stored text = "the store"; free text `use commit` -> stored as written; from a session: `not_pilot_action`; no presence: `presence_required`; `n = 9` absent: `unknown_question`; head moved: `gesture_changed`.

**RG-88-5 Answers carried into the next launch message.** `machine::launch_message` adds, after the file list, `Pilot's answers:` with one line `A-<n>: <text>` per stored answer of the work item (add-only text; unchanged when there is none). The session writes them into `arbitrations.md` as `closed` in its own commit; the tool never commits.
- AC: one answer `A-3: the store` -> the message of the next launch contains the line `A-3: the store`; none -> the message equals today's (byte for byte, ST-76 fixtures unchanged).

**RG-88-6 Comment on a passage sends the phase back.** The UI sends `decide back-<phase>` with the note `Comment on "<quoted sentence>": <text>` (quote cut at 300 characters). No new server action for the note itself; the existing pilot-only gesture and caps apply (RG-76-3, RG-76-6).
- AC: selecting `the key is per phase` and writing `explain why` calls `back-sheet` with the note `Comment on "the key is per phase": explain why`; a quote of 400 characters is sent as 300 followed by `...`; the next launch message contains the note (ST-76 behaviour).

**RG-88-7 Knowledge candidates once a story is validated.** When the last phase of the work item is validated, `agents.chantier.knowledge` (read-only) returns candidates parsed from a strict block of the sheet: `## Knowledge` with lines `- <decision|convention|trap|finding> | <files, comma-separated or empty> | <text>`, plus every closed A-n as a `decision` (text = question + answer). Each candidate carries `links` to the story and the phase and its provenance (story id, commit). A kind outside the four, a file outside the repository or a text over 300 characters is dropped with the reason shown.
- AC: the line `- convention | crates/agents/src/machine.rs | A phase launches by code` -> kind convention, one file, links `[ST-88, sheet]`; kind `rule` -> dropped `unknown_kind`; closed `A-3 [closed 2026-12-08] Where are answers stored? | answer: the store` -> a `decision` candidate; story not validated -> no candidate.

**RG-88-8 Batch validation, as the pilot.** Same UX as ST-78: candidates ticked by default, untick or edit, one Touch ID validation, calls the existing `memory assert` as the pilot (verified); nothing ticked writes nothing; re-validating the same set writes nothing twice (de-duplicated by kind + text against existing memory).
- AC: three candidates, one unticked -> two pieces asserted, verified author = pilot, `links` set; the same batch twice -> still two; nothing ticked -> zero writes.

**RG-88-9 No free editing; the tool writes nothing into the repository.** No action of this story writes a file of the repository or commits; answers and comments go through the store and the launch message. AC: after `answer`, `git status` of the story's branch is clean.

## Open questions for the pilot

Pilot decision (Quentin, 2026-12-07): A-1 to A-7 accepted as their defaults below.

Pilot decisions (2026-12-07):
- Formal diagrams (UML, ER, state machines) produced in a project are readable in the app.
- Renderer chosen by the user: Mermaid by default, PlantUML when installed locally.
- Rendering is SVG (PlantUML `-tsvg`), shown zoomable with pan and zoom. No external rendering service.
- A "Documents" tab per project lists the phase documents and the diagrams.
- Once validated, diagrams are absorbed into the project memory (knowledge base).

- A-1 Where are answers stored? Default: in the work item store (add-only `answers`) and carried in the next launch message; the next session transcribes them into `arbitrations.md`. The tool never commits (no branch to push to, and the main session is not needed).
- A-2 Machine-readable shape. Default: the one-line forms of RG-88-3 for new sheets only; legacy sheets are shown as text, not parsed, not rewritten. A brief update of the `story-writer` and `devil-advocate` agents (phase 4) makes sessions write this shape.
- A-3 Absorption trigger. Default: once, at story close (last phase validated), one batch per story; per phase would propose decisions the next phase supersedes.
- A-4 Where candidates come from. Default: a strict `## Knowledge` block written by the sheet's session plus closed A-n; no LLM extraction by the tool (RG-76-9, no `Ai` port).
- A-5 Comment anchor. Default: the quoted sentence in the back note (RG-88-6); no stored inline annotations, no per-line comment thread.
- A-6 Stories not run by OpenArbitre (`state.json` only, this repository today). Default: documents and diff readable (file on the current head of the repository); answer, comment and absorption refused (`no_work_item`), since no session carries them.
- A-7 "Since the previous round" when a phase is re-opened by `back-<phase>`. Default: diff against the head of the previous round of that same phase, not of the previous phase.

## Size, split and zones

Size L; full cycle; three PRs, read first (each merges on green CI; phase 8 per PR):

1. **PR 1 Read** (RG-88-1, RG-88-2): `agents.chantier.documents`, document panels and diff in Progress. Useful alone.
2. **PR 2 Answer and comment** (RG-88-3 to RG-88-6, RG-88-9): `parse_arbitrations`, `agents.chantier.answer`, `answers` field, launch message line, comment UI.
3. **PR 3 Absorb** (RG-88-7, RG-88-8): candidates parser, batch UI reusing ST-78's.

Zones guess (exact list in phase 4): `Full` for `crates/agents/src/machine.rs` and the `agents_chantier.rs` actions (`scripts/full-paths.toml`: cannot be lowered) and for the `answers` field of `chantier.rs`; `Std` for the new parsers (`arbitrations.rs`, `knowledge.rs` in `crates/agents`); `Gen` for `Progress.tsx`, `progress.ts` and `crates/web/dist`. Frozen contract: add-only (`documents`, `answer`, `knowledge`, `answers`, error ids `unknown_question`, `path_refused`, `no_work_item`), written into `CONTRIBUTING.md` and `docs/glossary.md` in phase 4.

Dependencies: ST-76 (heads, rounds, `back-<phase>`, launch message), ST-85 (presence), ST-41/42 (memory), ST-78 (batch UX; PR 3 reuses its component, so it waits for ST-78 or extracts it).
