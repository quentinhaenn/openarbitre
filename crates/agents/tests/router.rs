//! ST-137: the pure difficulty router (RG-137-1 to RG-137-4, INV-137-1).

use arbitre_agents::cycle::Zone;
use arbitre_agents::role::{Declaration, ModelSource};
use arbitre_agents::router::*;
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
