# ST-88 architecture

Modules depend on the foundation only (CADRAGE): everything below is the agents module (`crates/agents`, `crates/cli/src/wiring/agents_*.rs`) plus the interface; no new crate, no new dependency (`sha2` and `serde_json` are already used by the wiring).

## Pieces

1. **`crates/agents/src/arbitrations.rs` (pure, Std)**: `parse_arbitrations(text)` -> questions, `unparsed`, `duplicate`; `diff_lines(old, new)` (added/removed, 2 lines of context); `parse_knowledge(text, files_exist)` (RG-88-7).
2. **`crates/agents/src/story_notes.rs` (pure, Std)**: encode/decode of the add-only lists `answers` and `verdicts` as store fields (text-field style of `Chantier::decode`); `unapplied(verdicts, phase_states)`. `chantier.rs` (Full) is not touched.
3. **`machine.rs` (Full)**: `launch_message` takes the answers; empty = today's bytes.
4. **`crates/cli/src/wiring/agents_story.rs` (new, Std)**: the five `agents.story.*` actions. Reads reuse `agents_progress.rs` helpers (`stories_of`, `regular`, `names`, `plain_dir`; made `pub(super)`) and `checkout::blob_at` for work-item heads (`load`, `Stored::rec.submitter`). Writes: `record(CAT_STORY, name, fields)` as in `agents_chantier.rs`. Pilot gate: the `pilot(a)` descriptor wrapper and caller check of `agents_pilot.rs`. Push: the `new_push`/`push_key`/`of_project` core of `note_push` is extracted into a helper shared with `decide` (pure move in `agents_chantier.rs`, Full).
5. **`agents_progress.rs`**: rows gain `waiting_phase` (the phase in `to_validate`) and `pending` (unapplied verdict); add-only, `waiting: plan` kept.
6. **Interface** (`Progress.tsx`, `progress.ts`, `store.tsx`): `canReview` extended to repo stories; documents card (tab per phase, diff as marked lines); A-n answer rows; quote-to-comment on selection; one branch on `source` picks `agents.story.verdict` or `agents.chantier.decide`.

## Data flow (repo story)

UI reads `agents.story.documents` (files, digest) -> pilot clicks Approve behind Touch ID -> `agents.story.verdict` checks pilot, presence, `to_validate`, digest, appends to the `agents.story` record, pushes to the project's live orchestrator -> the orchestrator edits `state.json` in its commit -> `progress.list` shows the phase validated -> `verdicts` stops listing it.

## Authorization

Approving is a pilot gesture: `pilot_only` descriptors (`mutating` true, RG-STA1-9.1), caller is the presence-gated pilot, never a session. Stories with a work item keep one path (`decide`).

## Rejected

Writing files from the tool; copying documents into the store (stale, large); two state stores by story kind; LLM extraction (no `Ai` port).

## Zones

Full: `machine.rs`, `agents_chantier.rs` (`scripts/full-paths.toml`, cannot be lowered). Std: new pure modules, `agents_story.rs`, `agents_progress.rs`, `setup.rs`. Gen: UI.
