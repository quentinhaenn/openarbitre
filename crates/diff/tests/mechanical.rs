//! ST-206 T-14: mechanical blocks, computed last (RG-ST206-39).

mod analyzers_support;
mod eval_support;

use analyzers_support::{commit, compare, repo};
use anvil_core::Value;
use anvil_diff::analyzers::files::Files;
use anvil_diff::comparison::Outcome;
use anvil_diff::comparison::{Analyzer, Context, Output, build};
use anvil_diff::mechanical::mark;
use anvil_diff::model::{Comparison, Observation};

fn b(x: &str) -> Option<&[u8]> {
    Some(x.as_bytes())
}

/// `(path, before, after)` over two commits, marked; the comparison.
fn marked(tag: &str, path: &str, before: &str, after: &str) -> Comparison {
    let d = repo(tag);
    let base = commit(&d, &[(path, b(before))]);
    let head = commit(&d, &[(path, b(after))]);
    let mut c = compare(&d, &base, &head, &[]);
    mark(&d, &mut c);
    c
}

fn reasons(c: &Comparison) -> Vec<Option<String>> {
    c.blocks
        .iter()
        .map(|b| match &b.mechanical {
            Some(Value::Str(s)) => Some(s.clone()),
            None => None,
            other => panic!("{other:?}"),
        })
        .collect()
}

fn one(r: &str) -> Vec<Option<String>> {
    vec![Some(r.into())]
}

#[test]
fn indentation_change_in_rust_is_whitespace() {
    let c = marked(
        "m-ws-rs",
        "a.rs",
        "fn a() {\n    x\n}\n",
        "fn a() {\n        x\n}\n",
    );
    assert_eq!(reasons(&c), one("whitespace"));
}

#[test]
fn the_same_change_in_an_indentation_sensitive_file_is_not_mechanical() {
    for path in ["a.py", "a.yaml", "Makefile", "a.md", "a.hs", "a.rst"] {
        let c = marked("m-ws-sens", path, "a:\n    x\n", "a:\n        x\n");
        assert_eq!(reasons(&c), vec![None], "{path}");
    }
}

#[test]
fn an_added_blank_line_is_whitespace() {
    let c = marked("m-blank", "a.rs", "a\nb\n", "a\n\nb\n");
    assert_eq!(reasons(&c), one("whitespace"));
}

#[test]
fn changed_words_are_not_whitespace() {
    let c = marked("m-words", "a.rs", "fn  a ( )\n", "fn a()\n");
    assert_eq!(reasons(&c), vec![None]);
}

#[test]
fn a_comment_reworded_is_a_comment() {
    let c = marked(
        "m-comment",
        "a.rs",
        "// old note\nfn a() {}\n",
        "// new note\nfn a() {}\n",
    );
    assert_eq!(reasons(&c), one("comment"));
    let c = marked("m-comment-sh", "a.sh", "# old\nls\n", "# new\nls\n");
    assert_eq!(reasons(&c), one("comment"));
}

#[test]
fn a_comment_with_a_rule_id_directive_or_link_is_not_mechanical() {
    for note in [
        "// RG-ST04-5.2 item 5: required",
        "// INV-1 holds",
        "// PROP-3",
        "// AC-2 covered",
        "// clippy::all is off",
        "// rustfmt::skip",
        "// ponytail: ceiling",
        "// see https://x.y/z",
        "// see [doc](a.md)",
        "// allow(dead_code) here",
    ] {
        let c = marked(
            "m-comment-no",
            "a.rs",
            "// old note\nx\n",
            &format!("{note}\nx\n"),
        );
        assert_eq!(reasons(&c), vec![None], "{note}");
    }
}

#[test]
fn a_block_with_one_code_line_among_comments_is_not_a_comment() {
    let c = marked("m-mixed", "a.rs", "// a\n// b\n", "// a2\nlet x = 1;\n");
    assert_eq!(reasons(&c), vec![None]);
}

#[test]
fn lockfiles_are_never_mechanical() {
    let c = marked("m-lock", "Cargo.lock", "a = 1\n", "a  =  1\n");
    assert_eq!(reasons(&c), vec![None]);
}

#[test]
fn a_pure_rename_is_never_mechanical() {
    let d = repo("m-rename");
    let base = commit(&d, &[("a.rs", b("fn a() {}\nfn b() {}\nfn c() {}\n"))]);
    analyzers_support::git(&d, &["mv", "a.rs", "b.rs"]);
    let head = commit(&d, &[]);
    let mut c = compare(&d, &base, &head, &[]);
    mark(&d, &mut c);
    assert!(reasons(&c).iter().all(Option::is_none), "{:?}", reasons(&c));
}

struct Pin {
    fragments: bool,
    id: &'static str,
}

impl Analyzer for Pin {
    fn name(&self) -> &'static str {
        "pin"
    }
    fn version(&self) -> &'static str {
        "1"
    }
    fn run(&self, ctx: &Context) -> Result<Output, String> {
        let fragments = if self.fragments {
            ctx.blocks[0]
                .fragments
                .iter()
                .map(|f| f.id.clone())
                .collect()
        } else {
            vec![]
        };
        Ok(Output {
            observations: vec![Observation {
                id: self.id.into(),
                analyzer: "pin".into(),
                kind: "k".into(),
                fragments,
                text: "t".into(),
                evidence: vec![],
            }],
            limits: vec![],
        })
    }
}

fn with_pin(tag: &str, pin: &Pin) -> Comparison {
    let d = repo(tag);
    let base = commit(&d, &[("a.rs", b("fn a() {\n    x\n}\n"))]);
    let head = commit(&d, &[("a.rs", b("fn a() {\n        x\n}\n"))]);
    let Outcome::Built(mut c) = build(&d, &base, &head, &[pin]).unwrap() else {
        panic!("not built")
    };
    mark(&d, &mut c);
    c
}

#[test]
fn an_observation_on_a_fragment_or_on_the_file_blocks_the_mechanical_mark() {
    let on_fragment = with_pin(
        "m-obs-frag",
        &Pin {
            fragments: true,
            id: "o-k-x",
        },
    );
    assert_eq!(reasons(&on_fragment), vec![None]);
    let on_file = with_pin(
        "m-obs-file",
        &Pin {
            fragments: false,
            id: "o-config-a.rs",
        },
    );
    assert_eq!(reasons(&on_file), vec![None]);
    let elsewhere = with_pin(
        "m-obs-else",
        &Pin {
            fragments: false,
            id: "o-config-b.rs",
        },
    );
    assert_eq!(reasons(&elsewhere), one("whitespace"));
}

#[test]
fn the_lockfile_observation_of_the_files_analyzer_keeps_the_block_unexplained() {
    let d = repo("m-lock-files");
    let base = commit(&d, &[("Cargo.lock", b("a = 1\n"))]);
    let head = commit(&d, &[("Cargo.lock", b("a  =  1\n"))]);
    let mut c = compare(&d, &base, &head, &[&Files]);
    mark(&d, &mut c);
    assert!(c.observations.iter().any(|o| o.kind == "lockfile"));
    assert_eq!(reasons(&c), vec![None]);
}
