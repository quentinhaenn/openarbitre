## ST-39: work item cycle and end (PR 1 of 3: T-1 to T-4, pure rules, nothing wired)

Branch `st-39/story` (this PR also carries phases 1 to 5 and Quentin's answers A-1 to A-6 of 2026-12-06). Plan: `.ctdd/stories/ST-39/04_plan.md`. Stacked: PR 2 on `st-39/pr2`, PR 3 on `st-39/pr3`.

### What changes
- **T-1** `crates/agents/src/chantier.rs`: cycle, phases, state machine (submit, decide, reopen, amend), merge gate, end rule, record codec. No store, no clock, no path.
- **T-2** `crates/agents/src/resource.rs`: markers (`chantier_of_path`, `same_path`), copy truth table, session verdict, `Kind` port, `release_pass`.
- **T-3** `Git::is_ancestor` is `git merge-base --is-ancestor` (hex ids only, unknown commit is an error, never false).
- **T-4** `Docker` port, CLI adapter, `SimDocker`; new refusal ids.

### Trade-offs and where to find them
- `Kind::verdict` and `release` default to `kept(no_rule)` / error: a kind that gives no rule cannot be returned (`resource.rs`).
- Hard refusals win over covered reasons in `copy_verdict` (a dirty copy with an authorized go is `changes`, not `go_authorized`).
- Decision ids include the number of hand-overs (`Decision::seq`).

### Wrong cases tried
Each broken once, the named test fails: launch role check removed (`launch_gate_rows_2_3_4_25`); next phase not opened after validate; reopen not closing later phases; gate always Ok (`merge_gate_rows_28_29`); `OutsideCycle` rule dropped; round not incremented; `live()` always Ok (`finish_is_final...`); amend not truncating; `down` given `-v`; project name not validated; `is_ancestor` exit 1 read as true; unknown commit read as false; non-hex ids accepted; accord covering `session_live`; authorized go ignored; head `Other` recoverable; `merged` ignored; dirty ignored; shared ignored; `..` accepted in a marker; no canonicalisation; accord = all; failing release stops the loop.

### Mutation catch-up (suspended this sprint)
`crates/agents/src/{chantier,resource}.rs`, `adapters/docker.rs`, `crates/sources/src/git.rs` (`ancestor`).

### Checks
`scripts/ci.sh` green locally on the head of PR 3 (see PR 3); phase 8 in `07_review.md`.
