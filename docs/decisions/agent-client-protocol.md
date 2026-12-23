# Study: the Agent Client Protocol (ACP) as the common protocol for several providers

- Date: 2026-12-23 · Status: **proposed, not decided** · Backlog: BL-6 (provider spike, epic 7, story 3) · Challenged by an independent reviewer the same day (last section), then corrected; the text he read is commit `0d5e2f0b`.
- Read with: [provider independence](provider-independence.md), [ST-38a launcher](ST-38a-launcher.md), [ST-37 executor](ST-37-executor.md), [ST-36 presence](ST-36-presence.md), [ST-70 session states](ST-70-session-states.md).
- Evidence marks: **[O]** observed in a trial on 2026-12-23, **[R]** read in a source listed at the end, **[I]** inferred by the author.

## Summary

**Recommendation: no go for ACP now.**

1. Keep Claude Code on its direct adapter. Do not build a holder and do not add the SDK.
2. Do not choose between ACP and a direct Vibe adapter yet: the test that decides was **not run** (see "The deciding experiment").
3. When a second provider is really wanted, run that test first, in an isolated Vibe configuration.
4. If it passes, write a direct `vibe -p` adapter. If it fails and ACP passes the same test, or if a third provider is planned, use ACP with one detached process per turn.
5. In every case: refusal by default, connectors off, a throwaway repository, no approving mode.

## Question 1: `Launcher` against ACP v1

"Native" means stable in protocol v1. "Draft" means a proposal (RFD) that may change.

| `Launcher` | What ACP offers | What is missing |
|---|---|---|
| `launch` | Native: `initialize`, `session/new` (`cwd`, `mcpServers`), `session/set_config_option`, `session/prompt` [R][O] | A detached start. No session name, no budget, no sandbox and no tool list in the standard. The prompt request stays open for the whole turn, so something must keep reading. |
| `read` | Native, optional: `session/list` gives id, `cwd`, title, `updatedAt` [R][O] | No state (busy, idle, waiting). `session/status` is a draft, and its v1 form says only open or saved [R]; Vibe answers "method not found" [O]. The holder must keep the state itself. Vibe does not list a session that had no prompt [O]. |
| `stop` | Native: `session/cancel` (the turn), `session/close` (optional) [R][O] | Only the connection that owns the session can send them. Anvil must signal the process that holds it. |
| `resume` | Native, optional: `session/resume` (no replay), `session/load` (replay) [R][O]; then `session/prompt` for the message | Nothing in v1 protects from two processes resuming one session [I]; Vibe has its own file lock per session [R, not tried]. A lost answer leaves the delivery unknown; the retry key (`idempotencyKey`) is v2 only [R]. |
| `effective_model` | Native: the *selected* model, `configOptions` with category `model` [R][O] | The model that *ran* the last turn is not in the standard. Claude's adapter puts it in `_meta` (`_claude/model`) [R]; Vibe's usage update has no model [O]. |
| `last_sign` | Every `session/update` is a sign; `updatedAt` in the list [R][O] | The holder must stamp them. Vibe sends keep-alive updates during a turn [R], so "last message" proves a live process, not progress. |
| `limit_event` | Draft only: `quota/status`, `quota/status_update`, error "Quota exceeded" [R] | Vibe: "method not found" [O]. It has its own error, `-31001` with `reason: usage_limit` and `resetAt` [R, not triggered]. The Claude and Codex adapters already serve the draft [R]. |
| `capabilities` | Native: `agentCapabilities` in the `initialize` answer [R][O] | It is per protocol method, not per Anvil guarantee. `Restrict`, `Memory` and `UsageReport` must stay declared by Anvil, per provider. |

## Findings

### Life of the process (the structural question)

- The specification defines one transport, stdio: the client launches the agent as a subprocess, then closes its input and terminates it. Agents and clients may add custom transports [R1].
- **The agent dies with its client.** With a permission request pending, closing the input made `vibe-acp` exit with code 0 in 0.81 s [O, printed by the trial script, in no kept file]. A running shell command was not tried. The source of the Claude adapter also exits when its input closes, to avoid orphans [R5]. The Codex adapter shuts its server down on the same event [R6].
- **The conversation survives.** After a `SIGKILL` sent between two turns, a new process listed the session, resumed it, and the agent used the earlier context (trials 4 and 5) [O]. When the client closed the input during a turn, that turn was lost: the pending write was `failed`, "client interrupt", in the replay (trial 6) [O]. A `SIGKILL` during a turn was not tried.
- A remote transport (HTTP, WebSocket) is a draft [R4]. It says sessions persist on the server, but messages sent while the client is away are not sent again.
- Today Claude Code solves this itself: `claude --bg` holds the process and `claude agents --json` lists it. Anvil holds nothing.

What could hold an ACP agent:

| Holder | For | Against |
|---|---|---|
| `anvil serve` | No new process | Every session dies when `serve` restarts or is upgraded. Rejected. |
| One detached process **per turn** | Same pattern as `exec-envelope` ([ST-37](ST-37-executor.md)): a detached process, a kernel-held lease, a log file. The next turn resumes the session, as `Launcher::resume` does. One crash loses one turn. | New code: state file, permission rule, cancel on `SIGTERM`. Work the agent leaves running between turns would be lost [I]. |
| One shared daemon | One place | One crash loses every turn; ST-37 chose no daemon. |
| An existing tool, such as `acpx` 0.27.2 (MIT) | Already keeps sessions and queues | One more runtime between Anvil and permissions. Its pages were only skimmed. |

The second row is the only one that fits the repository [I]. A direct `vibe -p` adapter needs a detached process too; ACP adds a live reader that answers requests.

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

The presence check stays where it is. A `pilot_only` action is judged by Anvil's server (presence window and its secret), whatever the agent's permission system answered. So approving an ACP request for a tool named `anvil…` only lets the agent *call* Anvil, which then decides [I, from ST-36]. The risk left is the one that exists today: a shell command that avoids Anvil. ACP does not close it. Whether it stays the same depends on the mode, and also on the user's own Vibe configuration: his MCP servers, his connectors and the grants he saved earlier all join the session [R].

### The pilot's decisions, notifications, cancellation

- **Decisions.** Between turns: resume, then a new prompt, as today. During a turn: the v1 prompt page does not say what a second prompt does [R]. In v2 a client may prompt in any state [R7]. An agent's question can also arrive as an ACP elicitation; Anvil already has its own request channel through MCP, and should keep that one [I].
- **Notifications.** A turn gives a rich, typed stream: thoughts, messages, tool calls with paths and content, usage. It is better than reading a transcript file. The `session/prompt` answer ends the turn with a `stopReason` [O].
- **Cancellation.** It works: answer `cancelled` 0.08 s after the request [O].

### Quotas and model

- Quotas are the weakest point. The protocol method is a draft and Vibe 3.2.7 does not have it [O]. Vibe does offer a `usage` command [O]: text for a reader, not a contract; it was not run. BL-6 exists because of limits, so ACP does not solve BL-6 by itself.
- The model list, the change and a clear refusal of an unknown model work [O]. A model set on a session survived the loss of the process [O]. In Vibe the change is for the session only [R].

### Anvil's MCP server

- A stdio MCP server can be passed in `session/new`. Two facts were seen, **in different sessions**. In trials 0 and 7, without a prompt, the server started with the environment given to it, plus a few system variables [O]. In trial 3 the agent saw the tool, but from a cached list: the server never started in that session, nor at the resume [O]. No tool call ever reached a server. So the discovery works; the way `ANVIL_SESSION` and its token would travel is **not proven**.
- The list must be sent again at each resume [R3]. Then a new token is possible, but the holder must have it.
- **To verify:** Vibe keeps the tool list in a cache and starts the server late. With the same server and a new token, nothing started within 8 s [O]. The trials refused the tool call, so which token the real call gets is not proven. A stale token would fail closed, as `identity_mismatch` [I].
- `vibe --help` shows no option for a per-session MCP server in headless mode [O], but the source accepts one through the variable `VIBE_MCP_SERVERS` [R, not run]. It is not an established advantage of ACP.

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
| Detached process | One per turn, with a live reader | None for Claude Code. For a headless `vibe -p`, one per turn, without a reader |
| Launch, resume, cancel, model | Written once | Written and tested per tool |
| Permissions | One mechanism, one mode table per provider | Flags per tool; no live request |
| Per-session MCP server | Native | Claude: yes. Vibe headless: by a variable, to be tested |
| Quota, effective model, list of states | Still per provider | Per provider |
| Format risk | A versioned schema, moving to v2 | Undocumented outputs |

Rewriting Claude Code on ACP costs more and gives less [I]. For a second provider, a direct `vibe -p` adapter is probably cheaper than an ACP client, if it passes the test below [I]. ACP becomes the cheaper one when a third provider is planned [I].

The rival for the second provider is headless `vibe -p` (`--session-id`, `--resume`, `--approval-policy`, `--enabled-tools`, `--output streaming`, `--max-price`) [O, help text only]. An Anvil launch never waits for a permission answer (`card::Mode` has no such variant), so the live request, ACP's main strength, has little use today.

**What would change this recommendation:**

- *Towards ACP everywhere:* a stable transport where the agent outlives its client; quota and status stable and served by the providers; a third provider planned; Anthropic serving ACP from `claude` itself with background sessions.
- *Towards direct adapters:* the experiment below passes; no third provider is planned.

## Trials

Mistral Vibe `vibe-acp` 3.2.7, protocol version 1, macOS, model `mistral-5-0-nano`, then `mistral-5-0-flash`. A throwaway repository with one dummy file, a reduced environment, an empty shared skills folder. **6 prompts used out of 8.** No quota or billing message was seen. The existing sign-in was used; no credential was read.

| # | Trial | Outcome |
|---|---|---|
| 0 | Handshake, session with an MCP stub, no prompt | Capabilities: load, list, resume, close, delete, fork; MCP over stdio and HTTP. Default mode `accept-edits`. Stub started with its own token; no tool call. `session/status` and `quota/status`: `-32601`. Unknown model: `-32602` with the list of valid ones. |
| 1 | Write, refused | File absent. Tool call `failed`, "denied by approval callback". |
| 2 | Write, meant to be accepted | Refused by the client's own mistake: the request had only an id. File absent. |
| 3 | MCP tool, refused | Permission asked. The tool came from the cached list; the stub did not start. Options included a permanent grant. Two internal tool searches ran without asking, in `ask` mode. |
| 4 | Cancellation during a turn | `cancelled` in 0.08 s. Then the process was killed (`SIGKILL`). |
| 5 | Resume in a new process, other model, write accepted | Session listed and resumed, mode `ask` kept, context used. File written, with other content than expected. |
| 6 | Client lost while a permission was pending | Agent exited in 0.81 s, code 0. File absent. In a third process `session/load` replayed 36 updates; the write was `failed`; mode and model kept. |
| 7 | MCP start, no prompt | Same server with a new token: no start in 8 s. New server name: started. The trial session was then deleted with `session/delete`. |

### Were the pilot's own servers or connectors attached?

- **MCP servers: none seen.** The only server named in the transcripts is the stub. The user configuration file has no `mcp_servers` entry (key names checked, values not read). Other configuration sources were not checked.
- **Connectors: possible, not ruled out.** They are on by default in Vibe, the file does not turn them off, and the trial client did not either. In trial 3 the model wrote "Available connector groups includes mcp_stub", which does not say it was the only one. The study should have turned them off.
- **Called: none.** The tool calls in the transcripts are four file writes, two internal tool searches and the refused stub call. One more entry, without a tool name, is Vibe's own "Model changed" marker.
- The same file holds one saved shell grant (`allowlist_extra`). No shell command was run in the trials.

### The deciding experiment: not run

Plan: `vibe -p` detached, the stub as the only MCP server through `VIBE_MCP_SERVERS` with token A, then `--resume` with token B. Pass: a `tools/call` under each token in the stub's log, and a first run that outlives its launcher. **No prompt was sent**, because a condition set beforehand failed when read in the source of Vibe 3.2.7 (`core/config/vibe_schema.py`, `core/config/schema.py`):

| Condition | Result [R] |
|---|---|
| The variable replaces the user's MCP servers | **No.** `mcp_servers` is merged by name (`WithUnionMerge`): the variable adds to the user's servers. |
| Connectors off | Possible: `enable_connectors` is replaced by the higher layer. |
| Saved grants unable to act | Not directly: `tools` is merged in depth, so a saved grant stays. `enabled_tools` is replaced, so allowing only the stub's tool should leave the shell out. |

To run it later: a dedicated `VIBE_HOME` in which the pilot signs in himself, or his agreement that a merge is acceptable because he has no MCP server of his own.

## Limits of the study

- One agent was tried, for a few seconds per turn. Claude, Codex and Gemini over ACP were read, not run.
- Not tried: a real limit, a session of several hours, two clients on one session, a detached process, headless `vibe -p`, an accepted MCP call, sub-agents, `SIGKILL` in the middle of a turn (the client loss of trial 6 closed the input instead).
- The Rust SDK was read, not compiled. No cost in days is given: nothing was measured.
- Vibe sends its own telemetry (its error output mentions pending Sentry events) [O]. What it contains was not examined. This matters for the data categories of [provider independence](provider-independence.md).
- The protocol and the adapters are released almost weekly. Check the versions again before any decision.

## What the pilot has to decide

1. **Need:** is a second provider wanted now, and is a third one planned? Without either, this lead stops here. ACP does not solve the limits BL-6 was opened for.
2. **The experiment:** sign in once in a dedicated `VIBE_HOME`, or accept the merge described above. Two short prompts then decide between the two adapters.
3. **Data:** which repositories may be sent to Mistral. None was in this study.
4. **Permissions:** confirm "refuse by default, never `allow_always`, never an approving mode, connectors off".

## Sources (read 2026-12-23)

- Specification repository `agentclientprotocol/agent-client-protocol`, commit `5ae7a2a` (schema v1.39.1, v2.0.0-beta.9), <https://github.com/agentclientprotocol/agent-client-protocol>: **[R1]** <https://agentclientprotocol.com/protocol/v1/transports>; **[R2]** <https://agentclientprotocol.com/protocol/v1/security>; **[R3]** <https://agentclientprotocol.com/protocol/v1/tool-calls> and <https://agentclientprotocol.com/protocol/v1/session-setup>; **[R4]** drafts <https://agentclientprotocol.com/rfds/streamable-http-websocket-transport>, <https://agentclientprotocol.com/rfds/session-status>, <https://agentclientprotocol.com/rfds/quotas-and-limits>; **[R7]** <https://agentclientprotocol.com/announcements/acp-v2-preview>.
- **[R5]** `claude-agent-acp` 0.119.2, commit `b97c001`, <https://github.com/agentclientprotocol/claude-agent-acp> (`README.md`, `src/index.ts`, `src/new-session-meta.ts`, `src/v1/acp-agent.ts`, `src/quota-status.ts`).
- **[R6]** `codex-acp` 2.17.0, commit `bcbec20`, <https://github.com/agentclientprotocol/codex-acp> (`src/index.ts`, `docs/account-quota.md`).
- **[R8]** <https://code.claude.com/docs/en/agent-sdk/overview>.
- Rust SDK 5.10.0, commit `151bff6`, <https://github.com/agentclientprotocol/rust-sdk>; crate dates from the crates.io API. Registry: <https://github.com/agentclientprotocol/registry>. `acpx`: <https://github.com/openclaw/acpx>.
- Mistral Vibe 3.2.7: the installed Python package (`vibe/acp/agent.py`, `utils.py`, `exceptions.py`, `vibe/core/agents/models.py`, `vibe/core/config/vibe_schema.py`, `schema.py`, `layers/environment.py`), <https://github.com/mistralai/mistral-vibe>.

## Independent challenge (2026-12-23)

By a reviewer who did not write the study. Read and search only: no agent was run. Marks: **[T]** seen in the trial transcripts, **[S]** read in the installed Vibe 3.2.7 source (paths under `vibe/`), **[W]** read on the web on 2026-12-23, **[I]** inferred. The text above is unchanged.

**Verdict.** "Claude Code stays direct" and "no ACP for every provider" stand. "ACP for the second provider, starting with a holder prototype" does not stand yet: the fact that rules out the cheaper rival is contradicted by Vibe's source, and the holder is specified larger than it needs to be.

### Findings

| # | Claim | Verdict | Evidence | Consequence |
|---|---|---|---|---|
| 1 | Headless `vibe -p` has no per-session MCP server; this "is what blocks it" | **Contradicted by the source; not run** | Only `--help` was read. Every config key can be set by a `VIBE_<KEY>` variable (`core/config/layers/environment.py`, prefix `VIBE_`, nested values parsed) and `mcp_servers` is such a key (`core/config/vibe_schema.py`) [S]. The [configuration reference](https://docs.mistral.ai/vibe/code/cli/configuration-reference) documents the variables and a server's `env` table, but not the list format [W]. Second way: a project `.vibe/config.toml` with `--trust` [S][W]. | The main argument for ACP over a direct adapter falls unless a run disproves this. |
| 2 | Anvil must own a holder process **per session** | **Too strong: per turn** | A new process resumed the session with its mode and context (`t2a.jsonl`, 2.49 s: `"currentModeId": "ask"`) [T]. Nothing has to live between turns. `Launcher::resume` already has that shape. | A per-turn process needs no socket for messages. Work an agent leaves running between turns would be lost [I]. |
| 3 | The holder is a cost of ACP, "not in the protocol" | **Half true** | Any tool without its own background mode needs a detached process, a lease, a log and a state file, `vibe -p` included. Claude Code is the exception (`--bg`, `agents --json`). What ACP adds is a live reader that must answer requests, and a way to reach it to cancel [I]. | Compare "detached command" with "detached command plus protocol client", not "nothing" with "holder". |
| 4 | The agent dies with its client [O] | **True, on narrower evidence** | Vibe only, idle on a pending permission, input closed. The code 0 and the 0.81 s were printed by the script and are in no kept file. The Claude adapter's source agrees: "Exit cleanly when the ACP connection closes" ([`src/index.ts`](https://raw.githubusercontent.com/agentclientprotocol/claude-agent-acp/main/src/index.ts), `main`) [W]. | Not shown during a running shell command, where children may survive. |
| 5 | After a `SIGKILL`, the turn in progress is lost and the write became `failed` [O] | **Two trials merged** | The `SIGKILL` came after the turn had ended (`t1.jsonl`, 11.25 s: `"stopReason": "cancelled"`). The failed write (`"client interrupt"`, `t2b.jsonl`) followed the closed input of trial 6 [T]. | A kill in the middle of a turn is untested. The study's Limits say so; the finding does not. |
| 6 | The MCP server works and "its tool was offered to the agent" [O] | **Not shown together** | `stub.log` has two starts, `tok-A` and `tok-E`, both without a prompt. In the session where the agent saw the tool (`tok-B`) the server never started, nor at the resume (`tok-C`). No `tools/call` ever reached a server [T]. The specification says a resume "reconnects to the requested MCP servers" before it answers ([session setup](https://agentclientprotocol.com/protocol/v1/session-setup)) [W]. | "Native" is proven for discovery only. The agent saw a cached tool list (kept 24 h, `core/tools/mcp/descriptor_cache.py` [S]). |
| 7 | Two processes on one session: no protection | **True of ACP v1, not of Vibe** | The specification is silent [W]. Vibe takes a file-lock lease per session (`core/session/session_lease.py`) and refuses with "This session is open in another Vibe window" (`acp/exceptions.py`) [S]. | One failure mode is covered by the tool, if a run confirms it. |
| 8 | Quota is absent from Vibe | **Too strong** | `quota/status` gives `-32601`, true [T]. But a `usage` command is in the list Vibe sent during the trials [T], and the [changelog](https://raw.githubusercontent.com/mistralai/mistral-vibe/main/CHANGELOG.md) says `/usage` shows plan usage and reset date in ACP editors (3.2.0), weekly limit in 3.2.8 [W]. | Text, not a contract, but a source for BL-6. |
| 9 | One transport, stdio | **Incomplete** | The same page says agents and clients "**MAY** implement additional custom transport mechanisms" ([transports](https://agentclientprotocol.com/protocol/v1/transports)). The remote transport proposal is Active since 2026-07-02, aimed at v1; no message replay ([RFD](https://agentclientprotocol.com/rfds/streamable-http-websocket-transport)) [W]. | The holder may become unnecessary. A reason to keep it small. |
| 10 | Permissions are advisory; quota and status are drafts; `session/list` has no state | **Confirmed** | [Security](https://agentclientprotocol.com/protocol/v1/security): "Permission requests are advisory". [Quota](https://agentclientprotocol.com/rfds/quotas-and-limits): "Initial draft" 2026-10-06, behind an unstable flag. [Status](https://agentclientprotocol.com/rfds/session-status): v1 has only `open` and `saved`. [List](https://agentclientprotocol.com/protocol/v1/session-list): no state field [W]. | No change. |
| 11 | Rust SDK 5.10.0, Apache-2.0, Rust 1.88, unstable majors | **Confirmed** | [crates.io](https://crates.io/api/v1/crates/agent-client-protocol): 1.0.0 on 2026-06-24, 5.0.0 on 2026-11-02, 5.10.0 on 2026-12-22 [W]. | Not taking the SDK now is right. |
| 12 | With the mode controlled, ACP does not widen the risk | **Not established** | See Security. | Add conditions to the next step. |

Also confirmed in the transcripts: default mode `accept-edits`; a permission request with only a `toolCallId`; two scopes under `allow_always`; cancellation in 0.09 s; model and mode kept after the process was lost.

### The cheapest holder, and what it adds

One detached process **per turn**, on the ST-37 pattern: start the agent, `session/new` or `session/resume`, set the mode and read it back, send one prompt, refuse every permission, write the updates to a `0600` log, exit with the turn. `SIGTERM` makes it send `session/cancel`. No socket, no daemon. For `vibe -p` the command is its own holder.

| Failure | Per-turn ACP holder | Detached `vibe -p` |
|---|---|---|
| Anvil restarted | Survives if it leads its own process group; found again by lease and state file | Same |
| Mac asleep | Both processes stop; the model call may fail on wake; `last_sign` looks old, so a false "silent" is possible | Same |
| Holder killed | The agent sees its input close and stops; the turn is lost. A free lease with no recorded end must read "lost", never "finished" | No separate holder to lose |
| Two clients | Vibe's session lease should refuse the second [S] | To check |
| Holder stops reading | The agent can block on a full pipe | None if output goes to a file |

All of this table is [I] except where marked.

### Security

- **An ACP agent can act without Anvil seeing it first.** The client declared no file or terminal capability, so Vibe did its own operations. In `ask` mode two internal searches ran with no request [T], and read-only shell commands such as `cat` and `git status` are allowed by default (`core/tools/builtins/bash.py` [S], [safety page](https://docs.mistral.ai/vibe/code/safety-approvals-permissions) [W]). Anvil sees these at most as updates.
- **The pilot's own Vibe setup joins the session.** The servers sent by the client are merged by name with those of the user's configuration (`WithUnionMerge`), and connectors are on by default [S]. There is no equivalent of `--strict-mcp-config` in the study. "Never `allow_always`" does not cover grants the pilot made earlier, which Vibe saves in `config.toml` [W].
- **What would confine it:** a dedicated `VIBE_HOME`, connectors off, an explicit tool list, and an operating-system sandbox around the whole process. ACP gives none of them. How sign-in works with a separate `VIBE_HOME` was not checked.
- **The proposed prototype exposes the pilot** if run as the trials were: with the real `HOME`, so the real configuration. Its token question must use the stub or an Anvil sandbox store, never the real store. The repository must be a throwaway: its content goes to Mistral.
- A token passed through `VIBE_MCP_SERVERS` sits in the agent's environment, where its shell may read it. The project file has a similar weakness. To weigh against ACP, which sends it on the input stream.

### What the study did not ask

- Does a direct adapter already cover the need? An Anvil launch does not answer live permissions, and Vibe documents that `-p` denies any call that needs one ([programmatic mode](https://docs.mistral.ai/vibe/code/cli/work-with-cli)) [W]. That is the wanted behaviour.
- Is a third provider planned? Without one, "the third costs little" has no value.
- Which part of BL-6 does this serve? Its trigger is a usage limit, and the study says ACP does not solve it.
- Is Vibe growing its own background host? Its source has an experimental shared server that can keep a session until its turn ends after the client leaves (`app_server/_shared_serving.py`), for interactive CLIs and "not active yet" [S]. Watch it; do not build on it.

**The one experiment to run first** (two short prompts, throwaway repository, dedicated `VIBE_HOME` if sign-in allows it): start `vibe -p` detached with the stub in `VIBE_MCP_SERVERS` and only the stub's tool allowed; then `--resume` with a new token. Pass: `stub.log` shows a `tools/call` under each token, and the first run survives the end of its launcher. If it passes, the direct adapter is the cheaper second provider. If it fails, run the same two steps through ACP before any holder work.

### Sentences to correct

1. "`vibe --help` shows no option for a per-session MCP server in headless mode. This is ACP's clearest advantage over a direct Vibe adapter." The first half is true, the second does not follow (1).
2. "The missing MCP option is what blocks it." Remove, or mark as to be tested (1). Same for "Vibe headless: no option seen" in the cost table.
3. "Anvil would have to own a small holder process per session" and decision 2, "one detached process per ACP session": per turn is enough (2).
4. "The turn in progress is lost: the pending write had become `failed` in the replay", placed after "After a `SIGKILL`": name trial 6 and the closed input (5).
5. "It was started with the environment given to it, and its tool was offered to the agent": two different sessions; the second used the cache (6).
6. "The specification defines one transport, stdio": add that custom transports are allowed (9).
7. "Quotas are the weakest point: a draft, absent from Vibe 3.2.7": the draft method is absent; a usage command exists (8).
8. "ACP neither closes nor widens it, if the mode is controlled": also depends on the user's configuration, connectors and saved grants (12).

### Recommendation of the reviewer

1. Keep Claude Code on its direct adapter; no ACP for every provider. Agreed.
2. Do not choose ACP for the second provider yet, and do not start the holder prototype.
3. Run the `vibe -p` experiment first. If it passes, write a direct Vibe adapter when a second provider is really wanted.
4. Choose ACP if it fails and ACP passes the same test, or if a third provider is planned; then one process per turn, no SDK.
5. In both cases: isolated configuration, connectors off, refusal by default, a throwaway repository.
