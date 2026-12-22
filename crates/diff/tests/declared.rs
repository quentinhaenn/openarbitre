//! ST-207 T-12: declared sources, verbatim and with provenance (`02b_wave2.md` W2-A). No model.

mod eval_support;
mod wave2_common;

use std::path::Path;

use anvil_diff::comparison::{Analyzer, Outcome, build};
use anvil_diff::declared::{Declared, Role, collect, passages, role_of};
use anvil_diff::model::{Comparison, Range};
use wave2_common::{commit, git, repo};

fn compared(d: &Path, base: &str, head: &str) -> Comparison {
    let none: [&dyn Analyzer; 0] = [];
    match build(d, base, head, &none).expect("build") {
        Outcome::Built(c) => c,
        other => panic!("{other:?}"),
    }
}

fn of<'a>(items: &'a [Declared], source: &str) -> Vec<&'a Declared> {
    items.iter().filter(|i| i.source == source).collect()
}

// ---- A2: roles ---------------------------------------------------------------------------------

#[test]
fn st207_a_heading_gives_a_role_only_when_it_names_exactly_one() {
    for (h, want) in [
        ("Why", Role::Justification),
        ("2. Rationale", Role::Justification),
        ("What exists today (checked on `main`)", Role::Prior),
        ("Before", Role::Prior),
        ("Acceptance criteria", Role::Target),
        ("After", Role::Target),
        ("Open questions for the pilot", Role::Unknown),
        ("Hypotheses", Role::Unknown),
        // Not named, or named only in passing: never guessed.
        ("Need", Role::Unsorted), // names the state before in some stories, the target in others
        ("Target users", Role::Unsorted),
        ("Needle search", Role::Unsorted),
        ("Rules detailed after the merge", Role::Unsorted),
        ("Tasks", Role::Unsorted),
        ("", Role::Unsorted),
        // Two roles.
        ("Before and after", Role::Unsorted),
        ("Before / After", Role::Unsorted),
    ] {
        assert_eq!(role_of(h), want, "{h:?}");
    }
}

// ---- A3: passages ------------------------------------------------------------------------------

#[test]
fn st207_passages_are_verbatim_paragraphs_with_their_section_and_lines() {
    let text = "intro\n\n## Why\n\nThe limit does not\napply to admins.\n\n### Detail\nunless paused\n\n## Tasks\n- one\n";
    type Row = (Option<String>, Role, (u32, u32), String);
    let got: Vec<Row> = passages(text)
        .into_iter()
        .map(|p| (p.section, p.role, (p.range.start, p.range.end), p.text))
        .collect();
    let row = |s: Option<&str>, r, l, t: &str| (s.map(String::from), r, l, t.to_string());
    assert_eq!(
        got,
        [
            row(None, Role::Unsorted, (1, 1), "intro"),
            row(
                Some("Why"),
                Role::Justification,
                (5, 6),
                "The limit does not\napply to admins."
            ),
            row(Some("Detail"), Role::Justification, (9, 9), "unless paused"),
            row(Some("Tasks"), Role::Unsorted, (12, 12), "- one"),
        ]
    );
}

#[test]
fn st207_a_fenced_block_is_one_passage_and_its_hashes_are_not_headings() {
    let text = "## Why\n\n```sh\n# After\n\nrun it\n```\n\ntail\n";
    let got = passages(text);
    assert_eq!(got.len(), 2, "{got:?}");
    assert_eq!(got[0].text, "```sh\n# After\n\nrun it\n```");
    assert_eq!(got[0].range, Range { start: 3, end: 7 });
    assert_eq!(
        (got[1].role, got[1].text.as_str()),
        (Role::Justification, "tail")
    );
}

#[test]
fn st207_an_unclosed_fence_loses_no_text() {
    let got = passages("a\n\n```\n# x\n\nb\n");
    let all: Vec<&str> = got.iter().map(|p| p.text.as_str()).collect();
    assert_eq!(all, ["a", "```\n# x\n\nb"]);
}

// ---- A4: commits -------------------------------------------------------------------------------

#[test]
fn st207_commit_messages_are_quoted_whole_oldest_first_without_trailers() {
    let d = repo("dec-commits");
    let b = commit(&d, &[("a.txt", "1\n")], "base: not in range");
    let one = commit(
        &d,
        &[("a.txt", "2\n")],
        "raise the limit\n\nNever for guests,\nexcept in trials.\n\n## Why\n\nsupport asked\n\nSigned-off-by: X Y <x@y.z>\nReviewed-by: Z <z@y.z>",
    );
    let two = commit(&d, &[("a.txt", "3\n")], "second");
    let s = collect(&d, &compared(&d, &b, &two));
    let got: Vec<(&str, Role, &str)> = of(&s.items, "commit")
        .iter()
        .map(|i| (i.reference.id.as_str(), i.role, i.text.as_str()))
        .collect();
    assert_eq!(
        got,
        [
            (one.as_str(), Role::Unsorted, "raise the limit"),
            (
                one.as_str(),
                Role::Unsorted,
                "Never for guests,\nexcept in trials."
            ),
            (one.as_str(), Role::Unsorted, "support asked"),
            (two.as_str(), Role::Unsorted, "second"),
        ]
    );
    let r = &of(&s.items, "commit")[0].reference;
    assert_eq!(
        (r.ty.as_str(), r.revision.as_str()),
        ("git_commit", one.as_str())
    );
}

#[test]
fn st207_a_merge_commit_is_not_a_declared_source() {
    let d = repo("dec-merge");
    let b = commit(&d, &[("a.txt", "1\n")], "base");
    git(&d, &["checkout", "-q", "-b", "side"]);
    commit(&d, &[("b.txt", "1\n")], "side work");
    git(&d, &["checkout", "-q", "main"]);
    commit(&d, &[("c.txt", "1\n")], "main work");
    git(&d, &["merge", "-q", "--no-ff", "-m", "merge side", "side"]);
    let h = git(&d, &["rev-parse", "HEAD"]);
    let s = collect(&d, &compared(&d, &b, &h));
    let mut texts: Vec<&str> = of(&s.items, "commit")
        .iter()
        .map(|i| i.text.as_str())
        .collect();
    texts.sort_unstable();
    assert_eq!(texts, ["main work", "side work"]);
}

#[test]
fn st207_over_fifty_commits_keeps_the_newest_and_says_so() {
    let d = repo("dec-many");
    let b = commit(&d, &[("a.txt", "0\n")], "base");
    let mut h = String::new();
    for i in 1..=51 {
        h = commit(&d, &[], &format!("c{i}"));
    }
    let s = collect(&d, &compared(&d, &b, &h));
    let texts: Vec<&str> = of(&s.items, "commit")
        .iter()
        .map(|i| i.text.as_str())
        .collect();
    assert_eq!((texts.len(), texts[0], texts[49]), (50, "c2", "c51"));
    assert!(
        s.limits
            .contains(&("declared_truncated".into(), "50 of 51 commits read".into())),
        "{:?}",
        s.limits
    );
}

// ---- A5: comments ------------------------------------------------------------------------------

#[test]
fn st207_added_full_line_comments_are_quoted_with_their_place() {
    let d = repo("dec-comments");
    let b = commit(
        &d,
        &[("src/a.rs", "fn a() {}\n// old note\nfn z() {}\n")],
        "base",
    );
    let h = commit(
        &d,
        &[(
            "src/a.rs",
            "fn a() {}\n// old note\n// only when the lock is held,\n// never on retry\nlet x = 1; // trailing\nfn z() {}\n",
        )],
        "h",
    );
    let s = collect(&d, &compared(&d, &b, &h));
    let got = of(&s.items, "comment");
    assert_eq!(got.len(), 1, "{got:?}");
    let c = got[0];
    assert_eq!(
        c.text,
        "old note\nonly when the lock is held,\nnever on retry"
    );
    assert_eq!(
        (c.path.as_deref(), c.range),
        (Some("src/a.rs"), Some(Range { start: 2, end: 4 }))
    );
    assert_eq!(
        (c.reference.ty.as_str(), c.reference.id.as_str()),
        ("git_blob", "src/a.rs")
    );
    assert_eq!(
        (c.reference.revision.as_str(), c.role),
        (h.as_str(), Role::Unsorted)
    );
}

// ---- A6: cycle documents -----------------------------------------------------------------------

#[test]
fn st207_a_cycle_document_is_read_only_for_the_story_the_change_touches() {
    let d = repo("dec-cycle");
    let story = "# T\n\n## Why\n\nAdmins only.\n\n## Tasks\n\n- t\n";
    let b = commit(
        &d,
        &[
            (".ctdd/stories/ST-1/01_story.md", story),
            (".ctdd/stories/ST-2/01_story.md", "## Why\n\nother\n"),
        ],
        "base",
    );
    let h = commit(
        &d,
        &[(".ctdd/stories/ST-1/state.json", "{}\n"), ("a.txt", "x\n")],
        "h",
    );
    let s = collect(&d, &compared(&d, &b, &h));
    let got: Vec<(&str, Role, Option<&str>, Option<&str>)> = of(&s.items, "cycle_doc")
        .iter()
        .map(|i| {
            (
                i.text.as_str(),
                i.role,
                i.section.as_deref(),
                i.path.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        got,
        [(
            "Admins only.",
            Role::Justification,
            Some("Why"),
            Some(".ctdd/stories/ST-1/01_story.md")
        )]
    );
    assert_eq!(
        of(&s.items, "cycle_doc")[0].range,
        Some(Range { start: 5, end: 5 })
    );
}

/// A story without a sheet has nothing to read; a sheet that cannot be read is said.
#[test]
fn st225_a_missing_sheet_is_not_an_unreadable_one() {
    let d = repo("dec-sheet");
    let b = commit(&d, &[("a.txt", "x\n")], "base");
    let state = ".ctdd/stories/ST-1/state.json";
    let h = commit(&d, &[(state, "{}\n")], "no sheet");
    let limits = |h: &str| -> Vec<String> {
        let all = collect(&d, &compared(&d, &b, h)).limits;
        let unread = all.into_iter().filter(|l| l.0 == "declared_unreadable");
        unread.map(|l| l.1).collect()
    };
    assert_eq!(limits(&h), Vec::<String>::new());
    let sheet = ".ctdd/stories/ST-1/01_story.md";
    std::fs::write(d.join(sheet), b"## Why\n\n\xff\n").unwrap();
    let h = commit(&d, &[], "a sheet that is not UTF-8");
    assert_eq!(limits(&h), [format!("{sheet} at {h}")]);
}

// ---- A7 and ids --------------------------------------------------------------------------------

#[test]
fn st207_the_missing_pr_body_is_said_and_ids_are_unique_and_stable() {
    let d = repo("dec-ids");
    let b = commit(&d, &[("a.txt", "1\n")], "base");
    let h = commit(&d, &[("a.txt", "2\n"), ("b.rs", "// n\n")], "same\n\nsame");
    let c = compared(&d, &b, &h);
    let s = collect(&d, &c);
    assert!(
        s.limits.iter().any(|(k, _)| k == "pr_body_unavailable"),
        "{:?}",
        s.limits
    );
    let ids: Vec<&str> = s.items.iter().map(|i| i.id.as_str()).collect();
    assert_eq!(ids.len(), 3, "{ids:?}");
    let mut unique = ids.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), 3);
    assert_eq!(collect(&d, &c), s);
}

// ---- phase 8 findings --------------------------------------------------------------------------

#[test]
fn st207_an_edited_comment_is_quoted_whole_and_once() {
    let d = repo("dec-whole");
    let text = |two: &str, eleven: &str| {
        let mut l: Vec<String> = (1..=12).map(|n| format!("// c{n}")).collect();
        l[0] = "// Admins must never".into();
        l[1] = format!("// {two}");
        l[10] = format!("// {eleven}");
        l.join("\n") + "\nfn a() {}\n"
    };
    let b = commit(&d, &[("src/a.rs", &text("bypass this check.", "x"))], "b");
    let h = commit(
        &d,
        &[("src/a.rs", &text("bypass this check, even in tests.", "y"))],
        "h",
    );
    let s = collect(&d, &compared(&d, &b, &h));
    let got = of(&s.items, "comment");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0]
            .text
            .starts_with("Admins must never\nbypass this check, even in tests.\nc3"),
        "{:?}",
        got[0].text
    );
    assert_eq!(got[0].range, Some(Range { start: 1, end: 12 }));
}

#[test]
fn st207_a_heading_with_two_roles_or_a_negation_does_not_inherit() {
    for (parent, child, want) in [
        ("What changes", "Details", Role::Target),
        ("What changes", "Before and after", Role::Unsorted),
        ("Goals", "Non-goals", Role::Unsorted),
        ("Goals", "Out of scope", Role::Unsorted),
        ("Goals", "Goals and non-goals", Role::Unsorted),
        ("Tasks", "What does not change", Role::Unsorted),
        ("What changes", "State before", Role::Unsorted),
    ] {
        let got = passages(&format!("## {parent}\n\n### {child}\n\ntext\n"));
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].role, want, "{parent} > {child}");
    }
    assert_eq!(role_of("Goals and non-goals"), Role::Unsorted);
}

#[test]
fn st207_no_attribution_line_and_no_address_is_published() {
    let d = repo("dec-mail");
    let b = commit(&d, &[("a.txt", "1\n")], "b");
    let h = commit(
        &d,
        &[("a.txt", "2\n")],
        "subject\n\nNever for guests.\nCo-Authored-By: C <c@y.z>\n\nRefs: #12\nStand-by: never in tests\nSigned-off-by:X <x@y.z>\n\nReviewed-By: Z <z@y.z>",
    );
    let s = collect(&d, &compared(&d, &b, &h));
    let texts: Vec<&str> = of(&s.items, "commit")
        .iter()
        .map(|i| i.text.as_str())
        .collect();
    assert_eq!(
        texts,
        [
            "subject",
            "Never for guests.",
            "Refs: #12\nStand-by: never in tests"
        ]
    );
}

#[test]
fn st207_one_commit_that_is_not_utf8_does_not_hide_the_others() {
    let d = repo("dec-utf8");
    let b = commit(&d, &[("a.txt", "1\n")], "b");
    let one = commit(&d, &[("a.txt", "2\n")], "readable");
    // `git commit` repairs such a message, so the object is written raw.
    let tree = git(&d, &["rev-parse", "HEAD^{tree}"]);
    let mut raw =
        format!("tree {tree}\nparent {one}\nauthor t <t@t> 1 +0000\ncommitter t <t@t> 1 +0000\n\n")
            .into_bytes();
    raw.extend(b"caf\xe9 only for admins\n");
    std::fs::write(d.join(".git/raw"), raw).unwrap();
    let h = git(&d, &["hash-object", "-t", "commit", "-w", ".git/raw"]);
    let s = collect(&d, &compared(&d, &b, &h));
    let texts: Vec<&str> = of(&s.items, "commit")
        .iter()
        .map(|i| i.text.as_str())
        .collect();
    assert_eq!(texts, ["readable"]);
    let said: Vec<_> = s
        .limits
        .iter()
        .filter(|l| l.0 == "declared_unreadable")
        .collect();
    assert_eq!(said.len(), 1, "{:?}", s.limits);
    assert!(said[0].1.contains(&h[..12]), "{said:?}");
}
