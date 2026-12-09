# ST-137: plan

Light cycle (pure, Std). Owner writes skeleton (`router.rs` stubs with `todo!()`) and red tests; one fresh coder.

## T-1 Types and tier
- Rules: RG-137-1, RG-137-2, RG-137-3, INV-137-1
- Files: `crates/agents/src/router.rs`, `crates/agents/src/lib.rs` (`pub mod router;`)
- Reuse: roles are the words in `crates/agents/src/chantier.rs` (`builtin_full`) and `web/ui/src/agentSettings.ts` `ROLES`; none new.
- Red tests (unit tests in `router.rs`, task built by a helper with defaults `role:"codeur", has_skeleton:true, zone:Gen, files:1, fan_in:Some(0), contradiction:false, failures:0`):
  - `a_closed_local_red_to_green_is_tier_one`: default task gives `One`.
  - `no_skeleton_is_not_tier_one`: `has_skeleton:false` gives `Two`.
  - `a_full_zone_is_tier_three`: `zone:Full` gives `Three`.
  - `three_files_is_tier_two`: `files:3` gives `Two`; `files:2` gives `One`.
  - `unknown_fan_in_is_tier_two`: `fan_in:None` gives `Two`.
  - `a_caller_across_crates_is_tier_two`: `fan_in:Some(1)` gives `Two`; `Some(2)` gives `Two`; `Some(3)` gives `Three`.
  - `std_with_no_callers_is_tier_one`: `zone:Std, fan_in:Some(0)` gives `One` (the resolution of the audit's ambiguity).
  - `design_roles_are_tier_three`: `architecte` and `devil-advocate` give `Three`.
  - `skeleton_planner_story_writer_specificateur_reviewer_are_tier_two`: each gives `Two`.
  - `setup_and_triager_are_tier_one`; `a_contradiction_is_tier_three`; `an_unknown_role_is_tier_two`.
  - `one_failure_moves_up_one_tier`: default task with `failures:1` gives `Two`; `failures:2` gives `Three`; `failures:9` gives `Three`.
  - `more_failures_never_lower_the_tier` (proptest over `failures` 0..6 and `fan_in` Some 0..5: tier is monotone in both).

## T-2 Tier to declaration
- Rules: RG-137-4
- Files: `crates/agents/src/router.rs`
- Reuse: `role::Declaration`, `role::ModelSource`.
- Red tests:
  - `defaults_are_haiku_low_sonnet_medium_opus_medium`: `choose(One, &Tiers::default()) == ("haiku", Some("low"))`, `Two == ("sonnet", Some("medium"))`, `Three == ("opus", Some("medium"))`.
  - `settings_replace_a_tier`: `Tiers{three:("opus","high")}` gives `("opus", Some("high"))` for `Three`.
  - `a_role_pin_wins_and_is_reported`: `route(task, Some(&Declaration{model:"opus",effort:Some("high")}), &tiers) == (that declaration, ModelSource::Role)` even for a Tier 1 task.
  - `no_pin_reports_the_router`: `ModelSource` gains `Router` (string `router`); `as_str`/`parse` round-trip (`ModelSource::parse("router") == Some(Router)`).

Closing line for epic E4.3 (ST-137, 138): the coder receives the committed skeletons of `router.rs` and the launch wiring, all red tests of ST-137 and ST-138, order 137, 138, "make green, touch no test", and reads the skeleton and tests only.

Wrong case: swap the Tier 3 and Tier 1 checks in `tier`; `a_full_zone_is_tier_three` or `std_with_no_callers_is_tier_one` must fail.
