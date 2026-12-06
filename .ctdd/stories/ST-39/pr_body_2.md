## ST-39: work item cycle and end (PR 2 of 3: T-5, T-6, records, actions, gates)

Stacked on PR 1 (`st-39/story`), branch `st-39/pr2`.

### What changes
- **T-5** record `agents/chantier/<name>` and `agents/cycle/...`; actions `show`, `list`, `submit`, `review` (open) and `decide`, `reopen`, `amend`, `cycle-set` (`pilot_only`); decision items `ph-...`; the foundation guard refuses `item.done/reopen/choose` on `ph-`/`cl-` (`use_chantier_decide`). `Agents::new(repo, forge)`. Every write of a work item runs under the launch lock.
- **T-6** launch gate in `reserve` (before the cap, record created in the same batch as the session record, deleted by `undo` when nothing holds it); merge gate at `grant` and at the executor take, tied to the depositor's work item, the copy marker and the declaration; goes withdrawn when a phase unvalidates; `Extension` gains `scope` and `verified`; `released` mark of sessions excluded from the cap.

### Trade-offs and where to find them
- Existing tests launched sessions in role `dev`: a new work item now starts at `story`, so they use `story-writer` (`tests/agents_session.rs`, `support/memory.rs`, the live test). `tests/pilot.rs` lists the new pilot-only names.
- In-process tests cannot present a session token: hand-over and review by a real session go through the binary with a fake tool (`crates/cli/tests/agents_chantier.rs`); pilot actions are in-process (`agents_chantier_tests.rs`).
- `agents_chantier.rs` plus `agents_end.rs` instead of one file.

### Wrong cases tried
15, each named test fails: first and existing launch role check removed; merge scope check, marker, verified depositor, declaration each dropped; withdrawal of running goes and withdrawal itself dropped; items not closed; repository/default order swapped; review change by a session allowed; submit by another work item's session allowed; `forget_chantier` ignoring sessions; decision field not stored; `cl-` guard removed. The released-session cap case survived until T-8's binary test.

### Mutation catch-up (suspended this sprint)
`agents_chantier.rs`, the edits of `agents_session.rs`, `agents_pilot.rs`, `agents_exec.rs`, `arbitre_pilot.rs`.

### Checks
`scripts/ci.sh` on PR 3's head; the full workspace tests were green at this commit (one flake in `codes.rs` `unwritable_stdout_is_output_failed` under machine load, passes alone).
