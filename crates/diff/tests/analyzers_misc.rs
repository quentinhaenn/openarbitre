//! ST-206 T-12: `laws` and `structural` analyzers (RG-ST206-35), and RG-ST206-22 symbols (T-20).

mod analyzers_support;
mod eval_support;

use analyzers_support::{commit, compare, fragment_ids, ids, obs, repo};
use anvil_diff::analyzers::laws::Laws;
use anvil_diff::analyzers::structural::Structural;
use anvil_diff::model::{Range, Side};

fn b(x: &str) -> Option<&[u8]> {
    Some(x.as_bytes())
}

#[test]
fn st206_laws_reports_each_changed_law_file_and_executes_nothing() {
    let d = repo("laws");
    let base = commit(
        &d,
        &[
            ("laws/a.law", b("one\n")),
            ("laws/b.law", b("x\n")),
            ("laws/a.spec", b("s\n")),
            ("law.txt", b("t\n")),
        ],
    );
    let head = commit(
        &d,
        &[
            ("laws/a.law", b("two\n")),
            ("laws/a.spec", b("s2\n")),
            ("law.txt", b("t2\n")),
            ("laws/b.law", None),
        ],
    );
    let c = compare(&d, &base, &head, &[&Laws]);
    assert_eq!(
        ids(&c),
        ["o-law-changed-laws/a.law", "o-law-changed-laws/b.law"],
        "`.spec` and `law.txt` are not laws"
    );
    let o = obs(&c, "o-law-changed-laws/a.law");
    assert_eq!(
        (o.analyzer.as_str(), o.kind.as_str()),
        ("laws", "law-changed")
    );
    assert_eq!(o.fragments, fragment_ids(&c, "laws/a.law"));
    assert!(
        o.evidence
            .iter()
            .all(|e| e.kind == "changed" && e.support.iter().all(|q| q.kind != "executed"))
    );
    let del = obs(&c, "o-law-changed-laws/b.law");
    assert_eq!(
        del.evidence
            .iter()
            .filter(|e| e.side == Some(Side::New))
            .count(),
        0,
        "a deleted law has no head side"
    );
}

#[test]
fn st206_structural_turns_extractor_decisions_into_observations_on_matching_fragments() {
    let d = repo("structural");
    let base = commit(&d, &[("README.md", b("r\n"))]);
    let head = commit(
        &d,
        &[(
            ".config/nextest.toml",
            b("[profile.default]\nretries = 1\nslow-timeout = \"60s\"\n"),
        )],
    );
    let c = compare(&d, &base, &head, &[&Structural]);
    assert_eq!(ids(&c), ["o-config-.config/nextest.toml"]);
    let o = obs(&c, "o-config-.config/nextest.toml");
    assert_eq!(
        (o.analyzer.as_str(), o.kind.as_str()),
        ("structural", "config")
    );
    assert_eq!(o.fragments, fragment_ids(&c, ".config/nextest.toml"));
    assert_eq!(o.fragments.len(), 3);
    let e = &o.evidence[0];
    assert_eq!((e.kind.as_str(), e.role.as_str()), ("changed", "supports"));
    assert_eq!(
        (e.side, e.range),
        (Some(Side::New), Some(Range { start: 1, end: 3 }))
    );
    assert_eq!(e.claim, "after");
    assert_eq!(e.reference.revision, head);
    let scopes: Vec<(&str, &str)> = e
        .support
        .iter()
        .map(|q| (q.kind.as_str(), q.scope.as_str()))
        .collect();
    assert_eq!(
        scopes,
        [("resolved", "excerpt"), ("observed", "analyzer structural")]
    );
}

#[test]
fn st206_structural_is_silent_when_no_decision_is_found() {
    let d = repo("structural-none");
    let base = commit(&d, &[("a.txt", b("1\n"))]);
    let head = commit(&d, &[("a.txt", b("2\n"))]);
    let c = compare(&d, &base, &head, &[&Structural]);
    assert_eq!(ids(&c), Vec::<&str>::new());
}

#[test]
fn st206_fragments_and_blocks_carry_the_innermost_code_graph_symbol() {
    let d = repo("symbols");
    let src = "struct Z;\n\nimpl Z {\n    fn union(&self) -> u32 {\n        1\n    }\n}\n\nfn top() -> u32 {\n    2\n}\n";
    let base = commit(&d, &[("src/z.rs", b(src)), ("notes.txt", b("n\n"))]);
    let head = commit(
        &d,
        &[
            (
                "src/z.rs",
                b(&src
                    .replace("        1\n", "        3\n")
                    .replace("    2\n", "    4\n")),
            ),
            ("notes.txt", b("m\n")),
        ],
    );
    let c = compare(&d, &base, &head, &[]);
    let z: Vec<_> = c.blocks.iter().filter(|b| b.path == "src/z.rs").collect();
    assert_eq!(z.len(), 2);
    assert_eq!(z[0].symbols.old.as_deref(), Some("src/z.rs::Z::union"));
    assert_eq!(z[0].symbols.new.as_deref(), Some("src/z.rs::Z::union"));
    assert_eq!(z[1].symbols.new.as_deref(), Some("src/z.rs::top"));
    assert!(
        z[0].fragments
            .iter()
            .all(|f| f.symbol.as_deref() == Some("src/z.rs::Z::union"))
    );
    let n = c.blocks.iter().find(|b| b.path == "notes.txt").unwrap();
    assert!(n.symbols.old.is_none() && n.symbols.new.is_none());
    assert!(n.fragments.iter().all(|f| f.symbol.is_none()));
}

#[test]
fn st206_a_block_spanning_two_functions_has_no_block_symbol_but_each_fragment_its_own() {
    let d = repo("symbols-span");
    let base = commit(
        &d,
        &[(
            "s.rs",
            b("fn a() -> u32 {\n    1\n}\nfn b() -> u32 {\n    2\n}\n"),
        )],
    );
    let head = commit(&d, &[("s.rs", b("fn a() -> u32 {\n    9\n    8\n}\n"))]);
    let c = compare(&d, &base, &head, &[]);
    assert_eq!(c.blocks.len(), 1);
    let blk = &c.blocks[0];
    assert_eq!(
        (blk.old, blk.new),
        (
            Some(Range { start: 2, end: 5 }),
            Some(Range { start: 2, end: 3 })
        )
    );
    assert_eq!(blk.symbols.old, None, "old 2-5 spans `a` and `b`");
    assert_eq!(blk.symbols.new.as_deref(), Some("s.rs::a"));
    let at = |id: &str| {
        blk.fragments
            .iter()
            .find(|f| f.id == id)
            .unwrap()
            .symbol
            .as_deref()
    };
    assert_eq!(at("s.rs#1:old:2"), Some("s.rs::a"));
    assert_eq!(at("s.rs#1:old:3"), Some("s.rs::a"));
    assert_eq!(at("s.rs#1:old:4"), Some("s.rs::b"));
    assert_eq!(at("s.rs#1:old:5"), Some("s.rs::b"));
    assert_eq!(at("s.rs#1:new:3"), Some("s.rs::a"));
}

// CTDD: ST-206 amendment ST-225: a change of extractor changes the label of what reads its symbols
#[test]
fn st225_the_shipped_analyzers_name_the_current_extractor_version() {
    let current = format!("extractor-{}", anvil_codegraph::EXTRACTOR_VERSION);
    let naming: Vec<&str> = anvil_diff::analyzers::all()
        .iter()
        .filter(|a| a.version().ends_with(&current))
        .map(|a| a.name())
        .collect();
    assert_eq!(naming, ["impact", "structural", "tests"]);
}
