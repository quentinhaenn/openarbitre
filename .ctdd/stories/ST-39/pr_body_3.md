## ST-39: work item cycle and end (PR 3 of 3: T-7 to T-9, end, cleanup, docs)

Last PR of ST-39, branch `st-39/pr3` stacked on `st-39/pr2`. Merges the story: phase 8 closed in `state.json`, review in `07_review.md`.

### What changes
- **T-7** `agents_end.rs`: kinds `copy`, `session`, `compose` over their facts; actions `resources`, `end` (idempotent, any caller), `settle` and `abandon` (`pilot_only`); end question `cl-<name>-<n>`; `freed` stored.
- **T-8** end to end with real git (in-process, 6 tests), and through the binary with a fake tool and a fake `gh` (two `end` at once, the lock, the released session out of the cap).
- **T-9** `docs/decisions/ST-39-chantier.md`, `CONTRIBUTING.md`, README, frame fiche amendments (`merge` scope, rule (e), A-1 wording).

### Trade-offs and where to find them
- **R-1 holds**: `git worktree remove` without force refuses an untracked-only copy (test `a_copy_with_only_untracked_files_is_kept_by_gits_own_refusal...`). No force, no `Repo` amendment.
- **A-1 as answered**: a returned session is stopped; its conversation is left to Claude Code's retention.
- **Copy inventory** = worktrees git lists under the work item's directory (session copies on disk but not listed are not ours to remove).
- A forge read per copy at the verdict; `end` holds the lock during `docker compose down`; both named in the decision record.
- **R-6 measured**: `resources` over 40,000 files, 0.72 s (debug build).
- **R-2 not verified**: the ignored Docker test was not run, the daemon was off. Until it passes, an unresolved project stays `kept(unreadable)`.

### Wrong cases tried
17 in T-7 (merged forced true, marker `is_some`, dirty ignored, executing ignored, live session attach, merge state, head equality, removal refusal mapped to Ok, `down` skipped, accord always on, abandon not final, decision item not closed, freed overwritten, question opened twice, size, compose partition) and 6 in T-8 (ancestor inverted in git and in the verdict, removal refusal, lock removed, cap counting released sessions). One survivor: the release order compose, copy, session is not asserted.

### Mutation catch-up (suspended this sprint)
`crates/agents/src/{chantier,resource}.rs`, `adapters/docker.rs`, `crates/sources/src/git.rs`, `crates/cli/src/wiring/{agents_chantier,agents_end}.rs` and the edits to `agents_session.rs`, `agents_pilot.rs`, `agents_exec.rs`, `arbitre_pilot.rs`.

### Question for Quentin
ST-52's owner has not confirmed the store layout (R-8): `show` documents it, fields are add-only. Confirm before merge.

### Checks
`scripts/ci.sh` green locally (see the report). Phase 8 in `07_review.md`.
