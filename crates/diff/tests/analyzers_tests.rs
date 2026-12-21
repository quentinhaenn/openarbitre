//! ST-206 T-12: `tests` (RG-ST206-34) and `impact` (RG-ST206-35) analyzers.

mod analyzers_support;
mod eval_support;

use analyzers_support::{commit, compare, ids, obs, repo};
use anvil_diff::analyzers::impact::Impact;
use anvil_diff::analyzers::tests::Tests;
use anvil_diff::model::{Range, Side, parse_fragment_id};

fn b(x: &str) -> Option<&[u8]> {
    Some(x.as_bytes())
}

const BASE: &str = "#[test]\nfn a() {\n    assert_eq!(1, 1);\n    assert_eq!(2, 2);\n    assert!(true);\n}\n\n#[test]\nfn gone() {\n    assert!(true);\n}\n\n#[test]\nfn same() {\n    assert!(true);\n}\n\n#[test]\nfn dbg() {\n    debug_assert!(true);\n    assert_ne!(1, 2);\n}\n\nfn helper() {}\n";
const HEAD: &str = "#[test]\nfn a() {\n    assert_eq!(1, 1);\n    assert!(true);\n}\n\n#[test]\nfn same() {\n    assert!(true);\n}\n\n#[test]\nfn dbg() {\n    assert!(true);\n    assert_ne!(1, 2);\n}\n\nfn helper() {}\n";

#[test]
fn st206_a_removed_test_and_a_lowered_assertion_count_are_observed() {
    let d = repo("tests");
    let base = commit(
        &d,
        &[
            ("src/t.rs", b(BASE)),
            ("src/t.py", b("def test_x(): assert 1\n")),
        ],
    );
    let head = commit(&d, &[("src/t.rs", b(HEAD)), ("src/t.py", b(""))]);
    let c = compare(&d, &base, &head, &[&Tests]);
    // `dbg` is 2 asserts on both sides (`debug_assert!` is not `assert!`); `same` is untouched; `.py` is not looked at.
    assert_eq!(
        ids(&c),
        [
            "o-assertions-lowered-src/t.rs::a",
            "o-test-removed-src/t.rs::gone"
        ]
    );

    let low = obs(&c, "o-assertions-lowered-src/t.rs::a");
    assert_eq!(
        (low.analyzer.as_str(), low.kind.as_str()),
        ("tests", "assertions-lowered")
    );
    assert!(low.text.contains("assertions 3 -> 2"), "{}", low.text);
    assert!(
        low.fragments.contains(&"src/t.rs#1:old:4".to_string()),
        "{:?}",
        low.fragments
    );
    for f in &low.fragments {
        let (_, side, line) = parse_fragment_id(f).unwrap();
        let span = if side == Side::Old { 2..=6 } else { 2..=5 };
        assert!(span.contains(&line), "{f} is outside `a`");
    }

    let gone = obs(&c, "o-test-removed-src/t.rs::gone");
    assert_eq!(gone.kind, "test-removed");
    assert!(!gone.fragments.is_empty());
    for f in &gone.fragments {
        let (_, side, line) = parse_fragment_id(f).unwrap();
        assert!(
            side == Side::Old && (8..=11).contains(&line),
            "{f} is outside `gone`"
        );
    }
}

#[test]
fn st206_a_test_added_or_kept_with_more_assertions_gives_nothing() {
    let d = repo("tests-neutral");
    let base = commit(
        &d,
        &[("src/t.rs", b("#[test]\nfn a() {\n    assert!(true);\n}\n"))],
    );
    let head = commit(
        &d,
        &[(
            "src/t.rs",
            b(
                "#[test]\nfn a() {\n    assert!(true);\n    assert!(1 < 2);\n}\n\n#[test]\nfn new() {}\n",
            ),
        )],
    );
    let c = compare(&d, &base, &head, &[&Tests]);
    assert_eq!(ids(&c), Vec::<&str>::new());
}

const MANIFEST: &str = "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";

fn project(core_cmp: &str, touched_extra: &str) -> Vec<(&'static str, Option<Vec<u8>>)> {
    let core = format!(
        "pub fn can_share(x: u32) -> bool {{\n    x > {core_cmp}\n}}\n\npub fn other() -> u32 {{\n    7\n}}\n"
    );
    let user = "use crate::core::can_share;\n\npub fn may(x: u32) -> bool {\n    can_share(x)\n}\n\n#[test]\nfn may_works() {\n    assert!(may(2));\n}\n";
    let touched = format!(
        "use crate::core::can_share;\n\npub fn t() -> bool {{\n    can_share(1){touched_extra}\n}}\n"
    );
    vec![
        ("Cargo.toml", Some(MANIFEST.as_bytes().to_vec())),
        (
            "src/lib.rs",
            Some(b"pub mod core;\npub mod touched;\npub mod user;\n".to_vec()),
        ),
        ("src/core.rs", Some(core.into_bytes())),
        ("src/user.rs", Some(user.as_bytes().to_vec())),
        ("src/touched.rs", Some(touched.into_bytes())),
    ]
}

fn commit_owned(d: &std::path::Path, files: &[(&str, Option<Vec<u8>>)]) -> String {
    let f: Vec<(&str, Option<&[u8]>)> = files.iter().map(|(p, b)| (*p, b.as_deref())).collect();
    commit(d, &f)
}

#[test]
fn st206_impact_names_untouched_callers_and_tests_of_each_changed_symbol_only() {
    let d = repo("impact");
    let base = commit_owned(&d, &project("1", ""));
    // `can_share` changes; `other` does not; `touched.rs` changes too, so its caller is not "untouched".
    let head = commit_owned(&d, &project("0", " && true"));
    let c = compare(&d, &base, &head, &[&Impact]);
    assert_eq!(
        ids(&c),
        [
            "o-callers-src/core.rs::can_share",
            "o-tests-src/core.rs::can_share",
        ],
        "no observation for `other` (unchanged) nor for `t` (changed, no caller)"
    );
    let callers = obs(&c, "o-callers-src/core.rs::can_share");
    assert_eq!(
        (callers.analyzer.as_str(), callers.kind.as_str()),
        ("impact", "callers")
    );
    assert!(
        callers
            .fragments
            .iter()
            .all(|f| f.starts_with("src/core.rs#"))
            && !callers.fragments.is_empty()
    );
    assert_eq!(
        callers.evidence.len(),
        1,
        "src/touched.rs is changed by the PR, so only `may` is untouched"
    );
    let e = &callers.evidence[0];
    assert_eq!((e.kind.as_str(), e.role.as_str()), ("context", "context"));
    assert_eq!(e.path.as_deref(), Some("src/user.rs"));
    assert_eq!(
        (e.side, e.range),
        (Some(Side::New), Some(Range { start: 3, end: 5 }))
    );
    assert_eq!(e.reference.revision, head);
    let kinds: Vec<&str> = e.support.iter().map(|q| q.kind.as_str()).collect();
    assert_eq!(kinds, ["resolved", "observed"]);
    assert!(e.support[1].scope.contains("code graph callers"));

    let tests = obs(&c, "o-tests-src/core.rs::can_share");
    assert_eq!(tests.kind, "tests");
    assert_eq!(tests.evidence.len(), 1);
    assert_eq!(tests.evidence[0].kind, "test");
    assert_eq!(tests.evidence[0].path.as_deref(), Some("src/user.rs"));
    assert_eq!(tests.evidence[0].range, Some(Range { start: 7, end: 10 }));
}

#[test]
fn st206_impact_is_empty_when_no_rust_file_changed_or_a_symbol_has_no_dependents() {
    let d = repo("impact-none");
    let base = commit_owned(&d, &project("1", ""));
    let docs = commit(&d, &[("README.md", b("hi\n"))]);
    assert_eq!(
        ids(&compare(&d, &base, &docs, &[&Impact])),
        Vec::<&str>::new()
    );
    // only `other` changes: nothing calls it
    let mut p = project("1", "");
    p[2].1 = Some(
        b"pub fn can_share(x: u32) -> bool {\n    x > 1\n}\n\npub fn other() -> u32 {\n    8\n}\n"
            .to_vec(),
    );
    let head = commit_owned(&d, &p);
    let c = compare(&d, &base, &head, &[&Impact]);
    assert_eq!(ids(&c), Vec::<&str>::new());
    assert_eq!(c.analyzers[0].status, anvil_diff::model::Status::Ok);
}

#[test]
fn st206_impact_and_structural_read_the_trees_the_diff_was_built_on_not_a_replaced_commit() {
    use anvil_diff::analyzers::structural::Structural;
    let d = repo("replace-commit");
    let base = commit_owned(&d, &project("1", ""));
    let mut p = project("0", "");
    p.push((
        ".config/nextest.toml",
        Some(b"[profile.default]\nretries = 1\n".to_vec()),
    ));
    let head = commit_owned(&d, &p);
    // The head commit is replaced by the base commit: a tree read that honours it sees no change.
    analyzers_support::git(&d, &["replace", &head, &base]);
    let c = compare(&d, &base, &head, &[&Impact, &Structural]);
    assert_eq!(
        ids(&c),
        [
            "o-callers-src/core.rs::can_share",
            "o-config-.config/nextest.toml",
            "o-tests-src/core.rs::can_share",
        ]
    );
}
