# ST-137: plan

Light cycle (pure, zone `Std`, no authorization, no executor, no frozen contract). Opus pass on this plan 2026-12-11 (see `state.json`). The owner (Sonnet) writes the skeleton (`router.rs` stubs with `todo!()`, the `ModelSource::Router` variant) and the red tests below in their own commit; one fresh coder makes them green without touching a test (`docs/decisions/tests-first-coder.md`).

## T-1 Task, base tier, escalation
- Rules: RG-137-1, RG-137-2, RG-137-3, INV-137-1
- Files: `crates/agents/src/router.rs` (new), `crates/agents/src/lib.rs` (`pub mod router;`, alphabetical, after `resource`)
- Reuse: `crate::cycle::Zone` (`cycle.rs:12-16`); `crate::triage::ROLE` and `crate::setup::ROLE` are not needed here; role words are plain `&str` (`chantier.rs:90-102` `builtin_full` names them). No new dependency.
- Types: `pub enum Tier { One, Two, Three }` (`Ord`); `pub struct Task { role, has_skeleton, zone: Option<Zone>, files: u32, fan_in: Option<u32>, failures: u32 }`; `pub fn base_tier(&Task) -> Tier`; `pub fn tier(&Task) -> Tier` (`base_tier` then RG-137-3).
- Red tests (unit tests in `router.rs`; helper `codeur()` gives `role:"codeur", has_skeleton:true, zone:Some(Gen), files:1, fan_in:Some(0), failures:0`; `with(role, zone)` overrides):
  - `a_closed_codeur_is_tier_one`: `codeur()` gives `One`.
  - `no_skeleton_is_tier_two`: `has_skeleton:false` gives `Two`.
  - `a_codeur_in_a_full_zone_stays_tier_two`: `zone:Some(Full)` gives `Two` (not `Three`: implementation reaches Opus by escalation only).
  - `a_codeur_in_std_with_no_callers_is_tier_one`: `zone:Some(Std)` gives `One`.
  - `files_bound_the_tier`: `files:2` gives `One`, `files:3` gives `Two`.
  - `unknown_or_nonzero_fan_in_is_tier_two`: `fan_in:None`, `Some(1)`, `Some(7)` each give `Two`.
  - `review_and_devil_advocate_are_tier_three_only_in_full`: for `reviewer` and `devil-advocate`, with `has_skeleton:true, files:1, fan_in:Some(0)` (the Tier 1 inputs): `zone:Some(Full)` gives `Three`, `Some(Std)` gives `Two`, `Some(Gen)` gives `Two`, `None` gives `Two`.
  - `plans_stay_tier_two_even_in_full`: `planner`, `story-writer`, `specificateur`, `architecte`, `skeleton` with `zone:Some(Full)` each give `Two`.
  - `a_launch_with_no_files_is_not_full`: `orchestrator` with `zone:None` gives `Two`; `inbox-triager` gives `One`; an unknown role `x-unknown` gives `Two`.
  - `one_failure_moves_a_codeur_up_one_tier`: `codeur()` with `failures:1` gives `Two`, `2` gives `Three`, `9` gives `Three`; a `Two` codeur (`files:3`) with `failures:1` gives `Three`.
  - `failures_of_other_roles_are_ignored`: `reviewer` `Some(Std)` with `failures:3` gives `Two`; `reviewer` `Some(Full)` with `failures:5` gives `Three`; `planner` with `failures:3` gives `Two`; `inbox-triager` with `failures:2` gives `One`.
  - `more_failures_and_fan_in_never_lower_the_tier` (proptest): for `failures` 0..6 the tier of a `codeur` is non-decreasing; for `fan_in` in `[Some(0), Some(1..5), None]` it is `>=` the `Some(0)` tier.

## T-2 Tier to declaration and the Router source
- Rules: RG-137-4
- Files: `crates/agents/src/router.rs`, `crates/agents/src/role.rs` (`ModelSource::Router`, `as_str` `"router"`, `parse`; `Declaration` is reused as is)
- Reuse: `role::Declaration`, `role::ModelSource`, `role::gap` (`role.rs:117-123`, unchanged: `source != Some(ToolDefault)` already counts `Router`).
- Types: `pub struct Tiers { pub one: Declaration, pub two: Declaration, pub three: Declaration }` with `Default`; `pub fn choose(Tier, Option<&Declaration>, &Tiers) -> (Declaration, ModelSource)`.
- Red tests:
  - `defaults_are_haiku_low_sonnet_medium_opus_medium`: `choose(One, None, &Tiers::default())` is `(Declaration{"haiku", Some("low")}, Router)`; `Two` gives `("sonnet", Some("medium"))`; `Three` gives `("opus", Some("medium"))`.
  - `a_tier_setting_replaces_its_tier_only`: `Tiers{three: ("opus", Some("high")), ..default}`: `Three` gives `("opus", Some("high"))`, `Two` still `("sonnet", Some("medium"))`.
  - `a_pin_wins_and_keeps_its_source`: pin `("opus", Some("high"))` with tier `One` gives `(("opus", Some("high")), Role)`.
  - `a_pin_without_effort_takes_the_tiers`: pin `("opus", None)` with tier `Two` gives `(("opus", Some("medium")), Role)`.
  - `role.rs` `a_router_model_that_differs_is_a_gap`: `gap(Some(Router), "sonnet", Some("claude-opus-4"))` is `true`; `gap(Some(Router), "sonnet", Some("claude-sonnet-4-5"))` is `false`; `gap(Some(ToolDefault), "sonnet", Some("claude-opus-4"))` is `false`.

## Checks before push
`cargo fmt --check`; `cargo clippy -p arbitre-agents --all-targets --all-features -- -D warnings`; `cargo test -p arbitre-agents --all-features -q`.

## Wrong case to try
In `base_tier`, drop the `Some(Full)` condition of the Tier 3 arm (any `reviewer` gets `Three`): `review_and_devil_advocate_are_tier_three_only_in_full` must fail. Let the Tier 1 arm ignore the role (any role with the Tier 1 inputs gets `One`): the `reviewer` rows of the same test and `plans_stay_tier_two_even_in_full` must fail. Apply `failures` to every role: `failures_of_other_roles_are_ignored` must fail.

## Coder
Fresh Haiku (tier 1: closed brief, pure code), owner Sonnet. The coder receives the skeleton and the red tests only; the owner runs `git diff --name-only <start>..HEAD` for test files on return. Closing line for epic E4.3: one coder, `router.rs` and wiring skeletons plus all red tests of ST-137 and ST-138, order 137, 138, "make green, touch no test", reads the skeleton and tests only.
