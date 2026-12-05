# Requirements: ST-07, The assistant acts through MCP

Sources: `.ctdd/cadre/04_plan.md` v4.1 § ST-07 ("v3, modifiée") and the v3 entry it amends (`.ctdd/cadre/history/04_plan_v3.md`); `01_story.md` and `02_specs.md` of the frame (US-4 and RG-4.1, 4.6, 4.7, RG-25.12, RG-21.10, RG-35.3, CONFLICT-26 and 27, AMB-11, every "Arbitrages de Quentin" section); spike S5 (`.ctdd/spikes/S5.md`) and S7 (`.ctdd/spikes/S7.md`); merged foundation (ST-03 catalogue and derived CLI, ST-A1 PR 2 `pilot_only` and parity rule, ST-33 deposit). Written in English as of ST-02.

## Context

The pilot works with AI assistants (Claude Code first, any MCP client in principle) that must act on the same data and with the same actions as the command line, without a second, divergent implementation. Today an assistant has to shell out to the command line, which gives it no typed tools, no identity of its own in the history and no clean way to know which session it is. This story gives the assistant a tool server derived from the action catalogue, so that every module added later is reachable by the assistant with no extra work, while the actions only the pilot may perform are never offered to it.

## Target users

- **The assistant** (an AI agent in a client such as Claude Code): lists tools, calls them, gets the same results and refusals as the command line, as a typed document.
- **The pilot** (Quentin, solo developer): sees in the history that a deletion or move came from the assistant, and is sure the assistant cannot authorize, approve or decide for them.
- **A module author** (later stories): adds a module and gets its MCP tools, with no MCP code.

## User Stories

### US-1 : List the tools of the enabled modules
**As** an assistant, **I want** a list of tools that mirrors what the command line offers, **so that** I can do whatever the pilot can do by command line, and nothing that is the pilot's alone.

**Acceptance Criteria:**
- [ ] AC-1.1 : Every action the command line offers (foundation actions and enabled modules) is a tool, with its one-line summary and the input described in the catalogue.
- [ ] AC-1.2 : A module that is not enabled on this device offers no tool; enabling it makes its tools appear at the next listing, with no restart.
- [ ] AC-1.3 : No action reserved to the pilot (authorize, approve, declare done, choose, settings, and any other `pilot_only` action) is ever listed.
- [ ] AC-1.4 : A tool name is stable and survives the renaming some clients apply to dots (one fixed rule, derived from the action name, reversible).
- [ ] AC-1.5 : A new module of the build is covered by the generic conformance test with no edit to that test (registration of one surface file and one line).

**Cases:**
- Nominal: with `plan` enabled and `diff` disabled, the list holds the foundation tools and the `plan` tools only.
- Edge: a module enabled by the command line while the server runs is listed at the next request.

### US-2 : Act with the same result as the command line
**As** an assistant, **I want** to call a tool with a JSON input and get the same result document as the command line's JSON mode, **so that** I can rely on one contract.

**Acceptance Criteria:**
- [ ] AC-2.1 : A call returns the same result document (format, ok, data or error with category, code, id, message) as the equivalent command with `--json`; a failure is flagged as an error to the client.
- [ ] AC-2.2 : An input that does not fit the catalogue schema (unknown field, missing required field, wrong type, out of bounds) is refused with the command line's error ids, and nothing is written.
- [ ] AC-2.3 : An action that fails, refuses, or crashes returns a document; the server stays up for the next call.
- [ ] AC-2.4 : Two calls sent one after the other without waiting are applied in the order sent: a read sent right after a write sees it.
- [ ] AC-2.5 : Calling a disabled module's tool, or a pilot-only action, by name is refused with a document naming the reason (`module_not_enabled`, `pilot_only`); a name unknown to the build is a protocol error.

**Cases:**
- Nominal: the assistant adds an entry on a test module, then lists, and sees it.
- Edge: no input given to an action with no required field behaves like the bare command (absent flags are false, absent lists are empty).

### US-3 : The history says "assistant"
**As** the pilot, **I want** every write made through the tool server to be recorded with the author "assistant", **so that** I can tell what the assistant deleted or moved.

**Acceptance Criteria:**
- [ ] AC-3.1 : Any write made through a tool carries the author "assistant" and its date; the same action by command line carries the user's.
- [ ] AC-3.2 : A deletion or a move by the assistant is recorded in the same transaction as the change itself (all or nothing), proven on the test module.
- [ ] AC-3.3 : No tool can set or change the author.

**Edge cases:** an action that fails writes nothing, so no history entry exists for it.

### US-4 : The assistant knows which session it is
**As** a session of an assistant, **I want** the server to carry my session identity, **so that** what I deposit or ask is attributed to me and what is answered to me reaches me only.

**Acceptance Criteria:**
- [ ] AC-4.1 : The session identity is read from the `ARBITRE_SESSION` variable of the server process, exactly as the command line reads it; empty or absent means no identity.
- [ ] AC-4.2 : With the variable set, an action that records its caller (for example a gesture deposit) records that value; without it, the deposit is accepted as "unverified depositor", never refused for that reason.
- [ ] AC-4.3 : The identity cannot be passed, changed or spoofed through a tool input.
- [ ] AC-4.4 : A client configuration can give each session its own value (per-session MCP configuration with an `env` entry, verified by spike S7).

**Edge cases:** two servers started with two different identities on one store each attribute their own calls.

### US-5 : Start and run the server
**As** the pilot, **I want** `arbitre mcp` to be a plain command a client can launch, **so that** any MCP client can use the same store as the command line.

**Acceptance Criteria:**
- [ ] AC-5.1 : `arbitre mcp` serves over standard input and output until the client closes it, then exits successfully; nothing but protocol messages is written to standard output.
- [ ] AC-5.2 : The store location follows the same rule as the command line (flag, environment variable, platform default).
- [ ] AC-5.3 : `arbitre mcp` is not itself an action: it is absent from the tool list and from the command line's action help, and a client cannot start another server through a tool.
- [ ] AC-5.4 : With no network, the server works the same (tools needing a network declare it and fail as on the command line).
- [ ] AC-5.5 : Accepted by hand with two different MCP clients (Claude Code and one other).
- [ ] AC-5.6 : Signals left for the pilot's next command are neither shown nor marked read by the server.

**Edge cases:** a store that does not exist yet lists the foundation tools only; an unreadable store answers every call with the command line's error.

## Business rules (global)

- The assistant may do everything the command line can; it may never do what only the pilot may (RG-25.12; `GUI \ pilot_only ⊆ CLI ⊆ MCP`).
- One implementation per action: the server and the command line run the same action, differing only in author and identity.
- A module disabled on this device is invisible and refused, as everywhere else.
- Free-form identity is advisory in V1 (RG-21.10, "unverified depositor"); this story does not verify sessions.

## Out of scope

- Authorizing, approving, declaring done, choosing an option, changing settings: the pilot's interface only (ST-35 and later).
- Verifying that a session identity is real (ST-38a); launching sessions and writing the per-session configuration (ST-38a, spike S7).
- A remote or network MCP transport (standard input and output only).
- A viewer of the assistant's history (the entries are written; display belongs to the history features).
- The memory tools (ST-41) and gesture deposit actions (ST-33): they join through the catalogue, with no MCP code.
- Push notifications of tool-list changes to a running client.

## Hypotheses

- [HYPOTHESIS] The deletion and move journal is the author field of the writes themselves ("assistant", date), as the foundation already stores it; no separate journal.
- [HYPOTHESIS] One tool name rule `.` to `_` (spike S5 Q3 recommendation) is acceptable.
- [HYPOTHESIS] Signals are for the human's command line and are not delivered through the server.

## Open questions

- See `04_plan.md` § "Questions for Quentin" (second client at acceptance).
