# ST-233 - A story read from a file names its repository, and none disappears

Light cycle, size S, zone Std. The contract row is signed by the pilot (2026-12-22); authorization, presence and the executor are not touched. From the first real use (P1): every Needs you entry says "No project".

## Measured on the real checkout (2026-12-22, read only)
- `agents.progress.list` serves `repo` empty for every story read from a file, so no screen can place it in a project.
- One budget of 200 story folders is shared by the checkout and its worktrees, checkout first. The checkout alone holds about 200: the 24 worktrees are practically never read. A story that lives only in a worktree (ST-230, ST-231, ST-232) is absent, and one updated there (ST-223) shows its old state. Nothing says so.
- By date alone, an untouched copy in a worktree made this afternoon beats the copy an agent edited this morning (ST-223): creating a worktree dates every file.

## Rules
- **R-1** `repo` is the repository path as it was asked for, also when the copy that won lives in a worktree of it, and also for an unreadable record. A store row is unchanged.
- **R-2** every story of the checkout and of its worktrees is listed, once. No shared budget.
- **R-3 which copy wins.** The checkout's copies, and those of a worktree changed more than 5 min after that worktree was made (the date of its `.git` file), come before untouched ones; then the latest date; on a tie, the checkout. A copy that cannot be read loses to one that can. Without a `.git` file a copy counts as changed. 5 min: an untouched worktree was measured with files 93 s younger than its `.git`. A worktree copy with the same words as the checkout's never wins: a merge only dated it again. Known limits: a merge that brings newer words than the checkout's counts as an edit; an edit made less than 5 min after its worktree does not. The documents of a story (`agents.story.documents`) use the same order, still among the checkout and the worktrees named after the story; there, only a copy whose documents also match the checkout's is set aside, so that specs revised in the story's worktree are read. The name is matched whole (`st-20` never reads `st-200`), and when the list shows another copy, the page says so before any verdict (pilot).
- **R-4 no cap** (pilot, 2026-12-22: never again a silent disappearance, still valid at 1000 stories). The 200-folder budget goes, on stories and on worktrees; nothing is left out, so nothing has to be announced. Only names and dates are read for every copy (R-5).
  A folder with a `01_story.md` and no `state.json` is listed too, as an unreadable record: found on the real records, where ST-37b, ST-212, ST-221 and ST-222 were left out without a word. So is a record none of whose phases can be read (ST-226).
- **R-5** only the winning copies are read, not every copy of every worktree.
- **R-6** the interface places these stories by their repository; a project page shows its own stories only.
- **R-7 how a phase ended is a structured value, never read from a note** (pilot, 2026-12-22). `status` of a phase in `state.json`:

  | `status` | Served `state` | Meaning |
  |---|---|---|
  | `done` | `done` | finished; nobody is recorded as having validated it |
  | `validated` with `"by": "pilot"` | `validated` | the pilot validated it |
  | `validated` naming nobody, or anyone else | `done` | provenance unknown |
  | `admin_closed` | `admin_closed` | closed administratively, not validated |
  | `deferred` | `deferred` | put off |
  | `abandoned` | `abandoned` | given up |
  | `skipped…` | `skipped` | as before |
  | `pending`, `todo` or none | `closed`, or `in_progress` when current | not started |
  | anything else | `unknown` | the raw value is in `reason` |

  `by` is a declaration in a file: it never proves an authorization, for a transition or a merge (pilot). The 55 old phases that name nobody read `done`; no validation is rebuilt for them.

  Optional fields of a phase: `by`, `reason`, and `ref` (the proof; kept in the file, not served). A task may be `abandoned`. A store phase is `validated` when its history says the pilot validated it, else `done`. Measured on the 202 files: 33 `deferred`, 31 `todo`, 5 other words and every `done` were shown as validated; 55 phases say `validated` and name nobody.
- **R-8 the next active step** is the first one not started, in progress, to validate or unknown. A deferred, administratively closed, abandoned or skipped phase never is, and asks nobody for anything. A story whose only remaining phases are deferred says "Deferred", not "Done".
  A story whose steps are all over but which still has open tasks stays in what is left and says so (pilot; 20 real stories). It counts as finished for its epic.
  On screen (pilot): all steps abandoned or skipped, at least one abandoned: "Abandoned"; all skipped: "No applicable step"; a mix with an administratively closed step: "Closed".
- **R-9 the records of 2026-12-22 (#614) are moved to these values**, with the proof in `ref`.

## Tasks
- T-1: red tests. - T-2: `agents_progress.rs`, `agents_epic.rs` (no note), `docs/contract/ST-233.md`. - T-4: the phase states (R-7, R-8), Rust then interface. - T-5: the records (R-9). - T-3: `ofProject` and the comment of `workScope.ts`.

## Out of scope
- Two stories of the same name in two repositories give one row, as before: ST-237.
- The forecast still gives a finish date to a story whose only step left is deferred.
- The merge gate still refuses an `abandoned` task: an agent writes that file (ST-236).
- Recording a deferral or an administrative close in the store: ST-236, full cycle.
- Naming who validated the 55 old phases.
