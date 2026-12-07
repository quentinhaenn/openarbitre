//! The baseline, the prediction mapping and `diff-eval run` (ST-26 cases 34 to 36; INV-ST26-8).

mod eval_support;

use std::fs;

use arbitre_diff::Reader;
use arbitre_diff::eval::case::{Category, Decision, Split};
use arbitre_diff::eval::run::{Extractor, predict, render};
use arbitre_diff::extract::baseline::baseline;
use arbitre_diff::facts::Snapshot;
use arbitre_diff::rust::Rust;
use eval_support::{eval, git, put, tmp};

const PKG: &str = "[package]\nname = \"demo\"\n";

fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_string()).collect()
}

#[test]
fn case_34_baseline_reads_paths_not_content() {
    let base = Snapshot::from_files(&[
        ("Cargo.toml", "[package]\nname = \"c\"\n"),
        ("src/lib.rs", "pub fn f() { 1 }\n"),
        ("Cargo.lock", "a"),
    ]);
    let head = Snapshot::from_files(&[
        ("Cargo.toml", "[package]\n# c\nname = \"c\"\n"),
        ("src/lib.rs", "pub fn f() { 2 }\n"),
        ("migrations/1.sql", "x"),
        ("Cargo.lock", "b"),
    ]);
    let changed = strings(&["Cargo.toml", "src/lib.rs", "migrations/1.sql", "Cargo.lock"]);
    let b = baseline(&base, &head, &changed).unwrap();
    let got: Vec<(&str, &str)> = b
        .decisions
        .iter()
        .map(|d| (d.category.as_str(), d.files[0].as_str()))
        .collect();
    assert_eq!(
        got,
        [
            ("dependency", "Cargo.toml"),
            ("public_api", "src/lib.rs"),
            ("migration", "migrations/1.sql"),
        ]
    );
    let readers: [&dyn Reader; 1] = [&Rust];
    let s = arbitre_diff::extract::extract(&base, &head, &changed, &readers).unwrap();
    let got: Vec<&str> = s.decisions.iter().map(|d| d.category.as_str()).collect();
    assert_eq!(got, ["migration"]);
}

#[test]
fn baseline_module_decisions_are_added_or_deleted_entry_files() {
    let base = Snapshot::from_files(&[("src/lib.rs", "")]);
    let head = Snapshot::from_files(&[
        ("src/lib.rs", ""),
        ("x/Cargo.toml", ""),
        ("x/src/mod.rs", ""),
    ]);
    let changed = strings(&["src/lib.rs", "x/Cargo.toml", "x/src/mod.rs"]);
    let b = baseline(&base, &head, &changed).unwrap();
    let got: Vec<(&str, &str)> = b
        .decisions
        .iter()
        .map(|d| (d.category.as_str(), d.files[0].as_str()))
        .collect();
    assert_eq!(
        got,
        [
            ("dependency", "x/Cargo.toml"),
            ("public_api", "src/lib.rs"),
            ("public_api", "x/src/mod.rs"),
            ("module", "x/Cargo.toml"),
            ("module", "x/src/mod.rs"),
        ]
    );
}

#[test]
fn case_36_predictions_carry_every_decision_with_the_category_names_score_reads() {
    let base = Snapshot::from_files(&[("Cargo.toml", "[package]\nname = \"c\"\n")]);
    let head = Snapshot::from_files(&[(
        "Cargo.toml",
        "[package]\nname = \"c\"\n[dependencies]\na = \"1\"\nb = \"1\"\n",
    )]);
    let readers: [&dyn Reader; 1] = [&Rust];
    let p = predict(
        Extractor::Structural,
        &base,
        &head,
        &strings(&["Cargo.toml"]),
        &readers,
    )
    .unwrap();
    assert_eq!(
        p,
        [
            Decision {
                category: Category::Dependency,
                files: strings(&["Cargo.toml"]),
                summary: Some("adds dependency \"a\" to Cargo.toml".to_string()),
            },
            Decision {
                category: Category::Dependency,
                files: strings(&["Cargo.toml"]),
                summary: Some("adds dependency \"b\" to Cargo.toml".to_string()),
            },
        ]
    );
    let file = render(&[("case-1".to_string(), p)].into_iter().collect());
    assert_eq!(
        file,
        "format = 1\n\n[[case]]\nid = \"case-1\"\n\n[[case.decision]]\ncategory = \"dependency\"\nfiles = [\"Cargo.toml\"]\n\n[[case.decision]]\ncategory = \"dependency\"\nfiles = [\"Cargo.toml\"]\n"
    );
}

#[test]
fn rendered_predictions_escape_quotes_and_backslashes() {
    let d = Decision {
        category: Category::Config,
        files: strings(&["a\"b\\c.toml"]),
        summary: None,
    };
    let file = render(&[("x".to_string(), vec![d])].into_iter().collect());
    assert!(file.contains("files = [\"a\\\"b\\\\c.toml\"]"), "{file}");
}

struct World {
    work: std::path::PathBuf,
    upstream: std::path::PathBuf,
    /// `(head, split)` of each commit after the root, each adding one dependency.
    heads: Vec<(String, Split)>,
}

/// An upstream `demo` whose commits each add a dependency, until both splits have a head.
fn world(tag: &str) -> World {
    let work = tmp(tag);
    let upstream = work.join("up/demo");
    fs::create_dir_all(&upstream).unwrap();
    git(&upstream, &["init", "-q"]);
    put(&upstream, "Cargo.toml", PKG);
    put(&upstream, "src/lib.rs", "");
    git(&upstream, &["add", "-A"]);
    git(&upstream, &["commit", "-qm", "root"]);
    let mut heads = Vec::new();
    let mut deps = String::new();
    for i in 0..40 {
        deps.push_str(&format!("d{i} = \"1\"\n"));
        put(
            &upstream,
            "Cargo.toml",
            &format!("{PKG}[dependencies]\n{deps}"),
        );
        git(&upstream, &["commit", "-qam", &format!("c{i}")]);
        let head = git(&upstream, &["rev-parse", "HEAD"]);
        let split = Split::of(&head);
        heads.push((head, split));
        let has = |s: Split| heads.iter().any(|(_, x)| *x == s);
        if has(Split::Dev) && has(Split::Test) {
            break;
        }
    }
    let w = World {
        work,
        upstream,
        heads,
    };
    for split in [Split::Dev, Split::Test] {
        let head = &w.heads.iter().find(|(_, s)| *s == split).unwrap().0;
        let up = w.upstream.display().to_string();
        let (code, out, err) = eval(
            &w.work,
            &["add", "--set", "set", "--repo", &up, "--commit", head],
        );
        assert_eq!(code, 0, "{out}{err}");
    }
    w
}

impl World {
    fn id(&self, split: Split) -> String {
        let (head, _) = self.heads.iter().find(|(_, s)| *s == split).unwrap();
        format!("demo-{}", &head[..7])
    }
}

#[test]
fn case_35_run_defaults_to_dev_and_never_touches_a_test_case() {
    let w = world("run-dev");
    let (dev, test) = (w.id(Split::Dev), w.id(Split::Test));
    let (code, out, err) = eval(&w.work, &["run", "--set", "set", "--out", "p.toml"]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    let text = fs::read_to_string(w.work.join("p.toml")).unwrap();
    assert!(text.contains(&format!("id = \"{dev}\"")), "{text}");
    assert!(!text.contains(&test), "{text}");
    assert_eq!(out, format!("{dev}: 1 decisions\n"));
    let wt = w.work.join("target/eval-cache/wt");
    assert!(wt.join(format!("{dev}-head")).exists());
    assert!(wt.join(format!("{dev}-base")).exists());
    assert!(
        !wt.join(format!("{test}-head")).exists(),
        "a test case was materialised"
    );
    assert!(
        text.ends_with(
            "\n[[case.decision]]\ncategory = \"dependency\"\nfiles = [\"Cargo.toml\"]\n"
        ),
        "{text}"
    );
    // what `run` wrote is what `score` reads
    let (code, out, err) = eval(
        &w.work,
        &[
            "score",
            "--set",
            "set",
            "--predictions",
            "p.toml",
            "--split",
            "dev",
        ],
    );
    assert_eq!(code, 0, "{out}{err}");
}

#[test]
fn case_35_the_test_split_prints_the_held_out_line_first() {
    let w = world("run-test");
    let test = w.id(Split::Test);
    let (code, out, err) = eval(
        &w.work,
        &["run", "--set", "set", "--split", "test", "--out", "p.toml"],
    );
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert_eq!(
        out,
        format!("held-out test split: run once, at the end of the story\n{test}: 1 decisions\n")
    );
    let (_, out, _) = eval(
        &w.work,
        &["run", "--set", "set", "--split", "all", "--out", "q.toml"],
    );
    assert!(
        out.starts_with("held-out test split: run once, at the end of the story\n"),
        "{out}"
    );
}

#[test]
fn run_with_the_baseline_and_with_bad_arguments() {
    let w = world("run-args");
    let (code, _, _) = eval(
        &w.work,
        &[
            "run",
            "--set",
            "set",
            "--extractor",
            "baseline",
            "--out",
            "b.toml",
        ],
    );
    assert_eq!(code, 0);
    let text = fs::read_to_string(w.work.join("b.toml")).unwrap();
    assert!(text.contains("category = \"dependency\""), "{text}");
    assert!(!text.contains("category = \"module\""), "{text}");
    for args in [
        &["run", "--set", "set"][..],
        &["run", "--set", "set", "--out", "x", "--split", "nope"],
        &["run", "--set", "set", "--out", "x", "--extractor", "nope"],
    ] {
        let (code, out, err) = eval(&w.work, args);
        assert_eq!((code, out.as_str()), (2, ""), "{err}");
    }
}
