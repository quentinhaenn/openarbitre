//! ST-118 T-1: the summary body carries `decisions`, `decisions_error` and `impact`, add-only.
//! "wrong case" = the mutation that must fail it; "PIN" = already true with the stubs.

use anvil_core::{Schema, conforms, encode};
use anvil_diff::extract::{Category, Coverage, Risk};
use anvil_diff::summary::{Caller, Radius, Summary, SummaryDecision, output_schema};

const HEAD: &str = "2222222222222222222222222222222222222222";
const BASE: &str = "1111111111111111111111111111111111111111";
const OLD: &str = r#"{"base":"1111111111111111111111111111111111111111","head":"2222222222222222222222222222222222222222","rules":[],"verdict":"pass","zones":[],"zones_lowered":[]}"#;

fn plain() -> Summary {
    Summary::from_body(HEAD, OLD.as_bytes()).expect("old body decodes")
}

fn decision() -> SummaryDecision {
    SummaryDecision {
        id: "d1".into(),
        category: Category::PublicApi,
        summary: "New endpoint".into(),
        files: vec!["a.rs".into()],
        locations: vec![("a.rs".into(), 3)],
        risk: Risk::High,
        coverage: Coverage::Violates,
    }
}

fn with_decisions() -> Summary {
    Summary {
        decisions: Some(vec![decision()]),
        ..plain()
    }
}

fn body_with(extra: &str) -> Vec<u8> {
    OLD.replace("\"verdict\"", &format!("{extra},\"verdict\""))
        .into_bytes()
}

#[test]
fn body_roundtrips_decisions() {
    // wrong case: from_body drops the `decisions` key
    let s = with_decisions();
    assert_eq!(Summary::from_body(HEAD, &s.to_body()), Some(s));
}

#[test]
fn body_encodes_decisions_literally() {
    // wrong case: another key name, or locations as bare pairs
    let want = r#"{"base":"1111111111111111111111111111111111111111","decisions":[{"category":"public_api","coverage":"violates","files":["a.rs"],"id":"d1","locations":[{"file":"a.rs","line":3}],"risk":"high","summary":"New endpoint"}],"head":"2222222222222222222222222222222222222222","rules":[],"verdict":"pass","zones":[],"zones_lowered":[]}"#;
    assert_eq!(encode(&with_decisions().to_value()), want);
}

#[test]
fn every_risk_coverage_and_category_roundtrips() {
    // wrong case: parse maps two words to the same variant
    let mut ds = Vec::new();
    for (i, (c, r, v)) in [
        (Category::Dependency, Risk::Medium, Coverage::Respects),
        (Category::Module, Risk::Low, Coverage::Uncovered),
        (Category::Migration, Risk::Unrated, Coverage::Violates),
        (Category::Config, Risk::High, Coverage::Respects),
    ]
    .into_iter()
    .enumerate()
    {
        ds.push(SummaryDecision {
            id: format!("d{i}"),
            category: c,
            risk: r,
            coverage: v,
            ..decision()
        });
    }
    let s = Summary {
        decisions: Some(ds),
        ..plain()
    };
    assert_eq!(Summary::from_body(HEAD, &s.to_body()), Some(s));
}

#[test]
fn empty_list_is_not_absent() {
    // wrong case: an empty list is encoded as no key
    let s = Summary {
        decisions: Some(vec![]),
        ..plain()
    };
    assert!(encode(&s.to_value()).contains(r#""decisions":[]"#));
    assert_eq!(Summary::from_body(HEAD, &s.to_body()), Some(s));
}

#[test]
fn old_body_without_decisions_decodes() {
    // PIN: older records keep decoding, with nothing computed
    let s = Summary::from_body(HEAD, OLD.as_bytes()).expect("decodes");
    assert_eq!(s.base, BASE);
    assert_eq!(
        (s.decisions, s.decisions_error, s.impact),
        (None, None, None)
    );
    // and re-encodes without the new keys
    assert_eq!(encode(&plain().to_value()), OLD);
}

#[test]
fn error_roundtrips() {
    // wrong case: from_body drops `decisions_error`
    for e in ["change_too_large", "decisions_unreadable"] {
        let s = Summary {
            decisions_error: Some(e.into()),
            ..plain()
        };
        assert!(encode(&s.to_value()).contains(&format!(r#""decisions_error":"{e}""#)));
        assert_eq!(Summary::from_body(HEAD, &s.to_body()), Some(s));
    }
}

#[test]
fn error_and_list_are_exclusive() {
    // wrong case: accept both keys
    let both = body_with(r#""decisions":[],"decisions_error":"change_too_large""#);
    assert_eq!(Summary::from_body(HEAD, &both), None);
}

#[test]
fn an_unknown_error_or_malformed_decision_is_refused() {
    // wrong case: store any string as the error, skip a malformed entry
    let unknown = body_with(r#""decisions_error":"boom""#);
    assert_eq!(Summary::from_body(HEAD, &unknown), None);
    let bad_risk = body_with(
        r#""decisions":[{"category":"config","coverage":"respects","files":[],"id":"d","locations":[],"risk":"extreme","summary":"s"}]"#,
    );
    assert_eq!(Summary::from_body(HEAD, &bad_risk), None);
    let no_id = body_with(
        r#""decisions":[{"category":"config","coverage":"respects","files":[],"locations":[],"risk":"low","summary":"s"}]"#,
    );
    assert_eq!(Summary::from_body(HEAD, &no_id), None);
}

#[test]
fn impact_roundtrips_and_encodes_literally() {
    // wrong case: untouched_callers and tests swapped, or the key dropped
    let s = Summary {
        impact: Some(Radius {
            untouched_callers: vec![Caller {
                symbol: "rust:fx::b::run".into(),
                file: "b.rs".into(),
            }],
            tests: vec!["rust:fx::b::runs".into()],
        }),
        ..plain()
    };
    assert!(encode(&s.to_value()).contains(
        r#""impact":{"tests":["rust:fx::b::runs"],"untouched_callers":[{"file":"b.rs","symbol":"rust:fx::b::run"}]}"#
    ));
    assert_eq!(Summary::from_body(HEAD, &s.to_body()), Some(s));
}

#[test]
fn output_schema_has_the_new_keys() {
    // wrong case: a new key marked required
    let Schema::Object(props) = output_schema() else {
        panic!("the output schema is an object");
    };
    for key in ["decisions", "decisions_error", "impact"] {
        let p = props.iter().find(|p| p.name == key);
        assert!(
            p.is_some_and(|p| !p.required),
            "{key} is optional and listed"
        );
    }
    for key in ["base", "head", "rules", "verdict", "zones", "zones_lowered"] {
        assert!(props.iter().any(|p| p.name == key && p.required), "{key}");
    }
}

#[test]
fn a_full_value_conforms_to_the_schema() {
    // wrong case: schema lists the keys with another shape
    let s = Summary {
        impact: Some(Radius {
            untouched_callers: vec![Caller {
                symbol: "rust:fx::b::run".into(),
                file: "b.rs".into(),
            }],
            tests: vec![],
        }),
        ..with_decisions()
    };
    assert!(encode(&s.to_value()).contains(r#""decisions":[{"#));
    assert_eq!(conforms(&output_schema(), &s.to_value()), Ok(()));
    let e = Summary {
        decisions_error: Some("change_too_large".into()),
        ..plain()
    };
    assert_eq!(conforms(&output_schema(), &e.to_value()), Ok(()));
}

#[test]
fn st225_an_old_body_says_nothing_of_the_base_rules() {
    assert_eq!(plain().base_refused, None);
    assert!(!encode(&plain().to_value()).contains("base_refused"));
}

#[test]
fn st225_body_roundtrips_what_it_says_of_the_base_rules() {
    for (said, key) in [
        (true, "\"base_refused\":true"),
        (false, "\"base_refused\":false"),
    ] {
        let s = Summary {
            base_refused: Some(said),
            ..plain()
        };
        assert!(encode(&s.to_value()).contains(key));
        assert_eq!(Summary::from_body(HEAD, &s.to_body()), Some(s));
    }
    let bad = body_with("\"base_refused\":\"no\"");
    assert_eq!(Summary::from_body(HEAD, &bad), None);
}

#[test]
fn st225_body_roundtrips_the_version_of_its_analysis() {
    assert_eq!(plain().analysis, None);
    assert!(!encode(&plain().to_value()).contains("analysis"));
    let s = Summary {
        analysis: Some("1+extractor-3".into()),
        ..plain()
    };
    assert!(encode(&s.to_value()).starts_with("{\"analysis\":\"1+extractor-3\","));
    assert_eq!(Summary::from_body(HEAD, &s.to_body()), Some(s.clone()));
    assert_eq!(conforms(&output_schema(), &s.to_value()), Ok(()));
    let bad = body_with("\"analysis\":4");
    assert_eq!(Summary::from_body(HEAD, &bad), None);
}
