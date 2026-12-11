# ST-137: plan

Light cycle (pure, zone `Std`, no authorization, no executor, no frozen contract). Opus pass on this plan 2026-12-11 (see `state.json`). The owner (Sonnet) writes the skeleton (`router.rs` stubs with `todo!()`, the `ModelSource::Router` variant) and the red tests below in their own commit; one fresh coder makes them green without touching a test (`docs/decisions/tests-first-coder.md`).

## T-1 Task, base tier, escalation
- Rules: RG-137-1, RG-137-2, RG-137-3, INV-137-1
- Files: `crates/agents/src/router.rs` (new), `crates/agents/src/lib.rs` (`pub mod router;`, alphabetical, after `resource`)
- Reuse: `crate::cycle::Zone` (`cycle.rs:12-16`); `crate::triage::ROLE` and `crate::setup::ROLE` are not needed here; role words are plain `&str` (`chantier.rs:90-102` `builtin_full` names them). No new dependency.
- Types: `pub enum Tier { One, Two, Three }` (`Ord`); `pub struct Exhausted;`; `pub struct Task { role, has_skeleton, zone: Option<Zone>, fan_in: Option<u32>, failed_passes: u32 }`; `pub fn base_tier(&Task) -> Tier`; `pub fn tier(&Task) -> Result<Tier, Exhausted>` (`base_tier`, then RG-137-3).
- Red tests (unit tests in `router.rs`; helper `codeur()` gives `role:"codeur", has_skeleton:true, zone:Some(Gen), fan_in:Some(0), failed_passes:0`; `with(role, zone)` overrides):
  - `a_closed_codeur_is_tier_one`: `codeur()` gives `Ok(One)`.
  - `no_skeleton_is_tier_two`: `has_skeleton:false` gives `Ok(Two)`.
  - `a_codeur_in_a_full_zone_stays_tier_two`: `zone:Some(Full)` gives `Ok(Two)` (not `Three`: implementation reaches Opus by escalation only).
  - `a_codeur_in_std_with_no_callers_is_tier_one`: `zone:Some(Std)` gives `Ok(One)`; `zone:None` gives `Ok(One)`.
  - `unknown_or_nonzero_fan_in_is_tier_two`: `fan_in:None`, `Some(1)`, `Some(7)` each give `Ok(Two)`.
  - `review_and_devil_advocate_are_tier_three_only_in_full`: for `reviewer` and `devil-advocate`, with `has_skeleton:true, fan_in:Some(0)` (the Tier 1 inputs): `zone:Some(Full)` gives `Ok(Three)`, `Some(Std)` gives `Ok(Two)`, `Some(Gen)` gives `Ok(Two)`, `None` gives `Ok(Two)`.
  - `plans_stay_tier_two_even_in_full`: `planner`, `story-writer`, `specificateur`, `architecte`, `skeleton` with `zone:Some(Full)` each give `Ok(Two)`.
  - `a_launch_with_no_files_is_not_full`: `orchestrator` with `zone:None` gives `Ok(Two)`; `inbox-triager` gives `Ok(One)`; an unknown role `x-unknown` gives `Ok(Two)`.
  - `a_tier_one_codeur_rises_every_three_failed_passes`: `codeur()` with `failed_passes` 0, 2 give `Ok(One)`; 3, 5 give `Ok(Two)`; 6, 8 give `Ok(Three)`; 9 and 30 give `Err(Exhausted)`.
  - `a_tier_two_codeur_rises_every_three_failed_passes`: `has_skeleton:false` with `failed_passes` 2 gives `Ok(Two)`; 3 gives `Ok(Three)`; 6 gives `Err(Exhausted)`.
  - `failed_passes_of_other_roles_are_ignored`: `reviewer` `Some(Std)` with `failed_passes:9` gives `Ok(Two)`; `reviewer` `Some(Full)` with `failed_passes:9` gives `Ok(Three)`; `planner` with `failed_passes:9` gives `Ok(Two)`; `inbox-triager` with `failed_passes:9` gives `Ok(One)`.
  - `more_failed_passes_and_fan_in_never_lower_the_tier` (proptest): for `failed_passes` 0..12 the result of a `codeur` is non-decreasing (`Ok(One) <= Ok(Two) <= Ok(Three) <= Err`) and stays `Err` once `Err`; for `fan_in` in `[Some(0), Some(1..5), None]` the tier is `>=` the `Some(0)` tier.

## T-2 Tier to declaration and the Router source
- Rules: RG-137-4
- Files: `crates/agents/src/router.rs`, `crates/agents/src/role.rs` (`ModelSource::Router`, `as_str` `"router"`, `parse`; `Declaration` is reused as is)
- Reuse: `role::Declaration`, `role::ModelSource`, `role::gap` (`role.rs:117-123`, unchanged: `source != Some(ToolDefault)` already counts `Router`).
- Types: `pub struct Tiers { pub one: Declaration, pub two: Declaration, pub three: Declaration }` with `Default`; `pub fn choose(Tier, Option<&Declaration>, &Tiers) -> (Declaration, ModelSource)`.
- Red tests:
  - `defaults_are_haiku_medium_sonnet_medium_opus_medium`: `choose(One, None, &Tiers::default())` is `(Declaration{"haiku", Some("medium")}, Router)`; `Two` gives `("sonnet", Some("medium"))`; `Three` gives `("opus", Some("medium"))`.
  - `a_tier_setting_replaces_its_tier_only`: `Tiers{three: ("opus", Some("high")), ..default}`: `Three` gives `("opus", Some("high"))`, `Two` still `("sonnet", Some("medium"))`.
  - `a_pin_wins_and_keeps_its_source`: pin `("opus", Some("high"))` with tier `One` gives `(("opus", Some("high")), Role)`.
  - `a_pin_without_effort_takes_the_tiers`: pin `("opus", None)` with tier `Two` gives `(("opus", Some("medium")), Role)`.
  - `role.rs` `a_router_model_that_differs_is_a_gap`: `gap(Some(Router), "sonnet", Some("claude-opus-4"))` is `true`; `gap(Some(Router), "sonnet", Some("claude-sonnet-4-5"))` is `false`; `gap(Some(ToolDefault), "sonnet", Some("claude-opus-4"))` is `false`.

## Checks before push
`cargo fmt --check`; `cargo clippy -p arbitre-agents --all-targets --all-features -- -D warnings`; `cargo test -p arbitre-agents --all-features -q`.

## Wrong case to try
In `base_tier`, drop the `Some(Full)` condition of the Tier 3 arm (any `reviewer` gets `Three`): `review_and_devil_advocate_are_tier_three_only_in_full` must fail. Let the Tier 1 arm ignore the role (any role with the Tier 1 inputs gets `One`): the `reviewer` rows of the same test and `plans_stay_tier_two_even_in_full` must fail. Return `Ok(Three)` instead of `Err` at level 3: the `Exhausted` rows must fail. Apply `failed_passes` to every role, or divide by 2 instead of 3: `failed_passes_of_other_roles_are_ignored` and the two `rises_every_three_failed_passes` tests must fail.

## Coder
Fresh Haiku (tier 1: closed brief, pure code), owner Sonnet. The coder receives the skeleton and the red tests only; the owner runs `git diff --name-only <start>..HEAD` for test files on return. Closing line for epic E4.3: one coder, `router.rs` and wiring skeletons plus all red tests of ST-137 and ST-138, order 137, 138, "make green, touch no test", reads the skeleton and tests only.
