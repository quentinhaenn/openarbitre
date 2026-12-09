# ST-138: plan

Full cycle (launch authorization). Owner writes skeleton and red tests; one fresh coder; devil's advocate on this plan.

## T-1 Quota mode
- Rules: RG-138-1, RG-138-2, RG-138-3
- Files: `crates/agents/src/router.rs` (`Mode`, `mode`, `Initiator`, `gate`), tests
- Reuse: `limit::Gauge`, `limit::gauge`, `limit::THETA` is 80 and stays the alert threshold, untouched.
- Red tests:
  - `below_75_is_normal`: `mode(Some(74.99), None) == Normal`.
  - `75_is_economy_and_90_is_reserve`: `mode(Some(75.0),None) == Economy`, `mode(Some(89.99),None) == Economy`, `mode(Some(90.0),None) == Reserve`.
  - `the_larger_window_decides`: `mode(Some(10.0), Some(91.0)) == Reserve`.
  - `no_reading_is_normal`: `mode(None, None) == Normal`.
  - `economy_defers_background_and_allows_the_pilot`: `gate(Economy, Background, "setup") == Err("quota_economy")`, `gate(Economy, Pilot, "setup") == Ok`.
  - `reserve_refuses_everything_but_the_pilot`: `gate(Reserve, Background, "codeur") == Err("quota_reserved")`, `gate(Reserve, Pilot, "codeur") == Ok`.
  - `economy_lowers_a_closed_codeur_to_tier_one`: task `codeur, skeleton, Std, files:4, fan_in:Some(2)` in Economy gives `One`; the same with `zone:Full` gives `Three`.

## T-2 Escalation by round
- Rules: RG-138-4
- Files: `crates/agents/src/machine.rs` (`Launch` gains `failures: u32 = phase.round`), tests
- Reuse: `next_launch` already computes `round = phase.round + 1`.
- Red tests: `a_first_launch_has_zero_failures`; `a_fix_round_has_one_failure` (using the `after_sheet` and `back-code` fixtures of the machine tests, `l.failures == 0` then `1`); `a_second_send_back_has_two_failures`.

## T-3 Launch wiring
- Rules: RG-138-5, RG-138-2, RG-138-3
- Files: `crates/cli/src/wiring/agents_session.rs` (`launch_of`, ~l.803), `crates/cli/src/wiring/agents_chantier.rs` (initiator), `crates/cli/src/wiring/agents_session_tests.rs` or the existing agents tests
- Reuse: `super::role::declaration`, `assigned`, `effort_of` (the pin path is unchanged).
- Red tests (simulated launcher, `launched()` returns the spec):
  - `a_closed_codeur_launches_haiku_low`: spec `model == "haiku"`, `effort == "low"`.
  - `the_same_item_sent_back_launches_sonnet_medium`.
  - `a_declared_role_is_a_pin`: `agents.role.set codeur opus high` then Tier 1 task launches `opus`/`high`, session `source == "role"`.
  - `a_router_launch_stores_source_router`.
  - `at_92_percent_a_background_launch_is_refused_quota_reserved_and_a_pilot_validation_launches`.
  - `a_missing_usage_reading_does_not_throttle`.

## T-4 Tier settings
- Rules: RG-138-6
- Files: `crates/cli/src/wiring/agents_session.rs` or a small `agents_tier.rs`, `crates/agents/src/settings.rs`, `docs/contract/ST-138.md`
- Red tests: `tier_set_stores_model_and_effort`; `tier_set_refuses_a_bad_model` (`-x` gives `model_invalid`); `tier_set_refuses_a_bad_effort` (`max2` gives `effort_invalid`); `tier_set_is_pilot_only`; `an_absent_setting_gives_the_defaults` (ST-137 literals); `tier_set_with_a_tier_outside_1_to_3_is_refused`.

Closing line: see ST-137's plan.
