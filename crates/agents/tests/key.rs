//! Keys, ids, strip_control, rel_dir, settings (ST-33 INV-ST33-3, 9, 13).

use arbitre_agents::key::*;
use arbitre_agents::settings::Settings;
use proptest::prelude::*;

#[test]
fn fnv_known_answers() {
    assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(fnv1a64(b"foobar"), 0x8594_4171_f739_67e8);
}

#[test]
fn ids_have_prefix_and_16_hex() {
    assert_eq!(id("g-", "a"), "g-af63dc4c8601ec8c");
    assert_eq!(id("p-", ""), "p-cbf29ce484222325");
}

#[test]
fn generations_differ() {
    assert_ne!(generation_id("k", 0), generation_id("k", 1));
    assert_eq!(generation_id("k", 2), generation_id("k", 2));
}

#[test]
fn strip_vectors() {
    assert_eq!(strip_control("a\u{1b}[31mb\u{1b}[0mc"), "abc");
    assert_eq!(strip_control("a\u{7}b"), "ab");
    assert_eq!(strip_control("a\u{202e}b\u{200b}c\u{2028}d"), "abcd");
    assert_eq!(strip_control("plain é text"), "plain é text");
    assert_eq!(strip_control("a\nb"), "ab");
}

#[test]
fn rel_dir_cases() {
    assert_eq!(rel_dir("."), Some(".".into()));
    assert_eq!(rel_dir(""), Some(".".into()));
    assert_eq!(rel_dir("a/b"), Some("a/b".into()));
    assert_eq!(rel_dir("./a//b/"), Some("a/b".into()));
    assert_eq!(rel_dir("../x"), None);
    assert_eq!(rel_dir("/x"), None);
    assert_eq!(rel_dir("a/../b"), None);
    assert_eq!(rel_dir("a\u{7}"), None);
}

#[test]
fn settings_absent_empty_malformed_reported() {
    assert_eq!(Settings::from_text(None), Ok(Settings::default()));
    let ok = Settings::from_text(Some(r#"["prod","db"]"#)).unwrap();
    assert_eq!(ok.critical_targets, ["prod", "db"]);
    assert!(Settings::from_text(Some("{")).is_err());
    assert!(Settings::from_text(Some("[1]")).is_err());
}

proptest! {
    #[test]
    fn canonical_ignores_pair_order(a in ".*", b in ".*") {
        let x = canonical(vec![("a", text(&a)), ("b", text(&b))]);
        let y = canonical(vec![("b", text(&b)), ("a", text(&a))]);
        prop_assert_eq!(x, y);
    }

    #[test]
    fn one_changed_field_changes_the_key(a in ".*", b in ".*") {
        prop_assume!(a != b);
        let x = canonical(vec![("a", text(&a))]);
        let y = canonical(vec![("a", text(&b))]);
        prop_assert_ne!(x, y);
    }

    #[test]
    fn stripped_text_has_no_control_or_invisible(s in ".*") {
        prop_assert!(strip_control(&s).chars().all(|c| !c.is_control() && !invisible(c)));
    }

    #[test]
    fn clean_text_is_unchanged(s in "[a-zA-Z0-9 .,é]*") {
        prop_assert_eq!(strip_control(&s), s);
    }
}
