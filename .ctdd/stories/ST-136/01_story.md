# ST-136: agents, confinement gates live in the dispatcher

Chantier 4, epic E4.2. Audit 4.3.1, 4.3.2. Chantier 1 (`Principal`, `Dispatcher`) is on `main`; `Principal` stays as it is (`crates/core/src/principal.rs:9`: `Pilot`, `LocalCli`, `Agent { session }`, `UntrustedClient`).

## Need
The confinement of the `setup` and `inbox-triager` roles runs in the MCP entry only (`crates/cli/src/mcp/call.rs:119` calls `setup_gate`, defined `:132-154`). The CLI (`call::call`, `crates/cli/src/call.rs:40-56`) and the inter-module path (`Env::dispatcher`, `crates/cli/src/wiring/arbitre.rs:53`, used at `arbitre_forecast.rs:212`) both reach `Dispatcher::call` (`crates/cli/src/dispatch.rs:140-164`) without it. And `agents.orchestrator.thread` is not `pilot_only` (`agents_orchestrator.rs:178-188`): a caller with no session reads every thread.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| 4.3.1 empty `ARBITRE_SESSION` skips the gates | confirmed for the MCP-only gate and for the thread | `call.rs:18-22` `caller()` is `None` for an empty variable; `principal_of` (`call.rs:25-36`) gives `LocalCli` (CLI) or `Agent { session: None }` (MCP); `mcp/call.rs:138-140` `setup_gate` returns `Ok` without a session |
| ... and reads every orchestrator thread | confirmed | `THREAD` has no `pilot()` wrapper (`agents_orchestrator.rs:178`, `PASS` below it has one); the in-handler check `:348-353` fires only for a proven session |
| a wrong claim (session id with a missing or wrong token) is let through | false | `identify` (`crates/agents/src/session.rs:218-224`): a stored digest with no or another claimed digest is `Mismatch`; `caller_with` (`agents_session.rs:466-483`) refuses `identity_mismatch`; `principal_of` is pure and runs before the store opens, the refusal comes when the gate reads the role |
| a role with a shell unsets `ARBITRE_SESSION` | by design, not fixable by a gate | confined roles (`setup`, `inbox-triager`) are launched `dontAsk --restricted --tools=` (`claude_code.rs:86-98`): no shell; roles with Bash are bounded by their sandbox and worktree |
| 4.3.2 hijack via `agents.session.register` | false | no action of that name (`agents_session.rs:37-43`) |
| 4.3.2 `agents.session.send` with `origin: "system"` | false | `SEND` is `pilot_only` (`agents_wake.rs:98-109`), the origin is the literal `"pilot"`, no input sets one |
| audit "add `ARBITRE_SESSION_TOKEN`" | already exists | `agents_session.rs:46`, `:451` |

## Rules
**RG-136-1 One gate, every entry.** `Dispatcher::call` runs the confinement check (`setup::check_allowed` for a proven `setup` session, `triage::check_confined` for any other proven role) after `prepare_action`, keyed on the call's `Principal`. So the CLI, MCP, HTTP and module-to-module entries are gated by the same code. The refusal order stays: not enabled, `pilot_only` / `principal_forbidden`, input, then the confinement refusal.

**RG-136-3 The thread is the pilot's.** `agents.orchestrator.thread` is `pilot_only` (RG-ST50-3.3: a session does not read its thread). `Pilot` gets the rows; `LocalCli`, `Agent` and `UntrustedClient` get `pilot_only`. The in-handler `thread_forbidden` check and the `THREAD_FORBIDDEN` constant become unreachable through any entry and are deleted.

**INV-136-1 Same answer on every entry.** For a fixed principal and action, the verdict is the same from `Dispatcher::call` directly, from `call::call` (CLI) and from `mcp::call::call`.

(No RG-136-2: building `Principal` from the environment is unchanged.)

## Acceptance criteria
- AC-1 A `setup` or `inbox-triager` session is refused an action outside its list from the CLI and from a direct `Dispatcher::call`, as it is from MCP today.
- AC-2 `mcp/call.rs` holds no gate (`setup_gate` deleted); the P-11 refusal-order tests pass unchanged (`crates/cli/tests/mcp.rs:127`, `tests/agents_triage.rs`).
- AC-3 `agents.orchestrator.thread` is in `tests/pilot_only/` and refused `pilot_only` to the CLI.

## Out of scope
Binding the pilot's terminal to Touch ID and the pilot's own path to threads from a terminal (chantier 5): until then the pilot's no-session terminal is `LocalCli` (it already is, `call.rs:31`), so it no longer reads a thread from the CLI; the interface (`Pilot`) does.

## Dependencies
Chantier 1: on `main`. The order of E4.2 is 134, 135, 136.

Consequences to rewrite, not bend (the old tests encode the old behaviour): `agents_orchestrator_tests.rs:358` (thread listed as not `pilot_only`), `tests/agents_orchestrator.rs:155` (thread listed in the orchestrator help), `:196-199` and `:215-225` (CLI without a session reads the thread; a proven session gets `thread_forbidden`).
