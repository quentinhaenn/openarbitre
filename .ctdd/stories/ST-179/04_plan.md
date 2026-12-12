# ST-179 plan

Red tests first (commit `ST-179: sheet, skeleton, red tests`), then a fresh coder makes them green without touching a test.

- T-1 `crates/cli/src/wiring/prs.rs`: `list_prs` decodes the snapshot body (`snapshot::read`, account = bound login); `prs.version` answers the three fields. Reuse `login_of`, `pr_value` (single row encoder), `arbitre_core::{encode, decode}`.
- T-2 `prs.refresh`: `snapshot::refresh` with `crate::serve::refresh::FLIGHTS`, `max_age_ms(|_| None)` (the pilot record is in module `arbitre`, out of reach of a module view), fetch = `forge.token` + `forge.list`, body = `encode` of `{viewer, truncated, prs}`; answer renames `version` to `snapshot_version` (the catalogue reserves `version`). `merge`: after the record, `snapshot::rewrite` marks the row `merged` and drops `blocker*`. `set_account` / `connect`: `snapshot::remove` when the login changes / at start. `snapshot::rewrite` new (version up when the body hash changes, `fetched_at` kept).
- T-3 `wiring/pulls.rs`: query template with the files count, `list_argv()` = 100, retry with 20 when the error says `timeout`; `parse_node` reads `files.nodes[].path` (take 100), `changedFiles`, `baseRefOid`; `paths_truncated = changed_files > files.len()`. `get_argv` keeps the light fragment.
