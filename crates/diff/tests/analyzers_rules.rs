//! ST-206 T-11: `rules` analyzer (RG-ST206-33, RB-E6).

mod analyzers_support;
mod eval_support;

use analyzers_support::{commit, compare, ids, obs, repo};
use anvil_diff::analyzers::rules::Rules;
use anvil_diff::model::{Range, Side};

const SPEC: &str = "# spec\n\
(intro)\n\
**RG-ST04-5.2: subsets** `@Invariant`\n\
- **Formal:** each subset runs\n\
1. one\n\
2. two\n\
3. three\n\
4. four\n\
5. five: still required\n\
   continuation\n\
6. six\n\
**RG-ST04-6.1: next** `@Invariant`\n\
9. nine belongs to the next rule\n";

fn b(x: &str) -> Option<&[u8]> {
    Some(x.as_bytes())
}

/// Base: a code file citing the rule on line 3, the spec; head: `after` replaces the code file.
fn scenario(
    tag: &str,
    spec: Option<&str>,
    before: &str,
    after: &str,
) -> (std::path::PathBuf, String, String) {
    let d = repo(tag);
    let mut files = vec![("src/c.rs", b(before))];
    if let Some(s) = spec {
        files.push((".ctdd/stories/ST-04/02_specs.md", b(s)));
    }
    let base = commit(&d, &files);
    let head = commit(&d, &[("src/c.rs", b(after))]);
    (d, base, head)
}

const BEFORE: &str = "fn a() {}\n// kept\n    // (RG-ST04-5.2 item 5): each subset\nfn b() {}\n";
const AFTER: &str = "fn a() {}\n// kept\nfn b() {}\n";

#[test]
fn st206_a_removed_rule_id_still_in_the_spec_is_observed_with_the_spec_range() {
    let (d, base, head) = scenario("rule", Some(SPEC), BEFORE, AFTER);
    let c = compare(&d, &base, &head, &[&Rules]);
    assert_eq!(ids(&c), ["o-rule-removed-RG-ST04-5.2"]);
    let o = obs(&c, "o-rule-removed-RG-ST04-5.2");
    assert_eq!(
        (o.analyzer.as_str(), o.kind.as_str()),
        ("rules", "rule-removed")
    );
    assert_eq!(o.fragments, ["src/c.rs#1:old:3"]);
    assert!(o.text.contains("RG-ST04-5.2") && o.text.contains("src/c.rs"));
    let e = &o.evidence[..];
    assert_eq!(e.len(), 1);
    let e = &e[0];
    assert_eq!((e.kind.as_str(), e.role.as_str()), ("spec", "contradicts"));
    assert_eq!(e.path.as_deref(), Some(".ctdd/stories/ST-04/02_specs.md"));
    assert_eq!(e.side, Some(Side::New));
    assert_eq!(
        e.range,
        Some(Range { start: 3, end: 9 }),
        "heading line 3 to the first `5. ` item, line 9"
    );
    assert_eq!(
        (e.reference.ty.as_str(), e.reference.id.as_str()),
        ("git_blob", ".ctdd/stories/ST-04/02_specs.md")
    );
    assert_eq!(e.reference.revision, head);
    let kinds: Vec<&str> = e.support.iter().map(|q| q.kind.as_str()).collect();
    assert_eq!(kinds, ["resolved", "observed"]);
    assert!(e.claim.contains("RG-ST04-5.2") && e.claim.contains("item 5"));
    assert_eq!(c.analyzers[0].limits, []);
}

#[test]
fn st206_a_rule_id_still_present_in_an_added_line_of_the_file_is_not_removed() {
    let after = "fn a() {}\n// kept\n// moved: RG-ST04-5.2 item 5\nfn b() {}\n";
    let (d, base, head) = scenario("moved", Some(SPEC), BEFORE, after);
    let c = compare(&d, &base, &head, &[&Rules]);
    assert_eq!(ids(&c), Vec::<&str>::new());
}

#[test]
fn st206_without_an_item_the_range_is_the_heading_only() {
    let before = "// RG-ST04-5.2 is cited here, and again as RG-ST04-5.2.\nfn a() {}\n";
    let (d, base, head) = scenario("noitem", Some(SPEC), before, "fn a() {}\n");
    let c = compare(&d, &base, &head, &[&Rules]);
    let o = obs(&c, "o-rule-removed-RG-ST04-5.2");
    assert_eq!(
        o.fragments,
        ["src/c.rs#1:old:1"],
        "one fragment, however many times the id is on the line"
    );
    assert_eq!(o.evidence[0].range, Some(Range { start: 3, end: 3 }));
}

#[test]
fn st206_no_spec_no_heading_or_no_item_keeps_the_observation_with_a_limit() {
    let missing_item = "// RG-ST04-5.2 item 9\nfn a() {}\n";
    for (tag, spec, before) in [
        ("nospec", None, BEFORE),
        ("nohead", Some("# spec\nnothing here\n"), BEFORE),
        ("noitemline", Some(SPEC), missing_item),
    ] {
        let (d, base, head) = scenario(tag, spec, before, "fn a() {}\n");
        let c = compare(&d, &base, &head, &[&Rules]);
        let o = obs(&c, "o-rule-removed-RG-ST04-5.2");
        assert!(o.evidence.is_empty(), "{tag}");
        let codes: Vec<&str> = c.analyzers[0]
            .limits
            .iter()
            .map(|l| l.code.as_str())
            .collect();
        assert_eq!(codes, ["rule_not_in_spec"], "{tag}");
    }
}

#[test]
fn st206_the_item_search_stops_at_the_next_rule_heading() {
    // item 9 exists only after `**RG-ST04-6.1`
    let before = "// RG-ST04-5.2 item 9\nfn a() {}\n";
    let (d, base, head) = scenario("stop", Some(SPEC), before, "fn a() {}\n");
    let c = compare(&d, &base, &head, &[&Rules]);
    assert!(obs(&c, "o-rule-removed-RG-ST04-5.2").evidence.is_empty());
}

#[test]
fn st206_ids_are_matched_whole_and_the_same_rule_in_two_files_is_numbered() {
    let d = repo("two");
    let base = commit(
        &d,
        &[
            ("a.rs", b("// RG-ST04-5.2\n// RG-ST04-5 and RG-ST04-5.22\n")),
            ("z.rs", b("// RG-ST04-5.2\n")),
            (".ctdd/stories/ST-04/02_specs.md", b(SPEC)),
        ],
    );
    let head = commit(&d, &[("a.rs", b("")), ("z.rs", b(""))]);
    let c = compare(&d, &base, &head, &[&Rules]);
    assert_eq!(
        ids(&c),
        [
            "o-rule-removed-RG-ST04-5",
            "o-rule-removed-RG-ST04-5.2",
            "o-rule-removed-RG-ST04-5.2#2",
            "o-rule-removed-RG-ST04-5.22",
        ]
    );
    assert_eq!(
        obs(&c, "o-rule-removed-RG-ST04-5.2").fragments,
        ["a.rs#1:old:1"]
    );
    assert_eq!(
        obs(&c, "o-rule-removed-RG-ST04-5.2#2").fragments,
        ["z.rs#1:old:1"]
    );
}

#[test]
fn st206_a_spec_over_one_mebibyte_is_not_read_and_gives_the_limit() {
    let big = format!("{SPEC}{}", "x\n".repeat(600_000));
    let (d, base, head) = scenario("bigspec", Some(&big), BEFORE, AFTER);
    let c = compare(&d, &base, &head, &[&Rules]);
    assert!(obs(&c, "o-rule-removed-RG-ST04-5.2").evidence.is_empty());
    assert_eq!(c.analyzers[0].limits[0].code, "rule_not_in_spec");
}

#[test]
fn st206_the_analyzers_read_the_blobs_the_diff_was_built_on_not_replace_refs() {
    let d = repo("replace");
    let base = commit(
        &d,
        &[
            ("src/c.rs", b(BEFORE)),
            (".ctdd/stories/ST-04/02_specs.md", b(SPEC)),
        ],
    );
    let head = commit(&d, &[("src/c.rs", b(AFTER))]);
    let blob = analyzers_support::git(&d, &["rev-parse", &format!("{base}:src/c.rs")]);
    std::fs::write(d.join("other.txt"), "fn a() {}\n").unwrap();
    let other = analyzers_support::git(&d, &["hash-object", "-w", "other.txt"]);
    analyzers_support::git(&d, &["replace", &blob, &other]);
    let c = compare(&d, &base, &head, &[&Rules]);
    assert_eq!(ids(&c), ["o-rule-removed-RG-ST04-5.2"]);
}

#[test]
fn st206_a_file_that_cannot_be_read_gives_a_limit_not_silence() {
    let big = format!("// RG-ST04-5.2 item 5\n{}", "x".repeat(1_100_000));
    let (d, base, head) = scenario("bigold", Some(SPEC), &big, "fn a() {}\n");
    let c = compare(&d, &base, &head, &[&Rules]);
    assert_eq!(ids(&c), Vec::<&str>::new());
    let l = &c.analyzers[0].limits;
    assert_eq!(
        (l[0].code.as_str(), l[0].text.as_str()),
        ("file_unreadable", "src/c.rs")
    );
}
