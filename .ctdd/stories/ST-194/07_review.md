# ST-194 — Review

Coder's diff: `session.rs` (`ended_without_return`), `agents_session.rs` (`returned_ids`, the list reads sessions before rows; `cargo fmt` re-indented the row chain). No test file touched by the coder. One test fixed by the story session: the report test passed `point` as a string while `agents.report` takes a list, so nothing was written; it now sends a list.

- AC-1..AC-3: `Inactive`, not confined, not an orchestrator, nothing returned → `ended without returning`.
- AC-2 "returned": own `submitted` entry; a gesture deposited by the session; a report point of its work item (work-item level, `ponytail:`: report points carry no session).
- AC-4: derived at list time, clears by itself.
- AC-5: Sessions cards print `s.alert`; Story cards show work-item alerts, not session ones (unchanged).
- Wrong cases tried: dropping the report clause fails the report test; dropping the gesture clause fails the gesture test.
- Cost: `returned_ids` reads all gesture records and loads one work item per listed session on each list call; fine at today's sizes, watch it if the list slows.

Checks: `cargo fmt --check`, `cargo clippy -p anvil -p anvil-agents --all-targets --all-features -D warnings`, `cargo test -q -p anvil -p anvil-agents --all-features`: green.
