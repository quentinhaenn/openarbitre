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

// ST-134 RG-134-1: scoped keys.

#[test]
fn scoped_joins_the_project_hash_and_the_name() {
    assert_eq!(scoped("mon-saas", "st-76"), "p-9ee5a2deb6734b3c/st-76");
    assert_eq!(scoped("acme", "st-76"), "p-0724d383f4f6de0f/st-76");
    assert_eq!(
        scoped("acme", "st-76"),
        format!("{}/st-76", id("p-", "acme"))
    );
    assert_ne!(scoped("acme", "st-76"), scoped("other", "st-76"));
}

#[test]
fn the_name_is_kept_as_it_is() {
    assert_eq!(scoped("acme", "v1/2 x.y"), "p-0724d383f4f6de0f/v1/2 x.y");
    let long = "a".repeat(40);
    for name in [long.as_str(), "st-1.sheet", "M1 / beta"] {
        let key = scoped("acme", name);
        assert_eq!(unscope(&key), (Some("p-0724d383f4f6de0f"), name));
    }
}

#[test]
fn unscope_reads_the_prefix_shape() {
    assert_eq!(
        unscope("p-0724d383f4f6de0f/v1/2 x.y"),
        (Some("p-0724d383f4f6de0f"), "v1/2 x.y")
    );
    assert_eq!(unscope("st-1"), (None, "st-1"));
    // a legacy milestone with `/` is not scoped
    assert_eq!(unscope("a/b c"), (None, "a/b c"));
    // not hex, uppercase, too short, too long, no name after the slash
    for bad in [
        "p-0724d383f4f6de0g/x",
        "P-0724d383f4f6de0f/x",
        "p-0724d383f4f6de0/x",
        "p-0724d383f4f6de0f0/x",
        "p-0724d383f4f6de0f",
        "p-0724D383f4f6de0f/x",
    ] {
        assert_eq!(unscope(bad), (None, bad), "{bad}");
    }
}
