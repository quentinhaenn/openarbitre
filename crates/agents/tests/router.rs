//! ST-137: the pure difficulty router (RG-137-1 to RG-137-4, INV-137-1).

use anvil_agents::cycle::Zone;
use anvil_agents::role::{Declaration, ModelSource};
use anvil_agents::router::*;
use proptest::prelude::*;

fn codeur() -> Task {
    Task {
        role: "codeur".into(),
        has_skeleton: true,
        zone: Some(Zone::Gen),
        fan_in: Some(0),
        failed_passes: 0,
    }
}

fn with(role: &str, zone: Option<Zone>) -> Task {
    Task {
        role: role.into(),
        zone,
        ..codeur()
    }
}

fn failed(t: Task, n: u32) -> Task {
    Task {
        failed_passes: n,
        ..t
    }
}

fn decl(model: &str, effort: Option<&str>) -> Declaration {
    Declaration {
        model: model.into(),
        effort: effort.map(String::from),
    }
}

#[test]
fn a_closed_codeur_is_tier_one() {
    assert_eq!(tier(&codeur()), Ok(Tier::One));
    assert_eq!(base_tier(&codeur()), Tier::One);
}

#[test]
fn no_skeleton_is_tier_two() {
    let t = Task {
        has_skeleton: false,
        ..codeur()
    };
    assert_eq!(tier(&t), Ok(Tier::Two));
}

#[test]
fn a_codeur_in_a_full_zone_stays_tier_two() {
    assert_eq!(tier(&with("codeur", Some(Zone::Full))), Ok(Tier::Two));
}

#[test]
fn a_codeur_in_std_with_no_callers_is_tier_one() {
    assert_eq!(tier(&with("codeur", Some(Zone::Std))), Ok(Tier::One));
    assert_eq!(tier(&with("codeur", None)), Ok(Tier::One));
}

#[test]
fn unknown_or_nonzero_fan_in_is_tier_two() {
    for fan_in in [None, Some(1), Some(7)] {
        let t = Task { fan_in, ..codeur() };
        assert_eq!(tier(&t), Ok(Tier::Two), "{fan_in:?}");
    }
}

#[test]
fn review_and_devil_advocate_are_tier_three_only_in_full() {
    for role in ["reviewer", "devil-advocate"] {
        for (zone, want) in [
            (Some(Zone::Full), Tier::Three),
            (Some(Zone::Std), Tier::Two),
            (Some(Zone::Gen), Tier::Two),
            (None, Tier::Two),
        ] {
            assert_eq!(tier(&with(role, zone)), Ok(want), "{role} {zone:?}");
        }
    }
}

#[test]
fn plans_stay_tier_two_even_in_full() {
    for role in [
        "planner",
        "story-writer",
        "specificateur",
        "architecte",
        "skeleton",
    ] {
        assert_eq!(tier(&with(role, Some(Zone::Full))), Ok(Tier::Two), "{role}");
    }
}

#[test]
fn a_launch_with_no_files_is_not_full() {
    assert_eq!(tier(&with("orchestrator", None)), Ok(Tier::Two));
    assert_eq!(tier(&with("inbox-triager", None)), Ok(Tier::One));
    assert_eq!(tier(&with("x-unknown", None)), Ok(Tier::Two));
}

#[test]
fn a_tier_one_codeur_rises_every_three_failed_passes() {
    let rows = [
        (0, Ok(Tier::One)),
        (2, Ok(Tier::One)),
        (3, Ok(Tier::Two)),
        (5, Ok(Tier::Two)),
        (6, Ok(Tier::Three)),
        (8, Ok(Tier::Three)),
        (9, Err(Exhausted)),
        (30, Err(Exhausted)),
    ];
    for (n, want) in rows {
        assert_eq!(tier(&failed(codeur(), n)), want, "{n} failed passes");
    }
}

#[test]
fn a_tier_two_codeur_rises_every_three_failed_passes() {
    let base = Task {
        has_skeleton: false,
        ..codeur()
    };
    assert_eq!(tier(&failed(base.clone(), 2)), Ok(Tier::Two));
    assert_eq!(tier(&failed(base.clone(), 3)), Ok(Tier::Three));
    assert_eq!(tier(&failed(base, 6)), Err(Exhausted));
}

#[test]
fn failed_passes_of_other_roles_are_ignored() {
    let rows = [
        (with("reviewer", Some(Zone::Std)), Tier::Two),
        (with("reviewer", Some(Zone::Full)), Tier::Three),
        (with("planner", None), Tier::Two),
        (with("inbox-triager", None), Tier::One),
    ];
    for (t, want) in rows {
        assert_eq!(tier(&failed(t.clone(), 9)), Ok(want), "{}", t.role);
    }
}

fn rank(r: Result<Tier, Exhausted>) -> u8 {
    match r {
        Ok(Tier::One) => 1,
        Ok(Tier::Two) => 2,
        Ok(Tier::Three) => 3,
        Err(Exhausted) => 4,
    }
}

proptest! {
    #[test]
    fn more_failed_passes_never_lower_the_tier(n in 0u32..12, has_skeleton: bool) {
        let t = Task { has_skeleton, ..codeur() };
        let (a, b) = (tier(&failed(t.clone(), n)), tier(&failed(t, n + 1)));
        prop_assert!(rank(a) <= rank(b));
        if a == Err(Exhausted) {
            prop_assert_eq!(b, Err(Exhausted));
        }
    }

    #[test]
    fn a_larger_or_unknown_fan_in_never_lowers_the_tier(fan in prop_oneof![Just(None), (1u32..5).prop_map(Some)], n in 0u32..12) {
        let zero = Task { failed_passes: n, ..codeur() };
        let other = Task { fan_in: fan, ..zero.clone() };
        prop_assert!(rank(tier(&other)) >= rank(tier(&zero)));
    }
}

#[test]
fn defaults_are_haiku_medium_sonnet_medium_opus_medium() {
    let t = Tiers::default();
    assert_eq!(
        choose(Tier::One, None, &t),
        (decl("haiku", Some("medium")), ModelSource::Router)
    );
    assert_eq!(
        choose(Tier::Two, None, &t),
        (decl("sonnet", Some("medium")), ModelSource::Router)
    );
    assert_eq!(
        choose(Tier::Three, None, &t),
        (decl("opus", Some("medium")), ModelSource::Router)
    );
}

#[test]
fn a_tier_setting_replaces_its_tier_only() {
    let t = Tiers {
        three: decl("opus", Some("high")),
        ..Tiers::default()
    };
    assert_eq!(
        choose(Tier::Three, None, &t),
        (decl("opus", Some("high")), ModelSource::Router)
    );
    assert_eq!(
        choose(Tier::Two, None, &t),
        (decl("sonnet", Some("medium")), ModelSource::Router)
    );
}

#[test]
fn a_pin_wins_and_keeps_its_source() {
    let pin = decl("opus", Some("high"));
    assert_eq!(
        choose(Tier::One, Some(&pin), &Tiers::default()),
        (decl("opus", Some("high")), ModelSource::Role)
    );
}

#[test]
fn a_pin_without_effort_takes_the_tiers() {
    let pin = decl("opus", None);
    assert_eq!(
        choose(Tier::Two, Some(&pin), &Tiers::default()),
        (decl("opus", Some("medium")), ModelSource::Role)
    );
}

#[test]
fn the_router_source_round_trips() {
    assert_eq!(ModelSource::Router.as_str(), "router");
    assert_eq!(ModelSource::parse("router"), Some(ModelSource::Router));
}

// ---- ST-138: quota mode, gate, tier settings ----

use anvil_agents::limit::Gauge;

fn value(pct: f64, old: bool) -> Gauge {
    Gauge::Value {
        pct,
        resets_at_ms: 9,
        read_at_ms: 1,
        old,
    }
}

#[test]
fn below_75_is_normal() {
    assert_eq!(mode(value(74.99, false), Gauge::Unavailable), Mode::Normal);
    assert_eq!(mode(Gauge::Unavailable, Gauge::Unavailable), Mode::Normal);
}

#[test]
fn seventy_five_is_economy_and_ninety_is_reserve() {
    assert_eq!(mode(value(75.0, false), Gauge::Unavailable), Mode::Economy);
    assert_eq!(mode(value(89.99, false), Gauge::Unavailable), Mode::Economy);
    assert_eq!(mode(value(90.0, false), Gauge::Unavailable), Mode::Reserve);
}

#[test]
fn the_larger_window_decides() {
    assert_eq!(mode(value(10.0, false), value(91.0, false)), Mode::Reserve);
    assert_eq!(mode(value(80.0, false), value(10.0, false)), Mode::Economy);
}

#[test]
fn reset_and_unavailable_count_as_zero() {
    let reset = Gauge::Reset { resets_at_ms: 5 };
    assert_eq!(mode(reset, Gauge::Unavailable), Mode::Normal);
    assert_eq!(mode(reset, value(80.0, false)), Mode::Economy);
}

#[test]
fn an_old_reading_keeps_its_percentage() {
    assert_eq!(mode(value(95.0, true), Gauge::Unavailable), Mode::Reserve);
}

#[test]
fn economy_refuses_background_but_not_the_pilot() {
    assert_eq!(gate(Mode::Economy, "setup", false), Err("quota_economy"));
    assert_eq!(
        gate(Mode::Economy, "inbox-triager", false),
        Err("quota_economy")
    );
    assert_eq!(gate(Mode::Economy, "setup", true), Ok(()));
    assert_eq!(gate(Mode::Economy, "codeur", false), Ok(()));
}

#[test]
fn reserve_refuses_all_but_the_pilot() {
    assert_eq!(gate(Mode::Reserve, "codeur", false), Err("quota_reserved"));
    assert_eq!(gate(Mode::Reserve, "setup", false), Err("quota_reserved"));
    assert_eq!(gate(Mode::Reserve, "codeur", true), Ok(()));
    assert_eq!(gate(Mode::Normal, "setup", false), Ok(()));
}

#[test]
fn economy_lowers_only_the_base_of_a_closed_codeur() {
    let two = Task {
        zone: Some(Zone::Std),
        fan_in: Some(2),
        ..codeur()
    };
    assert_eq!(tier_in(&two, Mode::Economy), Ok(Tier::One));
    assert_eq!(tier_in(&two, Mode::Normal), Ok(Tier::Two));
    assert_eq!(tier_in(&two, Mode::Reserve), Ok(Tier::Two));
    // the escalation is added after the lowering
    assert_eq!(
        tier_in(&failed(two.clone(), 3), Mode::Economy),
        Ok(Tier::Two)
    );
    assert_eq!(
        tier_in(&failed(two.clone(), 3), Mode::Normal),
        Ok(Tier::Three)
    );
    assert_eq!(
        tier_in(&failed(two.clone(), 6), Mode::Economy),
        Ok(Tier::Three)
    );
    assert_eq!(
        tier_in(&failed(two.clone(), 9), Mode::Economy),
        Err(Exhausted)
    );
    assert_eq!(
        tier_in(&failed(two.clone(), 5), Mode::Normal),
        Ok(Tier::Three)
    );
    assert_eq!(tier_in(&failed(two, 6), Mode::Normal), Err(Exhausted));
}

#[test]
fn economy_lowers_neither_a_full_zone_nor_an_open_codeur_nor_a_reviewer() {
    let full = Task {
        zone: Some(Zone::Full),
        fan_in: Some(2),
        ..codeur()
    };
    assert_eq!(tier_in(&full, Mode::Economy), Ok(Tier::Two));
    let open = Task {
        has_skeleton: false,
        fan_in: Some(2),
        ..codeur()
    };
    assert_eq!(tier_in(&open, Mode::Economy), Ok(Tier::Two));
    let none = Task {
        zone: None,
        fan_in: None,
        ..codeur()
    };
    assert_eq!(tier_in(&none, Mode::Economy), Ok(Tier::One));
    for mode in [Mode::Economy, Mode::Reserve] {
        assert_eq!(
            tier_in(&with("reviewer", Some(Zone::Full)), mode),
            Ok(Tier::Three)
        );
        assert_eq!(
            tier_in(&with("reviewer", Some(Zone::Std)), mode),
            Ok(Tier::Two)
        );
    }
}

#[test]
fn in_normal_mode_tier_in_is_tier() {
    for n in [0, 3, 6, 9] {
        let t = failed(codeur(), n);
        assert_eq!(tier_in(&t, Mode::Normal), tier(&t), "{n}");
    }
}

#[test]
fn a_bad_stored_tier_value_falls_back_to_its_default() {
    let t = Tiers::from_texts(&[
        (Some("-x"), Some("max2")),
        (Some("sonnet"), Some("high")),
        (Some("opus"), None),
    ]);
    assert_eq!(t.one, decl("haiku", Some("medium")));
    assert_eq!(t.two, decl("sonnet", Some("high")));
    assert_eq!(t.three, decl("opus", Some("medium")));
}

#[test]
fn absent_stored_tier_values_give_the_defaults() {
    let t = Tiers::from_texts(&[(None, None), (None, None), (None, None)]);
    assert_eq!(t, Tiers::default());
    let t = Tiers::from_texts(&[(Some("opus"), Some("xhigh")), (None, None), (None, None)]);
    assert_eq!(t.one, decl("opus", Some("xhigh")));
}

// ---- ST-253 second part: the why line and a tier left without a model ----

// CTDD: RG-253-9
#[test]
fn the_why_line_states_the_facts_of_the_choice() {
    let closed = Task {
        role: "codeur".into(),
        has_skeleton: true,
        zone: Some(Zone::Std),
        fan_in: Some(0),
        failed_passes: 2,
    };
    assert_eq!(
        why_line(&closed, Mode::Normal, None, Tier::Two, ModelSource::Router),
        "role codeur, zone std, tests sealed, callers 0, failed passes 2, quota normal, tier 2 router"
    );
    let open = Task {
        role: "reviewer".into(),
        has_skeleton: false,
        zone: Some(Zone::Full),
        fan_in: None,
        failed_passes: 0,
    };
    assert_eq!(
        why_line(&open, Mode::Economy, None, Tier::Three, ModelSource::Router),
        "role reviewer, zone full, tests not sealed, callers unknown, failed passes 0, quota economy, tier 3 router"
    );
    // no zone, reserve mode, a launch-named model
    let bare = Task {
        role: "planner".into(),
        has_skeleton: false,
        zone: None,
        fan_in: None,
        failed_passes: 0,
    };
    assert_eq!(
        why_line(&bare, Mode::Reserve, None, Tier::Two, ModelSource::Launch),
        "role planner, zone none, tests not sealed, callers unknown, failed passes 0, quota reserve, tier 2 launch"
    );
    // a pin names its model instead of the tier
    let pin = decl("opus", Some("high"));
    assert_eq!(
        why_line(
            &closed,
            Mode::Normal,
            Some(&pin),
            Tier::One,
            ModelSource::Role
        ),
        "role codeur, zone std, tests sealed, callers 0, failed passes 2, quota normal, pin opus"
    );
    // a gen zone and some callers
    let in_gen = Task {
        zone: Some(Zone::Gen),
        fan_in: Some(3),
        ..closed.clone()
    };
    assert_eq!(
        why_line(&in_gen, Mode::Normal, None, Tier::One, ModelSource::Router),
        "role codeur, zone gen, tests sealed, callers 3, failed passes 2, quota normal, tier 1 router"
    );
}

// CTDD: RG-253-10
#[test]
fn a_tier_set_to_the_word_dash_has_no_model_and_the_others_keep_theirs() {
    let t = Tiers::from_texts(&[
        (Some("-"), Some("medium")),
        (Some("sonnet"), Some("high")),
        (None, None),
    ]);
    assert_eq!(t.none, [true, false, false]);
    assert_eq!(declaration_of(&t, Tier::One), None, "tier 1 has no model");
    assert_eq!(
        declaration_of(&t, Tier::Two),
        Some(decl("sonnet", Some("high")))
    );
    assert_eq!(
        declaration_of(&t, Tier::Three),
        Some(decl("opus", Some("medium")))
    );
    // any other invalid word still reads as the tier's default, not as no model
    let bad = Tiers::from_texts(&[(Some("-x"), None), (None, None), (None, None)]);
    assert_eq!(bad.none, [false, false, false]);
    assert_eq!(
        declaration_of(&bad, Tier::One),
        Some(decl("haiku", Some("medium")))
    );
    // absent values: every tier keeps its default model
    let absent = Tiers::from_texts(&[(None, None), (None, None), (None, None)]);
    assert_eq!(absent.none, [false, false, false]);
    for tier in [Tier::One, Tier::Two, Tier::Three] {
        assert!(declaration_of(&absent, tier).is_some(), "{tier:?}");
    }
}
