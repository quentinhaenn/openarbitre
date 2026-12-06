## ST-42: shared memory (PR 3 of 3: T-7 to T-9, seen action)

Last PR of ST-42 (`.ctdd/stories/ST-42/04_plan.md`), closes #34. PR 1 (pure rules) and PR 2 (records, reconcile, surfaces) are merged. This PR merges the story: phase 8 closed in `state.json`.

### What changes
- **T-10 (Quentin, 2026-12-06): "seen" on alerts.** `arbitre.memory.seen <id>` (`pilot_only`): the alert leaves N, the knowledge is untouched, a new withdrawal of the same knowledge counts again. Record `arbitre/alert-seen/<id>`; `alert_seen` in `read` and `search` rows. Written in specs (RG-ST42-3.6, rows 62 to 65), archi (13), plan (T-10), `arbitrations.md`. Answers the question of PR 2.
- **T-7** session binding: a proven session acts in the project whose repository contains its own (canonical path): `memory_scope_forbidden`, `memory_no_project`; `project list` shows only its own; attestations take revision and fingerprints from its own copy (absent once removed). `Capability::Memory` (Claude adapter, `SimLauncher`), watched row, one launch-message line (A-5) via `session::launch_message`; launch result `memory`.
- **T-8** end to end through the binary (`memory_e2e.rs`), row 20 by two real processes. It found a defect: two writers creating the same keyed individual at once, the second refused `item_invalid`; `classify` and `assert` now replan once.
- **T-9** `memory_cost.rs` extended and run, `docs/decisions/ST-42-memory-vocabulary.md`, `CONTRIBUTING.md`, README, frame fiche.

### Trade-offs and where to find them
- **Launch result does not name the project (A-9, default taken, reversible).** The `agents` module cannot read the memory's projects (namespaced store, frozen core): `memory` is `tools` or `none: launcher without memory capability`; the project is resolved at each memory call. `arbitrations.md` has the alternatives.
- The launch line is added only when the launch has a prompt (`launch_message`); no prompt, no message.
- **Measure**: a write is 135 ms with 1,000 pieces (ST-41: 25 ms), over the 100 ms threshold; reads stay at 70 ms; 20 files of git fingerprints cost about 160 ms on the default branch. Verdict and remedy in the decision record; the projection is not built here. Question below.
- A PR 2 test relied on a launched session confirming from the current directory; with binding it uses its own copy: test adapted (`memory_vocab.rs`).

### Question for Quentin
Open a follow-up story for the projection (write above 100 ms from about 750 pieces)? Recommendation: not yet, no project is near it; first merge the double read (`Snap::load` and `build_assert`).

### Wrong cases tried
Each broken once, the named test fails: `unseen` boundary `>=` (`an_alert_counts_until_seen_*`); `Ev::Seen` ignored by reconcile (`seen_takes_an_alert_out_of_n_*`); `seen` not `pilot_only` (`the_pilot_actions_are_absent_*`); binding off, any project allowed (`a_launched_session_is_bound_*`); evidence ignores the session copy (`a_session_attests_from_its_own_copy_*`); project list not filtered (`a_launched_session_is_bound_*`); proven session reads its repository at the default branch (`a_session_attests_*`, `a_session_reads_its_repository_*`); other repositories read at a copy (`a_session_reads_its_repository_*`); launch line dropped (`the_launch_message_gains_*`); taken-individual retry off (`two_real_processes_*`, failed twice).

### Mutation catch-up (suspended this sprint)
Files to mutate: `crates/memory/src/{reconcile,answer,ops,record,fresh}.rs` (new here: `Pile::knowledge_alert`, `edge_alert`, `seen`, `taken_retry`, `unseen`) plus PR 1's `tbox,contradict,promote,vocab`; `crates/agents/src/session.rs` (`launch_message`).

### Checks
`scripts/ci.sh` green locally (an earlier run hit a flake under load in the `lease` timeout test, unrelated; it passes alone and in the green run). Phase 8 in `07_review.md` under "PR 3".
