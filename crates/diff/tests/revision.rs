//! ST-207 T-15: evidence revision and declared-source hash (`02b_wave2.md` W2-D).

mod eval_support;
mod wave2_common;

use anvil_diff::declared::Sources;
use anvil_diff::model::Decision;
use anvil_diff::revision::{evidence, parts, sources};
use wave2_common::*;

/// The decision `d-a` citing every changed line of `path`.
fn whole(s: &Scene, path: &str) -> Decision {
    one(&s.composed(Default::default(), |_| {
        vec![answer("d-a", &s.all_of(&[path]), &[])]
    }))
    .clone()
}

fn rev(s: &Scene, path: &str) -> String {
    evidence(&s.inputs(), &whole(s, path)).unwrap()
}

const A: &str = "pub fn a(n: u32) -> bool {\n    n <= 6\n}\n";

#[test]
fn st207_a_line_shift_keeps_the_revision_and_a_changed_or_reordered_text_does_not() {
    let d = repo("rev-shift");
    let b = commit(&d, &[("src/a.txt", "one\ntwo\n")], "b");
    let r = |body: &str| {
        git(&d, &["checkout", "-q", "--detach", &b]);
        let h = commit(&d, &[("src/a.txt", body)], "same message");
        let mut s = scene(&d, &b, &h);
        s.sources = Sources::default();
        let ids: Vec<String> =
            s.c.blocks
                .last()
                .unwrap()
                .fragments
                .iter()
                .map(|f| f.id.clone())
                .collect();
        let dec = one(&s.composed(Default::default(), |_| vec![answer("d-a", &ids, &[])])).clone();
        evidence(&s.inputs(), &dec).unwrap()
    };
    let first = r("one\ntwo\nvalidate\npersist\n");
    assert_eq!(first.len(), 64);
    assert_eq!(
        r("zero\none\ntwo\nvalidate\npersist\n"),
        first,
        "lines moved down, same text"
    );
    assert_ne!(r("one\ntwo\npersist\nvalidate\n"), first, "order counts");
    assert_ne!(r("one\ntwo\nvalidate\npersist!\n"), first);
}

#[test]
fn st207_a_new_caller_or_a_raised_zone_changes_the_revision_of_identical_code() {
    let d = repo("rev-caller");
    let caller = "use crate::a::a;\npub fn b() -> bool {\n    a(1)\n}\n";
    let b = commit(
        &d,
        &[
            ("Cargo.toml", CRATE),
            ("src/lib.rs", LIB),
            ("src/a.rs", A),
            ("src/b.rs", caller),
        ],
        "b",
    );
    let h = commit(&d, &[("src/a.rs", &A.replace("<=", "<"))], "h");
    let mut s = scene(&d, &b, &h);
    let first = rev(&s, "src/a.rs");
    let zone = s.zones.clone();
    s.zones = zones_of("Full = [\"src/a.rs\"]\n");
    assert_ne!(rev(&s, "src/a.rs"), first, "zone raised to Full");
    s.zones = zone;
    assert_eq!(rev(&s, "src/a.rs"), first);
    git(&d, &["checkout", "-q", "--detach", &b]);
    let b2 = commit(
        &d,
        &[(
            "src/admin.rs",
            "use crate::a::a;\npub fn admin() -> bool {\n    a(9)\n}\n",
        )],
        "main moves",
    );
    let h2 = commit(&d, &[("src/a.rs", &A.replace("<=", "<"))], "h");
    let mut s2 = scene(&d, &b2, &h2);
    s2.sources = s.sources.clone();
    assert_ne!(rev(&s2, "src/a.rs"), first, "a caller appeared on main");
}

#[test]
fn st207_only_sources_cited_or_on_its_files_count() {
    let d = repo("rev-src");
    let b = commit(
        &d,
        &[("src/a.txt", "1\n"), ("src/b.rs", "fn b() {}\n")],
        "b",
    );
    let h = commit(
        &d,
        &[
            ("src/a.txt", "2\n"),
            ("src/b.rs", "// only for admins\nfn b() { a() }\n"),
        ],
        "why it changed",
    );
    let mut s = scene(&d, &b, &h);
    let (a, bb) = (rev(&s, "src/a.txt"), rev(&s, "src/b.rs"));
    for i in &mut s.sources.items {
        i.text.push_str(" (edited)");
    }
    assert_eq!(
        rev(&s, "src/a.txt"),
        a,
        "an uncited commit message and another file's comment"
    );
    assert_ne!(rev(&s, "src/b.rs"), bb, "the comment sits in its file");
}

#[test]
fn st207_the_hash_of_the_sources_is_absent_without_any_and_follows_the_text() {
    assert_eq!(sources(&[]), None);
    let d = repo("rev-hash");
    let b = commit(&d, &[("src/a.txt", "1\n")], "b");
    let h = commit(&d, &[("src/a.txt", "2\n")], "why");
    let mut s = scene(&d, &b, &h);
    let first = sources(&s.sources.items).unwrap();
    assert_eq!(first.len(), 64);
    s.sources.items[0].text = "why not".into();
    assert_ne!(sources(&s.sources.items).unwrap(), first);
}

#[test]
fn st207_an_unreadable_citation_is_an_error_not_a_hash() {
    let d = repo("rev-err");
    let b = commit(&d, &[("src/a.txt", "1\n")], "b");
    let h = commit(&d, &[("src/a.txt", "2\n")], "h");
    let s = scene(&d, &b, &h);
    let mut dec = whole(&s, "src/a.txt");
    dec.fragments = vec!["src/gone.txt#1:new:1".into()];
    assert!(evidence(&s.inputs(), &dec).is_err());
}

/// ST-223 RG-3: a changed revision names the part that moved, and only it.
#[test]
fn st223_the_parts_name_what_moved() {
    let d = repo("rev-parts");
    let b = commit(
        &d,
        &[("Cargo.toml", CRATE), ("src/lib.rs", LIB), ("src/a.rs", A)],
        "b",
    );
    let h = commit(&d, &[("src/a.rs", &A.replace("<=", "<"))], "h");
    let mut s = scene(&d, &b, &h);
    let mut dec = whole(&s, "src/a.rs");
    let first = parts(&s.inputs(), &dec).unwrap();
    let names: Vec<&str> = first.iter().map(|p| p.0).collect();
    assert_eq!(
        names,
        [
            "text",
            "callers",
            "tests",
            "guarantees",
            "full_zone",
            "sources"
        ]
    );
    let moved = |s: &Scene, d: &Decision| -> Vec<&str> {
        let now = parts(&s.inputs(), d).unwrap();
        let pairs = first.iter().zip(&now).filter(|(a, b)| a != b);
        pairs.map(|(a, _)| a.0).collect()
    };
    assert!(moved(&s, &dec).is_empty());
    s.zones = zones_of("Full = [\"src/a.rs\"]\n");
    assert_eq!(moved(&s, &dec), ["full_zone"]);
    dec.impact.callers.push("src/z.rs#z".into());
    assert_eq!(moved(&s, &dec), ["callers", "full_zone"]);
    dec.fragments.push("src/a.rs#9:new:1".into());
    assert!(parts(&s.inputs(), &dec).is_err(), "unreadable is not empty");
}
