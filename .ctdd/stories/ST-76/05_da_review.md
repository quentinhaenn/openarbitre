# ST-76: Devil's advocate review (independent, pass 3, last)

Read: `01_story.md` v3, `arbitrations.md`, `zones.toml`, `history/05_da_review_v2.md`, `AGENTS.md`, `CONTRIBUTING.md`, and the code: `crates/agents/src/chantier.rs`, `session.rs`, `crates/cli/src/wiring/agents_session.rs`, `agents_chantier.rs`, `crates/core/src/ports.rs`, `crates/sources/src/git.rs`, `scripts/lib/{judge,mutation}.py`, every `.ctdd/stories/*/zones.toml`. Pilot decisions (R-1, A-11, A-14, A-15) are taken as given.

## Verdict: RÉSERVES

The refocus removes the pass-2 blocker: no task chain, one copy and one branch per phase, no shared copy. Gates hold: only the pilot (presence, `pilot_only`) confirms a phase or Light; prechecks only refuse a submit; the key is stored and checked under the lock. Four majors remain, all fixable inside the plan (sheet amendments, files added to T-8): the base is a moving branch (F-24), the Light precheck contradicts A-11 (F-25), the base needs a change to the frozen `Repo` port (F-26), the send-back note and `resume` do not fit RG-76-3 (F-27).

## Pass-2 findings

| # | Status | Evidence |
|---|---|---|
| F-15 | RESOLVED | No chain (R-1); each phase gets its own copy and branch (RG-76-3, A-14). `undo` removes only `rec.copy`, the copy this launch made (`agents_session.rs:864-866`). |
| F-16 | RESOLVED | RG-76-5 `code`: every task of `state.json` `tasks` is `done`, missing or empty map refuses; `ponytail:` names the ceiling. |
| F-17 | RESOLVED | `sheet_digest` from `show`, required on `decide validate sheet`, `gesture_changed` on mismatch (RG-76-2); no task list, so no task cap. See F-24 for the launch side. |
| F-18 | PARTLY | Base defined (previous phase's last submitter's branch) and message defined. But the base is read at launch time (F-24) and the port cannot start a copy from it (F-26). |
| F-19 | PARTLY | `reopen` / `back-code` launches with the note (RG-76-3). But `back-<phase>` refuses a note today, and `resume` launches nothing (F-27). |
| F-20 | RESOLVED | Rule judges changed `zones.toml` only (RG-76-8); grep confirms exactly nine files, ten entries (ST-36 has two). |
| F-21 | RESOLVED | Exclusions listed: `.ctdd/stories/<work item>/**`, `crates/web/dist/**`, `Cargo.lock`, `lib.rs`/`mod.rs`/`tests/` of a touched crate. |
| F-22 | NOT | §4 still calls PR 1 "inert" and gives the skeleton review to PR 2 and 3 only; T-2 edits `chantier.rs`, `agents_chantier.rs` (Full list) and changes the default cycle on merge. Minor. |
| F-23 | PARTLY | `agents/plan` part moot. Still open: reasons `zone_not_on_base`, `file_not_planned` and the widened `decide resume` absent from §3; "frozen-contract list" still in RG-76-2; `RG-n-m` precheck not limited to the story's prefix. Minor. |

## New findings

Numbered from F-24 (F-22, F-23 are pass 2's).

### F-24 [MAJEUR] The next phase starts from a moving branch, not from the sheet the pilot validated
- **Where**: RG-76-2 (digest), RG-76-3 "Base".
- **Evidence**: the digest is checked at `decide`, the copy starts later "at its head" of the submitter's branch. `submit` does not stop the session (`chantier.rs:322-353`, no session effect), so the sheet session can commit after the go and `da`/`code` start on a sheet the pilot never saw. And when the submitter's session ends, `worktree_remove` deletes its branch with `branch -d` once merged (`git.rs:221-224`, called from `agents_end.rs:305`): the base can vanish before the launch.
- **Minimal fix**: `decide validate` stores the commit id whose `01_story.md` matched the digest; the launch starts from that commit (also for later phases: the submitter's commit at its submit). AC: a commit after the go is not in the next copy.

### F-25 [MAJEUR] A Light work item lightened by the pilot against Full files can never submit `code`
- **Where**: RG-76-5 `code` last clause vs RG-76-2 / A-11.
- **Evidence**: A-11 lets the pilot confirm Light when a named file is `Full` on the base or in the Full-paths list; RG-76-5 then refuses every `code` submit of a Light work item that changes a `Full` file. The pilot's own decision dead-ends the cycle (no submit, so no `to_validate`, so no validate).
- **Minimal fix**: the check applies only to files that were not in the proposal's stored reasons (or not at all when the alert is `cycle_lightened`). AC: lightened against a Full file, the `code` submit touching it passes; an unnamed Full file still refused.

### F-26 [MAJEUR] Starting a copy from a base changes the frozen `Repo` port, undeclared and outside T-8's files
- **Where**: RG-76-3 "Base", §3 "Contract additions", T-8 files.
- **Evidence**: `Repo::worktree_add(repo, path, branch)` has no start point (`crates/core/src/ports.rs:50-55`); the adapter runs `git worktree add -b <branch> <path>` at the repository head (`git.rs:194-206`); `base_of` says so (`agents_session.rs:728-729`, "until the `Repo` port takes one"). `Repo` is a frozen type (`CONTRIBUTING.md:101`). T-8 lists neither `ports.rs`, `sim_ports.rs` nor `crates/sources/src/git.rs`; T-8's own `file_not_planned` would refuse them.
- **Minimal fix**: an add-only port method with a default body (the ST-70 `Launcher::last_sign` pattern), e.g. `worktree_add_at(repo, path, branch, start)`; list it in §3 and T-7, add the three files to T-8 (zones: `ports.rs`/`sim_ports.rs` are `Std` from ST-A1, `git.rs` `Std` from ST-38a).

### F-27 [MAJEUR] Send-back with a note: `back-<phase>` refuses the note, `resume` launches nothing
- **Where**: RG-76-3 "Send-back", RG-76-6 (A-9).
- **Evidence**: `decide_with` accepts a note with `resume` only; `back-<phase>` calls `bare()` and refuses it (`chantier.rs:392-421`, "a note goes with resume only"). RG-76-3 launches on `validate` and `reopen` only, so `resume` (same phase sent back with a note, the usual review outcome) starts no session. A-9 also widens `resume` to an `in_progress` phase, while `decide_with` requires `to_validate` (`chantier.rs:395-397`).
- **Minimal fix**: state that `resume` launches the same phase with its note, and either accept a note on `back-<phase>` (contract widening, in §3/T-7) or carry no note there. Name the `in_progress` widening of `resume` in §3. One AC each.

## Minor

- `zone_of`, `read_zones` live in `scripts/lib/mutation.py` (`:57`, `:73`), not `judge.py` (T-1 reuse).
- "Copy safety" says the failed launch removes the copy and branch it created; `undo` removes the copy, the new branch goes only if merged (`git.rs:221-224`): a branch leaks. Harmless; reword or delete it.
- RG-76-5 `code`: the diff base of "changed files" is not stated (vs `origin/main`, or vs the launch base).
- A direct `agents.chantier.reopen` of an earlier phase while a later phase has a live session re-enters that later phase at the same round: `launch_exists`. A-9 `resume` is the escape; say so.
- F-22 and F-23 leftovers (table above).

## Holds
- No agent can advance a phase, choose Light, set size or skip the digest: all on `decide`, `pilot_only`, presence.
- Key `(work item, phase, round)` under the lock in `reserve` (`agents_session.rs:753+`); a failed launch deletes its record (`undo`), so the key frees; restart-safe.
- Caps in `launch_gate` for hand and machine launches; rounds bump at submit (`chantier.rs:347`), so a reopened phase gets a fresh key.
- Module rule: `crates/agents` depends on `arbitre-core` only; `propose` takes `Facts` built by the wiring.
- Every RG-76-1..9 has a task; YAGNI: nothing speculative left after the refocus.
