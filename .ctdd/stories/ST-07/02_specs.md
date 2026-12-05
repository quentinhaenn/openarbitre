# Functional specifications: ST-07, The assistant acts through MCP

## Traceability
- Source: `01_story.md` (US-1 to US-5); frame `.ctdd/cadre/02_specs.md` RG-4.1, 4.6, 4.7, RG-5.4, RG-25.12, RG-21.10, RG-35.3, INV-10, 18, 19, 23, 159, CONFLICT-6, 26, 27, AMB-11; every "Arbitrages de Quentin" section (binding); `.ctdd/cadre/04_plan.md` v4.1 § ST-07; spikes S5 and S7.
- Codebase read at `0bc8d33`: `crates/core/src/{catalog,error,module,value}.rs`, `crates/cli/src/{main,modules,store,cli/mod}.rs`, `crates/cli/src/wiring/{arbitre,fake}.rs`, `crates/cli/tests/{conformance,support/}`, `docs/decisions/ST-01-dependencies.md`, `CONTRIBUTING.md`.
- Date: 2026-12-05. Status: DRAFT. Rule ids `RG-ST07-n.m` (n = US). Mutation: suspended this sprint; no rule depends on it.

## Decided inputs

| # | Decision | Rule |
|---|---|---|
| D-1 | Tool name = action name with `.` replaced by `_` (`fake-a_put`, `arbitre_module_list`). Reversible: no segment contains `_` (segments are `[a-z][a-z0-9]*(-[a-z0-9]+)*`). Recommendation of spike S5 Q3 (b); keeps parity derived from the catalogue. | 1.4 |
| D-2 | Tool calls are served one at a time by construction: the action runs synchronously inside the handler (the store port is driven by `block_on`), with no yield point between reading the request and writing the response. Spike S5 Q1 (a) is met with no lock; a test pins it. | 2.4 |
| D-3 | The result of a call is the result document of RG-ST03-2.1, unchanged: `structuredContent` = the document, one text content = its canonical JSON, `isError = !ok`. Same bytes as `--json`. | 2.1 |
| D-4 | Input errors are documents of category `usage` with the CLI's ids (`unknown_option`, `missing_option`, `invalid_value`), not protocol errors, so the assistant can correct itself. | 2.2 |
| D-5 | The foundation's "assistant" history entry is the `author` of the write (`Author::Assistant`), already stored by `ModuleStore`; no new journal and no new action. | 3.1 |
| D-6 | The server does not show or mark signals (they address the human's next command). | 5.6 |
| D-7 | The enabled state and the catalogue are read at every request (cheap, store opened per call as the CLI does per command). No list-changed notification (`listChanged = false`). | 1.2 |
| D-8 | `arbitre mcp` is recognised before the derived command tree is built (like the later `serve`): it is not an action, has no command path, and does not appear in `--help` of the derived CLI, so check 7 on the `cli` surface is unaffected. | 5.3 |
| D-9 | **Amended 2026-12-05 (Q-ST07-2 b):** no `rmcp`, no `tokio`; a hand-written JSON-RPC 2.0 loop over stdio on `serde_json`, which becomes a normal dependency of `arbitre` (already a workspace dependency: no new crate). Order of requests holds by construction (synchronous loop). | 5.1 |

## Glossary

| Term | Definition |
|---|---|
| tool | One MCP tool; one per exposed action. |
| tool name | The action name with `.` replaced by `_`. |
| exposed action | An action of the catalogue of the enabled modules plus the foundation, that is not `pilot_only`. |
| result document | The one JSON object of RG-ST03-2.1 (`format`, `ok`, `data` or `error`). |
| session identity | The non-empty `ARBITRE_SESSION` of the server process, stored as `Context.caller`. |
| server | The `arbitre mcp` process: one client, one identity, one store location. |

## SPEC-US-1: List the tools

**Ref**: US-1; [US-4 of the frame].

**RG-ST07-1.1: The list is the exposed actions** `@Property`
- **Ref AC**: [US-1/AC-1.1], [AC-1.3]
- **Expression**: `tools/list = { tool(a) | a ∈ catalog(enabled) ∧ ¬a.pilot_only }`; `tool(a)` = name (1.4), description = `a.summary`, input schema = `a.input_json_schema()` as is, `readOnlyHint = ¬a.mutating`.
- **State**: the enabled state of the store at the request. **Simulator**: the fake modules `fake-a`, `fake-b` and the test pilot-only actions.
- **Errors**: unreadable store → protocol error `internal` carrying the CLI's id and message in `data` (no tool can be known); absent store → foundation tools only.

**RG-ST07-1.2: Enabled state at each request** `@Property`
- **Ref AC**: [US-1/AC-1.2]; INV-23.
- **Expression**: a module enabled or disabled by another process is reflected at the next `tools/list` and at the next call; `listChanged = false`.

**RG-ST07-1.3: No pilot-only action is ever listed** `@Invariant`
- **Ref AC**: [US-1/AC-1.3]; INV-159.
- **Expression**: `∀ a, a.pilot_only → tool(a) ∉ tools/list` whatever the modules and the enabled state.

**RG-ST07-1.4: Tool name rule** `@Invariant`
- **Ref AC**: [US-1/AC-1.4]
- **Expression**: `name(a) = a.name with '.'→'_'`; injective on valid names; `unname(name(a)) = a.name`; length ≤ 64 (action names are ≤ 64 already) and only `[a-z0-9_-]`.
- **Errors**: a tool name that maps to no action of the build → protocol error `invalid_params` (unknown tool).

**RG-ST07-1.5: Parity** `@Property`
- **Ref AC**: [US-1/AC-1.1], [AC-1.5]; INV-10.
- **Expression**: with the `mcp` surface registered, check 7 holds: `CLI ⊆ MCP`, `MCP ∩ pilot_only = ∅`, same code and same document on the intersection, for every module and subset.

### Matrix: US-1

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 1 | List with all fake modules | Nominal | `tools/list` | all enabled | foundation + fake-a/b tools, no `*_approve` | 1.1, 1.3 |
| 2 | Module disabled | Nominal | `tools/list` | `fake-a` off | no `fake-a_*` tool | 1.2 |
| 3 | Enabled by CLI while running | Edge | `module enable` then `tools/list` | server up | tool appears, no restart | 1.2 |
| 4 | Absent store | Edge | `tools/list` | no file | foundation tools only | 1.1 |
| 5 | Unreadable store | Error | `tools/list` | garbage file | error with the CLI's id | 1.1 |
| 6 | Name round trip | Edge | every name | catalogue | `unname(name(a)) = a.name` | 1.4 |
| 7 | Unknown tool name | Error | `tools/call nope` | — | protocol error | 1.4 |

## SPEC-US-2: Call a tool

**Ref**: US-2; [RG-4.1], [RG-4.7].

**RG-ST07-2.1: Same document as the CLI** `@Property`
- **Ref AC**: [US-2/AC-2.1]; INV-10.
- **Expression**: for exposed `a` and conforming input `x`, `call(name(a), x)` yields `document(r)` where `r` is the result of the same dispatch as the CLI (`settle` included: output checked against its schema, `Usage` from an action turned into `internal_error`); `isError ⇔ ¬ok`; code (exit code) = `error.code`.
- **State**: the store. **Simulator**: fake modules, pinned clock (`ARBITRE_TEST_NOW`).

**RG-ST07-2.2: Input checked against the catalogue** `@Invariant`
- **Ref AC**: [US-2/AC-2.2]; INV-19; RG-4.7.
- **Expression**: arguments (a JSON object, absent = `{}`) are decoded to a `Value` (no null, no float); absent `Boolean` properties become `false` and absent `List` properties `[]` (as `cli::input`); then `conforms(a.input, v)`. Failure → `ActionError::usage` with id `unknown_option` (key not declared), `missing_option` (required key absent), `invalid_value` (wrong type, bounds, enum, date, null, float, non-object arguments); no store opened for writing, nothing written.
- **Errors**: arguments that are not an object → `invalid_value`.

**RG-ST07-2.3: One call never stops the server** `@Invariant`
- **Ref AC**: [US-2/AC-2.3]
- **Expression**: an action returning `Err`, a panic (document `tool_error` / `internal_error`, as the CLI's "crash"), or a store failure answers with a document and the next request is served.

**RG-ST07-2.4: Order of requests** `@Property`
- **Ref AC**: [US-2/AC-2.4]; spike S5 reservation 1.
- **Expression**: requests written without waiting are answered in order and each sees the previous one's writes.
- **Simulator**: pipelined requests on one pipe against a real store. (Q-ST07-2 b: guaranteed by the synchronous loop, no probe.)

**RG-ST07-2.5: Disabled and pilot-only by name** `@Property`
- **Ref AC**: [US-2/AC-2.5]; INV-23, INV-159; RG-25.12; ST-A1 (explicit call refused with the table's code).
- **Expression**: name of an action of a build module whose module is disabled → document `module_not_enabled` (code 4, CLI's message); name of a `pilot_only` action → document refusal `pilot_only` (`check_pilot(a, Assistant)`), nothing written; name unknown to the build → protocol error.

### Matrix: US-2

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 1 | Call a read-only action | Nominal | `{}` | enabled | document equals the CLI's | 2.1 |
| 2 | Add then list, pipelined | Nominal | two requests, no wait | enabled | list sees the add | 2.4 |
| 3 | Unknown field | Error | `{"zz":1}` | — | `usage` `unknown_option`, nothing written | 2.2 |
| 4 | Required field absent | Error | `{}` | — | `usage` `missing_option` | 2.2 |
| 5 | Wrong type, over bound, null, float | Error | `{"n":"x"}`… | — | `usage` `invalid_value` | 2.2 |
| 6 | Arguments absent, action needs none | Edge | no `arguments` | — | like the bare command; absent bool false | 2.2 |
| 7 | Action refuses | Error | valid | — | `ok=false`, `isError`, server up | 2.1, 2.3 |
| 8 | Action panics | Error | valid | test action | `internal_error`, server up | 2.3 |
| 9 | Disabled module | Error | valid | off | `module_not_enabled`, code 4 | 2.5 |
| 10 | Pilot-only by name | Error | valid | enabled | refusal `pilot_only`, nothing written | 2.5 |
| 11 | Unknown name | Error | — | — | protocol error | 1.4 |

## SPEC-US-3: Author "assistant"

**Ref**: US-3; [RG-4.6], [AMB-11].

**RG-ST07-3.1: Author of every write** `@Invariant`
- **Ref AC**: [US-3/AC-3.1], [AC-3.3]; INV-18.
- **Expression**: every dispatch from the server uses `Author::Assistant` (`ModuleStore` and the foundation `Env`); no input property reaches the author; the CLI keeps `Author::CliUser`.

**RG-ST07-3.2: Deletion and move are in the log, atomically** `@Property`
- **Ref AC**: [US-3/AC-3.2]; INV-18.
- **Expression**: for an action with `logged_as ∈ {delete, move}` called through MCP, the store holds in the same write batch the change and `author = Assistant` with the clock's date; a refused or failed call writes nothing.
- **Simulator**: `fake-a.delete` (`logged_as = delete`) on a real store, writes read back through the store.
- **[HYPOTHESIS]** "history entry" = the write's own author and stamp (D-5); a viewer is out of scope.

### Matrix: US-3

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 1 | Delete by MCP | Nominal | `fake-a_delete` | entry exists | write with author Assistant, same batch as the delete | 3.1, 3.2 |
| 2 | Same by CLI | Nominal | CLI | entry exists | author CliUser | 3.1 |
| 3 | Failed delete | Error | unknown key | — | nothing written | 3.2 |
| 4 | Foundation write by MCP | Edge | `arbitre_module_*` excluded; an item action | — | author Assistant | 3.1 |

## SPEC-US-4: Session identity

**Ref**: US-4; [RG-21.10], [RG-35.3].

**RG-ST07-4.1: Identity from the process environment** `@Property`
- **Ref AC**: [US-4/AC-4.1], [AC-4.2], [AC-4.3]
- **Expression**: `caller = ARBITRE_SESSION` read once at start (non-empty, UTF-8; else none), passed as `Context.caller` and `Env.caller`; no tool input, header or protocol field feeds it; the same `caller()` rule as the CLI (one function).
- **Simulator**: server started with `ARBITRE_SESSION=s1` and without; an action that echoes or stores the caller (`arbitre.test.*` or the `fake` module, see the plan).

**RG-ST07-4.2: Per-session configuration** `@Property`
- **Ref AC**: [US-4/AC-4.4]; spike S7 (5).
- **Expression**: two servers with two values on one store attribute their own calls; the contract is the process environment, so a client's per-server `env` entry works; verified by the test of two processes and by hand with Claude Code.

### Matrix: US-4

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 1 | Identity set | Nominal | call recording the caller | `ARBITRE_SESSION=s1` | records `s1` | 4.1 |
| 2 | No identity | Edge | same | unset | records none, not refused | 4.1 |
| 3 | Empty identity | Edge | same | `""` | none | 4.1 |
| 4 | Spoof via input | Error | `{"caller":"x"}` | — | `unknown_option` | 4.1, 2.2 |
| 5 | Two servers, two ids | Edge | one call each | one store | each records its own | 4.2 |

## SPEC-US-5: The server

**Ref**: US-5.

**RG-ST07-5.1: Transport and lifecycle** `@Property`
- **Ref AC**: [US-5/AC-5.1]
- **Expression**: `arbitre mcp [--store PATH]` speaks MCP (protocol 2025-06-18 or the SDK's negotiated version) on stdin/stdout; `initialize` returns `serverInfo.name = "arbitre"`, version = the crate's, capabilities `tools` only (`listChanged = false`); stdout carries protocol frames only; diagnostics go to stderr; EOF on stdin → exit 0. One thread, no `Send` bound on the store.
- **Errors**: any other argument → usage error, exit 2, nothing started.

**RG-ST07-5.2: Store location** `@Invariant`
- **Ref AC**: [US-5/AC-5.2]
- **Expression**: `--store`, `ARBITRE_STORE`, platform default, by `store::location`; an error is returned by each call (as the CLI), not at start.

**RG-ST07-5.3: Not an action** `@Invariant`
- **Ref AC**: [US-5/AC-5.3]
- **Expression**: `mcp` is a reserved module id and a command word outside the catalogue: no descriptor, absent from `tools/list` and from the derived CLI help.

**RG-ST07-5.4: Offline** `@Property`
- **Ref AC**: [US-5/AC-5.4]
- **Expression**: the server opens no socket; with the network observer in cut mode every call behaves as the CLI's (check 6 on the `mcp` surface is not required by the contract: checks 3 to 6 run on the CLI only).

**RG-ST07-5.5: Two clients** `@Property`
- **Ref AC**: [US-5/AC-5.5]
- **Expression**: a hand-written stdio client in the test (initialize, list, call) plus Claude Code by hand, plus one other client by hand at acceptance (plan Q-ST07-1).

**RG-ST07-5.6: Signals untouched** `@Invariant`
- **Ref AC**: [US-5/AC-5.6]
- **Expression**: `signals::show_and_mark` is never called by the server; an unread signal is still unread after any number of calls.

### Matrix: US-5

| # | Case | Type | Input | State | Expected | Rule |
|---|---|---|---|---|---|---|
| 1 | Start, initialize, close stdin | Nominal | frames | — | name `arbitre`, exit 0 | 5.1 |
| 2 | Stdout hygiene | Edge | any session | — | every stdout line parses as a JSON-RPC frame | 5.1 |
| 3 | `--store` and env | Nominal | both | — | flag wins | 5.2 |
| 4 | `arbitre mcp extra` | Error | — | — | exit 2 | 5.1 |
| 5 | `mcp` in help/list | Edge | `--help`, `tools/list` | — | absent | 5.3 |
| 6 | Unread signal | Edge | calls | signal deposited | still unread | 5.6 |
| 7 | Store unreadable | Error | any call | garbage | document with the CLI's error | 5.2 |

## Dependencies

| Dependency | Type | Description | Impact |
|---|---|---|---|
| ST-A1 PR 2 (merged) | Internal | `pilot_only`, `check_pilot`, `input_json_schema`, check 7 as `GUI \ pilot_only ⊆ CLI ⊆ MCP`, `Surface::pilot()` | Blocking, met |
| Spike S5 | Internal | fallback R-9 (synchronous loop) retained by Q-ST07-2 (b) | Met |
| `serde_json` | External, already in the workspace | normal dependency of `arbitre` (no amendment; note in `docs/decisions/ST-01-dependencies.md`) | Blocking |
| ST-33 (merged) | Internal | `Context.caller` consumer, gesture deposit becomes reachable | Non-blocking |

## Conflicts and ambiguities

| # | Rules | Description | Resolution |
|---|---|---|---|
| [CONFLICT-ST07-1] | RG-ST07-1.1 vs frame RG-4.1 | Frame says `catalogue(CLI) ⊆ catalogue(MCP)`; the foundation catalogue also holds actions the CLI shows under `arbitre.*`. | MCP lists the whole catalogue minus `pilot_only`, a superset of the CLI. |
| [CONFLICT-ST07-2] | RG-ST07-2.5 vs AC-1.3 | A pilot-only action is invisible yet answers by name. | Matches ST-A1: invisible in lists, refused (`pilot_only`) in an explicit call. |
| [AMBIGUITY-ST07-3] | RG-ST07-5.6 | Whether the assistant should see signals. | Not in V1 (D-6); recorded as a hypothesis. |
| [AMBIGUITY-ST07-4] | RG-ST07-3.2 | "History entry (date, assistant)" has no viewer yet. | The author and stamp of the write are the entry; a viewer is another story. |

## Candidate invariants

### @Invariant
- `INV-ST07-1`: no `pilot_only` action in `tools/list`, whatever the state (RG-ST07-1.3).
- `INV-ST07-2`: `unname(name(a)) = a.name` for every catalogue name (RG-ST07-1.4).
- `INV-ST07-3`: invalid input (unknown, missing, wrong type) → `usage` document, store unchanged (RG-ST07-2.2).
- `INV-ST07-4`: every write from the server has `author = Assistant`; no input reaches the author or the caller (RG-ST07-3.1, 4.1).
- `INV-ST07-5`: signals are untouched by the server (RG-ST07-5.6).
- `INV-ST07-6`: `mcp` is not a catalogue action (RG-ST07-5.3).

### @Property
- `PROP-ST07-1`: for every action, module subset and surface, same code and same document as the CLI (RG-ST07-1.5, 2.1); simulator: fake modules, pinned time.
- `PROP-ST07-2`: a module enabled or disabled elsewhere is reflected at the next list and call (RG-ST07-1.2).
- `PROP-ST07-3`: pipelined requests are served in order (RG-ST07-2.4); simulator: pipe, real store.
- `PROP-ST07-4`: deletion and move through MCP are in the log with author Assistant, atomically (RG-ST07-3.2).
- `PROP-ST07-5`: two servers, two identities (RG-ST07-4.2).
- `PROP-ST07-6`: a panic or refusal never stops the server (RG-ST07-2.3).
