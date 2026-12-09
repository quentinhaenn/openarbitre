# ST-120: plan

Tests first (`tests-first-coder.md`): the owner session writes the skeleton and the red tests of every task in one commit; one fresh coder makes the whole epic 3A green without touching a test. Checks: `cargo fmt --check`, clippy `-D warnings` and `cargo test -p arbitre-memory -p arbitre-cli` (and `-p arbitre-core` if touched). Blocked until ST-106 merges.

### T-1 `reach::allowed` on `Principal` (Full)
- Rules: RG-120-1, AC-1. Files: `crates/memory/src/reach.rs` (replace `Option<&Scope>`; update its unit tests), `crates/cli/src/wiring/arbitre_memory.rs` (`project_of`, the two calls at `:454-460`). Reuse: `Scope::global`, `ActionError::refusal("memory_scope_forbidden", ..)`.
- RED (in `reach.rs` tests, scopes A/employer, B/employer, A/personal, global:employer, global:personal):
  - `pilot_and_local_cli_reach_every_scope`: both principals, 5 scopes, Read and Write: all `Ok`.
  - `agent_session_writes_exactly_its_scope`: `AgentSession{id:"s1"}`, own `A/employer`: Write ok only on `A/employer` (the 4 others `memory_scope_forbidden`); Read ok on `A/employer` and `global:employer`, refused on `global:personal`, `B/employer`, `A/personal`.
  - `agent_session_without_own_scope_reads_nothing`: own `None`, each of the 5 scopes, Read and Write: all refused (replaces `unbound_caller_is_not_limited`, which is deleted).
  - `untrusted_client_is_refused_everything`: 5 scopes x 2 accesses: 10 refusals with id `memory_scope_forbidden`.

### T-2 Verified pilot in alerts (Full)
- Rules: RG-120-2, RG-120-3, AC-2. Files: `crates/memory/src/fresh.rs` (`alert`, `alert_edge`), `crates/memory/src/ops.rs` (`knowledge_alert` `:618`, `edge_alert` `:634`). Reuse: `confirmed()`'s `(author, verified)` pair shape.
- RED (`fresh.rs` tests):
  - `unverified_user_attestation_never_triggers_an_alert`: trace `{withdrawn:true, by:"s1", verified:false, at:5}`, attestations `[("user", false)]` -> `None`.
  - `verified_user_attestation_and_session_withdrawal_alert`: same trace, `[("user", true)]` -> `Some(UserKnowledgeWithdrawn)`; with `corrected=true` -> `Some(UserKnowledgeCorrected)`.
  - `an_unverified_user_withdrawal_is_a_session_act`: trace `{by:"user", verified:false}`, `[("user", true)]` -> `Some(UserKnowledgeWithdrawn)` (the impersonation case).
  - `the_verified_pilot_withdrawal_never_alerts`: trace `{by:"user", verified:true}`, `[("user", true)]` -> `None`.
  - `edge_alert_same_four_cases`: `alert_edge(Some(("s1", false)), ("user", true))` -> `Some(UserEdgeRetired)`; `Some(("user", false))` + `("user", true)` -> `Some(..)`; `Some(("user", true))` + `("user", true)` -> `None`; `Some(("s1", false))` + `("user", false)` -> `None`.

### T-3 `verified` on `Trace` and the retire event (Full)
- Rules: AC-4. Files: `crates/memory/src/record.rs` (`Trace`, `Out::trace`, `Out::retire_edge`, `MemEdge.retired_verified`, decoders), `ops.rs` (`withdraw`, `withdraw_edge`, `correct` pass it). Reuse: the `put`/`put_text` writers and `Fields::val` decoders.
- RED (`crates/memory/tests/ops.rs`):
  - `withdraw_stores_who_and_whether_verified`: withdraw as `("s1", verified=false)` then read: trace `by == "s1"`, `verified == false`; withdraw as `("user", true)`: `verified == true`.
  - `legacy_trace_without_verified_reads_by_user_as_verified`: write the record fields by hand without `verified`, `by:"user"` -> `verified == true`; `by:"s1"` -> `false`.
  - `retire_edge_stores_verified`: same two cases on `MemEdge`.

### T-4 One identity function, reserved ids (Std)
- Rules: RG-120-4, AC-3, INV-120-1. Files: `crates/cli/src/wiring/arbitre_memory.rs` (`identity` `:354`, `who` `:363`, `attestation` `:542`); tests in the same file's `mod tests` (existing `a_session_is_verified_only_when_proven_the_pilot_interface_is_user_and_verified` is rewritten on `Principal`). Reuse: ST-106 `Principal::{is_pilot, session, author}`.
- RED:
  - `pilot_is_user_verified_nobody_else_is`: `identity(Pilot, false)` -> `("user", true)`; `identity(LocalCli, false)` -> `("cli", false)`; `identity(AgentSession{id:"s1"}, true)` -> `("s1", true)`; `identity(AgentSession{id:"s1"}, false)` -> `("s1", false)`.
  - `an_agent_cannot_take_a_reserved_id`: ids `user`, `cli`, `assistant` -> `Err` id `identity_reserved`.
  - `untrusted_client_cannot_assert`: `assert_action` as `UntrustedClient` -> id `memory_scope_forbidden`, store unchanged.
  - `agent_named_user_withdrawing_still_alerts_the_pilot` (end to end through actions): pilot asserts (verified `user`); `AgentSession{id:"s9"}` withdraws; `memory.search states:["alerted"]` lists the note with `alert: "user_knowledge_withdrawn"`.

Epic 3A coder receives: stories ST-120, ST-121, ST-122 as one batch: the red-test commit, the skeletons, and this plan's briefs; it reads only the skeletons and tests. Order for it: ST-120, ST-121, ST-122.
