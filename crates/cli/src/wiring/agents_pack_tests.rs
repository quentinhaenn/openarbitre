//! ST-139 T-2 red tests: `assemble` (RG-139-1 sources, -3, -5). Locked: a coder never edits them.
//! Body formats: `Sealed tests` and `Code` chunks are `<id or path>\n<text>` joined by `\n`;
//! `Spec rules` is the `spec::print` of each spec, concatenated; `Memory` is the lines joined by `\n`.

use std::cell::RefCell;

use arbitre_agents::pack::Pack;
use arbitre_ctdd::lock::{Lock, Sealed};

use super::*;

const PRICING: &str = include_str!("../../../ctdd/tests/laws/pricing.spec");
const LIB: &str = "pub fn f() {}\n#[cfg(test)] mod tests { #[test] fn t1() { assert_eq!(1, 1); } #[test] fn t2() { assert_eq!(2, 2); } }";
const X_RS: &str = "pub struct Q { pub a: u32 }\n/// Doc.\npub fn f(x: u32) -> u32 {\n    x + 1\n}\nimpl Q {\n    pub fn g(&self) -> u32 { self.a }\n}\n";
const INV_01: &str = "\\spec pricing \\rigor Full \\law_hash c95f9174d675cd5ce7e31db8fd6a754e65142080c665a34880f0a695e5d4410c
\\rule INV-01 \\hash 6c3550574c7376d1641243e89862f5fcb71a4656e69a08dc392509ba93df8a7c
\\canonical \\invariant INV-01 \\forall quote \\except profile = Employee \\ensure quote.final_price >= quote.cost_price
\\sort profile enum [Employee, Management] ; quote entity ; quote.cost_price numeric ; quote.final_price numeric
\\resolve Employee rust:pricing::Profile::Employee exact
\\resolve profile rust:pricing::Profile exact
\\resolve quote rust:pricing::Quote exact
\\resolve quote.cost_price rust:pricing::Quote::cost_price exact
\\resolve quote.final_price rust:pricing::Quote::final_price exact
\\obligation holds \\min_activations 10
\\checks rust:pricing::tests::margin_floor_holds
";

fn sheet(rules: &str, files: &str) -> String {
    format!("**T-1 t**\n- Rules: {rules}\n- Files: {files}\n- Reuse: y\n")
}

fn lock(symbols: &[&str]) -> Lock {
    Lock {
        tests: symbols
            .iter()
            .map(|s| Sealed {
                symbol: (*s).into(),
                body_hash: "h".into(),
            })
            .collect(),
        files: vec![],
    }
}

/// `assemble` over `files` (path, text), none created by the skeleton, no memory.
fn run(sheet: &str, lock: Option<&Lock>, specs: &[String], files: &[(&str, &str)]) -> Pack {
    run_with(sheet, lock, specs, files, &[], &|_| Ok(vec![]))
}

fn run_with(
    sheet: &str,
    lock: Option<&Lock>,
    specs: &[String],
    files: &[(&str, &str)],
    created: &[String],
    notes: Notes<'_>,
) -> Pack {
    let read = |p: &str| {
        files
            .iter()
            .find(|(f, _)| *f == p)
            .map(|(_, t)| (*t).to_string())
    };
    assemble(&Inputs {
        sheet,
        num: "139",
        lock,
        specs,
        read: &read,
        created,
        notes,
    })
}

fn block(pack: &Pack, title: &str) -> Option<String> {
    pack.blocks
        .iter()
        .find(|(t, _)| *t == title)
        .map(|(_, b)| b.clone())
}

#[test]
fn a_sealed_test_block_holds_the_body_of_each_symbol() {
    let l = lock(&["crates/a/src/lib.rs#tests::t1"]);
    let p = run("", Some(&l), &[], &[("crates/a/src/lib.rs", LIB)]);
    assert_eq!(
        block(&p, "Sealed tests").as_deref(),
        Some("crates/a/src/lib.rs#tests::t1\nfn t1() { assert_eq!(1, 1); }")
    );
    assert_eq!(p.unavailable, Vec::<&str>::new());
}

#[test]
fn two_sealed_symbols_are_chunks_in_lock_order() {
    let l = lock(&[
        "crates/a/src/lib.rs#tests::t2",
        "crates/a/src/lib.rs#tests::t1",
    ]);
    let p = run("", Some(&l), &[], &[("crates/a/src/lib.rs", LIB)]);
    assert_eq!(
        block(&p, "Sealed tests").as_deref(),
        Some(
            "crates/a/src/lib.rs#tests::t2\nfn t2() { assert_eq!(2, 2); }\ncrates/a/src/lib.rs#tests::t1\nfn t1() { assert_eq!(1, 1); }"
        )
    );
}

#[test]
fn a_missing_sealed_file_names_tests_unavailable() {
    let l = lock(&["crates/a/src/lib.rs#tests::t1"]);
    let p = run("", Some(&l), &[], &[]);
    assert_eq!(
        p,
        Pack {
            blocks: vec![],
            unavailable: vec!["tests"]
        }
    );
}

#[test]
fn an_empty_lock_adds_no_block_and_nothing_unavailable() {
    let l = lock(&[]);
    assert_eq!(run("", Some(&l), &[], &[]), Pack::default());
}

#[test]
fn the_spec_block_holds_only_the_cited_rules() {
    let s = sheet("RG-139-1, INV-01", "docs/n.md");
    let p = run(&s, None, &[PRICING.to_string()], &[]);
    assert_eq!(block(&p, "Spec rules").as_deref(), Some(INV_01));
    let body = block(&p, "Spec rules").unwrap();
    for out in ["DEG-01", "POL-01", "\\explored", "\\terminal"] {
        assert!(!body.contains(out), "{out}");
    }
}

#[test]
fn a_rule_id_in_two_specs_prints_twice() {
    let s = sheet("INV-01", "docs/n.md");
    let two = [PRICING.to_string(), PRICING.to_string()];
    let p = run(&s, None, &two, &[]);
    assert_eq!(block(&p, "Spec rules"), Some(format!("{INV_01}{INV_01}")));
}

#[test]
fn a_sheet_citing_no_law_id_gives_no_spec_block() {
    let s = sheet("RG-139-1", "docs/n.md");
    assert_eq!(
        block(&run(&s, None, &[PRICING.to_string()], &[]), "Spec rules"),
        None
    );
    let none = sheet("NOPE-99", "docs/n.md");
    let p = run(&none, None, &[PRICING.to_string()], &[]);
    assert_eq!(p, Pack::default());
}

#[test]
fn a_malformed_spec_names_spec_unavailable() {
    let s = sheet("INV-01", "docs/n.md");
    let p = run(&s, None, &["not a spec".to_string()], &[]);
    assert_eq!(
        p,
        Pack {
            blocks: vec![],
            unavailable: vec!["spec"]
        }
    );
}

#[test]
fn code_is_signatures_except_for_a_skeleton_created_file() {
    let s = sheet("RG-139-1", "crates/a/src/x.rs, crates/a/src/y.rs");
    let files = [
        ("crates/a/src/x.rs", X_RS),
        ("crates/a/src/y.rs", "pub fn h() {}"),
    ];
    let created = ["crates/a/src/y.rs".to_string()];
    let p = run_with(&s, None, &[], &files, &created, &|_| Ok(vec![]));
    assert_eq!(
        block(&p, "Code").as_deref(),
        Some(
            "crates/a/src/x.rs\npub struct Q { pub a: u32 }\n/// Doc.\npub fn f(x: u32) -> u32\nimpl Q\npub fn g(&self) -> u32\ncrates/a/src/y.rs\npub fn h() {}"
        )
    );
}

#[test]
fn a_non_rust_file_is_skipped() {
    let s = sheet("RG-139-1", "docs/n.md");
    let seen = RefCell::new(Vec::new());
    let notes = |f: &[String]| {
        seen.borrow_mut().push(f.to_vec());
        Ok(vec![])
    };
    let p = run_with(&s, None, &[], &[("docs/n.md", "# n")], &[], &notes);
    assert_eq!(p, Pack::default());
    assert_eq!(*seen.borrow(), [["docs/n.md".to_string()]]);
}

#[test]
fn an_unreadable_sheet_file_names_code_unavailable() {
    let s = sheet("RG-139-1", "crates/a/src/x.rs");
    let p = run(&s, None, &[], &[]);
    assert_eq!(
        p,
        Pack {
            blocks: vec![],
            unavailable: vec!["code"]
        }
    );
}

#[test]
fn the_memory_source_gets_the_sorted_deduplicated_files_once() {
    let s = "**T-1 a**\n- Files: crates/b/src/y.rs, crates/a/src/x.rs\n**T-2 b**\n- Files: crates/a/src/x.rs\n";
    let seen = RefCell::new(Vec::new());
    let notes = |f: &[String]| {
        seen.borrow_mut().push(f.to_vec());
        Ok(vec![
            "n-1 (symbol, fresh): one".to_string(),
            "n-2 (motivated, to_recheck): two".to_string(),
        ])
    };
    let files = [
        ("crates/a/src/x.rs", "pub fn f() {}"),
        ("crates/b/src/y.rs", "pub fn g() {}"),
    ];
    let p = run_with(s, None, &[], &files, &[], &notes);
    assert_eq!(
        *seen.borrow(),
        [vec![
            "crates/a/src/x.rs".to_string(),
            "crates/b/src/y.rs".to_string()
        ]]
    );
    assert_eq!(
        block(&p, "Memory").as_deref(),
        Some("n-1 (symbol, fresh): one\nn-2 (motivated, to_recheck): two")
    );
}

#[test]
fn blocks_come_in_the_order_tests_spec_code_memory() {
    let l = lock(&["crates/a/src/lib.rs#tests::t1"]);
    let s = sheet("INV-01", "crates/a/src/lib.rs");
    let notes = |_: &[String]| Ok(vec!["n (symbol, fresh): m".to_string()]);
    let files = [("crates/a/src/lib.rs", LIB)];
    let p = run_with(&s, Some(&l), &[PRICING.to_string()], &files, &[], &notes);
    let titles: Vec<&str> = p.blocks.iter().map(|(t, _)| *t).collect();
    assert_eq!(titles, ["Sealed tests", "Spec rules", "Code", "Memory"]);
}

#[test]
fn a_failing_notes_source_is_named_and_the_others_kept() {
    let l = lock(&["crates/a/src/lib.rs#tests::t1"]);
    let s = sheet("RG-139-1", "crates/a/src/x.rs");
    let files = [("crates/a/src/lib.rs", LIB), ("crates/a/src/x.rs", X_RS)];
    let p = run_with(&s, Some(&l), &[], &files, &[], &|_| Err("store".into()));
    assert_eq!(p.unavailable, ["memory"]);
    let titles: Vec<&str> = p.blocks.iter().map(|(t, _)| *t).collect();
    assert_eq!(titles, ["Sealed tests", "Code"]);
}

#[test]
fn two_failing_sources_are_named_in_source_order() {
    let s = sheet("RG-139-1", "crates/a/src/x.rs");
    let p = run_with(&s, None, &[], &[], &[], &|_| Err("store".into()));
    assert_eq!(
        p,
        Pack {
            blocks: vec![],
            unavailable: vec!["code", "memory"]
        }
    );
}

#[test]
fn no_file_means_no_source_call() {
    let s = "**T-1 t**\n- Reuse: y\n";
    let read = |_: &str| -> Option<String> { panic!("read called") };
    let notes = |_: &[String]| -> Result<Vec<String>, String> { panic!("notes called") };
    let p = assemble(&Inputs {
        sheet: s,
        num: "139",
        lock: None,
        specs: &[],
        read: &read,
        created: &[],
        notes: &notes,
    });
    assert_eq!(p, Pack::default());
}

#[test]
fn a_sheet_with_no_files_no_lock_no_spec_gives_an_empty_pack() {
    assert_eq!(run("", None, &[], &[]), Pack::default());
}
