# ST-216 review (phase 8)

## Phase 8 review results

_Placeholder: the reviewer and ponytail-review results are added here when handed over._

## Evidence: live recovery run (T-18, S4 / R3)

**Not yet run.** Needs the pilot's go (PD-4: one paid run by hand, cheapest model and role, calm machine). The test is `crates/cli/tests/agents_recovery_live.rs` (`#[ignore = "live agent, ST-216"]`), it refuses to start without `ANVIL_LIVE_PAID=1`.

**Attempt 2026-12-22 (pilot go, one trial): failed before any launch.** Roles pinned to haiku, $0.05 cap per launch. The first `serve` start reconcile printed `reconcile failed: refused: attempt: wrong type` on the item planted by `plant_items_at` (profile s2); the next `session list` returned no `sessions` array (test line 133). No rerun without a new go from the pilot.

Command:

```
ANVIL_LIVE_PAID=1 cargo test -p anvil --all-features --test agents_recovery_live -- --ignored --nocapture
```

Scratch repository: `$ANVIL_LIVE_DIR/recovery` (default `$HOME/Documents/anvil-live/recovery`), outside the working copy, trusted once by the tool.

Record, one block per run:

- date, git head, `claude --version`, scratch path, the exact command;
- `agents.chantier.show` and `agents.session.list` JSON before the kill, after the kill, after the restart reconcile, after `declare-ended`, after `resume`;
- the `serve` log lines of the start reconcile;
- what the pilot would read at S4 steps 3, 4 and 5;
- which process was killed and when;
- the R3 verdict ("the state machine matches real agent work": yes, or the divergence, which goes to the pilot as an amendment, never into the code silently);
- the cost shown by the tool;
- the cleanup done (worktree, copies, sessions stopped).

# The `project` input of `agents.reconcile`

The input was declared and signed (`docs/contract/ST-216.md`) but never read: a run asked for project `q` launched the owed session of project `p`, and marked its sessions lost. Fixed in `gather`: items are kept by the rule every other action uses (`scope::held_by`, taken out of `find`), sessions by the project of their repository. Without `project`, nothing changes.

Red first: five of the first six tests failed, among them a launch landing in `/r` when `/q` was asked. The sixth pins that no `project` still covers both.

## Independent Opus review, two passes

1. Blocker: the launch test failed in `q`, the fixture accepted no role card there. Fixed in the fixture.
2. A launch works out its project again from the repository, so an item whose repository had moved still launched in the other project. Reproduced by a red test, fixed: no launch is owed then.
3. The page offered the gesture on a shared name whose project is no longer registered. Fixed, red test first.
4. No test covered stopping a fenced session. Added.

Second pass: approved, on condition that the project tests pass on the final code. Over-engineering: nothing to cut.

Left as they are:

- An item whose repository moved appears in no list of the report. Saying it would need a new `skipped.why`, a contract change.
- Older: without `project`, an unscoped legacy item takes the sessions of any project of the same name, so a session can be fenced against the wrong attempt and stopped when idle. Outside this mandate.
