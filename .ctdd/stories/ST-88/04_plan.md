# ST-88 plan

One PR for the story (pilot rule 2026-12-08). One fresh subagent per task. Tests first; each must fail when the code is broken (one wrong case per behaviour, listed in the PR).

- **T-1 Pure parsers** (RG-88-2, 88-3, 88-7). Files: `crates/agents/src/arbitrations.rs` (+ `lib.rs`). `parse_arbitrations`, `diff_lines`, `parse_knowledge`. Reuse: line scanning of `sheet.rs`; ST-76's legacy `arbitrations.md` as a fixture.
- **T-2 Story notes** (RG-88-4, 88-10, 88-11). Files: `crates/agents/src/story_notes.rs`. Encode/decode `answers`, `verdicts`; `unapplied`. Reuse: field style of `Chantier::decode`, `record` of `agents_chantier.rs`.
- **T-3 Launch message** (RG-88-5). Files: `crates/agents/src/machine.rs` (Full), caller in `agents_chantier.rs`. Empty answers leave ST-76 fixtures byte-identical.
- **T-4 Read actions documents and knowledge** (RG-88-1, 88-2, 88-7). Files: `crates/cli/src/wiring/agents_story.rs` (new), `agents_progress.rs` (helpers `pub(super)`), `agents.rs` registration. Reuse: `checkout::blob_at`, `stories_of`, `regular`, `plain_dir`, `names`, `valid_name`, `story_of`.
- **T-5 Actions answer, verdict, verdicts** (RG-88-4, 88-9, 88-10, 88-11). Files: `agents_story.rs`, `agents_chantier.rs` (extract the push helper, Full), pattern of `agents_pilot.rs`. Reuse: `pilot(a)`, `new_push`, `push_key`, `of_project`, `record`, `sha2`. Tests: every refusal id, push addressed to the orchestrator, no repository write.
- **T-6 Progress rows** (RG-88-12). Files: `agents_progress.rs` and its tests: `waiting_phase`, `pending`, add-only.
- **T-7 Interface** (RG-88-6, 88-8, 88-12). Files: `crates/web/ui/src/screens/Progress.tsx`, `progress.ts`, `store.tsx`, tests beside (`npm test`). Reuse: `useRead`, `windowMessage`, `OPTION`, `decideInput`, ST-78's batch component for knowledge (extract if not shared).
- **T-8 Prompts, contract, docs**. Files: `crates/agents/src/setup.rs` (story-writer, devil-advocate, orchestrator briefs: strict A-n shape, `## Knowledge`, apply verdicts), `CONTRIBUTING.md`, `docs/glossary.md`, `docs/decisions/ST-88-story-documents.md` (B-1 and the rejected options).
- **T-9 Follow-up story for diagrams** (B-4): a story sheet, no code.

Gates: fmt, clippy `-D warnings`, unit tests of the touched crate while working; the full suite once at the end, with `npm test` and `npm run build`.
