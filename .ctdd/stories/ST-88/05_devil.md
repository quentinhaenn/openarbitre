# ST-88 devil's advocate and plan amendment (pilot decision 2026-12-08)

The plan of `04_plan.md` is cut to what unblocks the pilot. This file wins over `02_specs.md` and `04_plan.md` where they differ.

## Scope kept

- `.ctdd` files stay the source of truth; the tool never writes the repository.
- Exactly three actions: `agents.story.documents` and `agents.story.verdicts` (read), `agents.story.verdict` (`pilot_only`, `crates/cli/tests/pilot_only/ST-88.txt`). No clash under `agents.story.*` (only `agents.story.draft` exists). Module `agents_phase_docs.rs` (`agents_story_tests.rs` is ST-67's).
- No push: the orchestrator reads `agents.story.verdicts` at each turn. RG-88-11 reduces to that read.
- Deferred, with their rules: `answer` (RG-88-4), `knowledge` (RG-88-7, 88-8), the launch-message change in `machine.rs` (RG-88-5), the comment on a passage (RG-88-6), diffs (RG-88-2), `arbitrations` parsing (RG-88-3), diagrams. `machine.rs` and `agents_chantier.rs` are untouched, so zones.toml lists only Std and Gen files.
- Contract: `docs/contract/ST-88.md`, add-only.

## Findings applied

1. A verdict is bound to the digest of the files and to `source` (the root of the copy read). A changed digest or source: `gesture_changed` at write, `stale` in `verdicts`; a stale verdict is never `pending`. Replay: a phase that moved on is not listed; a phase re-opened changes `state.json`, so the old verdict is `stale`. Ceiling: a byte-identical revert of every file replays it.
2. "Phase moved without your verdict": `documents.phases[].moved_without_verdict`, true for a validated phase with no recorded approval, only in a story that has at least one verdict.
3. The worktree read follows a fixed allow-list of file names, within the ST-52 limits (no symlink on the way, 1 MiB, 20 repos); a symlinked story directory, `.ctdd/stories` and file are tested. Content is shown as plain text, never as HTML or Markdown.
4. Disagreeing copies: the newest `state.json` wins, the other roots whose digest differs are returned in `disagree` and shown; a verdict given on another source is refused.

## Tasks (replace T-1 to T-9; one PR)

- T-1 Rust: `agents_phase_docs.rs` and tests (stale, replay, disagreeing copies, symlinks, refusals). Done.
- T-2 Interface: documents panel and Approve / Request changes for repo stories; `progress.ts` helpers and tests.
- T-3 Contract, pilot_only list, state.json closed. The orchestrator agent brief lives outside the repository: the PR body says to add "read `agents.story.verdicts` at each turn and apply the pending ones".
