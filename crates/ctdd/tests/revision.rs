//! ST-209 T-2 red tests: `stale` is a pure function of (record, current revision) (RG-209-10).
use anvil_ctdd::revision::{Revision, VerdictRecord, sha256_hex, stale};

fn rev(head: &str, clean: bool, law: &str, spec: &str) -> Revision {
    Revision {
        head: head.into(),
        clean,
        law_hash: law.into(),
        spec_hash: spec.into(),
    }
}

fn record(rev: Revision) -> VerdictRecord {
    VerdictRecord {
        repo: "/r".into(),
        domain: "sharing".into(),
        rev,
        at: 1_700_000_000,
        action: "law.verify".into(),
        commands: vec![],
        rows: vec![],
    }
}

fn reasons(rec: Revision, now: Revision) -> Vec<&'static str> {
    let s = stale(&record(rec), &now);
    assert_eq!(s.stale, !s.reasons.is_empty(), "stale is reasons != []");
    s.reasons
}

#[test]
fn sha256_hex_is_the_lowercase_digest() {
    assert_eq!(
        sha256_hex(b"1"),
        "6b86b273ff34fce19d6b804eff5a3f5747ada4eaa22f1d49c01e52ddb7875b4b"
    );
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}

#[test]
fn stale_by_head_only() {
    // main merged into the branch without touching the change: new head, same law and spec
    assert_eq!(
        reasons(rev("H1", true, "l", "s"), rev("H2", true, "l", "s")),
        ["head"]
    );
}

#[test]
fn unchanged_clean_tree_is_fresh() {
    assert_eq!(
        reasons(rev("H1", true, "l", "s"), rev("H1", true, "l", "s")),
        Vec::<&str>::new()
    );
}

#[test]
fn uncommitted_law_edit_is_law_and_dirty_then_head_and_law_once_committed() {
    assert_eq!(
        reasons(rev("H1", true, "l", "s"), rev("H1", false, "l2", "s")),
        ["law", "dirty"]
    );
    assert_eq!(
        reasons(rev("H1", true, "l", "s"), rev("H2", true, "l2", "s")),
        ["head", "law"]
    );
}

#[test]
fn spec_regenerated_and_committed_is_head_and_spec() {
    assert_eq!(
        reasons(rev("H1", true, "l", "s"), rev("H2", true, "l", "s2")),
        ["head", "spec"]
    );
}

#[test]
fn all_four_reasons_come_in_the_fixed_order() {
    assert_eq!(
        reasons(rev("H1", true, "l", "s"), rev("H2", false, "l2", "s2")),
        ["head", "law", "spec", "dirty"]
    );
}

#[test]
fn a_record_computed_on_a_dirty_tree_is_never_fresh() {
    // same dirty tree on both sides: it names no commit
    assert_eq!(
        reasons(rev("H1", false, "l", "s"), rev("H1", false, "l", "s")),
        ["dirty"]
    );
    // computed dirty, read clean at the same hashes: still dirty (the record, not the commit, was uncertain)
    assert_eq!(
        reasons(rev("H1", false, "l", "s"), rev("H1", true, "l", "s")),
        ["dirty"]
    );
}

#[test]
fn comparing_only_the_head_would_miss_an_edit_of_the_law() {
    let s = stale(
        &record(rev("H1", true, "l", "s")),
        &rev("H1", true, "edited", "s"),
    );
    assert!(s.stale);
    assert_eq!(s.reasons, ["law"]);
}
