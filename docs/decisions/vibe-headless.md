# Decision: Vibe sessions run headless, not over ACP

- Date: 2026-12-30 · Decided by the delegated orchestrator (ST-251) · Vibe 3.2.7, macOS.
- Follows the study on branch `docs/bl-6-acp-study`, which left its deciding experiment not run. It ran here,
  in throwaway repositories with a stub tool server.

## Observed

| Question | Result |
|---|---|
| Does a run outlive its launcher? | Yes, started detached with its input closed. |
| Does the session's own tool server start, with its token? | Yes, through `VIBE_MCP_SERVERS`; a resumed run started it again with the new token. |
| Who answers a permission request? | Nobody: headless Vibe denies it, tells the agent, and lists it in the export's `warnings`. |
| Can rights be closed per session? | Yes: `VIBE_TOOLS`, `--enabled-tools`, `VIBE_OUTSIDE_WORKDIR=deny`. The user's saved shell grants did not apply. |
| How does a run say how it ended? | `export.json`, written atomically, one closed list of outcomes, with tokens, cost and steps. |
| `SIGTERM` during a shell command | Gone within 1 s, command included; outcome `terminated`. |
| `SIGKILL` during a shell command | The command is gone too; no export is written. |

## Decision

A direct adapter over `vibe -p`. ACP needs a process of ours that stays connected for the whole turn and
answers requests; an Anvil launch never waits for an answer, so that process would buy nothing. ACP becomes
the cheaper choice when a third provider is planned, or if a session must be steered in the middle of a turn.

## Limits

- The prefix list is not a sandbox: `cargo test` runs any code of the copy, as with Claude Code.
- `VIBE_*` settings and the export format are the tool's, not a contract: the ignored live test is the check to
  run after a Vibe update.
- Tool servers and hooks of the user's own Vibe configuration still load. Their tools are outside the closed list.
- A shell call that runs another git command after a commit is denied; the mandate says so. An effort the model
  does not accept (Flash: `low`, `high`, `max` only) ends the run `failed` with the reason.
- Vibe (3.2.7) keeps the tool list of a server for a day under its name, command, arguments, folder and the names,
  not the values, of its environment. A session was therefore served the tools of the role before it. The server's
  folder is the session's copy, which makes the entry its own (seen and fixed in ST-252).
