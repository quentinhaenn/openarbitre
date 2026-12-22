//! ST-206 T-13: evidence verification (RG-ST206-36 to 38): seven reference types, range and identifier checks.

mod analyzers_support;
mod eval_support;

use analyzers_support::{commit, repo};
use anvil_diff::evidence::{filter, verify};
use anvil_diff::model::{Evidence, Limit, Observation, Qualification, Range, Ref, Side};

const ZERO: &str = "0000000000000000000000000000000000000000";

fn spec_text() -> String {
    let mut lines: Vec<String> = (1..=400).map(|n| format!("line {n}")).collect();
    lines[198] = "**RG-ST04-5.2: subsets** `@Invariant`".into();
    lines[203] = "4. four".into();
    lines.join("\n") + "\n"
}

/// One commit with `SPEC` (400 lines) at `.ctdd/spec.md`, and the sha.
fn fixture(tag: &str) -> (std::path::PathBuf, String) {
    let d = repo(tag);
    let sha = commit(&d, &[(".ctdd/spec.md", Some(spec_text().as_bytes()))]);
    (d, sha)
}

fn r(ty: &str, id: &str, rev: &str) -> Ref {
    Ref {
        ty: ty.into(),
        id: id.into(),
        revision: rev.into(),
    }
}

fn no_port(_: &Ref) -> Result<bool, String> {
    Ok(false)
}

#[test]
fn git_blob_present_absent_and_bad_revision() {
    let (d, sha) = fixture("ev-blob");
    assert_eq!(
        verify(&d, &r("git_blob", ".ctdd/spec.md", &sha), &no_port),
        Ok(())
    );
    assert_eq!(
        verify(&d, &r("git_blob", "nope.md", &sha), &no_port),
        Err("ref_absent")
    );
    assert_eq!(
        verify(&d, &r("git_blob", ".ctdd/spec.md", ZERO), &no_port),
        Err("ref_absent")
    );
}

#[test]
fn git_commit_present_absent_and_revision_must_equal_id() {
    let (d, sha) = fixture("ev-commit");
    assert_eq!(verify(&d, &r("git_commit", &sha, &sha), &no_port), Ok(()));
    assert_eq!(
        verify(&d, &r("git_commit", ZERO, ZERO), &no_port),
        Err("ref_absent")
    );
    assert_eq!(
        verify(&d, &r("git_commit", &sha, ZERO), &no_port),
        Err("ref_absent")
    );
}

#[test]
fn each_port_type_ok_unverifiable_unreadable() {
    let (d, _) = fixture("ev-port");
    for ty in [
        "pr_revision",
        "knowledge_revision",
        "cycle_doc_revision",
        "test_run",
        "law_verdict",
    ] {
        let x = r(ty, "id-1", "rev-1");
        assert_eq!(verify(&d, &x, &|_: &Ref| Ok(true)), Ok(()), "{ty}");
        assert_eq!(
            verify(&d, &x, &|_: &Ref| Ok(false)),
            Err("ref_unverifiable"),
            "{ty}"
        );
        assert_eq!(
            verify(&d, &x, &|_: &Ref| Err("x".to_string())),
            Err("ref_unreadable"),
            "{ty}"
        );
    }
}

#[test]
fn port_receives_the_reference_and_git_types_never_call_it() {
    let (d, sha) = fixture("ev-port-arg");
    let seen = std::cell::RefCell::new(Vec::new());
    let port = |x: &Ref| {
        seen.borrow_mut().push(x.clone());
        Ok(true)
    };
    verify(&d, &r("pr_revision", "7", "abc"), &port).unwrap();
    verify(&d, &r("git_commit", &sha, &sha), &port).unwrap();
    assert_eq!(*seen.borrow(), vec![r("pr_revision", "7", "abc")]);
}

#[test]
fn unknown_type_is_dropped_even_when_the_port_says_yes() {
    let (d, _) = fixture("ev-unknown");
    assert_eq!(
        verify(&d, &r("telepathy", "a", "b"), &|_: &Ref| Ok(true)),
        Err("ref_type_unknown")
    );
}

fn ev(path: &str, rev: &str, side: Side, range: Option<(u32, u32)>, claim: &str) -> Evidence {
    Evidence {
        kind: "spec".into(),
        reference: r("git_blob", path, rev),
        path: Some(path.into()),
        side: Some(side),
        range: range.map(|(start, end)| Range { start, end }),
        symbol: None,
        role: "contradicts".into(),
        claim: claim.into(),
        support: vec![Qualification {
            kind: "resolved".into(),
            scope: "excerpt".into(),
            reference: None,
        }],
    }
}

fn observation(id: &str, analyzer: &str, evidence: Vec<Evidence>) -> Observation {
    Observation {
        id: id.into(),
        analyzer: analyzer.into(),
        kind: "k".into(),
        fragments: vec![],
        text: "t".into(),
        evidence,
    }
}

/// Filters one observation holding `e` (base = head = `sha`); returns the kept evidence count and the limits.
fn run(d: &std::path::Path, sha: &str, e: Evidence) -> (usize, Vec<(String, Limit)>) {
    let mut obs = vec![observation("o-1", "rules", vec![e])];
    let limits = filter(d, (sha, sha), &mut obs, &no_port);
    (obs[0].evidence.len(), limits)
}

fn lim(code: &str, text: &str) -> (String, Limit) {
    (
        "rules".into(),
        Limit {
            code: code.into(),
            text: text.into(),
        },
    )
}

#[test]
fn range_inside_the_file_is_kept() {
    let (d, sha) = fixture("ev-range-ok");
    for range in [(1, 400), (399, 400), (400, 400), (1, 1)] {
        let e = ev(".ctdd/spec.md", &sha, Side::New, Some(range), "plain claim");
        let (kept, limits) = run(&d, &sha, e);
        assert_eq!((kept, limits), (1, vec![]), "{range:?}");
    }
}

#[test]
fn range_past_the_end_or_malformed_is_dropped() {
    let (d, sha) = fixture("ev-range-bad");
    for range in [(399, 401), (401, 401), (0, 5), (5, 4)] {
        let e = ev(".ctdd/spec.md", &sha, Side::New, Some(range), "plain claim");
        let (kept, limits) = run(&d, &sha, e);
        assert_eq!(
            (kept, limits),
            (0, vec![lim("evidence_dropped", "o-1: past_end")]),
            "{range:?}"
        );
    }
}

#[test]
fn identifier_must_be_in_the_range_text() {
    let (d, sha) = fixture("ev-ident");
    let claim = "RG-ST04-5.2 item 4 is still required by the spec";
    let wrong = ev(".ctdd/spec.md", &sha, Side::New, Some((204, 204)), claim);
    assert_eq!(
        run(&d, &sha, wrong),
        (0, vec![lim("evidence_dropped", "o-1: identifier_absent")])
    );
    let wrong = ev(".ctdd/spec.md", &sha, Side::New, Some((205, 205)), claim);
    assert_eq!(
        run(&d, &sha, wrong),
        (0, vec![lim("evidence_dropped", "o-1: identifier_absent")])
    );
    let right = ev(".ctdd/spec.md", &sha, Side::New, Some((199, 205)), claim);
    assert_eq!(run(&d, &sha, right), (1, vec![]));
}

#[test]
fn side_old_reads_the_base_and_side_new_the_head() {
    let d = repo("ev-sides");
    let base = commit(&d, &[("f.md", Some(b"a\nb\n"))]);
    let head = commit(&d, &[("f.md", Some(b"a\nb\nc\nd\ne\n"))]);
    let obs = |side, range| {
        let mut o = vec![observation(
            "o-1",
            "files",
            vec![ev("f.md", &head, side, Some(range), "x")],
        )];
        let limits = filter(&d, (&base, &head), &mut o, &no_port);
        (o[0].evidence.len(), limits.len())
    };
    assert_eq!(obs(Side::New, (4, 5)), (1, 0));
    assert_eq!(obs(Side::Old, (4, 5)), (0, 1));
    assert_eq!(obs(Side::Old, (1, 2)), (1, 0));
}

#[test]
fn a_dropped_reference_is_removed_and_recorded_on_its_analyzer() {
    let (d, sha) = fixture("ev-drop-ref");
    let good = ev(".ctdd/spec.md", &sha, Side::New, Some((1, 2)), "c");
    let bad = ev("nope.md", &sha, Side::New, Some((1, 2)), "c");
    let mut other = ev(".ctdd/spec.md", &sha, Side::New, None, "c");
    other.reference = r("pr_revision", "7", "abc");
    let mut obs = vec![
        observation("o-1", "rules", vec![bad, good.clone()]),
        observation("o-2", "laws", vec![other]),
    ];
    let limits = filter(&d, (&sha, &sha), &mut obs, &no_port);
    assert_eq!(obs[0].evidence, vec![good]);
    assert!(obs[1].evidence.is_empty());
    assert_eq!(limits.len(), 2);
    assert_eq!(limits[0].0, "rules");
    assert_eq!(limits[0].1.code, "ref_absent");
    assert!(
        limits[0].1.text.starts_with("o-1: "),
        "{}",
        limits[0].1.text
    );
    assert_eq!(limits[1].0, "laws");
    assert_eq!(limits[1].1.code, "ref_unverifiable");
    assert!(
        limits[1].1.text.starts_with("o-2: "),
        "{}",
        limits[1].1.text
    );
}

#[test]
fn a_port_error_never_publishes() {
    let (d, sha) = fixture("ev-port-err");
    let mut e = ev(".ctdd/spec.md", &sha, Side::New, None, "c");
    e.reference = r("law_verdict", "v", "1");
    let mut obs = vec![observation("o-1", "laws", vec![e])];
    let limits = filter(&d, (&sha, &sha), &mut obs, &|_: &Ref| {
        Err("down".to_string())
    });
    assert!(obs[0].evidence.is_empty());
    assert_eq!(limits[0].1.code, "ref_unreadable");
}

#[test]
fn evidence_without_range_is_not_range_checked() {
    let (d, sha) = fixture("ev-no-range");
    let e = ev(
        ".ctdd/spec.md",
        &sha,
        Side::New,
        None,
        "RG-ST04-9.9 anywhere",
    );
    assert_eq!(run(&d, &sha, e), (1, vec![]));
}

#[test]
fn rule_ids_are_compared_exactly_not_by_prefix_substring_or_case() {
    let d = repo("ev-exact");
    let body = "x\n**RG-ST04-5.2: subsets**\nsee RG-ST04-5.21 here\nlower rg-st04-7.1 here\nxRG-ST04-9.1 glued\n";
    let sha = commit(&d, &[("s.md", Some(body.as_bytes()))]);
    let dropped = |claim: &str, range: (u32, u32)| {
        let e = ev("s.md", &sha, Side::New, Some(range), claim);
        run(&d, &sha, e)
    };
    let id_absent = (0, vec![lim("evidence_dropped", "o-1: identifier_absent")]);
    // `RG-ST04-5` is a prefix of the heading's `RG-ST04-5.2`.
    assert_eq!(dropped("RG-ST04-5 item 1 is required", (2, 2)), id_absent);
    // `RG-ST04-5.2` is a prefix of `RG-ST04-5.21`.
    assert_eq!(dropped("RG-ST04-5.2 is required", (3, 3)), id_absent);
    // case folded and glued ids are not the id.
    assert_eq!(dropped("RG-ST04-7.1 is required", (4, 4)), id_absent);
    assert_eq!(dropped("RG-ST04-9.1 is required", (5, 5)), id_absent);
    // the exact id is kept.
    assert_eq!(dropped("RG-ST04-5.2 is required", (2, 2)), (1, vec![]));
}
