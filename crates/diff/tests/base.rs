//! ST-24: revision reads and `check_against` on real two-commit git repositories, no network
//! (RG-ST24-1 to 8, cases 1, 2, 4 to 6, 14 to 19, 21 to 23).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use anvil_core::{ActionError, Category, Value, encode};
use anvil_diff::{check_against, repo};

fn tmp(tag: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!(
        "anvil-base-{}-{}-{tag}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p.canonicalize().unwrap()
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn put(dir: &Path, rel: &str, text: &str) {
    let p = dir.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn commit(dir: &Path, msg: &str) -> String {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", msg]);
    git(dir, &["rev-parse", "HEAD"])
}

const PKG: &str = "[package]\nname = \"demo\"\n";
const INV: &str = ".anvil/invariants.toml";
const CLEAN: &str = "pub struct M;\n";
const DIRTY: &str = "use std::fmt;\npub struct M;\n";
const A_NO_STORE: &str = "[[invariant]]\nname = \"a-no-store\"\ndescription = \"No store.\"\nfrom = \"rust:demo\"\nnever_imports = [\"rust:demo_store\"]\n";
const B_NO_STD: &str = "[[invariant]]\nname = \"b-no-std\"\ndescription = \"No std.\"\nfrom = \"rust:demo\"\nnever_imports = [\"rust:std\"]\n";

fn i2() -> String {
    format!("format = 1\n{A_NO_STORE}{B_NO_STD}")
}

fn only_a() -> String {
    format!("format = 1\n{A_NO_STORE}")
}

/// Commit A (`lib`, `inv`), then the working tree at commit B built by `pr`.
fn pr(tag: &str, lib: &str, inv: Option<&str>, change: impl FnOnce(&Path)) -> (PathBuf, String) {
    let d = tmp(tag);
    git(&d, &["init", "-q"]);
    put(&d, "Cargo.toml", PKG);
    put(&d, "src/lib.rs", lib);
    if let Some(i) = inv {
        put(&d, INV, i);
    }
    let a = commit(&d, "base");
    change(&d);
    commit(&d, "pr");
    (d, a)
}

fn data(e: &ActionError) -> String {
    encode(e.data().expect("data"))
}

fn weakened_of(e: &ActionError) -> String {
    let d = data(e);
    let i = d.find("\"weakened\":[").expect("weakened");
    let rest = &d[i + 11..];
    rest[..=rest.find(']').unwrap()].to_string()
}

fn removed(name: &str, n: usize) -> String {
    format!(
        "{{\"detail\":\"removed from .anvil/invariants.toml; the base version still applies\",\"invariant\":\"{name}\",\"kind\":\"removed\",\"violations\":{n}}}"
    )
}

#[test]
fn removed_and_violated_fails_with_the_base_rule() {
    let (d, a) = pr("c2", CLEAN, Some(&i2()), |d| {
        put(d, INV, &only_a());
        put(d, "src/lib.rs", DIRTY);
    });
    assert!(
        check_against(&d, None).is_ok(),
        "without --base the removal passes"
    );
    let e = check_against(&d, Some(&a)).unwrap_err();
    assert_eq!((e.category(), e.id()), (Category::Refusal, "check_failed"));
    assert_eq!(
        e.message(),
        "diff check failed: 1 violation, 1 invariant weakened"
    );
    let json = data(&e);
    assert!(json.contains(&format!("\"base\":\"{a}\"")), "{json}");
    assert!(json.contains("\"at\":\"src/lib.rs:1:5\""), "{json}");
    assert!(
        json.contains("\"changed_files\":[\".anvil/invariants.toml\",\"src/lib.rs\"]"),
        "{json}"
    );
    assert!(
        json.contains("\"counts\":{\"bypassed\":0,\"changed_files\":2,"),
        "{json}"
    );
    assert_eq!(weakened_of(&e), format!("[{}]", removed("b-no-std", 1)));
    assert_eq!(data(&e), data(&check_against(&d, Some(&a)).unwrap_err()));
}

#[test]
fn deleted_or_emptied_file_does_not_end_the_check() {
    for (tag, change) in [("c4", None), ("c5", Some("# nothing left\n"))] {
        let (d, a) = pr(tag, CLEAN, Some(&i2()), |d| {
            match change {
                None => fs::remove_file(d.join(INV)).unwrap(),
                Some(t) => put(d, INV, t),
            }
            put(d, "src/lib.rs", DIRTY);
        });
        let e = check_against(&d, Some(&a)).unwrap_err();
        assert_eq!(
            e.message(),
            "diff check failed: 1 violation, 2 invariants weakened",
            "{tag}"
        );
        assert_eq!(
            weakened_of(&e),
            format!("[{},{}]", removed("a-no-store", 0), removed("b-no-std", 1)),
            "{tag}"
        );
    }
}

#[test]
fn deleted_file_with_clean_code_passes_with_two_removed() {
    let (d, a) = pr("c6", CLEAN, Some(&i2()), |d| {
        fs::remove_file(d.join(INV)).unwrap()
    });
    let v = check_against(&d, Some(&a)).unwrap();
    let json = encode(&v);
    assert!(json.contains("\"verdict\":\"pass\""), "{json}");
    assert!(!json.contains("no invariant declared"), "{json}");
    assert!(
        json.contains("\"counts\":{\"bypassed\":0,\"changed_files\":1,"),
        "{json}"
    );
    assert!(
        json.contains(&format!(
            "\"weakened\":[{},{}]",
            removed("a-no-store", 0),
            removed("b-no-std", 0)
        )),
        "{json}"
    );
}

#[test]
fn base_without_a_file_adds_no_weakening() {
    let (d, a) = pr("c14", DIRTY, None, |d| put(d, INV, &i2()));
    let e = check_against(&d, Some(&a)).unwrap_err();
    assert_eq!(e.message(), "diff check failed: 1 violation");
    let json = data(&e);
    assert!(json.contains("\"weakened\":[]"), "{json}");
    assert!(json.contains(&format!("\"base\":\"{a}\"")), "{json}");
}

#[test]
fn nothing_declared_at_both_ends_is_the_note_with_the_base_keys() {
    let (d, a) = pr("none", DIRTY, None, |d| put(d, "README.md", "x\n"));
    let json = encode(&check_against(&d, Some(&a)).unwrap());
    assert!(
        json.contains("\"note\":\"no invariant declared; write them in .anvil/invariants.toml\""),
        "{json}"
    );
    assert!(json.contains("\"changed_files\":[\"README.md\"]"), "{json}");
}

#[test]
fn refused_base_file_is_treated_as_none_with_a_note() {
    let broken = "format = 2\n";
    let (d, a) = pr("c15", CLEAN, Some(broken), |d| put(d, INV, &i2()));
    let json = encode(&check_against(&d, Some(&a)).unwrap());
    assert!(
        json.contains("\"note\":\"base invariants file refused (1 problem): treated as none\""),
        "{json}"
    );
    assert!(json.contains("\"weakened\":[]"), "{json}");
    assert!(json.contains("\"invariants\":2"), "{json}");
    assert!(
        json.contains("\"verdict\":\"pass-without-base-rules\""),
        "{json}"
    );
}

#[test]
fn head_file_refused_wins_over_the_base() {
    let (d, a) = pr("c16", CLEAN, Some(&i2()), |d| {
        put(d, INV, "format = 1\n[[invariant]]\nname = \"x\"\n")
    });
    let e = check_against(&d, Some(&a)).unwrap_err();
    assert_eq!(
        (e.category(), e.id()),
        (Category::ToolError, "invariants_refused")
    );
    // base_invalid (shape) comes before reading the head file; base_unreadable after it.
    assert_eq!(
        check_against(&d, Some("-x")).unwrap_err().id(),
        "base_invalid"
    );
    assert_eq!(
        check_against(&d, Some(&"0".repeat(40))).unwrap_err().id(),
        "invariants_refused"
    );
}

#[test]
fn missing_or_malformed_base_is_a_tool_error() {
    let (d, _) = pr("c17", CLEAN, Some(&i2()), |_| {});
    let zeros = "0".repeat(40);
    let e = check_against(&d, Some(&zeros)).unwrap_err();
    assert_eq!(
        (e.category(), e.id()),
        (Category::ToolError, "base_unreadable")
    );
    assert_eq!(
        e.message(),
        format!(
            "cannot read base {zeros}: no merge-base with the checked-out code; fetch the history (actions/checkout: fetch-depth: 0)"
        )
    );
    for bad in ["-x", "", "--output=/tmp/anvil-never"] {
        let e = check_against(&d, Some(bad)).unwrap_err();
        assert_eq!(
            (e.category(), e.id()),
            (Category::ToolError, "base_invalid"),
            "{bad:?}"
        );
        assert_eq!(e.message(), "base must be a revision, not an option");
    }
    assert!(!Path::new("/tmp/anvil-never").exists());
    // Refused before any process starts: a directory git cannot run in still says base_invalid.
    assert_eq!(
        repo::merge_base(&d.join("nowhere"), "-x").unwrap_err().id(),
        "base_invalid"
    );
}

#[test]
fn shallow_clone_without_the_base_is_base_unreadable() {
    let (d, a) = pr("shallow", CLEAN, Some(&i2()), |d| {
        put(d, "src/lib.rs", DIRTY)
    });
    let c = tmp("shallow-clone");
    let url = format!("file://{}", d.display());
    git(&c, &["clone", "-q", "--depth", "1", &url, "w"]);
    let e = check_against(&c.join("w"), Some(&a)).unwrap_err();
    assert_eq!(e.id(), "base_unreadable");
}

#[test]
fn base_is_the_merge_base_not_the_tip() {
    let (d, a) = pr("c23", CLEAN, Some(&i2()), |d| put(d, "pr.txt", "pr\n"));
    // The target branch advances after the PR branched: unrelated change to the invariants.
    git(&d, &["branch", "target", &a]);
    git(&d, &["switch", "-q", "target"]);
    put(&d, INV, &only_a());
    put(&d, "other.txt", "x\n");
    let tip = commit(&d, "target moves on");
    git(&d, &["switch", "-q", "-"]);
    assert_eq!(repo::merge_base(&d, "target").unwrap(), a);
    assert_ne!(repo::merge_base(&d, "target").unwrap(), tip);
    let v = check_against(&d, Some("target")).unwrap();
    let json = encode(&v);
    assert!(json.contains("\"weakened\":[]"), "{json}");
    assert!(json.contains("\"changed_files\":[\"pr.txt\"]"), "{json}");
}

#[test]
fn base_equal_to_head_adds_exactly_three_keys() {
    let (d, _) = pr("c19", CLEAN, Some(&i2()), |_| {});
    let plain = check_against(&d, None).unwrap();
    let with = check_against(&d, Some("HEAD")).unwrap();
    let (Value::Object(mut with), Value::Object(plain)) = (with, plain) else {
        unreachable!()
    };
    assert_eq!(with.remove("weakened"), Some(Value::List(vec![])));
    assert_eq!(with.remove("changed_files"), Some(Value::List(vec![])));
    assert_eq!(
        with.remove("base"),
        Some(Value::Str(git(&d, &["rev-parse", "HEAD"])))
    );
    let Some(Value::Object(c)) = with.get_mut("counts") else {
        unreachable!()
    };
    assert_eq!(c.remove("weakened"), Some(Value::Int(0)));
    assert_eq!(c.remove("changed_files"), Some(Value::Int(0)));
    assert_eq!(Value::Object(with), Value::Object(plain));
}

#[test]
fn no_base_is_the_old_check() {
    let (d, _) = pr("c1", DIRTY, Some(&only_a()), |_| {});
    assert_eq!(check_against(&d, None), check_against(&d, None));
    let e = check_against(&tmp("outside"), Some("-x")).unwrap_err();
    assert_eq!(e.id(), "not_a_repository");
}

#[test]
fn changed_lists_tracked_paths_sorted_and_without_renames() {
    let (d, a) = pr("c21", CLEAN, Some(&i2()), |d| {
        put(d, "src/lib.rs", DIRTY);
        fs::remove_file(d.join(INV)).unwrap();
        put(d, "b/new.txt", "n\n");
        put(d, "a dir/space name.txt", "n\n");
    });
    put(&d, "untracked.txt", "u\n");
    assert_eq!(
        repo::changed(&d, &a).unwrap(),
        [
            ".anvil/invariants.toml",
            "a dir/space name.txt",
            "b/new.txt",
            "src/lib.rs"
        ]
    );
    assert_eq!(repo::changed(&d, "HEAD").unwrap(), Vec::<String>::new());
}

/// The change drops the rule its code breaks. A base file git cannot give refuses the check, never a pass with a note.
#[test]
fn a_base_file_that_is_not_there_to_read_refuses_the_check() {
    let (d, a) = pr("hole", DIRTY, Some(&i2()), |d| put(d, INV, &only_a()));
    let e = check_against(&d, Some(&a)).unwrap_err();
    assert_eq!(e.id(), "check_failed", "the base rule still judges");
    let blob = git(&d, &["rev-parse", &format!("{a}:{INV}")]);
    let object = d.join(".git/objects").join(&blob[..2]).join(&blob[2..]);
    fs::remove_file(object).unwrap();
    let e = check_against(&d, Some(&a)).unwrap_err();
    assert_eq!(
        (e.category(), e.id()),
        (Category::ToolError, "base_unreadable")
    );
    assert!(e.message().contains("cannot read the invariants of base"));
    assert!(check_against(&d, None).is_ok(), "the head alone is fine");
    let summary = anvil_diff::summarize_with(&d, None, Some(&a), &anvil_codegraph::extract_rust);
    assert_eq!(summary.err().unwrap().id(), "check_failed_unreadable");
}

#[test]
fn a_partial_clone_refuses_a_check_against_a_base() {
    let (d, a) = pr("partial", DIRTY, Some(&i2()), |d| put(d, INV, &only_a()));
    git(&d, &["config", "uploadpack.allowFilter", "true"]);
    let c = tmp("partial-clone");
    let url = format!("file://{}", d.display());
    git(&c, &["clone", "-q", "--filter=blob:none", &url, "."]);
    let e = check_against(&c, Some(&a)).unwrap_err();
    assert_eq!(
        (e.category(), e.id()),
        (Category::ToolError, "partial_clone_unsupported")
    );
    assert!(
        e.message().contains("--filter"),
        "says how to get out: {e:?}"
    );
    assert!(
        check_against(&c, None).is_ok(),
        "the files on disk are enough"
    );
}

/// `git sparse-checkout` keeps `patterns`; git marks the rest as left out.
fn sparse(d: &Path, patterns: &[&str]) {
    let mut args = vec!["sparse-checkout", "set", "--no-cone"];
    args.extend(patterns);
    git(d, &args);
}

fn assert_left_out(d: &Path, base: Option<&str>, file: &str) {
    let e = check_against(d, base).unwrap_err();
    assert_eq!(
        (e.category(), e.id()),
        (Category::ToolError, "repository_unreadable")
    );
    assert!(
        e.message().contains(&format!("({file}, 1 in all)")),
        "{e:?}"
    );
}

/// A sparse checkout hides something the check reads: refused, with and without a base.
#[test]
fn a_sparse_checkout_that_hides_code_or_rules_refuses_the_check() {
    for (tag, file) in [
        ("sp-rules", INV),
        ("sp-code", "src/lib.rs"),
        ("sp-manifest", "Cargo.toml"),
        ("sp-other", "web/app.ts"),
    ] {
        let (d, a) = pr(tag, DIRTY, Some(&i2()), |d| put(d, "web/app.ts", "x\n"));
        assert_eq!(check_against(&d, None).unwrap_err().id(), "check_failed");
        sparse(&d, &["/*", &format!("!/{file}")]);
        assert!(!d.join(file).exists(), "{file}");
        assert_left_out(&d, None, file);
        assert_left_out(&d, Some(&a), file);
    }
}

/// What the check does not read may be left out, and a deleted file is not a hidden one.
#[test]
fn a_sparse_checkout_that_hides_only_documents_is_checked() {
    let (d, a) = pr("sp-docs", CLEAN, Some(&i2()), |d| {
        put(d, "docs/a.md", "x\n");
        put(d, "src/old.rs", CLEAN);
    });
    sparse(&d, &["/*", "!/docs/"]);
    assert!(!d.join("docs/a.md").exists());
    fs::remove_file(d.join("src/old.rs")).unwrap();
    assert!(check_against(&d, None).is_ok());
    assert!(check_against(&d, Some(&a)).is_ok());
}

/// Without a rule the check reads no code: hidden code changes nothing.
#[test]
fn hidden_code_without_any_rule_still_declares_nothing() {
    let (d, _) = pr("sp-none", CLEAN, None, |_| {});
    sparse(&d, &["/*", "!/src/"]);
    assert!(encode(&check_against(&d, None).unwrap()).contains("no invariant declared"));
}

/// The clone's state cannot be known: refused, not assumed complete.
#[test]
fn a_clone_whose_state_cannot_be_told_refuses_a_check_against_a_base() {
    let (d, a) = pr("unknown", CLEAN, Some(&i2()), |_| {});
    assert!(check_against(&d, Some(&a)).is_ok());
    // a file where the directory of packs is expected: unreadable for root too
    let pack = d.join(".git/objects/pack");
    fs::remove_dir(&pack).unwrap();
    fs::write(&pack, "").unwrap();
    let e = check_against(&d, Some(&a)).unwrap_err();
    assert_eq!(
        (e.category(), e.id()),
        (Category::ToolError, "repository_unreadable")
    );
    assert!(e.message().contains("partial clone"), "{e:?}");
}

/// A refused base is none only for a change that brings valid rules; with none left, nothing would be checked.
#[test]
fn a_refused_base_without_a_valid_replacement_refuses_the_check() {
    let removed = |d: &Path| fs::remove_file(d.join(INV)).unwrap();
    let emptied = |d: &Path| put(d, INV, "# nothing\n");
    let none = |d: &Path| put(d, INV, "format = 1\n");
    for (tag, change) in [
        ("gone", &removed as &dyn Fn(&Path)),
        ("empty", &emptied),
        ("no-rule", &none),
    ] {
        let (d, a) = pr(tag, CLEAN, Some("format = 2\n"), |d| change(d));
        let e = check_against(&d, Some(&a)).unwrap_err();
        assert_eq!(
            (e.category(), e.id()),
            (Category::ToolError, "invariants_refused"),
            "{tag}"
        );
        assert!(e.message().contains("base"), "{e:?}");
        assert!(
            data(&e).contains(".anvil/invariants.toml:"),
            "lists the problem"
        );
    }
}

/// Deleting a valid base file changes nothing: its rules still judge.
#[test]
fn a_valid_base_judges_a_change_that_deletes_the_file() {
    let (d, a) = pr("dropped", DIRTY, Some(&i2()), |d| {
        fs::remove_file(d.join(INV)).unwrap()
    });
    let e = check_against(&d, Some(&a)).unwrap_err();
    assert_eq!(e.id(), "check_failed");
}

#[test]
fn invariants_blob_at_a_revision() {
    let (d, a) = pr("blob", CLEAN, Some(&i2()), |d| {
        fs::remove_file(d.join(INV)).unwrap()
    });
    assert_eq!(repo::read_invariants_at(&d, &a), Ok(Some(i2())));
    let head = git(&d, &["rev-parse", "HEAD"]);
    assert_eq!(repo::read_invariants_at(&d, &head), Ok(None));
}

#[test]
fn invariants_blob_symlink_directory_and_bad_utf8_are_refused() {
    let issue = |d: &Path| match repo::read_invariants_at(d, &git(d, &["rev-parse", "HEAD"])) {
        Err(repo::NoInvariants::Refused(i)) => i.to_string(),
        other => panic!("{other:?}"),
    };
    let (d, _) = pr("link", CLEAN, None, |d| {
        fs::create_dir_all(d.join(".anvil")).unwrap();
        std::os::unix::fs::symlink("elsewhere.toml", d.join(INV)).unwrap();
    });
    assert_eq!(
        issue(&d),
        format!("{INV}: cannot read the file (symbolic link)")
    );
    let (d, _) = pr("dir", CLEAN, None, |d| {
        put(d, ".anvil/invariants.toml/x", "x")
    });
    assert_eq!(
        issue(&d),
        format!("{INV}: cannot read the file (not a regular file)")
    );
    let (d, _) = pr("utf8", CLEAN, None, |d| {
        fs::create_dir_all(d.join(".anvil")).unwrap();
        fs::write(d.join(INV), [0xff, 0xfe, b'\n']).unwrap();
    });
    assert_eq!(
        issue(&d),
        format!("{INV}: cannot read the file (not valid UTF-8)")
    );
}
