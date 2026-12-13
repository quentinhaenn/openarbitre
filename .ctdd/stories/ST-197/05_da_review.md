# ST-197 — Devil's advocate review (phase 5)

Input: `01_story.md` at `fc0e9d32`. D-1..D-18 are taken as fixed; the findings challenge their consequences and the plan. Code read: `chantier.rs`, `machine.rs`, `card.rs`, `agents_chantier.rs` (`reads_of`, `sheet_view`, `decide_write`, `submit_by`, `check_submit`, `store_lock`), `agents_progress.rs`, `prs.rs` (`merge`), `law.rs` (`locked_by`), `core/src/module.rs` (`apply`), `diff/src/hook.rs`, `progress.ts`.

## Blocking (fix in the sheet before the skeleton)

**DA-1 — `files check` refuses every push from day one.** RG-197-18 exits 1 on "a repository file that has no revision". The repository holds 127 `zones.toml` and 2 `mutants_equivalents.toml` of archived stories (D-4, D-13), none with a revision. Once PR 4 merges and the hook is installed, every push is refused.
Fix: `sync` and `check` cover only stories that have a revision of that kind; a file with no revision is a plain file (the archive), never a finding. `adopt` stays an explicit command.

**DA-2 — `sync` and `check` are global, the hooks run on every branch.** `sync` writes the files of *every* story with a revision and the pre-commit `git add`s them. A commit on story A's branch then stages story B's files: B's files spread into unrelated branches and cause merge conflicts between story branches. `check` compares the working tree, not the pushed commit, so an older branch that lacks story B's latest revision cannot be pushed, and a dirty tree can hide a bad commit.
Fix: scope both commands to the stories the change touches: those with a path under `.ctdd/stories/<ST>/` in the staged diff (pre-commit) or in the pushed range `rsha..lsha` (pre-push). Compare the blob of the pushed commit (`git show <lsha>:<path>`), not the working tree. One test per scope rule (a staged file of another story is left untouched; an unrelated push passes).

**DA-3 — PR 1 cannot merge alone.** Cards gate the MCP actions (`card.rs`, RG-192-13). `plan.set` and `task.set` reach the cards only in T-12 (PR 2), while PR 1 already moves `tasks_not_done` to the store (T-4). Between the two PRs, no session can write tasks, so every `code` submit is refused.
Fix: move the card lines for `plan.set` and `task.set` (and the launch lines that name them) into PR 1. Each card edit changes the card digest, so the pilot must accept the 8 cycle roles again in Settings after each PR: say so in both PR bodies.

**DA-4 — The revision counter has no atomicity, and nothing serialises the document actions with the phase transitions.** `ModuleStore::apply` (`core/src/module.rs:140`) has no compare-and-set, so RG-197-3's `doc_changed` cannot be built as written. Two racing submissions both compute `n` and write the same record id; the projection keeps the last write per field, so revision `n` is silently overwritten (AC-2 broken). Three related races:
(a) `doc.submit` reads the phase as `in_progress`, a concurrent `chantier.submit` hands the phase over, and the revision lands in a `waiting` document.
(b) `submit_by` runs `check_submit` outside the lock (`agents_chantier.rs:1713`): the prechecks pass on revision `n`, then the transition hands over `n+1`, which was never checked.
(c) `plan.set` and `task.set` race the same way against `back-sheet`.
Fix: `doc.submit`, `plan.set` and `task.set` take the same `lock(&data)` as `transition` (`agents_chantier.rs:1391`) and read the work item and the latest `n` inside it. `submit_by` records the sheet digest it checked and refuses with `doc_changed` if the latest revision differs under the lock. Cross-device sync: the id `<story>.<kind>.<n>` can collide on two devices. Mark it with a `ponytail:` comment (one writing device), with the upgrade path of a stamp-based id and `n` derived at read time.

## To fix in the plan

**DA-5 — Validating the sheet still reads git.** `decide` on `sheet` compares `sheet_digest` from `sheet_view`, which reads `01_story.md` at the submitter's head (`agents_chantier.rs:1288-1321`). It also stores `Confirm.base = seen.commit`, and `reads_of` needs that base (`?` at l.818). No task lists `sheet_view`. Left as is, the digest is empty, so every validate is `gesture_changed` and the pilot can never validate a sheet.
Fix: T-11 adds `sheet_view`: the digest is the latest `sheet` revision's digest, the proposal is built from its text, and the commit stays the submitter's head (still the base of the next copy).

**DA-6 — Launch messages still name the files.** `machine.rs::message` hard-codes `01_story.md`, `arbitrations.md`, `05_da_review.md` and `07_review.md` (6 tests assert them). T-12 lists only `agents_session.rs`.
Fix: add `machine.rs` and its tests to T-12. The message names `agents.story.doc.show {kind}`.

**DA-7 — There is no replan after a send-back.** `plan_locked` holds once any task leaves `todo`, and the table has no move to `todo`. "Back-sheet reopens the list" is stated, but no rule makes it so. After `back-sheet` from `code` or `review`, the planner cannot change the plan, and a task of dropped scope blocks `tasks_not_done` forever (a task cannot be deleted).
Fix in RG-197-5: `plan.set` is allowed whenever `sheet` is `in_progress`. A task with the same id keeps its status and `started`; an id that is absent is removed. Add the removal to `task.law`.

**DA-8 — The document state is undefined when its owner phase is `closed`.** `back-code` sets `review` to `closed` (`chantier.rs:594`). A Light confirm drops `da`. Fix: derive the state from the owner phase alone: `in_progress` gives `open`, `to_validate` gives `waiting`, `validated` gives `approved`, `closed` gives read-only (submit refused `doc_not_open`). The machine in the sheet and TR-02 get a `closed` row.

**DA-9 — `arbitrations` cannot be written.** It is "pilot only", but RG-197-7 gives pilot twins only to `task.set` and `plan.set`. Questions already live in gesture records. Fix: drop the kind (YAGNI), along with `arbitrations.md` in `machine.rs`.

**DA-10 — `mutants_equivalents` has no writer in practice.** Its owner is `code`, but equivalents come out of the mutation catch-up session (mutation is suspended), which is not a `code` session, and `skeleton` is refused by the phase/role rule anyway. Fix: the pilot route of `doc.submit` (file kinds only), or drop the kind until mutation runs again.

**DA-11 — Store-only rows break the plan review screen.** `row()` sets `waiting: plan` only for a step named `plan` (`agents_progress.rs:259-262`), and `slots()` in `progress.ts:64-69` maps no `sheet`. With the repository rows gone, `waitingForPlan` and `canReview` never fire, and the 4 sheet columns read "not required". Fix in T-3/T-6: `waiting = plan` when `sheet` is `to_validate`, and `slots('sheet') = [0,1,2,3]`, with one test each.

**DA-12 — The lock is written before the transition.** `store_lock` runs inside `check_submit` (`agents_chantier.rs:1802`). Today it is written in the copy and read at the validated skeleton base, so a failed hand-over left no lock that anyone read. In the store it is live at once and bound to nothing. Fix: write `story_lock` in the same `apply` as the `submitted` step (`write_step`). `locked_by` filters by project: with a store keyed by project, `law status` must not report another project's lock.

**DA-13 — The bootstrap, including ST-197 itself.** D-14 says in-flight stories "finish by hand". After PR 1, `tasks_not_done` reads an empty store, so their `code` submit is refused. After PR 2, `cycle_doc_in_repo` refuses their `state.json` and `01_story.md` edits. ST-197's own PRs 2 to 4 are in that case.
Fix, one line and no compatibility code: `cycle_doc_in_repo` and the store tasks apply only to a story that has a `sheet` revision; the others keep the old reads until they end. If that is too much, state in the plan that the pilot seeds the tasks with the `plan.set` twin and ends in-flight stories `outside_cycle`.

**DA-14 — Closing at merge: false matches and misses.** Branches are per session, `an/<chantier>/<session>` (`session.rs:341`), so the work item has no single "copy branch". Matching any of them lets a merge of a code-phase branch end the work item with `review` not validated. Today's PRs come from `story/st-xx-…` branches, so nothing matches until D-7. A merge done outside Anvil (GitHub UI) never closes the work item. The merge is in `prs.rs:540`, not `pulls.rs`, which is the gh adapter; `head_ref` is already in the `pr` fetched at l.567.
Fix: match only the branch of the session that made the last `submitted` entry, and require `Chantier::gate` to pass; otherwise do not close, and warn `close_not_ready`. Say in the decision record that a merge outside Anvil means the pilot ends the work item by hand. Point T-15 at `prs.rs`.

**DA-15 — Backup at start.** Every binary start counts: the hooks at each commit and push, and the MCP server of each session. Concurrent starts race on the same name. Fix: only `serve` runs the start-up backup, and `backup_exists` is silent there. Prune by the date in the file name, not by mtime.

**DA-16 — Generated files that are stale but unchanged pass.** RG-197-12 checks a generated file only when it changed in the diff. If the planner submits a `zones` revision after the last commit, the head keeps the old file (unchanged in the diff), so the submit passes and the judge reads stale zones. Fix: at `sheet` and `code` submit, whenever a revision exists, compare the head's file to it; a difference gives `generated_file_diverges` with "run `anvil story files sync`, commit".

**DA-17 — Source-text test.** The RG-197-15 "no `state.json` string in `crates/**/src`" test asserts on source text, which AGENTS.md rejects. Fix: drop it. The deleted functions, which then fail to compile when called, and the review cover it.

## Notes

- **DA-18** `approved(n)` derived from timestamps breaks under clock skew between devices. No revision can be added while the document is `waiting` or `approved`, so the approved revision is simply the latest one. Drop `approved_n`.
- **DA-19** `plan.set` is "planner session", but only the phase is checked. Every `sheet` role, including `specificateur`, which shares `PLANNER`, can replace the plan. Either check `role == planner` or reword the rule. The pilot twin of `task.set` still follows the table, so the pilot cannot undo a wrong `done`. Accepted, but say so.
- **DA-20** D-5 consequence: the backups sit on the store's disk. The cycle documents, which used to live in git on the remote, now die with that disk. Write it in the ST-197 decision record as an accepted ceiling.
- **DA-21** ST-197's `state.json` lacks T-17..T-19 (PR 4). Its order line puts PR 3 last, while PR 3 is independent: merge it first, it is the smallest.

## Verdict

**Go with corrections.** DA-1 to DA-4 must be folded into the sheet (rules and plan) before the skeleton phase; DA-5 to DA-17 as plan edits in the same pass. No finding questions D-1..D-18 themselves.
