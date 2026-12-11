# ST-138: plan

Full cycle (a launch refusal, what runs). Opus pass 2026-12-11 on this plan (see `state.json`). The owner (Sonnet) writes the skeleton and the red tests per task in their own commit; one fresh coder makes them green without touching a test. `crates/agents/src/router.rs` stays pure (the crate depends on `arbitre-core` only: no `ctdd` or `diff` type); every reading is in `crates/cli/src/wiring/`. No change to `machine.rs`. Order: T-1 to T-5.

## T-1 Quota mode and gate (pure)
- Rules: RG-138-1, RG-138-2, RG-138-3
- Files: `crates/agents/src/router.rs`
- Reuse: `limit::Gauge` (`limit.rs:82`); `triage::ROLE`, `setup::ROLE`; ST-137 `base_tier`, `Task`, `Tier`.
- Types: `pub enum Mode { Normal, Economy, Reserve }`; `pub fn mode(Gauge, Gauge) -> Mode`; `pub fn tier_in(&Task, Mode) -> Result<Tier, Exhausted>` (`base_tier`, Economy lowering of a skeleton-backed non-`Full` `codeur` to `One`, then the ST-137 escalation by `failed_passes / 3`); `pub fn gate(Mode, role: &str, pilot_gesture: bool) -> Result<(), &'static str>`.
- Red tests (task helper as ST-137's `codeur()`; helper `value(pct, old)` builds `Gauge::Value{pct, resets_at_ms: 9, read_at_ms: 1, old}`):
  - `below_75_is_normal`: `mode(value(74.99,false), Unavailable) == Normal`.
  - `75_is_economy_and_90_is_reserve`: `75.0` and `89.99` give `Economy`, `90.0` gives `Reserve`.
  - `the_larger_window_decides`: `mode(value(10.0,false), value(91.0,false)) == Reserve`.
  - `reset_and_unavailable_count_as_zero`: `mode(Reset{resets_at_ms: 5}, Unavailable) == Normal`; `mode(Reset{..}, value(80.0,false)) == Economy`.
  - `an_old_reading_keeps_its_percentage`: `mode(value(95.0, true), Unavailable) == Reserve`.
  - `economy_refuses_background_but_not_the_pilot`: `gate(Economy, "setup", false) == Err("quota_economy")`, `gate(Economy, "inbox-triager", false) == Err("quota_economy")`, `gate(Economy, "setup", true) == Ok(())`, `gate(Economy, "codeur", false) == Ok(())`.
  - `reserve_refuses_all_but_the_pilot`: `gate(Reserve, "codeur", false) == Err("quota_reserved")`, `gate(Reserve, "codeur", true) == Ok(())`, `gate(Normal, "setup", false) == Ok(())`.
  - `economy_lowers_only_the_base_of_a_closed_codeur`: `codeur, skeleton, Some(Std), fan_in:Some(2), failed_passes:0` in Economy gives `Ok(One)`, in Normal `Ok(Two)`; with `failed_passes:3` in Economy gives `Ok(Two)` (not `Three`), in Normal `Ok(Three)`; with `zone:Some(Full)` in Economy gives `Ok(Two)`; `reviewer` `Some(Full)` in Economy and Reserve gives `Ok(Three)`; with `failed_passes:9` and `fan_in:Some(2)` Economy gives `Err(Exhausted)` (base One, level 3), Normal gives `Err(Exhausted)` after 6.

## T-2 Tier settings
- Rules: RG-138-6
- Files: `crates/agents/src/router.rs` (`Tiers::from_texts`), `crates/cli/src/wiring/agents_session.rs` (action `agents.settings.tier` next to `session_limit` `:1458`, a reader `tiers(view)` next to `settings` `:426`, descriptor next to `SESSION_LIMIT` `:251`), `crates/cli/src/wiring/agents.rs` (dispatch arm next to `:980`), `crates/cli/src/wiring/agents_pilot.rs` (`settings_get` `:556` adds `tiers`), `crates/cli/tests/pilot_only/ST-138.txt` (`agents.settings.tier`, `agents.role.unset`), `docs/contract/ST-138.md` (the two actions, the `tier` list field, `quota_economy`, `quota_reserved`)
- Reuse: `role::validate_model`, `role::validate_effort`; the `session_limit` shape (`pilot_only` + `mutating`, `record("settings","pilot", fields)`); `SessionSettings::from_texts` fallback pattern. No new action file.
- Types: `Tiers::from_texts(&[(Option<&str>, Option<&str>); 3]) -> Tiers` (per field, an absent or invalid text gives the default); input `{tier: 1..3, model, effort}`.
- Red tests:
  - router: `a_bad_stored_tier_value_falls_back_to_its_default`: `("-x", Some("max2"))` for tier 1 gives `("haiku", Some("medium"))`; `("opus", None)` for tier 3 gives `("opus", Some("medium"))`; a valid `("sonnet", Some("high"))` for tier 2 is kept.
  - cli: `tier_set_stores_model_and_effort`: `{tier:2, model:"opus", effort:"high"}` then `agents.settings.get` shows tier 2 `("opus","high")`, tiers 1 and 3 default.
  - `tier_set_refuses_a_bad_model` (`-x` gives `model_invalid`), `tier_set_refuses_a_bad_effort` (`max2` gives `effort_invalid`), `tier_set_with_a_tier_outside_1_to_3_is_refused` (`4`, schema refusal), `tier_set_is_pilot_only` (an `Agent` principal gets `pilot_only`).
  - `a_tier_set_does_not_erase_the_session_limits`: `session-limit` set to 6, then a tier set: `n_sessions` still 6.
  - `pilot_only/ST-138.txt` test of `tests/pilot.rs` goes red by the new file alone: the guard of this task and T-3.

## T-3 `agents.role.unset`
- Rules: RG-138-7
- Files: `crates/cli/src/wiring/agents_role.rs` (`UNSET`, descriptor `pilot_only`, `role_unset` writing `(CAT, role, Change::Delete)` as `undo` does at `agents_session.rs:1045`), `crates/cli/src/wiring/agents.rs` (dispatch arm next to `role::SET` `:976`), `crates/cli/src/wiring/agents_role_tests.rs`
- Reuse: `declaration()` already reads a deleted record as absent (`agents_role.rs:57-65`); `role_list` skips non-present records.
- Red tests: `unset_removes_the_pin_and_list_forgets_it` (`role set codeur opus high`, `unset`, `declaration()` is `None`, `role list` has no `codeur`); `unset_of_an_absent_role_is_ok_and_changes_nothing`; `unset_is_pilot_only` (`Agent` gets `pilot_only`); `unset_with_a_bad_role_word_is_refused` (`Bad Role` gives `role_invalid`).

## T-4 Router inputs in `launch_gate`
- Rules: RG-138-4
- Files: `crates/cli/src/wiring/agents_chantier.rs` (`Gate` gains `route: Route`, `:683`; `launch_gate` `:1709` fills it on both return paths; private helpers `strictest_zone`, `fan_in_of`, `failed_passes_of`, `route_of`; the alert block `:1744-1753` becomes a shared `raise_cap`; the code arm of `over` (`:1783`) is deleted, only `da` keeps a cap; `cap_code` (`:374, 454, 1379`) is replaced by `failed_base`, written at the pilot decision of `resume`/`back-<phase>` while the alert is `cap_reached` in phase `code`, and `failed_passes` = derived minus `failed_base`, RG-138-8), `crates/cli/src/wiring/agents_chantier_tests.rs`
- Reuse: `facts_of` (`:746`, called with `Size::L`; its `Facts.files` carry `zone`, `full_path`, `frozen`); `parse_sheet`, `story_of`; `mine()` (`:1725`) and `Rec.alerts` for `LimitHit`; `lock_from_json` (`:789`); the `history` lookup of the validated `sheet` and `skeleton` entries as the code submit does (`:1604-1632`); `checkout::blob_at`, `checkout::read_tree`, `arbitre_diff::radius::radius` with `&arbitre_codegraph::extract_rust` as indexer (`diff/src/lib.rs:28`). Runs git on a code launch only for the sheet files and the radius; `// ponytail:` ceiling: a full `read_tree` per code launch under the launch lock; cache by base sha if it shows.
- Types: `pub(super) struct Route { failed_passes: u32, has_skeleton: bool, zone: Option<Zone>, fan_in: Option<u32> }`, `Default` = `0, false, None, None`; `fan_in_of(callers: &[String], cargo_dirs: &[String]) -> u32` counts distinct nearest-enclosing crate dirs (a file under no `Cargo.toml` is its own crate `""`); `failed_passes_of(history, &[Pass]) -> u32` (RG-138-4 a + b), `Pass { id, phase, ended, limit_hit, pilot_stop }` built from the session records (`Rec.stopped_by`, `Rec.tier` are new fields of the record; `stop_live` writes `stopped_by` from `ctx.principal`: `Pilot` and `LocalCli` give `pilot`, else `agent`).
- Red tests:
  - `strictest_zone_is_full_when_any_file_is_full`: `[Gen, Std]` gives `Some(Std)`, `[Gen, Full]` gives `Some(Full)`, `[Gen, zone None]` gives `Some(Full)`, `[Gen]` with `full_path` or `frozen` gives `Some(Full)`, `[]` gives `None`.
  - `fan_in_counts_distinct_crates`: callers `crates/a/src/x.rs`, `crates/a/src/y.rs`, `crates/b/src/z.rs` with dirs `crates/a/`, `crates/b/` give `2`; no caller gives `0`.
  - code cap removed (RG-138-8): `back_codes_no_longer_refuse_at_the_gate_the_router_escalates` (4 back-codes, gate still `code`, no alert; replaces the old third-fix-round test), launch tests with 3 and 6 back-codes (Tier 2, Tier 3), `a_pilot_decision_after_exhaustion_restarts_from_the_base_tier` (resume after `escalation_exhausted` launches `haiku`, tier 1). `da` cap tests stay.
  - `the_first_launch_of_a_work_item_has_the_default_route` (creation path of `launch_gate`).
  - `a_back_code_counts_one_failed_pass`: history `reopened code`, `reopened sheet` and no code session gives `1`; two `reopened code` give `2`.
  - `an_ended_code_session_without_its_submit_counts`: sessions `s-1` (phase `code`, ended, history has `submitted code` by `s-1`) and `s-2` (phase `code`, ended, no `submitted` by `s-2`) give `1`; a live `s-3` adds none; a `review` session without submit adds none.
  - `a_quota_stall_resume_adds_none`: `s-2` ended with alert `LimitHit` and a `resumed code` entry give `0`.
  - `a_session_the_pilot_stopped_by_hand_adds_none_but_an_agents_stop_counts` (unit) and `a_session_the_pilot_stopped_by_hand_does_not_escalate` (launch, `stopped_by` `pilot` stays Tier 1, `agent` goes to Tier 2), `stopping_a_session_records_who_stopped_it` (`agents.session.stop` by the pilot writes `stopped_by = pilot`).
  - `a_submit_that_was_reopened_counts_once`: `s-1` submitted then `reopened code` gives `1` (not 2).
  - `zone_exists_only_from_the_validated_sheet`: a story work item (`st-1`) before the sheet is validated gives `zone == None`; after, with a sheet naming one `Gen` file and one `Std` file, `zone == Some(Std)` (fixtures `sheeted`/`sheet_repo` `agents_chantier_tests.rs:885-892`); a non-story work item name gives the default.
  - `has_skeleton_follows_the_lock_at_the_validated_skeleton_base`: a lock in `state.json` at that base gives `true`; none gives `false`; a light cycle (no `skeleton` phase) gives `false`.
  - `a_caller_in_another_crate_gives_fan_in_one` on a real two-crate repo (the `git` helper of `agents_end_real_tests.rs:23`): `fan_in == Some(1)` for a codeur launch, `None` for a reviewer launch.

## T-5 Launch wiring
- Rules: RG-138-2, RG-138-3, RG-138-5
- Files: `crates/cli/src/wiring/agents_session.rs` (`launch_of` `:789`: drop the model block `:801-808`, read the pin, the tiers and the mode, run `gate`; `reserve` `:892` after the gate branch builds the `Task`, calls `tier_in` and `choose`, writes `model`, `model_source`, `effort`, `tier` at `:961-964` and drops no other field and returns the routed values that `launch_of` copies into `ask` before `make_copy`; `model_text` `:1431` gains a `Router` arm; `list_rows` `:63` and `session_list` `:1118` gain `tier`; `Rec` gains `tier`), `crates/cli/src/wiring/agents_limit.rs` (`quota_mode(view, now)` reading `USAGE`/`PROVIDER` with `stored_of` and `gauge`, as `limits_show` `:387`), `crates/cli/src/wiring/agents_chantier_tests.rs` or `agents_session_tests` as the existing launch tests are placed
- Reuse: `role::Declaration`, `effort_of(input, Some(&decision))` (`role.rs:95`); `super::role::declaration`; `caller`; the `setup` branch's `sonnet` rule moves into an `if setup && no pin` arm; `gap` unchanged.
- Red tests (simulated launcher: `f.sim.launched()` returns the spec, `agents_chantier_tests.rs:1376`; failed passes are seeded as history entries and ended sessions):
  - `a_closed_codeur_launches_haiku_medium`: spec `model == "haiku"`, `effort == "medium"`; record `model_source == "router"`, `tier == "1"`; no `RoleUndeclared` alert.
  - `two_failed_passes_stay_tier_one_three_go_to_sonnet`: 2 gives `haiku`; 3 (one `back-code` plus two sessions without submit) gives `sonnet`/`medium`, `tier == "2"`; 6 gives `opus`/`medium`, `tier == "3"`.
  - `nine_failed_passes_refuse_escalation_exhausted`: error id `escalation_exhausted`, no session record, the work item's alert is `cap_reached`; a pilot decision clears it.
  - `a_second_review_stays_tier_two` and `a_resume_after_a_quota_stall_does_not_escalate` (a `LimitHit` session then `resumed`: relaunch `haiku`).
  - `the_orchestrator_launches_tier_two`: `sonnet`/`medium`, `tier == "2"`; `the_triager_launches_tier_one`: `haiku`/`medium`.
  - `setup_stays_sonnet_whatever_the_tiers`: tier 2 set to `opus/high`; a `setup` launch with no pin starts `sonnet`, `model_source == "role"`, `tier == ""`.
  - `a_declared_role_is_a_pin`: `role set codeur opus high` then a Tier 1 task launches `opus`/`high`, `model_source == "role"`, `tier == "1"`; `a_pin_without_effort_takes_the_tiers` (`opus` no effort, Tier 2: effort `medium`); `a_launch_effort_beats_the_pin` (`--effort max`: spec `max`); `an_unset_pin_returns_the_role_to_the_router`.
  - `at_92_percent_an_agent_launch_is_refused_quota_reserved_and_the_pilot_still_launches`: a fresh reading `92` leaves no session record on the refusal; `Pilot` and `LocalCli` launch; an `Agent` is refused.
  - `an_old_reading_still_throttles` (reading `95`, older than 15 min: `quota_reserved`); `a_reset_window_or_no_reading_does_not_throttle`.
  - `economy_refuses_a_triage_launch_by_an_agent_and_lowers_a_codeur`: `75`: `quota_economy` for an `Agent` triage launch; a `codeur` with `fan_in` 2 (Tier 2 in Normal) launches `haiku` in Economy, and `sonnet` after 3 failed passes.
  - `session_list_returns_the_tier`: row `tier == "1"`; an old record without it gives `""`.

## Checks before push
`cargo fmt --check`; `cargo clippy -p arbitre-agents -p arbitre-cli --all-targets --all-features -- -D warnings`; `cargo test -p arbitre-agents --all-features -q`; `cargo test -p arbitre-cli --all-features -q`; `make graph` is not needed (no `Cargo.toml` change).

## Wrong case to try
Add the escalation before the Economy lowering inside `tier_in` (lower after adding): `economy_lowers_only_the_base_of_a_closed_codeur` must fail. Count `resumed` entries, or sessions with `LimitHit`, as failed passes: `a_quota_stall_resume_adds_none` must fail; count a reopened-after-submit twice: `a_submit_that_was_reopened_counts_once` must fail. Route before `launch_gate` (every item `Route::default()`): `two_failed_passes_stay_tier_one_three_go_to_sonnet` must fail. Treat `Reset` as its old pct: `reset_and_unavailable_count_as_zero` must fail.

## Coder
Fresh Haiku makes T-1 to T-4 green; T-5 touches the launch path (zone `Full`): Sonnet coder, owner reviews its diff. The owner runs `git diff --name-only <start>..HEAD` for test files on return. Closing line for epic E4.3: the coder receives the committed skeletons of `router.rs` and the launch wiring and all red tests of ST-137 and ST-138, order 137, 138, "make green, touch no test", and reads the skeleton and tests only.
