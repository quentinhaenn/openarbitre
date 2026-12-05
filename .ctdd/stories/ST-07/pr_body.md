## ST-07: the assistant acts through MCP (`arbitre mcp`)

What: `arbitre mcp` serves the catalogue over MCP on stdio: `initialize`, `notifications/initialized`, `tools/list`, `tools/call`, `ping`, JSON-RPC errors. Tools are the non-pilot-only actions, named with `.` as `_`; results are the CLI's `--json` document (`structuredContent` and text, `isError` on failure). Writes are authored `assistant`; the caller is `ARBITRE_SESSION`; signals are untouched.

Trade-offs (see `.ctdd/stories/ST-07/04_plan.md`, v3 note):
- **No `rmcp`, no `tokio`** (Q-ST07-2 b): a synchronous loop on `serde_json` in `crates/cli/src/mcp/server.rs` (about 110 lines); order of responses holds by construction. No foundation amendment: `serde_json` only moves to a normal dependency of `arbitre`.
- Reuses `call::call` from ST-35 (T-1 cherry-picked; merge ST-35 PR 1 first, this branch then rebases cleanly on it).
- The store is opened per call, like one CLI command; `tools/list` never creates it.
- Order of refusals as the CLI: unknown name (protocol error), `module_not_enabled`, `pilot_only`, arguments.
- `module enable|disable` stay exposed to the assistant (Q-ST07-3 a).

Tests: 16 acceptance tests (`crates/cli/tests/mcp.rs`), unit tests in `mcp/{tools,call}.rs`, conformance with the `mcp` surface (check 7). Wrong case tried: author `CliUser` instead of `Assistant` fails the author test. Mutation suspended this sprint; files to mutate at catch-up: `crates/cli/src/mcp/tools.rs`, `crates/cli/src/mcp/call.rs`.

Hand checks to do (not run by the agent): Claude Code and MCP Inspector, commands in the PR comment / hand-over note.
