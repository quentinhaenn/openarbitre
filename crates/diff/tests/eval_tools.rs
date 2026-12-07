//! `diff-eval add` and `prelabel` against temporary local repositories (ST-25 specs cases 26 to 32; INV-ST25-4, 5).

mod eval_support;

use std::fs;
use std::path::{Path, PathBuf};

use arbitre_diff::eval::case::{Split, Violation, parse_case};
use eval_support::{eval, eval_with, git, put, tmp};

const PKG: &str = "[package]\nname = \"demo\"\n";
const INV: &str = "format = 1\n[[invariant]]\nname = \"no-std\"\ndescription = \"d\"\nfrom = \"rust:demo\"\nnever_imports = [\"rust:std\"]\n";
const VIOLATION: &str = "[[violation]]\ninvariant = \"no-std\"\nfile = \"src/a.rs\"\nline = 3\n";

struct World {
    /// Working directory of `diff-eval` (holds `set/` and `target/eval-cache`).
    work: PathBuf,
    upstream: PathBuf,
    root: String,
    head: String,
    /// `<parent directory>-<name>`, the key of the invariants file.
    key: String,
}

/// An upstream repository `demo` with a root commit and a second commit that adds `use std::fmt;` at `src/a.rs:3`;
/// `src/old.rs:1` violates too but is not changed by the second commit.
fn world(tag: &str) -> World {
    let work = tmp(tag);
    let upstream = work.join("up/demo");
    fs::create_dir_all(&upstream).unwrap();
    git(&upstream, &["init", "-q"]);
    put(&upstream, "Cargo.toml", PKG);
    put(&upstream, "src/lib.rs", "mod a;\nmod old;\n");
    put(&upstream, "src/a.rs", "// a\n// b\n");
    put(&upstream, "src/old.rs", "use std::fs;\n");
    git(&upstream, &["add", "-A"]);
    git(&upstream, &["commit", "-qm", "one"]);
    let root = git(&upstream, &["rev-parse", "HEAD"]);
    put(&upstream, "src/a.rs", "// a\n// b\nuse std::fmt;\n");
    git(&upstream, &["commit", "-qam", "two"]);
    let head = git(&upstream, &["rev-parse", "HEAD"]);
    let key = "up-demo".to_string();
    World {
        work,
        upstream,
        root,
        head,
        key,
    }
}

impl World {
    fn add(&self, extra: &[&str]) -> (i32, String, String) {
        let up = self.upstream.display().to_string();
        let mut args = vec!["add", "--set", "set", "--repo", &up];
        args.extend_from_slice(extra);
        eval(&self.work, &args)
    }

    fn case_path(&self) -> PathBuf {
        self.work.join("set/cases/demo-7.toml")
    }

    fn text(&self) -> String {
        fs::read_to_string(self.case_path()).unwrap()
    }

    fn prelabel(&self) -> (i32, String, String) {
        eval(&self.work, &["prelabel", "--set", "set"])
    }

    fn invariants(&self, text: &str) {
        put(
            &self.work,
            &format!("set/invariants/{}.toml", self.key),
            text,
        );
    }
}

fn dir_has_no_case(w: &World) -> bool {
    !Path::new(&w.work.join("set/cases")).exists()
        || fs::read_dir(w.work.join("set/cases")).unwrap().count() == 0
}

#[test]
fn case_26_add_writes_the_skeleton_from_the_first_parent() {
    let w = world("add");
    let (code, out, err) = w.add(&[
        "--commit",
        &w.head,
        "--pr",
        "7",
        "--title",
        "second \"change\"",
    ]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert_eq!(out, "set/cases/demo-7.toml\n");
    let c = parse_case("cases/demo-7.toml", &w.text()).unwrap();
    assert_eq!(c.id, "demo-7");
    assert_eq!(c.head, w.head);
    assert_eq!(c.base, w.root, "base is the first parent of the commit");
    assert_eq!(c.changed, ["src/a.rs"]);
    assert_eq!(
        (c.pr, c.title.as_deref()),
        (Some(7), Some("second \"change\""))
    );
    assert_eq!(
        (c.labelled, c.cosmetic, c.split),
        (false, false, Split::of(&w.head))
    );
    // an abbreviated hash and no --pr: the id is the first 7 hex digits
    let short = &w.head[..7];
    let up = w.upstream.display().to_string();
    let (code, out, _) = eval(
        &w.work,
        &["add", "--set", "set2", "--repo", &up, "--commit", short],
    );
    assert_eq!(code, 0, "{out}");
    assert_eq!(out, format!("set2/cases/demo-{short}.toml\n"));
}

#[test]
fn case_27_add_refuses_a_root_commit_an_existing_case_and_an_option() {
    let w = world("refuse");
    let (code, _, err) = w.add(&["--commit", &w.root, "--pr", "7"]);
    assert_eq!(code, 2);
    assert!(err.contains("a root commit has no base"), "{err}");
    assert!(dir_has_no_case(&w));
    assert_eq!(w.add(&["--commit", &w.head, "--pr", "7"]).0, 0);
    let before = w.text();
    let (code, _, err) = w.add(&["--commit", &w.head, "--pr", "7"]);
    assert_eq!(code, 2);
    assert!(err.contains("refused, the case exists"), "{err}");
    assert_eq!(w.text(), before);
    // `-x` is refused before any git process: PATH holds no git
    let empty = tmp("nogit");
    let up = w.upstream.display().to_string();
    let (code, out, err) = eval_with(
        &w.work,
        &["add", "--set", "set3", "--repo", &up, "--commit", "-x"],
        Some(&empty),
    );
    assert_eq!((code, out.as_str()), (2, ""));
    assert!(
        err.starts_with("--commit must be a hash (4 to 40 hex digits), not \"-x\"\n"),
        "{err}"
    );
    let (code, _, err) = eval_with(
        &w.work,
        &["add", "--set", "set3", "--repo", &up, "--commit", &w.head],
        Some(&empty),
    );
    assert_eq!(
        code, 3,
        "with no git on PATH the same call reaches git and fails: {err}"
    );
    assert!(err.starts_with("git_failed: "), "{err}");
}

#[test]
fn case_32_an_unreachable_commit_is_exit_3() {
    let w = world("unreachable");
    for sha in ["deadbeef", &"d".repeat(40)] {
        let (code, _, err) = w.add(&["--commit", sha, "--pr", "9"]);
        assert_eq!(code, 3, "{sha}");
        assert!(err.starts_with("commit_unreachable: "), "{err}");
    }
    // a case whose head is gone: prelabel stops with the same id
    assert_eq!(w.add(&["--commit", &w.head, "--pr", "7"]).0, 0);
    w.invariants(INV);
    let gone = w.text().replace(&w.head, &"d".repeat(40));
    fs::write(w.case_path(), &gone).unwrap();
    let (code, _, err) = w.prelabel();
    assert_eq!(code, 3);
    assert!(err.starts_with("commit_unreachable: "), "{err}");
    assert_eq!(w.text(), gone);
}

#[test]
fn case_28_prelabel_records_only_violations_in_changed_files_and_is_idempotent() {
    let w = world("prelabel");
    assert_eq!(w.add(&["--commit", &w.head, "--pr", "7"]).0, 0);
    let skeleton = w.text();
    w.invariants(INV);
    let (code, out, err) = w.prelabel();
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert_eq!(out, "prelabel: 1 cases rewritten\n");
    let first = w.text();
    assert_eq!(
        first,
        skeleton.replace(
            "# ---- end of verifier violations ----",
            &format!("{VIOLATION}# ---- end of verifier violations ----")
        )
    );
    let c = parse_case("cases/demo-7.toml", &first).unwrap();
    assert_eq!(
        c.violations,
        [Violation {
            file: "src/a.rs".into(),
            line: 3,
            invariant: "no-std".into()
        }]
    );
    assert!(!first.contains("old.rs"), "src/old.rs is not changed");
    let (code, out, _) = w.prelabel();
    assert_eq!((code, out.as_str()), (0, "prelabel: 0 cases rewritten\n"));
    assert_eq!(w.text(), first, "second run is byte-identical");
}

#[test]
fn a_repository_without_an_invariants_file_gets_no_violation_and_is_said_so() {
    let w = world("noinv");
    assert_eq!(w.add(&["--commit", &w.head, "--pr", "7"]).0, 0);
    let before = w.text();
    let (code, out, _) = w.prelabel();
    assert_eq!(code, 0);
    assert_eq!(
        out,
        format!(
            "no invariants file set/invariants/{}.toml: no violation recorded for {}\nprelabel: 0 cases rewritten\n",
            w.key, w.key
        )
    );
    assert_eq!(w.text(), before);
}

#[test]
fn case_29_prelabel_keeps_every_byte_outside_the_violations() {
    let w = world("keep");
    assert_eq!(w.add(&["--commit", &w.head, "--pr", "7"]).0, 0);
    let mut mine = String::from("# my note, kept\n");
    mine += &w.text();
    mine += "\n[[decision]]\ncategory = \"dependency\"   # my comment\nfiles = [\"src/a.rs\"]\n# trailing\n";
    fs::write(w.case_path(), &mine).unwrap();
    w.invariants(INV);
    assert_eq!(w.prelabel().0, 0);
    let after = w.text();
    assert_ne!(after, mine);
    assert_eq!(after.replace(VIOLATION, ""), mine);
}

#[test]
fn case_30_prelabel_skips_a_labelled_case_by_name() {
    let w = world("labelled");
    assert_eq!(w.add(&["--commit", &w.head, "--pr", "7"]).0, 0);
    let labelled = w
        .text()
        .replace("labelled = false", "labelled = true")
        .replace(
            "# [[decision]]\n# category = \"public_api\"",
            "[[decision]]\ncategory = \"module\"",
        )
        .replace("# files = [\"path/in/changed\"]", "files = [\"src/a.rs\"]");
    fs::write(w.case_path(), &labelled).unwrap();
    parse_case("cases/demo-7.toml", &labelled).expect("the labelled file is valid");
    w.invariants(INV);
    let (code, out, _) = w.prelabel();
    assert_eq!(code, 0);
    assert_eq!(
        out,
        "skipped (labelled): set/cases/demo-7.toml\nprelabel: 0 cases rewritten\n"
    );
    assert_eq!(w.text(), labelled);
}

#[test]
fn case_31_a_refused_invariants_file_is_exit_3_and_touches_no_case() {
    let w = world("badinv");
    assert_eq!(w.add(&["--commit", &w.head, "--pr", "7"]).0, 0);
    let before = w.text();
    w.invariants("format = 2\n");
    let (code, out, err) = w.prelabel();
    assert_eq!((code, out.as_str()), (3, ""));
    assert!(
        err.starts_with(&format!("set/invariants/{}.toml: ", w.key))
            && err.contains("format 2 is not supported"),
        "{err}"
    );
    assert_eq!(w.text(), before);
}

#[test]
fn a_case_without_its_generated_region_is_a_tool_error() {
    let w = world("noregion");
    assert_eq!(w.add(&["--commit", &w.head, "--pr", "7"]).0, 0);
    let broken = w
        .text()
        .replace("# ---- end of verifier violations ----\n", "");
    fs::write(w.case_path(), &broken).unwrap();
    w.invariants(INV);
    let (code, _, err) = w.prelabel();
    assert_eq!(code, 3);
    assert_eq!(
        err,
        "set/cases/demo-7.toml: no generated violations region\n"
    );
    assert_eq!(w.text(), broken);
}
