//! ST-206 PR 3a: the comparison fixtures C reads are what the engine produces on F-476 and F-ATLAS #33.
//! `ANVIL_REGEN_FIXTURES=1` rewrites the two files instead of checking them (review the diff).

mod analyzers_support;
#[path = "../../agents/tests/common/atlas.rs"]
mod atlas;
mod eval_support;
mod f476_support;

use std::path::PathBuf;

use anvil_codegraph::extract_rust;
use anvil_core::{decode, encode};
use anvil_diff::account::{PrContext, report};
use anvil_diff::analyzers::all;
use anvil_diff::comparison::{Analyzer, Outcome, build_with};
use anvil_diff::model::{Comparison, Report};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/report")
        .join(name)
}

fn run(root: &std::path::Path, base: &str, head: &str) -> Comparison {
    let owned = all();
    let a: Vec<&dyn Analyzer> = owned.iter().map(|x| x.as_ref()).collect();
    match build_with(root, base, head, &a, &extract_rust).expect("build") {
        Outcome::Built(c) => c,
        o => panic!("{o:?}"),
    }
}

/// Pretty JSON with the fixtures' key order is not needed: both sides are compared as canonical values.
fn check(name: &str, c: &Comparison) {
    check_value(name, c.to_value());
}

fn check_value(name: &str, got: anvil_core::Value) {
    let path = fixture(name);
    if std::env::var_os("ANVIL_REGEN_FIXTURES").is_some() {
        std::fs::write(&path, pretty(&encode(&got))).unwrap();
        return;
    }
    let want = decode(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(
        encode(&got),
        encode(&want),
        "{name} differs from the engine output"
    );
}

/// The deterministic report of `c`; PR number, repo and requested ref are those of the fixture being checked.
fn check_report(name: &str, root: &std::path::Path, c: &Comparison) {
    let old = decode(&std::fs::read_to_string(fixture(name)).unwrap()).unwrap();
    let anvil_core::Value::Object(m) = &old else {
        panic!("{name}: not an object")
    };
    let text = |v: Option<&anvil_core::Value>| match v {
        Some(anvil_core::Value::Str(s)) => s.clone(),
        other => panic!("{name}: {other:?}"),
    };
    let anvil_core::Value::Object(base) = &m["base"] else {
        panic!("{name}: base")
    };
    let anvil_core::Value::Int(pr) = m["pr"] else {
        panic!("{name}: pr")
    };
    let p = PrContext {
        repo: text(m.get("repo")),
        pr: u32::try_from(pr).unwrap(),
        requested_ref: text(base.get("requested_ref")),
    };
    let zones = anvil_diff::report_zones(root, &c.base.resolved, &c.head);
    let r: Report = report(c, &p, &zones);
    check_value(name, r.to_value());
}

/// Two-space indented JSON of a canonical string (readable diffs for the fixture files).
fn pretty(canonical: &str) -> String {
    let v = decode(canonical).unwrap();
    let mut out = String::new();
    write(&v, 0, &mut out);
    out.push('\n');
    out
}

fn write(v: &anvil_core::Value, depth: usize, out: &mut String) {
    use anvil_core::Value::*;
    let pad = |n: usize| "  ".repeat(n);
    match v {
        Object(m) if !m.is_empty() => {
            out.push_str("{\n");
            // `key` first, at line 2: the `.gitleaksignore` fingerprints are line-based.
            let first = m.iter().filter(|(k, _)| *k == "key" && depth == 0);
            let rest = m.iter().filter(|(k, _)| !(*k == "key" && depth == 0));
            for (i, (k, x)) in first.chain(rest).enumerate() {
                out.push_str(&format!("{}{}: ", pad(depth + 1), encode(&Str(k.clone()))));
                write(x, depth + 1, out);
                out.push_str(if i + 1 < m.len() { ",\n" } else { "\n" });
            }
            out.push_str(&format!("{}}}", pad(depth)));
        }
        List(l) if !l.is_empty() => {
            out.push_str("[\n");
            for (i, x) in l.iter().enumerate() {
                out.push_str(&pad(depth + 1));
                write(x, depth + 1, out);
                out.push_str(if i + 1 < l.len() { ",\n" } else { "\n" });
            }
            out.push_str(&format!("{}]", pad(depth)));
        }
        other => out.push_str(&encode(other)),
    }
}

#[test]
fn st206_the_f476_comparison_fixture_is_the_engine_output() {
    let f = f476_support::build("fx-f476");
    check("comparison-f476.json", &run(&f.dir, &f.base, &f.heads[0]));
}

#[test]
fn st206_the_atlas_33_comparison_fixture_is_the_engine_output() {
    let dest = eval_support::tmp("fx-atlas").join("repo");
    let a = atlas::generate(&dest);
    let head = &a.pr33_one.heads[0];
    check("comparison-atlas33.json", &run(&dest, &a.b0, head));
}

#[test]
fn st206_the_f476_deterministic_report_fixture_is_the_engine_output() {
    let f = f476_support::build("fx-f476-report");
    let c = run(&f.dir, &f.base, &f.heads[0]);
    check_report("ex2-deterministic-complete.json", &f.dir, &c);
}

#[test]
fn st206_the_atlas_33_deterministic_report_fixture_is_the_engine_output() {
    let dest = eval_support::tmp("fx-atlas-report").join("repo");
    let a = atlas::generate(&dest);
    let c = run(&dest, &a.b0, &a.pr33_one.heads[0]);
    check_report("ex7-atlas33-deterministic.json", &dest, &c);
}
