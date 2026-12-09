//! ST-26 T-4 and T-5: coverage (case 30, INV-ST26-5), `run_detailed`, risk (cases 25, 31, 32, 33).

use std::collections::BTreeSet;

use arbitre_core::encode;
use arbitre_diff::coverage::{Covering, coverage};
use arbitre_diff::extract::risk::risk;
use arbitre_diff::extract::{Category, Coverage, Decision, Origin, Risk};
use arbitre_diff::facts::{Reader, Snapshot};
use arbitre_diff::invariants::Invariants;
use arbitre_diff::rust::Rust;
use arbitre_diff::zones::{self, Zones};
use arbitre_diff::{check, prepare};

fn set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

fn decision(id: &str, files: &[&str]) -> Decision {
    Decision {
        id: id.into(),
        category: Category::Config,
        summary: format!("summary of {id}"),
        digest: String::new(),
        origin: Origin::Structural,
        files: files.iter().map(|s| (*s).to_string()).collect(),
        locations: files.iter().map(|f| ((*f).to_string(), 1)).collect(),
        coverage: Coverage::Uncovered,
        risk: Risk::Unrated,
    }
}

fn coverages(ds: &[Decision]) -> Vec<Coverage> {
    ds.iter().map(|d| d.coverage).collect()
}

#[test]
fn case30_coverage_by_file() {
    let ds = vec![
        decision("a", &["bad.rs"]),
        decision("b", &["ok.rs"]),
        decision("c", &["other.rs"]),
        decision("d", &["gone.rs"]),
        decision("e", &["bad.rs", "ok.rs"]),
    ];
    let c = Covering {
        violated: set(&["bad.rs"]),
        covered: set(&["bad.rs", "ok.rs"]),
    };
    assert_eq!(
        coverages(&coverage(ds, &c)),
        [
            Coverage::Violates,
            Coverage::Respects,
            Coverage::Uncovered,
            Coverage::Uncovered,
            Coverage::Violates
        ]
    );
}

#[test]
fn inv5_coverage_depends_on_files_only() {
    let c = Covering {
        violated: set(&["bad.rs"]),
        covered: set(&["ok.rs"]),
    };
    let mut other = decision("x", &["ok.rs"]);
    other.summary = "something else".into();
    other.category = Category::Module;
    other.id = "module:y".into();
    let got = coverage(vec![decision("a", &["ok.rs"]), other], &c);
    assert_eq!(coverages(&got), [Coverage::Respects, Coverage::Respects]);
    assert_eq!(got[1].summary, "something else");
}

#[test]
fn covering_reads_violated_files_from_the_report() {
    let rust = Rust;
    let readers: [&dyn Reader; 1] = [&rust];
    let (report, covered) = run(&SRC, &readers);
    let c = Covering::from_report(&report, covered);
    assert_eq!(c.violated, set(&["src/core/bad.rs"]));
    assert_eq!(c.covered, covered_files());
}

const GOLDEN: &str = r#"{"bypassed":[],"counts":{"bypassed":0,"checked_files":5,"invariants":1,"not_checked":0,"suspect":0,"unreadable":0,"violations":1},"not_checked":[],"suspect":[],"unreadable":[],"verdict":"fail","violations":[{"at":"src/core/bad.rs:1:5","description":"d","found":"rust:std::fs","from":"rust:billing::core::bad","imports":"rust:std::fs","invariant":"r","rule":"never_imports"}]}"#;
const TOML: &str = "[package]\nname = \"billing\"\n";
const INV: &str = "format = 1\n[[invariant]]\nname = \"r\"\ndescription = \"d\"\nfrom = \"rust:billing::core\"\nnever_imports = [\"rust:std::fs\"]\n";
const SRC: [(&str, &str); 6] = [
    ("Cargo.toml", TOML),
    ("src/outside.rs", "pub fn f() {}\n"),
    ("src/lib.rs", "pub mod core;\nmod outside;\n"),
    ("src/core/mod.rs", "mod bad;\nmod ok;\n"),
    ("src/core/bad.rs", "use std::fs;\n"),
    ("src/core/ok.rs", "use std::fmt;\n"),
];

/// The crate root counts: its module holds the rule's module.
fn covered_files() -> BTreeSet<String> {
    set(&[
        "src/core/bad.rs",
        "src/core/mod.rs",
        "src/core/ok.rs",
        "src/lib.rs",
    ])
}

fn run(
    files: &[(&str, &str)],
    readers: &[&dyn Reader],
) -> (arbitre_diff::Report, BTreeSet<String>) {
    let inv: Invariants = prepare(Some(INV), readers).unwrap().unwrap();
    check::run_detailed(&inv, &Snapshot::from_files(files), readers)
}

#[test]
fn run_detailed_covered_is_the_scoped_readable_files() {
    let rust = Rust;
    let readers: [&dyn Reader; 1] = [&rust];
    let (report, covered) = run(&SRC, &readers);
    assert_eq!(covered, covered_files());
    assert_eq!(report.violations.len(), 1);
}

#[test]
fn run_detailed_unreadable_file_is_not_covered() {
    let rust = Rust;
    let readers: [&dyn Reader; 1] = [&rust];
    let mut files = SRC.to_vec();
    files[5] = ("src/core/ok.rs", "fn broken( {\n");
    let (_, covered) = run(&files, &readers);
    assert_eq!(
        covered,
        set(&["src/core/bad.rs", "src/core/mod.rs", "src/lib.rs"])
    );
}

#[test]
fn run_output_is_unchanged_by_the_split() {
    let rust = Rust;
    let readers: [&dyn Reader; 1] = [&rust];
    let inv = prepare(Some(INV), &readers).unwrap().unwrap();
    let snap = Snapshot::from_files(&SRC);
    let want = GOLDEN;
    assert_eq!(encode(&check::run(&inv, &snap, &readers).to_value()), want);
    let detailed = check::run_detailed(&inv, &snap, &readers).0;
    assert_eq!(encode(&detailed.to_value()), want);
    let union = check::run_union_detailed(&inv, &inv, ("abc", vec![]), &snap, &readers);
    assert_eq!(union.1, covered_files());
    assert_eq!(union.0.violations.len(), 1);
}

/// A decision on a violating, a clean and an unscoped file.
#[test]
fn end_to_end_violates_respects_uncovered() {
    let rust = Rust;
    let readers: [&dyn Reader; 1] = [&rust];
    let (report, covered) = run(&SRC, &readers);
    let ds = vec![
        decision("bad", &["src/core/bad.rs"]),
        decision("ok", &["src/core/ok.rs"]),
        decision("out", &["src/outside.rs"]),
    ];
    let got = coverage(ds, &Covering::from_report(&report, covered));
    assert_eq!(
        coverages(&got),
        [Coverage::Violates, Coverage::Respects, Coverage::Uncovered]
    );
}

fn zones_of(files: &[(&str, &str)]) -> Zones {
    zones::parse(files).unwrap()
}

fn risks(ds: Vec<Decision>, z: &Zones) -> Vec<Risk> {
    risk(ds, z).iter().map(|d| d.risk).collect()
}

const ZONES: &str = "Full = [\"core/**\"]\nStd = [\"lib/**\"]\nGen = [\"docs/**\"]\n";

#[test]
fn case31_strictest_zone_wins() {
    let z = zones_of(&[("z/zones.toml", ZONES)]);
    let ds = vec![
        decision("a", &["docs/a.md", "core/a.rs"]),
        decision("b", &["lib/a.rs"]),
        decision("c", &["docs/a.md"]),
        decision("d", &["lib/a.rs", "docs/a.md"]),
    ];
    assert_eq!(
        risks(ds, &z),
        [Risk::High, Risk::Medium, Risk::Low, Risk::Medium]
    );
}

#[test]
fn case32_a_pr_does_not_lower_its_own_zone() {
    let base = zones_of(&[("z/zones.toml", "Std = [\"x/**\"]\n")]);
    let head = zones_of(&[("z/zones.toml", "Gen = [\"x/**\"]\n")]);
    let ds = vec![decision("a", &["x/a.rs"])];
    assert_eq!(risks(ds.clone(), &base.strictest(&head)), [Risk::Medium]);
    assert_eq!(risks(ds, &head), [Risk::Low]);
}

#[test]
fn case33_uncovered_file_in_a_zoned_repo_is_high_none_declared_is_unrated() {
    let z = zones_of(&[("z/zones.toml", ZONES)]);
    let ds = vec![decision("a", &["elsewhere/a.rs"])];
    assert_eq!(risks(ds.clone(), &z), [Risk::High]);
    let none = zones_of(&[]);
    assert_eq!(risks(ds.clone(), &none), [Risk::Unrated]);
    assert_eq!(
        risks(ds, &none.strictest(&Zones::default())),
        [Risk::Unrated]
    );
}

#[test]
fn case25_invariants_file_is_high_in_every_repository() {
    let ds = vec![decision("c", &[".arbitre/invariants.toml"])];
    let none = zones_of(&[]);
    assert_eq!(risks(ds.clone(), &none), [Risk::High]);
    let gen_all = zones_of(&[("z/zones.toml", "Gen = [\"**\"]\n")]);
    assert_eq!(risks(ds, &gen_all), [Risk::High]);
}
