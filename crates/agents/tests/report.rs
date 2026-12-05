//! Report identity, ids, framing questions (ST-33 T-4; INV-ST33-4, PROP-ST33-4).

use arbitre_agents::refusal::FORM_INVALID;
use arbitre_agents::report::*;
use proptest::prelude::*;

#[test]
fn point_parsing() {
    let p = |s: &str| parse_point(s).unwrap();
    assert_eq!(
        p("k1=Fix  the X"),
        Point {
            identity: "k1".into(),
            title: "Fix  the X".into()
        }
    );
    assert_eq!(
        p("k1="),
        Point {
            identity: "k1".into(),
            title: "k1".into()
        }
    );
    assert_eq!(
        p("Fix  The X"),
        Point {
            identity: "fix the x".into(),
            title: "Fix  The X".into()
        }
    );
    assert_eq!(p("a b=c").identity, "a b=c", "a key has no whitespace");
    assert_eq!(p("=title").identity, "=title");
    for bad in ["", "  ", "\u{7}"] {
        assert_eq!(parse_point(bad).unwrap_err().id, FORM_INVALID, "{bad:?}");
    }
}

#[test]
fn point_ids_are_literal_and_scoped_to_the_chantier() {
    assert_eq!(point_id("c1", "k"), point_id("c1", "k"));
    assert_ne!(point_id("c1", "k"), point_id("c2", "k"));
    assert_ne!(point_id("c1", "k"), point_id("c1", "l"));
    assert!(point_id("c1", "k").starts_with("p-") && point_id("c1", "k").len() == 18);
    assert_ne!(batch_id("c1", "end"), batch_id("c1", "start"));
    assert_ne!(
        question_id("c1", "end", "Q?"),
        question_id("c1", "end", "R?")
    );
    assert_eq!(
        question_id("c1", "end", "Which  Q?"),
        question_id("c1", "end", "which q?")
    );
}

#[test]
fn case_and_whitespace_variants_give_one_id() {
    let id = |t: &str| point_id("c", &parse_point(t).unwrap().identity);
    assert_eq!(id("Fix  X"), id("fix x"));
    assert_eq!(id("  FIX\tx "), id("fix x"));
    assert_ne!(id("fix x"), id("fix y"));
}

#[test]
fn framing_questions_follow_the_decision_rules() {
    let (q, o) = parse_question("Which path?|b=slow|a=fast").unwrap();
    assert_eq!((q.as_str(), o.len()), ("Which path?", 2));
    assert_eq!(o[0], ("a".into(), "fast".into()));
    for bad in ["Q?", "Q?|a=x", "Q?|a=x|c=y", "|a=x|b=y"] {
        assert_eq!(parse_question(bad).unwrap_err().id, FORM_INVALID, "{bad}");
    }
}

proptest! {
    #[test]
    fn permuting_a_batch_keeps_the_ids(mut titles in prop::collection::vec("[a-zA-Z ]{1,12}", 1..6), seed in any::<u64>()) {
        let ids = |t: &[String]| {
            let mut v: Vec<_> = t.iter().filter_map(|x| parse_point(x).ok())
                .map(|p| point_id("c", &p.identity)).collect();
            v.sort();
            v.dedup();
            v
        };
        let before = ids(&titles);
        let n = titles.len();
        titles.rotate_left((seed as usize) % n);
        titles.reverse();
        prop_assert_eq!(before, ids(&titles));
    }
}
