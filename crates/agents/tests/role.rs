//! ST-38b T-1: role declarations and the model gap (matrix rows 3, 4, 8, 9, 12 to 17).

use arbitre_agents::role::*;
use arbitre_agents::session::Alert;
use proptest::prelude::*;

fn id<T>(r: Result<T, arbitre_agents::session::Refused>) -> &'static str {
    r.err().map_or("ok", |e| e.id)
}

#[test]
fn a_role_is_a_word_of_one_to_thirty_two_characters() {
    assert_eq!(id(validate_role("reviewer")), "ok");
    assert_eq!(id(validate_role(&"a".repeat(32))), "ok");
    assert_eq!(id(validate_role(&"a".repeat(33))), "role_invalid");
    for bad in ["", "Reviewer", "plan writer", "a_b"] {
        assert_eq!(id(validate_role(bad)), "role_invalid", "{bad:?}");
    }
}

#[test]
fn a_model_is_sixty_four_characters_at_most_and_never_starts_like_a_flag() {
    assert_eq!(id(validate_model(&"m".repeat(64))), "ok");
    assert_eq!(id(validate_model(&"m".repeat(65))), "model_invalid");
    for ok in ["sonnet", "claude-sonnet-5-5", "a.b:c_d-e"] {
        assert_eq!(id(validate_model(ok)), "ok", "{ok:?}");
    }
    for bad in ["", "-x", "--model", ".x", "a b", "a;b", "a[1m]"] {
        assert_eq!(id(validate_model(bad)), "model_invalid", "{bad:?}");
    }
}

#[test]
fn an_effort_is_one_of_the_five_words() {
    for w in ["low", "medium", "high", "xhigh", "max"] {
        assert_eq!(id(validate_effort(w)), "ok");
    }
    for bad in ["", "fast", "High", "ultra"] {
        assert_eq!(id(validate_effort(bad)), "effort_invalid", "{bad:?}");
    }
}

fn decl(model: &str, effort: Option<&str>) -> Declaration {
    Declaration {
        model: model.into(),
        effort: effort.map(String::from),
    }
}

#[test]
fn the_model_is_the_roles_and_an_undeclared_role_has_none() {
    let d = decl("sonnet", Some("high"));
    assert_eq!(
        assigned(Some(&d)),
        (Some("sonnet".into()), ModelSource::Role)
    );
    assert_eq!(assigned(None), (None, ModelSource::ToolDefault));
}

#[test]
fn effort_is_the_launchs_else_the_declarations_else_none() {
    let d = decl("sonnet", Some("high"));
    assert_eq!(effort_of(Some("max"), Some(&d)).as_deref(), Some("max"));
    assert_eq!(effort_of(None, Some(&d)).as_deref(), Some("high"));
    assert_eq!(effort_of(Some("low"), None).as_deref(), Some("low"));
    assert_eq!(effort_of(None, Some(&decl("sonnet", None))), None);
    assert_eq!(effort_of(None, None), None);
}

#[test]
fn the_matching_table_of_aliases_full_names_and_suffixes() {
    let rows = [
        ("sonnet", "claude-sonnet-5-5", true),
        ("sonnet", "sonnet", true),
        ("sonnet", "claude-sonnet", true),
        ("sonnet", "claude-sonnet-5-5[1m]", true),
        ("sonnet[1m]", "claude-sonnet-5-5", true),
        ("claude-sonnet-5-5", "claude-sonnet-5-5", true),
        ("haiku", "claude-sonnet-5-5", false),
        ("sonnet", "claude-sonnetx-1", false),
        ("sonnet", "xclaude-sonnet-1", false),
        ("sonnet", "claude-opus-5-1", false),
        ("", "claude-sonnet-5-5", false),
        ("sonnet", "", false),
        ("", "", false),
    ];
    for (a, e, want) in rows {
        assert_eq!(model_matches(a, e), want, "{a:?} vs {e:?}");
    }
}

#[test]
fn a_gap_needs_a_role_model_a_known_effective_model_and_a_mismatch() {
    let role = Some(ModelSource::Role);
    assert!(gap(role, "sonnet", Some("claude-opus-5-1")));
    assert!(!gap(role, "sonnet", Some("claude-sonnet-5-5")));
    assert!(!gap(role, "sonnet", None), "unknown is never flagged");
    assert!(!gap(
        Some(ModelSource::ToolDefault),
        "sonnet",
        Some("claude-opus-5-1")
    ));
    assert!(!gap(role, "", Some("claude-opus-5-1")));
    // a session of ST-38a has no source: compared when it stored a model (row 17)
    assert!(gap(None, "haiku", Some("claude-sonnet-5-5")));
    assert!(!gap(None, "", Some("claude-sonnet-5-5")));
}

#[test]
fn a_router_model_that_differs_is_a_gap() {
    let router = Some(ModelSource::Router);
    assert!(gap(router, "sonnet", Some("claude-opus-4")));
    assert!(!gap(router, "sonnet", Some("claude-sonnet-4-5")));
    assert!(!gap(
        Some(ModelSource::ToolDefault),
        "sonnet",
        Some("claude-opus-4")
    ));
}

#[test]
fn the_gap_alerts_on_entry_only_and_re_arms_on_leaving() {
    assert_eq!(gap_alert(false, true), Some(Alert::ModelGap));
    assert_eq!(gap_alert(true, true), None);
    assert_eq!(gap_alert(true, false), None);
    assert_eq!(gap_alert(false, false), None);
}

proptest! {
    #[test]
    fn an_alias_matches_its_own_full_names_and_no_other_family(
        a in "[a-z]{3,8}", b in "[a-z]{3,8}", n in 0u8..99,
    ) {
        let own = format!("claude-{a}-{n}");
        let other = format!("claude-{b}-{n}");
        prop_assert!(model_matches(&a, &own));
        prop_assume!(a != b);
        prop_assert!(!model_matches(&a, &other));
    }
}
