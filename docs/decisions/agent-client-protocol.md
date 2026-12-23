# Study: the Agent Client Protocol (ACP) as the common protocol for several providers

- Date: 2026-12-23 · Status: **proposed, not decided** · Backlog: BL-6 (provider spike, epic 7, story 3) · To be challenged by an independent reviewer.
- Read with: [provider independence](provider-independence.md), [ST-38a launcher](ST-38a-launcher.md), [ST-37 executor](ST-37-executor.md), [ST-36 presence](ST-36-presence.md), [ST-70 session states](ST-70-session-states.md).
- Evidence marks: **[O]** observed in a trial on 2026-12-23, **[R]** read in a source listed at the end, **[I]** inferred by the author.

## Summary

**Recommendation: no go as the one protocol for every provider; go for one bounded step, ACP for the second provider only.**

- Claude Code keeps its direct adapter. Moving it to ACP adds a layer and loses its detached sessions.
- ACP is a good candidate for the *other* providers. It gives creation, resume, cancellation, model choice, permission requests and a per-session MCP server in one shape.
- ACP does not give the thing `Launcher` rests on: a session that lives without its client. On stdio the agent stops with its client. Anvil would have to own a small **holder** process per session. That is the real cost, and it is not in the protocol.
- ACP permissions are advisory. They never replace Anvil's presence check, and the default mode of an agent can skip them.

Bounded next step, if the pilot agrees: a throwaway prototype of the holder with Mistral Vibe, outside the product, no new dependency. Its exit questions are at the end.

## Question 1: `Launcher` against ACP v1

"Native" means stable in protocol v1. "Draft" means a proposal (RFD) that may change.

| `Launcher` | What ACP offers | What is missing |
|---|---|---|
| `launch` | Native: `initialize`, `session/new` (`cwd`, `mcpServers`), `session/set_config_option`, `session/prompt` [R][O] | A detached start. No session name, no budget, no sandbox and no tool list in the standard. The prompt request stays open for the whole turn, so something must keep reading. |
| `read` | Native, optional: `session/list` gives id, `cwd`, title, `updatedAt` [R][O] | No state (busy, idle, waiting). `session/status` is a draft, and its v1 form says only open or saved [R]; Vibe answers "method not found" [O]. The holder must keep the state itself. Vibe does not list a session that had no prompt [O]. |
| `stop` | Native: `session/cancel` (the turn), `session/close` (optional) [R][O] | Only the connection that owns the session can send them. Anvil must reach the holder, or signal its process group. |
| `resume` | Native, optional: `session/resume` (no replay), `session/load` (replay) [R][O]; then `session/prompt` for the message | Nothing in v1 protects from two processes resuming one session [I]. A lost answer leaves the delivery unknown; the retry key (`idempotencyKey`) is v2 only [R]. |
| `effective_model` | Native: the *selected* model, `configOptions` with category `model` [R][O] | The model that *ran* the last turn is not in the standard. Claude's adapter puts it in `_meta` (`_claude/model`) [R]; Vibe's usage update has no model [O]. |
| `last_sign` | Every `session/update` is a sign; `updatedAt` in the list [R][O] | The holder must stamp them. Vibe sends keep-alive updates during a turn [R], so "last message" proves a live process, not progress. |
| `limit_event` | Draft only: `quota/status`, `quota/status_update`, error "Quota exceeded" [R] | Vibe: "method not found" [O]. It has its own error, `-31001` with `reason: usage_limit` and `resetAt` [R, not triggered]. The Claude and Codex adapters already serve the draft [R]. |
| `capabilities` | Native: `agentCapabilities` in the `initialize` answer [R][O] | It is per protocol method, not per Anvil guarantee. `Restrict`, `Memory` and `UsageReport` must stay declared by Anvil, per provider. |

## Findings

### Life of the process (the structural question)

- The specification defines one transport, stdio: the client launches the agent as a subprocess, then closes its input and terminates it [R1].
- **The agent dies with its client.** With a permission request pending, closing the input made `vibe-acp` exit with code 0 in 0.81 s [O]. The source of the Claude adapter also exits when its input closes, to avoid orphans [R5]. The Codex adapter shuts its server down on the same event [R6].
- **The conversation survives.** After a `SIGKILL`, a new process listed the session, resumed it, and the agent used the earlier context [O]. The turn in progress is lost: the pending write had become `failed` in the replay [O].
- A remote transport (HTTP, WebSocket) is a draft [R4]. It says sessions persist on the server, but messages sent while the client is away are not sent again.
- Today Claude Code solves this itself: `claude --bg` holds the process and `claude agents --json` lists it. Anvil holds nothing.

What could hold an ACP agent:

| Holder | For | Against |
|---|---|---|
| `anvil serve` | No new process | Every session dies when `serve` restarts or is upgraded. Rejected. |
| One detached holder per session | Same pattern as `exec-envelope` ([ST-37](ST-37-executor.md)): a detached process, a kernel-held lease, a log file. One crash loses one turn. | New code: state file, local socket for message and cancel, permission rule, upgrade while running. |
| One shared daemon | One place | One crash loses every turn; ST-37 chose no daemon. |
| An existing tool, such as `acpx` 0.27.2 (MIT) | Already keeps sessions and queues | One more runtime between Anvil and permissions. Its pages were only skimmed. |

The second row is the only one that fits the repository [I].

### Permissions and presence

- The specification is explicit: "Permission requests are advisory". The agent does its own operations and is responsible for honouring the answer [R2]. ACP does not sandbox.
- **Vibe starts in `accept-edits`: file writes are approved without asking.** The answer to `session/new` said so [O]. A client that sets nothing never sees a request for a write. `auto-approve` (every tool) is offered in the same list [O].
- Setting the mode to `ask` before the first prompt works, and it was kept after resume [O].
- A refused write was not executed. An accepted one was [O].
- **The request itself can be nearly empty.** Vibe sends only a `toolCallId`. The path, the content and the tool name are in an earlier `tool_call` update [O]. The trial client matched on the request alone and refused a write it meant to accept. A client that approves what it cannot read is the dangerous version of the same mistake.
- A path is not enough either. One write was accepted on its path only; its content was not the expected word [O].
- **`allow_always` hides two scopes.** For an MCP tool Vibe offers "for this session" and "always", both with the kind `allow_always` [O]. The second is a permanent grant [R]. The agent owns remembered decisions, and `kind` is only a hint [R3].

What maps and what must not:

| ACP | Anvil | Rule |
|---|---|---|
| `session/request_permission` | The state "waiting for permission" of a session | Shown at most. **Never** an Anvil go, never an authorization record. |
| `allow_once` on an ordinary tool | A tool permission of the session | Only by a rule written in the role card, else refuse. |
| `allow_always`, any scope | Nothing | Never selected. |
| Modes that approve (`auto-approve`, `accept-edits`, `smart-approve`, `bypassPermissions`) | `card::Mode` | An explicit allow-list per provider. The mode is set before the first prompt and read back; a failure stops the launch. |
| Unknown option, lost holder, timeout | Refusal | Fails closed. |

The presence check stays where it is. A `pilot_only` action is judged by Anvil's server (presence window and its secret), whatever the agent's permission system answered. So approving an ACP request for a tool named `anvil…` only lets the agent *call* Anvil, which then decides [I, from ST-36]. The risk left is the one that exists today: a shell command that avoids Anvil. ACP neither closes nor widens it, if the mode is controlled.

### The pilot's decisions, notifications, cancellation

- **Decisions.** Between turns: resume, then a new prompt, as today. During a turn: the v1 prompt page does not say what a second prompt does [R]. In v2 a client may prompt in any state [R7]. An agent's question can also arrive as an ACP elicitation; Anvil already has its own request channel through MCP, and should keep that one [I].
- **Notifications.** A turn gives a rich, typed stream: thoughts, messages, tool calls with paths and content, usage. It is better than reading a transcript file. The `session/prompt` answer ends the turn with a `stopReason` [O].
- **Cancellation.** It works: answer `cancelled` 0.08 s after the request [O].

### Quotas and model

- Quotas are the weakest point: a draft, absent from Vibe 3.2.7 [O]. BL-6 exists because of limits, so ACP does not solve BL-6 by itself.
- The model list, the change and a clear refusal of an unknown model work [O]. A model set on a session survived the loss of the process [O]. In Vibe the change is for the session only [R].

### Anvil's MCP server

- A stdio MCP server passed in `session/new` works: it was started with the environment given to it, and its tool was offered to the agent [O]. The variables of the client were not passed on, except a few system ones [O]. So `ANVIL_SESSION` and its token can travel the way they do today.
- The list must be sent again at each resume [R3]. Then a new token is possible, but the holder must have it.
- **To verify:** Vibe keeps the tool list in a cache and starts the server late. With the same server and a new token, nothing started within 8 s [O]. The trials refused the tool call, so which token the real call gets is not proven. A stale token would fail closed, as `identity_mismatch` [I].
- `vibe --help` shows no option for a per-session MCP server in headless mode [O]. This is ACP's clearest advantage over a direct Vibe adapter.

### What Claude Code would lose

1. Detached sessions held by the tool, and their list with states (`agents --json`). Anvil would rebuild both.
2. Flags checked today by a fixture test: strict MCP configuration, `--setting-sources project`, settings file, permission mode. The ACP adapter loads user, project and local settings by default; changing that goes through a vendor key, `_meta.claudeCode.options` [R5]. The guarantee would rest on an extension.
3. Independence from a third party. The adapter is version 0.119.2, with 4 releases from 16 to 22 December 2026 and 96 open issues [R]. It needs Node 22 or a bundled binary, and Claude Code 2.1.327 or later.
4. Possibly the billing mode. The adapter uses the Claude Agent SDK. Its page says that, unless previously approved, third-party developers may not offer claude.ai login or rate limits in their products [R8]. How this applies to a pilot running Anvil with a personal subscription is not settled here.

It would gain typed permission requests and a quota snapshot. `effective_model`, `last_sign` and `limit_event` read transcript files; they would probably keep working, because the adapter reads the same files [I].

### Rust SDK and maturity

| Item | Facts on 2026-12-23 |
|---|---|
| `agent-client-protocol` (official) | 5.10.0, 2026-12-22, Apache-2.0, Rust 1.88. 1.0.0 on 2026-06-24, 5.0.0 on 2026-11-02: several breaking majors in under five months. Asynchronous, not tied to tokio; subprocess support uses `async-process`, already in our lock file. |
| `agent-client-protocol-schema` (types only) | 1.26.1, 2026-12-22, Apache-2.0. |
| `agent-client-protocol-tokio`, `sacp` | 0.11.1 (2026-04-21) and 11.0.0 (2026-03-16). No release since: do not start on them. |
| Protocol | v1 stable. v2 in Preview since 2026-11-20 [R7]; it changes the turn, the permissions and the replay. |
| `claude-agent-acp`, `codex-acp` | 0.119.2 and 2.17.0, both 2026-12-22. Active; 96 and 92 open issues. Both serve the quota draft. |
| `vibe-acp` | 3.2.7 tested; 3.2.8 released 2026-12-22. Written by the provider. v1 only, as far as the trial shows. |
| Others | The public registry lists more than 40 agents, Gemini CLI and Copilot CLI among them. Not tested. |

A client needs few messages: the trial client is 43 long lines of standard-library Python. A first Rust client could be written on `serde_json`, with no foundation amendment. The SDK is worth its dependency if v2 or several agents are needed [I].

### One generic client, or two direct adapters

| Cost | Generic ACP client | Direct adapter per provider |
|---|---|---|
| Holder process | One, needed for all | None for Claude Code. For a headless `vibe -p`, only a detached process per turn |
| Launch, resume, cancel, model | Written once | Written and tested per tool |
| Permissions | One mechanism, one mode table per provider | Flags per tool; no live request |
| Per-session MCP server | Native | Claude: yes. Vibe headless: no option seen |
| Quota, effective model, list of states | Still per provider | Per provider |
| Format risk | A versioned schema, moving to v2 | Undocumented outputs |

For two providers, with Claude Code already written, the cheapest is **the existing Claude adapter plus one ACP client** [I]. It costs about one direct adapter plus the holder, and the third provider then costs little. Rewriting Claude Code on ACP costs more and gives less.

A cheaper rival exists for the second provider: headless `vibe -p` (`--session-id`, `--resume`, `--approval-policy`, `--enabled-tools`, `--output streaming`, `--max-price`) [O, help text only]. An Anvil launch never waits for a permission answer (`card::Mode` has no such variant), so the live request, ACP's main strength, has little use today. The missing MCP option is what blocks it.

**What would change this recommendation:**

- *Towards ACP everywhere:* a stable transport where the agent outlives its client; quota and status stable and served by the providers; Anthropic serving ACP from `claude` itself with background sessions.
- *Towards direct adapters:* the holder prototype proves fragile; Vibe gains a per-session MCP option in headless mode; no third provider is planned.

## Trials

Mistral Vibe `vibe-acp` 3.2.7, protocol version 1, macOS, model `mistral-5-0-nano`, then `mistral-5-0-flash`. A throwaway repository with one dummy file, a reduced environment, an empty shared skills folder. **6 prompts used out of 8.** No quota or billing message was seen. The existing sign-in was used; no credential was read.

| # | Trial | Outcome |
|---|---|---|
| 0 | Handshake, session with an MCP stub, no prompt | Capabilities: load, list, resume, close, delete, fork; MCP over stdio and HTTP. Default mode `accept-edits`. Stub started with its own token. `session/status` and `quota/status`: `-32601`. Unknown model: `-32602` with the list of valid ones. |
| 1 | Write, refused | File absent. Tool call `failed`, "denied by approval callback". |
| 2 | Write, meant to be accepted | Refused by the client's own mistake: the request had only an id. File absent. |
| 3 | MCP tool, refused | Permission asked. Options included a permanent grant. Two internal tool searches ran without asking, in `ask` mode. |
| 4 | Cancellation during a turn | `cancelled` in 0.08 s. Then the process was killed (`SIGKILL`). |
| 5 | Resume in a new process, other model, write accepted | Session listed and resumed, mode `ask` kept, context used. File written, with other content than expected. |
| 6 | Client lost while a permission was pending | Agent exited in 0.81 s, code 0. File absent. In a third process `session/load` replayed 36 updates; the write was `failed`; mode and model kept. |
| 7 | MCP start, no prompt | Same server with a new token: no start in 8 s. New server name: started. The trial session was then deleted with `session/delete`. |

## Limits of the study

- One agent was tried, for a few seconds per turn. Claude, Codex and Gemini over ACP were read, not run.
- Not tried: a real limit, a session of several hours, two clients on one session, a holder process, headless `vibe -p`, an accepted MCP call, sub-agents, `SIGKILL` in the middle of a turn (the client loss of trial 6 closed the input instead).
- The Rust SDK was read, not compiled. No cost in days is given: nothing was measured.
- Vibe sends its own telemetry (its error output mentions pending Sentry events) [O]. What it contains was not examined. This matters for the data categories of [provider independence](provider-independence.md).
- The protocol and the adapters are released almost weekly. Check the versions again before any decision.

## What the pilot has to decide

1. **Direction:** keep Claude Code direct, and take ACP as the candidate for the second provider. Yes or no.
2. **The holder:** accept that Anvil owns one detached process per ACP session, on the ST-37 pattern. Without it, ACP cannot implement `Launcher`.
3. **The prototype:** a throwaway one, outside the product, with Vibe. It answers four questions. Does a session outlive a restart of Anvil and get found again? Is a lost holder seen as lost, never as finished? Does the MCP call carry the token of *this* session, after a resume too? Does an unset or unknown mode stop the launch? One "no" without a simple fix ends the lead.
4. **Data:** which repositories may be sent to Mistral. None was in this study.
5. **Permissions:** confirm "refuse by default, never `allow_always`, never an approving mode outside the role card".

## Sources (read 2026-12-23)

- Specification repository `agentclientprotocol/agent-client-protocol`, commit `5ae7a2a` (schema v1.39.1, v2.0.0-beta.9), <https://github.com/agentclientprotocol/agent-client-protocol>: **[R1]** <https://agentclientprotocol.com/protocol/v1/transports>; **[R2]** <https://agentclientprotocol.com/protocol/v1/security>; **[R3]** <https://agentclientprotocol.com/protocol/v1/tool-calls> and <https://agentclientprotocol.com/protocol/v1/session-setup>; **[R4]** drafts <https://agentclientprotocol.com/rfds/streamable-http-websocket-transport>, <https://agentclientprotocol.com/rfds/session-status>, <https://agentclientprotocol.com/rfds/quotas-and-limits>; **[R7]** <https://agentclientprotocol.com/announcements/acp-v2-preview>.
- **[R5]** `claude-agent-acp` 0.119.2, commit `b97c001`, <https://github.com/agentclientprotocol/claude-agent-acp> (`README.md`, `src/index.ts`, `src/new-session-meta.ts`, `src/v1/acp-agent.ts`, `src/quota-status.ts`).
- **[R6]** `codex-acp` 2.17.0, commit `bcbec20`, <https://github.com/agentclientprotocol/codex-acp> (`src/index.ts`, `docs/account-quota.md`).
- **[R8]** <https://code.claude.com/docs/en/agent-sdk/overview>.
- Rust SDK 5.10.0, commit `151bff6`, <https://github.com/agentclientprotocol/rust-sdk>; crate dates from the crates.io API. Registry: <https://github.com/agentclientprotocol/registry>. `acpx`: <https://github.com/openclaw/acpx>.
- Mistral Vibe 3.2.7: the installed Python package (`vibe/acp/agent.py`, `utils.py`, `exceptions.py`, `vibe/core/agents/models.py`), <https://github.com/mistralai/mistral-vibe>.
