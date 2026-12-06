## ST-42 PR 2: records, reconcile in every write, identity, surfaces (T-4 to T-6)

Second of three PRs of ST-42 (`.ctdd/stories/ST-42/04_plan.md`). PR 1 (pure rules) is merged. T-7 to T-9 (session binding, launch line, `Capability::Memory`, end to end, measure, docs) are **not** in this PR. Reading A-8 as Quentin confirmed on 2026-12-06: questions are records only, one grouped item `mg-<generation>` "Knowledge to arbitrate (N)".

### What changes
- **T-4** `crates/memory`: records `tbox-version`, `compatible`, `memory-question` (+ `group`); `reconcile.rs` (state after the write = stored state + typed events of the batch, so question ops ride in the same `apply_items`); `answer.rs` (vocabulary set/remove, `answer`, listing, examples); `ops.rs` (`confirm`, `correct`, `reconcile`, every write goes through `commit`; `withdraw`, `restore`, `withdraw_edge` left `apply_local`).
- **T-5** wiring: `agents::proven` (verified identity by token), freshness at the reader's place (proven session: its copy; others: default branch), `freshness`, `contradicted`, `question`, `confirmed`, `alert` in `search` and `read`, `states` filter, `project list` `readable`.
- **T-6** `arbitre_memory_vocab.rs`: `vocabulary` (`at_version`), pilot-only `vocabulary set|remove`, `answer`, `question list|show`; open `confirm`, `correct`, `reconcile`; guard `use_memory_answer` on `mg-` items in `item.choose|done|reopen`; 11 error ids and glossary in `CONTRIBUTING.md`.

### Trade-offs and where to find them
- `reconcile::commit`: one retry on a fresh read, then the write goes through without question ops and reports `reconcile: pending` (F-2, F-12: no message matching). `Snap::load` rereads whole categories on each write (`ponytail:`); T-9 measures.
- Moot records the counting authors **before** the write (a first version recorded the ones left and flapped; found by test).
- `pilot_only` implies `mutating` in the core contract, so `question list` and `question show` are declared mutating though they write nothing.
- Setting is `arbitre.memory-n-promo`, not `memory_n_promo`: `settings.set` names are `is_segment` (no underscore). Read input is `at_version` (`version` is reserved).
- `states` filter: every listed state must hold.
- `Proven` carries `repo` and `copy` only; evidence still uses the current directory (canonical-path match now); binding to the session copy is T-7.
- Group item id after a lost group record: ceiling, `memory reconcile` cannot skip a taken `mg-<n>`.

### Question for Quentin
Alerts (a session undid what you attested) count in N and never clear by themselves: you clear one by restoring or withdrawing the knowledge yourself. Do you want an explicit acknowledge action (a stored `acknowledged` mark)? Not built.

### Gaps against the plan (named)
Row 20 (two real processes) and the 200-question stack are not tested (questions no longer have items; row 20 goes with T-8). PROP-ST42-2 proptest covers the explicit motif; motifs (b), (c) by literal cases. Row 36 and the author-copy side of row 31 are tested on `freshness()` directly.

### Wrong cases tried (15)
Each broken once, the named test fails: lift loop disabled (`an_explicit_contradiction_*`); unverified authors count (`unlaunched_sessions_*`); moot without prior authors (`moot_does_not_flap_*`); generation not incremented (`an_explicit_contradiction_*`); failed question write refuses the assertion (`a_failed_question_write_*`); group title never updated (`the_group_item_follows_n_*`); closed question answered again (`accepting_adds_a_version_*`); `keep_first` drops the first (`keeping_one_side_*`); `both` not recorded (`both_hold_*`); proven session reads default branch (`a_proven_session_reads_*`); every session verified (`a_session_is_verified_only_when_proven`); guard lets `mg-` through (`the_grouped_item_of_the_memory_*`); `to_recheck` filter ignored (`the_states_filter_*`); confirm of a withdrawn knowledge (`confirm_adds_an_attestation_*`); correct leaves the old active (`a_correction_is_one_batch_*`).

### Mutation catch-up (suspended this sprint)
Files to mutate: `crates/memory/src/{reconcile,answer,ops,record}.rs` (plus PR 1's `tbox,contradict,promote,fresh,vocab`).

### Checks
`scripts/ci.sh` green locally (no mutation). Phase 8 in `07_review.md` under "PR 2".
