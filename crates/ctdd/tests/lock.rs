//! ST-163 T-1, T-2: `seal`, `check_red`, `verify` (red until the coder).
use anvil_ctdd::lock::{
    DomainFiles, Kind, Lock, Ran, RunResult, Sealed, Violation, check_green, check_red, seal,
    verify,
};

fn s(symbol: &str, hash: &str) -> Sealed {
    Sealed {
        symbol: symbol.into(),
        body_hash: hash.into(),
    }
}

fn lock(tests: &[Sealed]) -> Lock {
    Lock {
        tests: tests.to_vec(),
        files: vec![],
    }
}

fn v(subject: &str, kind: Kind, detail: &str) -> Violation {
    Violation {
        subject: subject.into(),
        kind,
        detail: detail.into(),
    }
}

fn run(test: &str, outcome: Ran) -> RunResult {
    RunResult {
        test: test.into(),
        outcome,
    }
}

fn strs(x: &[&str]) -> Vec<String> {
    x.iter().map(|y| (*y).into()).collect()
}

fn pair(a: &str, b: &str) -> (String, String) {
    (a.into(), b.into())
}

#[test]
fn seal_keeps_only_the_cited_rules_tests() {
    let tagged = [
        ("REF-05".to_string(), s("t.rs#b", "hb")),
        ("REF-04".to_string(), s("t.rs#a", "ha")),
    ];
    let got = seal(&strs(&["REF-04"]), &tagged, &[]);
    assert_eq!(got.tests, [s("t.rs#a", "ha")]);
}

#[test]
fn seal_takes_law_and_spec_of_cited_domains() {
    let chantier = DomainFiles {
        rules: strs(&["REF-04"]),
        files: vec![
            pair("laws/chantier.spec", "h2"),
            pair("laws/chantier.law", "h1"),
        ],
    };
    let pricing = DomainFiles {
        rules: strs(&["REF-01"]),
        files: vec![
            pair("laws/pricing.law", "h3"),
            pair("laws/pricing.spec", "h4"),
        ],
    };
    let got = seal(&strs(&["REF-04"]), &[], &[pricing, chantier]);
    assert_eq!(
        got.files,
        [
            pair("laws/chantier.law", "h1"),
            pair("laws/chantier.spec", "h2")
        ]
    );
}

#[test]
fn seal_sorts_the_tests_by_symbol() {
    let tagged = [
        ("REF-04".to_string(), s("t.rs#b", "hb")),
        ("REF-04".to_string(), s("t.rs#a", "ha")),
    ];
    let got = seal(&strs(&["REF-04"]), &tagged, &[]);
    assert_eq!(got.tests, [s("t.rs#a", "ha"), s("t.rs#b", "hb")]);
}

#[test]
fn a_passing_sealed_test_is_vacuous_red() {
    let l = lock(&[s("t.rs#a", "ha"), s("t.rs#b", "hb")]);
    let got = check_red(
        &l,
        &[run("t.rs#a", Ran::Failed), run("t.rs#b", Ran::Passed)],
    );
    assert_eq!(got, [v("t.rs#b", Kind::VacuousRed, "")]);
}

#[test]
fn a_non_compiling_one_is_refused() {
    let l = lock(&[s("t.rs#a", "ha")]);
    let got = check_red(&l, &[run("t.rs#a", Ran::NotCompiled)]);
    assert_eq!(got, [v("t.rs#a", Kind::NotCompiling, "")]);
}

#[test]
fn a_sealed_test_with_no_result_is_not_run() {
    let l = lock(&[s("t.rs#a", "ha"), s("t.rs#b", "hb")]);
    let got = check_red(&l, &[run("t.rs#b", Ran::Failed)]);
    assert_eq!(got, [v("t.rs#a", Kind::NotRun, "")]);
}

#[test]
fn all_red_gives_no_violation() {
    let l = lock(&[s("t.rs#a", "ha")]);
    assert_eq!(check_red(&l, &[run("t.rs#a", Ran::Failed)]), []);
}

#[test]
fn a_new_test_is_free() {
    let l = lock(&[s("t.rs#a", "ha")]);
    assert_eq!(verify(&l, &[s("t.rs#a", "ha"), s("t.rs#new", "hn")]), []);
}

#[test]
fn violations_sorted() {
    let l = lock(&[s("t.rs#c", "hc"), s("t.rs#a", "ha"), s("t.rs#b", "hb")]);
    let got = verify(&l, &[s("t.rs#c", "hc2"), s("t.rs#b", "hb")]);
    assert_eq!(
        got,
        [
            v("t.rs#a", Kind::SealedRemoved, ""),
            v("t.rs#c", Kind::SealedChanged, "hc -> hc2")
        ]
    );
}

// CTDD: RG-252-6
#[test]
fn a_failed_sealed_test_is_not_green() {
    let l = lock(&[s("t.rs#a", "ha")]);
    let got = check_green(&l, &[run("t.rs#a", Ran::Failed)]);
    assert_eq!(got, [v("t.rs#a", Kind::NotGreen, "")]);
    assert_eq!(got[0].kind.name(), "test_not_green");
    // all passed: no violation
    assert_eq!(check_green(&l, &[run("t.rs#a", Ran::Passed)]), []);
}

// CTDD: RG-252-6
#[test]
fn a_not_compiling_sealed_test_is_not_green() {
    let l = lock(&[s("t.rs#a", "ha")]);
    assert_eq!(
        check_green(&l, &[run("t.rs#a", Ran::NotCompiled)]),
        [v("t.rs#a", Kind::NotCompiling, "")]
    );
}

// CTDD: RG-252-6
#[test]
fn a_sealed_test_with_no_result_is_not_run_green() {
    let l = lock(&[s("t.rs#a", "ha"), s("t.rs#b", "hb")]);
    assert_eq!(
        check_green(&l, &[run("t.rs#b", Ran::Passed)]),
        [v("t.rs#a", Kind::NotRun, "")]
    );
}
