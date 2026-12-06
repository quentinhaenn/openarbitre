# Decision ST-39: the work item cycle and the end of a work item

- Date: 2026-12-06 · Story: ST-39 · Sources: `.ctdd/stories/ST-39/` (specs v2, archi, plan v2, arbitrations A-1 to A-6 answered 2026-12-06, DA review, `07_review.md`).
- Status: adopted. Code comments point here; this file holds the *why*.

## Shape

Pure rules in `arbitre-agents`: `chantier.rs` (cycle, phases, state machine, merge gate, end rule, record codec) and `resource.rs` (markers, verdicts, the `Kind` port, return planning). The `Docker` port, its CLI adapter and `SimDocker` are `adapters/docker.rs`. The wiring is `agents_chantier.rs` (records, cycle actions, launch and merge gates) and `agents_end.rs` (the three kinds over their facts, `resources`, `end`, `settle`, `abandon`). `Git::is_ancestor` is `git merge-base --is-ancestor`.

- **One record per work item** (`agents/chantier/<name>`) holds the whole phase list in one field, not one record per phase: a transition is one field write, the reader decodes once, ST-52 gets one row per work item.
- **The phases live in the store, never in the branch.** No function of `chantier.rs` takes a path; a cycle file committed in a copy changes nothing.
- **Every write of a work item takes the launch lock** (`<data>/sessions.lock`): a session's process and the pilot's process both read and rewrite whole fields, so without it a hand-over and a send-back lose each other's history entry. `end` holds it while it runs `docker compose down` (seconds): launches wait. Per-work-item locks if it hurts.
- **Decision items are plain items**, closed by their own actions (`decide`, `settle`); the foundation guard refuses `item.done`, `reopen` and `choose` on ids starting `ph-` or `cl-` (`use_chantier_decide`). The id of a phase decision includes the number of hand-overs so far: an amended cycle that reuses a phase name never collides with an older item.
- **A merge go is gated for every work item the gesture is tied to**: the verified depositor's, the one whose directory contains the gesture's copy (the marker), the one it declares. The deposit's `copy` and `chantier` are free text from the agent, so no single resolved name is trusted; only the depositor's work item is unforgeable. The gate runs at the go and again at the executor's take, and a phase that becomes unvalidated clears the unexecuted merge goes of the work item in the same batch. A session that removes its token from its environment deposits as unverified and escapes the first element: the threat model excludes a hostile session (frame PROP-53, retired), the pilot still gives every go.
- **A failed launch leaves nothing**: the work item record a launch would create is written in the same batch as the session record (after the phase check and the cap), and deleted by `undo` when no other session references it.
- **`end` is an action, not a loop** (A-3): any caller may run it, it reads the forge once (`show` and `list` never do), and it is idempotent. Until the interface or the refresh loop calls it, the pilot asks.

## What is returned, and what never is

Verdicts are evaluated per resource at the return, from the facts read then (a push between the question and the return is seen). The order is compose, copy, session.

- **Copy**: recoverable when no tracked file is modified, the main review is merged per the forge, its head equals the review head or is its ancestor (a squash merge and a branch deleted by the forge count), no authorized or executing go refers to it, and no live session is attached. The review head must exist locally (OpenArbitre never fetches): otherwise `unreadable`, kept.
- **No force** (A-2): the `Repo` port has none, so a copy with a modified or untracked file is refused by `git worktree remove` and kept as `changes`, accord included. `Repo::tracked_clean` ignores untracked files; the real-git test of row 50 proves git's refusal covers them (R-1 holds). Unpushed commits are safe: the branch is kept when it is not merged (`branch -d`).
- **Session** (A-1, as answered): stopped, or never started in the tool. Returning removes `<data>/sessions/<id>` and marks the record `released`; OpenArbitre does not purge the conversation and leaves it to Claude Code's own retention, so it stays recoverable for a while, then disappears on its own. A released session no longer counts toward the cap.
- **Compose**: recoverable always; returning runs `docker compose -p <name> down` with a fixed argument vector, never `-v`, `--volumes` or `--rmi`. A project belongs to a work item only when it is named after one of its copies; the others are listed apart and never touched.
- **The pilot's accord** (`settle release`) covers `not_proven`, `go_authorized` and `no_rule`. The hard refusals (`changes`, `go_running`, `unreadable`, `session_live`, `shared`) are never overridden. A kind with no rule is `kept(no_rule)`, and a kind with no `release` stays kept even on the accord.

## The store ST-52 reads (PL-16)

`agents.chantier.show` (open) or `arbitre_agents::chantier::Chantier::decode`; never the raw fields. Fields are add-only: `phases` (`name`, `roles`, `pilot`, `state`, `round`), `history` (`at`, `kind`, `phase`, `by`), `review`, `end`, `alert`, `decision`, `question`, `freed`, `repo`, `cycle_source`, `created_at`, `ended_at`. A work item with no record (created before ST-39) shows `no cycle` and is not enforced.

## Measures and checks run by hand

- R-6: `resources` over a copy with 40,000 files (a Rust `target/` directory) takes 0.72 s in a debug build, on demand only (`cargo test -p arbitre --all-features --bin arbitre -- --ignored --nocapture timing`). No cached size.
- R-2: `down -p <name>` without the compose file is the ignored test `down_by_name_removes_a_project_started_from_a_file_it_no_longer_has` (`crates/agents/tests/docker.rs`). **Not run**: the Docker daemon was not running on the Mac when this was written. Until it passes, a project that cannot be resolved by name stays `kept(unreadable)`; the fallback is the file path from `docker compose ls` (`ConfigFiles`).

## Actions the interface offers (ST-36, ST-45)

Pilot only (absent from the CLI and the tool server): `agents.chantier.decide` (`validate`, `resume`, `back-<phase>`), `.reopen`, `.amend`, `.cycle-set`, `.settle` (`release`, `keep`), `.abandon`. Open: `.show`, `.list`, `.resources`, `.end`, `.submit` (a proven session of the work item), `.review`. The decision items `ph-<digest>` and the end question `cl-<work item>-<n>` appear on the stack; their options are the actions' inputs.

## Ceilings

A forge read per copy at the verdict (one `gh` call each); `resources` walks files on demand; `end` holds the lock while Docker runs; `Env::copies` lists worktrees through the work item's repository only (the first launch's `repo` wins); the local branch of a squash-merged copy stays; a rebase-merge puts a clean copy in the question.
