# ST-216 review (phase 8)

## Phase 8 review results

_Placeholder: the reviewer and ponytail-review results are added here when handed over._

## Evidence: live recovery run (T-18, S4 / R3)

**Not yet run.** Needs the pilot's go (PD-4: one paid run by hand, cheapest model and role, calm machine). The test is `crates/cli/tests/agents_recovery_live.rs` (`#[ignore = "live agent, ST-216"]`), it refuses to start without `ANVIL_LIVE_PAID=1`.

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
