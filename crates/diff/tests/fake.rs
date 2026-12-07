//! The core through a language that is not Rust (INV-ST22-17, A-10, matrix US-3) and the verdict rules.

mod common;

use arbitre_diff::check_snapshot;
use arbitre_diff::facts::{Reader, Snapshot};
use common::Fake;

fn run(files: &[(&str, &str)], inv: &str) -> Result<arbitre_diff::Report, Vec<String>> {
    let f = Fake;
    let readers: [&dyn Reader; 1] = [&f];
    check_snapshot(&Snapshot::from_files(files), Some(inv), &readers)
        .map_err(|v| v.iter().map(ToString::to_string).collect())
}

fn rule(name: &str, from: &str, never: &str) -> String {
    format!(
        "[[invariant]]\nname = \"{name}\"\ndescription = \"{name} desc\"\nfrom = \"{from}\"\nnever_imports = [\"{never}\"]\n"
    )
}

#[test]
fn fake_language_violation_through_unchanged_core() {
    let inv = format!("format = 1\n{}", rule("a-not-b", "fake:a", "fake:b"));
    let r = run(&[("a/x.fake", "import b/c\n")], &inv).unwrap();
    assert!(r.failed());
    assert_eq!(r.violations.len(), 1);
    let v = &r.violations[0];
    assert_eq!(
        (
            v.at.as_str(),
            v.from.as_str(),
            v.imports.as_deref().unwrap(),
            v.invariant.as_str()
        ),
        ("a/x.fake:1:8", "fake:a", "fake:b/c", "a-not-b")
    );
    assert_eq!(v.description, "a-not-b desc");
    assert_eq!(r.checked_files, 1);
}

#[test]
fn unregistered_language_is_refused() {
    let inv = format!("format = 1\n{}", rule("a-not-b", "fake:a", "fake:b"));
    let r = arbitre_diff::check_snapshot(&Snapshot::from_files(&[]), Some(&inv), &[]);
    let p: Vec<String> = r.unwrap_err().iter().map(ToString::to_string).collect();
    assert!(
        p[0].contains("language \"fake\" is not read by this arbitre (supported: )"),
        "{p:?}"
    );
}

#[test]
fn prefix_by_segment_and_direct_only() {
    let inv = format!("format = 1\n{}", rule("a-not-bb", "fake:a", "fake:bb"));
    let r = run(
        &[("a/x.fake", "import b/c\n"), ("b/y.fake", "import bb/z\n")],
        &inv,
    )
    .unwrap();
    assert!(!r.failed(), "{r:?}");
}

#[test]
fn suspect_never_changes_verdict() {
    let inv = format!("format = 1\n{}", rule("ghost", "fake:zzz", "fake:b"));
    let r = run(&[("a/x.fake", "import b/c\n")], &inv).unwrap();
    assert!(!r.failed());
    assert_eq!(r.suspect.len(), 1);
    assert_eq!(r.suspect[0].no_code_matches, "fake:zzz");
}

#[test]
fn planned_crate_in_never_imports_is_not_suspect() {
    let inv = format!("format = 1\n{}", rule("a-not-web", "fake:a", "fake:web"));
    let r = run(&[("a/x.fake", "\n")], &inv).unwrap();
    assert!(r.suspect.is_empty());
}

#[test]
fn unreadable_in_scope_fails_and_bypass_lifts_only_it() {
    let inv = format!(
        "format = 1\n{}{}",
        rule("one", "fake:a", "fake:b"),
        rule("two", "fake:a", "fake:c")
    );
    let files = [("a/x.fake", "import b/q\nBROKEN\n")];
    let r = run(&files, &inv).unwrap();
    assert_eq!(r.violations.len(), 1);
    assert_eq!(r.unreadable.len(), 2);
    assert_eq!(r.unreadable[0].at, "a/x.fake:2:1");
    assert_eq!(r.unreadable[0].invariant, "one");

    let by = |i: &str| {
        format!("[[bypass]]\nfile = \"a/x.fake\"\ninvariant = \"{i}\"\nreason = \"checked\"\n")
    };
    let r = run(&files, &format!("{inv}{}", by("one"))).unwrap();
    assert_eq!(r.unreadable.len(), 1);
    assert_eq!(r.unreadable[0].invariant, "two");
    assert_eq!(r.violations.len(), 1, "a bypass never removes a violation");
    assert_eq!(r.bypassed.len(), 1);
    assert_eq!(
        r.bypassed[0].problem,
        "a/x.fake:2:1: the reader could not parse this part (BROKEN)"
    );
    assert_eq!(r.bypasses, 1);
}

#[test]
fn stale_bypasses() {
    let inv = format!(
        "format = 1\n{}[[bypass]]\nfile = \"a/x.fake\"\ninvariant = \"one\"\nreason = \"r\"\n[[bypass]]\nfile = \"gone.fake\"\ninvariant = \"one\"\nreason = \"r\"\n[[bypass]]\nfile = \"z/y.fake\"\ninvariant = \"one\"\nreason = \"r\"\n",
        rule("one", "fake:a", "fake:b")
    );
    let r = run(&[("a/x.fake", "\n"), ("z/y.fake", "BROKEN\n")], &inv).unwrap();
    assert!(!r.failed());
    let p: Vec<(&str, &str)> = r
        .bypassed
        .iter()
        .map(|b| (b.file.as_str(), b.problem.as_str()))
        .collect();
    assert_eq!(
        p,
        [
            (
                "a/x.fake",
                "none: the file now reads fully; this bypass can be removed"
            ),
            ("gone.fake", "none: file not found"),
            ("z/y.fake", "none: file is not in this invariant's scope"),
        ]
    );
}

#[test]
fn nothing_declared_reads_no_file() {
    let f = Fake;
    let readers: [&dyn Reader; 1] = [&f];
    let snap = Snapshot::new(vec!["a/x.fake".into()], |_| panic!("read"));
    for text in [None, Some(""), Some("format = 1\n")] {
        let r = check_snapshot(&snap, text, &readers).unwrap();
        assert_eq!(
            r.note.as_deref(),
            Some("no invariant declared; write them in .arbitre/invariants.toml")
        );
        assert_eq!(r.checked_files, 0);
        assert!(!r.failed());
    }
}

#[test]
fn not_checked_lists_known_languages_without_reader() {
    let inv = format!("format = 1\n{}", rule("one", "fake:a", "fake:b"));
    let r = run(
        &[
            ("a/x.fake", "\n"),
            ("t/gen.py", "x"),
            ("README.md", "x"),
            ("run.sh", "x"),
        ],
        &inv,
    )
    .unwrap();
    assert_eq!(r.not_checked, ["t/gen.py"]);
}
