# ST-96 plan: one PR, 3 tasks

## T-1 Setup vocabulary and prompt (Std: `crates/agents/src/setup.rs`)
Brief: RG-96-4, RG-96-5; AC-3, AC-4. Files: `crates/agents/src/setup.rs` only. Reuse: the `match` in `knowledge_of` (replace by a `KINDS` lookup), `prompt()`. Update the exact-text prompt test.
Tests: (a) every `(kind, class)` of `KINDS` is accepted by the parser and a kind outside it is dropped `kind_unknown`; (b) the prompt contains each kind of `KINDS`; (c) every `(arbitre|agents)\.[a-z.]+` token of the prompt is in `ALLOWED`, and the prompt does not contain `project.list`. Wrong cases: a kind removed from `KINDS`; `memory.project.list` in the prompt.

## T-2 Allow list (Std `setup.rs`, Full `agents_session.rs`)
Brief: RG-96-1..3, 6; AC-1, AC-2, AC-5. Files: `crates/agents/src/setup.rs` (`allow_rules`), `crates/cli/src/wiring/agents_session.rs` (`write_files` param; the launch path passes `allow_rules()` when `rec.role == setup::ROLE`, else `&[]`), `crates/cli/src/wiring/agents_limit_tests.rs` (existing call gets `&[]`). Reuse: `write_files`, `mcp::tools::tool_name`, `setup::{TOOLS, ALLOWED}`.
Tests: (a) `allow_rules()` equals the 9 literal strings; (b) cli: each rule equals `mcp__arbitre__` + `tool_name(a)` for `ALLOWED`; (c) `write_files` with the rules gives `permissions.allow` equal to them, with `&[]` the file equals the row-18 expectation (no `permissions`); (d) through the launch path with the fake launcher, a non-setup session's settings file has no `permissions` and a setup one has the 9 rules. Wrong cases: a wildcard; the allow list for all roles.

## T-3 Live check and docs
Brief: `crates/cli/tests/agents_setup_live.rs` (ignored, by hand): assert the session reaches `agents.setup.submit` with no permission left pending; put the measurement (does `--bg` honour the settings allow list) in the PR body, in `docs/decisions/` only if surprising. `docs/glossary.md`: one line under the setup session term. No contract file.

## Zones
`zones.toml`: Full = `crates/cli/src/wiring/agents_session.rs` (already Full by `scripts/full-paths.toml`); Std = `crates/agents/src/setup.rs`, `crates/cli/src/wiring/agents_limit_tests.rs`. The permissions part is Full: wrong case tried and said in the PR. No `ci-change` path touched.
