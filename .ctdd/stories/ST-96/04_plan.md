# ST-96 plan: one PR, 4 tasks

## T-0 Spike (5 minutes, by hand)
`claude --bg` with a `--settings` file holding `permissions.allow` for one `mcp__arbitre__...` tool and `--permission-mode dontAsk`: the tool runs with no prompt, a non-allowed one is refused at once. Also `claude --help` choices and whether `default` is still accepted; reads of files inside the working copy under `dontAsk`. Result in `03_architecture.md`; a "no" stops the story.

## T-1 Setup vocabulary and prompt (Std: `crates/agents/src/setup.rs`)
Brief: RG-96-4, RG-96-5; AC-3, AC-4. Files: `crates/agents/src/setup.rs` only. Reuse: the `match` in `knowledge_of` (replace by a `KINDS` lookup), `prompt()`. Update the exact-text prompt test.
Tests: (a) every `(kind, class)` of `KINDS` is accepted by the parser and a kind outside it is dropped `kind_unknown`; (b) the prompt contains each kind of `KINDS`; (c) every `(arbitre|agents)[._][a-z._]+` token of the prompt, with a trailing `.` trimmed and underscore forms normalised, is in `ALLOWED`, and the prompt does not contain `project.list`. Wrong cases: a kind removed from `KINDS`; `memory.project.list` in the prompt.

## T-2 Allow list and `dontAsk` (Std `setup.rs`, Full `agents_session.rs`, Std `claude_code.rs`)
Brief: RG-96-1..3, 6; AC-1, AC-2, AC-5. Files: `crates/agents/src/setup.rs` (`allow_rules`), `crates/cli/src/wiring/agents_session.rs` (`write_files` param; the single call site passes `allow_rules()` when `rec.role == setup::ROLE`, else `&[]`), `crates/agents/src/adapters/claude_code.rs` (`launch_args`: `dontAsk` when `spec.tools.is_some()`, else `default`), `crates/cli/src/wiring/agents_limit_tests.rs` (existing call gets `&[]`). Reuse: `write_files`, `mcp::tools::tool_name`, `setup::ALLOWED`.
Tests: (a) `allow_rules()` equals the 6 literal strings; (b) cli: each rule equals `mcp__<mcpServers key of mcp.json>__` + `tool_name(a)` for `ALLOWED`; (c) `write_files` with the rules gives `permissions.allow` equal to them, with `&[]` the file is byte-identical to the row-18 expectation; (d) through the launch path with the fake launcher, a non-setup session's settings file has no `permissions` and a setup one has the 6 rules; (e) `launch_args`: `dontAsk` with tools, `default` without. Wrong cases: a wildcard; the allow list for all roles; setup settings missing the rules. Server gate: existing `crates/cli/tests/agents_setup.rs::a_setup_session_reaches_the_allowed_actions_and_nothing_else` (`setup_forbidden`).

## T-3 Live check and docs
Brief: `crates/cli/tests/agents_setup_live.rs` (ignored, by hand): assert the session reaches `agents.setup.submit` with no permission left pending; the T-0 measurement goes in the PR body. `docs/glossary.md`: one line under the setup session term. No contract file.

## Zones
`zones.toml`: Full = `crates/cli/src/wiring/agents_session.rs` (already Full by `scripts/full-paths.toml`); Std = `crates/agents/src/setup.rs`, `crates/agents/src/adapters/claude_code.rs`, `crates/cli/src/wiring/agents_limit_tests.rs`. The permissions part is Full: wrong case tried and said in the PR. No `ci-change` path touched.
