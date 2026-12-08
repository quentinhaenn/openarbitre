# ST-96 devil's advocate

Pilot decision 2026-12-08: `--permission-mode dontAsk` for setup sessions.

| # | Finding | Addressed in |
|---|---|---|
| 1 | The open question (does `--bg` honour `permissions.allow`) came last (T-3); a "no" voids the plan. | T-0 spike first; a "no" means stop and report. |
| 2 | An allow list alone still prompts for every non-listed call, which no UI can answer. | Setup sessions launch with `--permission-mode dontAsk`: unlisted tools are refused at once, never asked. Others unchanged. |
| 3 | `--permission-mode default` is not in the 2.1.339 choices. | T-0 records it: still accepted (hidden alias), so kept for other roles; moving to `manual` is a separate change. |
| 4 | Read/Grep/Glob in the list are redundant. | T-0: reads inside the working copy run under `dontAsk` with no rule; the list is the 6 `mcp__arbitre__` entries only, exact, no wildcard. |
| 5 | RG-96-2 trusted "the caller's input" for the role. | The role is checked at the single `write_files` call site, from the record. |
| 6 | Test (c) hard-coded the `arbitre` prefix. | Prefix built from the `mcpServers` key of the written `mcp.json`. |
| 7 | The prompt-token test misses a trailing `.` or underscore tool forms. | T-1 test trims a trailing `.` and also rejects `arbitre_`/`agents_` forms outside the allowed set. |
| 8 | Test (d) had no wrong case for missing rules; "no change" was loose. | Wrong case "setup settings missing the rules"; the non-setup file is byte-identical to the existing expectation. |
| 9 | Server gate not shown to still hold. | Existing `crates/cli/tests/agents_setup.rs::a_setup_session_reaches_the_allowed_actions_and_nothing_else` (non-ALLOWED gives `setup_forbidden`). |
| 10 | A repo's `.claude` could add rules. | `--restricted` ignores user/project/local settings files (managed and `--settings` still apply). |
| 11 | Residual: prompt injection from the scanned repo can drive memory read/search and `setup.submit` without a click. | Accepted: submissions are pilot-reviewed (stated in the PR). |
