# ST-136: agents, confinement gates live in the dispatcher

Chantier 4, epic E4.2. Audit 4.3.1, 4.3.2. Needs chantier 1 (`Principal`, unified `Dispatcher`).

## Need
The confinement of the `setup` and `inbox-triager` roles is a function of the MCP entry only, keyed on an environment variable the process can clear. Any other entry (CLI, HTTP, inter-module) is ungated, and "no caller" means the pilot.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| 4.3.1 empty `ARBITRE_SESSION` gives `caller == None`, skipping `setup_gate`/`triage_gate` | confirmed | `crates/cli/src/call.rs:16-19` returns `None` for an empty or absent variable; `crates/cli/src/mcp/call.rs:134-136` `setup_gate` returns `Ok(())` on `None`; the gate is only called at `mcp/call.rs:120` |
| ... and reads every orchestrator thread | confirmed | `agents.rs:346` and `agents_session.rs:480-500` (`proven`): `None` yields the pilot view with no confinement |
| residual: a role with a shell can unset the variable | by design, not fixable by a gate | confined roles (`setup`, `inbox-triager`) are launched `dontAsk --restricted --tools=` (`claude_code.rs:97-105`) with no shell; roles with Bash (codeur) are bounded by their sandbox and worktree, not by the gate |
| 4.3.2 hijack via `agents.session.register` | false | no action of that name exists (`agents_session.rs:37-43` lists launch, list, stop, refresh, story.draft, inbox.triage, session-limit) |
| 4.3.2 hijack via `agents.session.send` `origin: "system"` | false | `SEND` is `pilot_only` (`agents_wake.rs:96-109`, test `agents_wake.rs:594` `flags(SEND)==(true,true)`), the push origin is the literal `"pilot"` (`:534`), no input field sets an origin |
| token already proves identity | confirmed, so audit "jeton `ARBITRE_SESSION_TOKEN` to add" is false | `agents_session.rs:46,452-480`: sha256 digest compared, `identity_mismatch` on a wrong claim |

## Rules
**RG-136-1 One gate, every entry.** The check of `setup::check_allowed` / `triage::check_confined` runs inside the `Dispatcher` (chantier 1) for every call, whichever entry brought it, keyed on the call's `Principal`.

**RG-136-2 Principal not variable.** A `Principal::AgentSession { id, role }` is built only from a session id plus a token that matches; a claim without a matching token is `UntrustedClient`; neither id nor token present is `LocalCli` (never `Pilot`).

**RG-136-3 Deny by default for non-pilot reads of the agents data.** `LocalCli` and `UntrustedClient` calling an `agents.*` action that is `pilot_only` are refused `pilot_only`; read access to an orchestrator thread needs `Pilot` or that orchestrator's own session.

**INV-136-1 Same answer on every entry.** For a fixed principal and action the verdict is identical from CLI, MCP and the inter-module path.

## Acceptance criteria
- AC-1 A `setup` session reaches `setup::ALLOWED` only from every entry.
- AC-2 An empty `ARBITRE_SESSION` is `LocalCli` and cannot read an orchestrator thread.
- AC-3 `mcp/call.rs` no longer holds a gate.

## Out of scope
Binding a pilot to Touch ID (chantier 5); `Principal` design itself (chantier 1).

## Dependencies
Chantier 1 hard: `Principal`, unified `Dispatcher`. If its names differ the owner adapts the red tests before the coder starts. Chantier 5 (Pilot vs LocalCli on the CLI) is an open question for the pilot: today the pilot's terminal is a no-session CLI, under RG-136-2 it would be `LocalCli` and lose read of orchestrator threads.
