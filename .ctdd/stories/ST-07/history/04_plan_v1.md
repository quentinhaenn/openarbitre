# Implementation plan: ST-07, The assistant acts through MCP (v1)

## Traceability
- Inputs: `01_story.md` (US-1 to US-5), `02_specs.md` (RG-ST07-*, INV-ST07-*, PROP-ST07-*, D-1 to D-9), `03_archi.md`; frame `.ctdd/cadre/04_plan.md` v4.1 § ST-07 (voie F, M, arbitrage moyenne, 296 min), § Collisions, "Protocole d'integration"; spikes S5, S7.
- Mutation testing is **suspended this sprint** (`AGENTS.md`): no task runs it. A catch-up session runs `cargo mutants --copy-vcs=true --jobs 1` on `crates/cli/src/mcp/{tools,call}.rs` (Std); tests below assert exact values to make that cheap.

## Technical context
- **Codebase**: `arbitre` CLI (`main.rs`, `modules.rs`, `store.rs`, `wiring/`), `arbitre-core` frozen, conformance in `tests/support/`.
- **Stack**: Rust 2024; **new**: `rmcp` 3.8.0, `tokio` 1.54.1 (foundation amendment, see P-1); `serde_json` becomes a normal dependency of `arbitre`.
- **Patterns**: one dispatch shared by surfaces; catalogue-derived tools; `Surface` registry for conformance; result document built once.

## Decisions taken by this plan (within the specs' latitude)
- **P-1 Foundation amendment, stated explicitly.** `rmcp = "=3.8.0"` (`default-features = false`, features `server`, `transport-io`, `local` in the consumer) and `tokio = "1.54.1"` (`default-features = false`, `rt`, `macros`, `io-std` in the consumer) join `[workspace.dependencies]` and the table of `docs/decisions/ST-01-dependencies.md`; the story that first consumes them declares them (rule of 2026-11-05), so this is PR 2. Weight (S5): about 53 crates, clean debug build 7 s. The PR body says "foundation amendment".
- **P-2 Two PRs, merge in order (merge commits only).** PR 1: extract `dispatch` from `main.rs` (no behavior change, no dependency): shortens the window on `main.rs`. PR 2: the surface, the dependencies, the conformance registration, docs. Lane F runs PR 2 after ST-A1 PR 2 (merged) and rebases on ST-05 and ST-33 (merged) and ST-35/ST-36 if they land first.
- **P-3 No new crate.** `crates/cli/src/mcp/` only; `graph.py` is untouched (no `ci-change` PR).
- **P-4 Ordering probe first (R-1).** T-4 begins with a probe on the real `rmcp` build: two pipelined requests on one pipe must be answered in order and the second must see the first's write. Outcome decides: pass → rmcp as planned; fail → contingency P-5.
- **P-5 Contingency, pre-decided.** If `rmcp` cannot keep arrival order, `server.rs` becomes a synchronous line-delimited JSON-RPC loop on `serde_json` (`initialize`, `ping`, `tools/list`, `tools/call`, notifications ignored; about 120 lines, spike S5's fallback R-9). Then **no** new crate is added (no `rmcp`, no `tokio`), `tools.rs` and `call.rs` are unchanged, and the amendment shrinks to moving `serde_json` to a normal dependency. The decision is made once, at T-4, and written in the PR body.
- **P-6 `dispatch` signature.** `dispatch(action, input: Value, author, caller, modules, store, clock) -> Outcome` returns the `settle`d outcome. The CLI's `execute` keeps `check_pilot(CliUser)`, store opening, signals, then `dispatch`. The MCP path does `check_pilot(Assistant)`, opens the store per call (`store::open`; absent store: opened and created like the CLI's first write), then `dispatch`.
- **P-7 Not-enabled by name.** `action_of` searches the **full build catalogue** (`modules::catalog(&modules, |_| true)`) to recognise a disabled module's tool; the enabled catalogue decides whether to run it. Unknown to both → protocol error.
- **P-8 Test-only observation of the caller.** `arbitre.test.caller` (exists) proves RG-ST07-4.1; `arbitre.test.panic` proves 2.3; `fake-a.delete` proves 3.2; `arbitre.test.signal` plus `signals` proves 5.6.
- **P-9 Zones** (`zones.toml` below): `tools.rs`, `call.rs` Std; `server.rs`, `mod.rs` Gen; `crates/cli/src/main.rs` keeps its current zone (the judge rejects a lowered zone; read the zone on `main` first).
- **P-10 Error ids**: none new (the CLI's `unknown_option`, `missing_option`, `invalid_value`, `module_not_enabled`, `pilot_only`, `internal_error`).

## Pre-plan analysis

### Over-engineering detected
- `outputSchema` per tool: skipped. The document is one constant shape; clients get `structuredContent`. `ponytail:` add when a client needs typed outputs.
- A list-changed notification and a file watcher on the enabled state: skipped (D-7); the list is read at each request.
- A long-lived store handle or a lock for serialisation: skipped (D-2).
- A hand-rolled `Value`/JSON converter: skipped; `encode`/`decode` bridge through text.
- A `Mutex`/semaphore around calls (S5 Q1): not needed if P-4 passes; if rmcp reorders, P-5 replaces rmcp, a lock would not help.

### Under-engineering detected
- `rmcp` spawns one local task per request; ordering rests on the probe (R-1) and a pipelined test, not on a documented guarantee. Mitigated by P-4 and P-5.
- Check 7 compares only the document on minimal inputs, so effect parity (author difference aside) on richer inputs is proven only by sharing `dispatch` (P-6); T-5 adds a direct comparison on `fake-a` write actions.
- `tools/list` of a store that is unreadable: no tool can be known; the protocol error carries the CLI's id (RG-ST07-1.1).

### Risks identified
| # | Risk | Probability | Impact | Mitigation |
|---|---|---|---|---|
| R-1 | `rmcp` does not preserve arrival order of pipelined requests (S5 saw reversed responses) | Moyenne | RG-ST07-2.4 fails | P-4 probe first, P-5 pre-decided fallback |
| R-2 | `rmcp` 3.x major churn | Moyenne | migration every ~2 quarters | exact pin, only `get_info`/`list_tools`/`call_tool` used, SDK types only in `server.rs` |
| R-3 | `30-st01-graph.sh` or `cargo tree` flags a pulled crate (`chrono`, two `syn`) | Basse | red CI | `tokio`/`chrono` rules apply to the browser list only; run the graph check at T-2 |
| R-4 | A panic in an action unwinds into the SDK task | Basse | server dies | `catch_unwind` per call, test with `arbitre.test.panic` |
| R-5 | Collision on `crates/cli/Cargo.toml`, `main.rs`, `surfaces/mod.rs` with ST-35, ST-36, ST-41 | Haute | textual conflict | PR 1 small and early, one line each, rebase before merge, `Cargo.lock` from `main` |
| R-6 | Stdout polluted by a stray print | Basse | client breaks | acceptance test parses every stdout line; no `println!` in `mcp/` |
| R-7 | Hand-written client in tests and SDK disagree on framing | Basse | flaky | line-delimited JSON (the SDK's stdio framing), checked against Claude Code by hand |
| R-8 | `main.rs` zone lowered by the extraction | Basse | judge red | P-9 |

## Tasks

### T-1 (PR 1): Extract `dispatch` from `main.rs`
- **Zone**: existing (unchanged). **Refs**: RG-ST07-3.1, 4.1 (shared dispatch, one `caller()`); INV-ST07-4. **Depends**: none. **Effort**: S.
- **Description**: move the foundation-or-module dispatch and `settle` into `dispatch(...)` (P-6); `execute` calls it with `Author::CliUser`; `caller()` stays the one function (made `pub(crate)`).
- **Deliverable**: `crates/cli/src/main.rs`.
- **Completion**: `scripts/ci.sh` green with the CLI suite untouched; a unit test builds a `dispatch` call with `Author::Assistant` on a `SqliteStore` and reads the write's author (`Assistant`) and the caller through `arbitre.test.caller`. Wrong case tried: dispatch with the wrong author, test fails.

### T-2 (PR 2): Dependencies and the tool rules
- **Zone**: Supporting (Std). **Refs**: RG-ST07-1.1, 1.3, 1.4, 5.3; INV-ST07-1, 2, 6; D-1, D-9. **Depends**: T-1. **Effort**: S.
- **Description**: declare `rmcp`, `tokio` (P-1) in the root `Cargo.toml`, `docs/decisions/ST-01-dependencies.md` (row and "amendment ST-07" paragraph) and `crates/cli/Cargo.toml` (alphabetical; `serde_json` also under `[dependencies]`); `mcp/tools.rs`: `tool_name`, `action_name`, `listed`, `action_of` (P-7).
- **Deliverable**: manifests, decision doc, `crates/cli/src/mcp/tools.rs`, `mod mcp;` in `main.rs`.
- **Completion**: tests on the full build catalogue: for every action `action_name(tool_name(n)) == n`; tool names match `[a-z0-9_-]{1,64}`; no `pilot_only` action in `listed`; `mcp` is not an action name; literal cases (`fake-a.put` to `fake-a_put`, `arbitre.module.list` to `arbitre_module_list`). `scripts/ci.sh` graph check green. Wrong case tried: drop the `pilot_only` filter, test fails.

### T-3 (PR 2): Arguments and call
- **Zone**: Supporting (Std). **Refs**: RG-ST07-2.1, 2.2, 2.3, 2.5, 3.1, 4.1, 5.6; INV-ST07-3, 4, 5; PROP-ST07-6. **Depends**: T-2. **Effort**: M.
- **Description**: `mcp/call.rs`: `arguments` (decode through `encode`/`decode`, fill absent bool and list, `conforms`, error ids by cause); `call` (resolve the action, `module_not_enabled` for a disabled module's tool, `check_pilot(Assistant)`, open store, `dispatch(.., Assistant, caller ..)`, `catch_unwind`, wrap as `document`); never touches signals.
- **Deliverable**: `crates/cli/src/mcp/call.rs` with unit tests (feature `test-actions`).
- **Completion**: tests assert exact ids and documents: unknown key `unknown_option`, absent required `missing_option`, string for integer, over bound, null and float `invalid_value`, non-object `invalid_value`, nothing written on each; absent bool/list equal to the CLI input of the bare command; disabled module code 4; `pilot_only` refusal and nothing written; panic gives `internal_error`; an unread signal is still unread after calls. Wrong case tried: skip the defaults, the bare-command parity test fails.

### T-4 (PR 2): Server and entry point
- **Zone**: Generic (Gen). **Refs**: RG-ST07-1.2, 2.4, 5.1, 5.2, 5.3; PROP-ST07-2, 3. **Depends**: T-3. **Effort**: M.
- **Description**: first the **ordering probe** (P-4) as a test; then `mcp/server.rs` (`ServerHandler`: `get_info` name `arbitre`/crate version/tools only, `list_tools` from the current catalogue with `readOnlyHint`, `call_tool` to `call::call`, unknown tool to `invalid_params`) and `mcp/mod.rs` (`run(store_flag)`: current-thread runtime, `LocalSet`, stdio, exit 0 at EOF, diagnostics to stderr); `main.rs`: `first_word == "mcp"` before the catalogue, other arguments than `--store` give exit 2. If the probe fails, apply P-5 instead and record it.
- **Deliverable**: `crates/cli/src/mcp/{server,mod}.rs`, the hook in `main.rs`.
- **Completion**: `arbitre mcp --store X` answers `initialize` with name `arbitre`; EOF gives exit 0; `arbitre mcp extra` exits 2; `arbitre --help` and `tools/list` do not show `mcp`.

### T-5 (PR 2): Acceptance through the binary
- **Zone**: test. **Refs**: all of US-1 to US-5; PROP-ST07-1 to 6. **Depends**: T-4. **Effort**: M.
- **Description**: `crates/cli/tests/mcp.rs` (`required-features = ["test-actions"]` in the manifest) with a small stdio client (spawn, send frames, read lines, `serde_json` only): initialize and list (matrix US-1), enable/disable by CLI while the server runs, calls and error cases (matrix US-2), pipelined add then list in one write, delete by MCP read back with author `Assistant` in the same batch and the CLI's delete with `CliUser` (matrix US-3), identity with `ARBITRE_SESSION` set/empty/unset and two servers on one store (matrix US-4), stdout hygiene, EOF exit, `--store` and `ARBITRE_STORE`, unreadable store (matrix US-5).
- **Deliverable**: `crates/cli/tests/mcp.rs`, manifest `[[test]]`.
- **Completion**: all matrix rows have an asserting test; each asserts literal values (ids, codes, authors, names). Wrong case tried: serve calls out of order, the pipelined test fails.

### T-6 (PR 2): The `mcp` surface in conformance
- **Zone**: test support. **Refs**: RG-ST07-1.5, 2.1; PROP-ST07-1; INV-10. **Depends**: T-4. **Effort**: S.
- **Description**: `tests/support/surfaces/mcp.rs` implementing `Surface` (`name` "mcp", `pilot` false; `actions` = `tools/list` names mapped back with `action_name` rule: `_` to `.`; `call` = initialize, `tools/call`, `Called{code: doc.error.code or 0, doc}`) and one line in `all()`; no edit to `conformance.rs`.
- **Deliverable**: the file and the registry line.
- **Completion**: `conformance` green with two surfaces: check 1 and 2 on `mcp`, check 7 including `CLI ⊆ MCP`, no pilot-only action in the MCP list, same document on every action of every subset. Wrong case tried: list a `pilot_only` tool, check 7 fails.

### T-7 (PR 2): Docs and hand acceptance
- **Zone**: docs. **Refs**: US-4/AC-4.4, US-5/AC-5.5. **Depends**: T-5, T-6. **Effort**: S.
- **Description**: `CONTRIBUTING.md` glossary rows (tool name, `arbitre mcp`, author "assistant", caller by MCP); README section "Use from an assistant" with a `.mcp.json` example showing a per-session `env` of `ARBITRE_SESSION` (spike S7); `.ctdd/stories/ST-07/pr_body.md` (draft bodies of both PRs: trade-offs, foundation amendment, where in the code); the hand run with Claude Code recorded in the PR body, the second client per Q-ST07-1.
- **Completion**: `scripts/ci.sh` green; the PR body lists what was tried by hand.

## Execution order

```
PR 1: T-1
PR 2: T-2 -> T-3 -> T-4 -> T-5
                      \-> T-6 (after T-4) -> T-7
```
Estimate: PR 1 about 45 min, PR 2 about 250 min (the 296 min of the frame, divided as the calendar does).

## Invariants and properties mapped

| Item | Task(s) | Verification |
|---|---|---|
| INV-ST07-1 (no pilot-only listed) | T-2, T-5, T-6 | unit on `listed`; list over the binary; check 7 |
| INV-ST07-2 (name round trip) | T-2 | every catalogue name |
| INV-ST07-3 (invalid input, nothing written) | T-3, T-5 | exact ids, store unchanged |
| INV-ST07-4 (author, caller not from input) | T-1, T-3, T-5 | `Assistant` write read back; spoof refused |
| INV-ST07-5 (signals untouched) | T-3, T-5 | unread stays unread |
| INV-ST07-6 (`mcp` not an action) | T-2, T-4 | catalogue and help |
| PROP-ST07-1 (parity) | T-6 | conformance check 7 |
| PROP-ST07-2 (live enabled state) | T-4, T-5 | enable by CLI while server up |
| PROP-ST07-3 (order) | T-4, T-5 | pipelined add then list |
| PROP-ST07-4 (delete log) | T-5 | author and batch |
| PROP-ST07-5 (two identities) | T-5 | two processes |
| PROP-ST07-6 (panic) | T-3, T-5 | `arbitre.test.panic`, next call served |

## Zones (`zones.toml`, written by T-2)

```toml
# ST-07 zones: format in CONTRIBUTING.md. A file not listed gets Full.
Std = [
  "crates/cli/src/mcp/tools.rs",
  "crates/cli/src/mcp/call.rs",
]
Gen = [
  "crates/cli/src/mcp/server.rs",
  "crates/cli/src/mcp/mod.rs",
]
```

## Questions for Quentin

- **Q-ST07-1: second client at acceptance.** (a) MCP Inspector CLI (`npx @modelcontextprotocol/inspector --cli`), which you run once because the agent session cannot; (b) another assistant (Codex CLI, Gemini CLI, Cursor) by hand; (c) a client built on `rmcp` (weak: same SDK). Recommendation (a), plus the automated hand-written client in the test suite and Claude Code by hand.
- **Q-ST07-2: SDK or a short hand-written loop.** (a) `rmcp` + `tokio` as decided by S5 and the architecture (about 53 more crates, a major version about every two quarters); (b) a synchronous JSON-RPC loop of about 120 lines on `serde_json`, no new crate, order guaranteed by construction. Recommendation (a), with (b) pre-decided as the fallback if the ordering probe fails (P-4, P-5); say (b) now if you prefer fewer dependencies over SDK upgrades.
