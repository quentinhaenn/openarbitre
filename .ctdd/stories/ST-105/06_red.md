# ST-105: skeleton and red tests

Skeleton: `Principal` (stub accessors), `check_principal` (stub), `principal_of` (wrong on purpose), `principal` field added next to `caller` on `Context` and `Env` with every literal filled. Deviations from the plan, and why: see `07_coder_brief.md` and the end of this file.

## Red (14 tests, each seen failing)
| Test | Where | Why it fails |
| --- | --- | --- |
| `principal_author_mapping` | `core/tests/module.rs` | `author()` is `todo!()` |
| `principal_session_only_for_agent_with_one` | same | `session()` is `todo!()` |
| `principal_is_pilot_for_pilot_only` | same | `is_pilot()` is `todo!()` |
| `check_pilot_admits_pilot_only` | same | `check_principal` is `todo!()` |
| `untrusted_client_refused_every_write` | same | `check_principal` is `todo!()` |
| `principal_of_maps_surfaces` | `cli/src/call_tests.rs` | stub returns `Pilot`; `(CliUser, None)` gives `Pilot`, wanted `LocalCli` |
| `clear_shown_skips_agent_with_session` | `plan/tests/plan.rs` | reader still uses `caller`: `Pilot` with stale caller does not clear |
| `plan_show_consumes_announcement_unless_session` | same | `Pilot` does not consume the announcement (reads `caller`) |
| `project_edit_refused_for_session_or_assistant` | same | `UiUser`/`Pilot` refused `pilot_only` because `caller` is set |
| `pilot_requires_no_session_and_non_assistant` | `plan/tests/calendarsync.rs` | `Pilot` does not see `operations` (reads `caller`) |
| `by_is_pilot_or_session` | `inbox/tests/inbox.rs` | `proposal_by` is `"stale"` (the caller), wanted `"pilot"` |
| `end_names_pilot_without_session` | `cli/src/wiring/agents_end_tests.rs` | `by` is `"stale"`, wanted `"pilot"` |
| `end_names_session` | same | `by` is `"pilot"`, wanted `"s1"` |

New tests set the legacy `caller` to the opposite of `principal` on purpose, so only a reader of `principal` passes.

## Green today (pins, cannot be red against the current code)
- `cli/tests/pilot_only.rs`: `cli_without_session_is_refused_pilot_only`, `cli_with_session_is_refused_pilot_only` (the CLI already refuses `CliUser`).
- `cli/tests/mcp.rs`: `mcp_without_session_is_refused_pilot_only`, `mcp_with_session_is_refused_pilot_only`.
- `cli/tests/memory.rs`: `local_cli_is_unbounded_in_memory` (project `other`, environment `personal`).
They fail if the coder wires `principal_of` wrongly (wrong case to try: `principal_of` returning `Pilot` without a session).

## Deviations from `04_plan.md`
- `check_pilot` keeps its `Author` signature (about 30 callers, most in test modules); the new `check_principal(action, &Principal)` is what the surfaces call.
- The `cli` crate is a binary: `principal_of` is tested in `cli/src/call_tests.rs`, not `cli/tests/principal.rs`; the `end_names_*` tests are in `agents_end_tests.rs` (in-process, where a Context can be built), not `tests/agents_session.rs`.
- T-3 is split: the skeleton adds `principal` next to `caller` (all literals); the coder deletes `caller` and its `caller:` lines, the only edit allowed in test files.
