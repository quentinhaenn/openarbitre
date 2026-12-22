# ST-233 - A story read from a file names its repository, and none disappears

Light cycle, size S, zone Std. The contract row is signed by the pilot (2026-12-22); authorization, presence and the executor are not touched. From the first real use (P1): every Needs you entry says "No project".

## Measured on the real checkout (2026-12-22, read only)
- `agents.progress.list` serves `repo` empty for every story read from a file, so no screen can place it in a project.
- One budget of 200 story folders is shared by the checkout and its worktrees, checkout first. The checkout alone holds about 200: the 24 worktrees are practically never read. A story that lives only in a worktree (ST-230, ST-231, ST-232) is absent, and one updated there (ST-223) shows its old state. Nothing says so.
- By date alone, an untouched copy in a worktree made this afternoon beats the copy an agent edited this morning (ST-223): creating a worktree dates every file.

## Rules
- **R-1** `repo` is the repository path as it was asked for, also when the copy that won lives in a worktree of it, and also for an unreadable record. A store row is unchanged.
- **R-2** every story of the checkout and of its worktrees is listed, once. No shared budget.
- **R-3 which copy wins.** The checkout's copies, and those of a worktree changed more than 60 s after that worktree was made (the date of its `.git` file), come before untouched ones; then the latest date; on a tie, the checkout. A copy that cannot be read loses to one that can. Without a `.git` file a copy counts as changed.
- **R-4 no cap** (pilot, 2026-12-22: never again a silent disappearance, still valid at 1000 stories). The 200-folder budget goes, on stories and on worktrees; nothing is left out, so nothing has to be announced. Only names and dates are read for every copy (R-5).
- **R-5** only the winning copies are read, not every copy of every worktree.
- **R-6** the interface places these stories by their repository; a project page shows its own stories only.
- **R-7 no fictitious validation.** Only `done` and `validated` read as `validated`. `deferred` reads `deferred`; any other value reads `unknown` with the raw value in `reason`; `todo`, the word of the tasks, reads as `pending`. Measured on the 202 files: 33 `deferred`, 31 `todo` and 5 other phases (`passe_avec_reserves` twice, `approved`, `done_pr1`, `done_pr2`) were shown as validated. This replaces ST-52's case 16, which counted every recorded word as done.
- **R-8** a deferred or unknown step is neither done nor waiting for the pilot. It keeps its story open: the current step is that step, and the story says "Deferred".

## Tasks
- T-1: red tests. - T-2: `agents_progress.rs`, `agents_epic.rs` (no note), `docs/contract/ST-233.md`. - T-3: `ofProject` and the comment of `workScope.ts`.
