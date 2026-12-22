//! ST-225 PR 2 (R-8): `diff.report` indexes through the blob cache of `diff.summarize`.
mod support;

use std::path::Path;
use std::process::Command;

use support::*;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap().trim().into()
}

fn commit(dir: &Path, lib: &str) -> String {
    std::fs::write(dir.join("lib.rs"), lib).unwrap();
    git(dir, &["add", "."]);
    git(dir, &["commit", "-qm", "c"]);
    git(dir, &["rev-parse", "HEAD"])
}

#[test]
fn a_report_leaves_the_files_it_parsed_in_the_index() {
    let home = tmp("report-cache");
    let clone = home.join("clone");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q", "-b", "main"]);
    git(
        &clone,
        &["remote", "add", "origin", "https://github.com/o/r"],
    );
    commit(&clone, "pub fn a() -> u32 {\n    1\n}\n");
    let store = home.join("anvil.db");
    // the index sits beside the store ANVIL_STORE names
    let vars = [("ANVIL_STORE".into(), store.clone().into_os_string())];
    let call = |args: &[&str]| {
        let r = run(on(&store, &vars, args).current_dir(&clone));
        assert_eq!(r.code, 0, "{args:?}: {} {}", r.stdout, r.stderr);
    };
    call(&["module", "enable", "--module", "diff"]);
    call(&["diff", "summarize"]);
    git(&clone, &["checkout", "-qb", "feat"]);
    let head = commit(&clone, "pub fn a() -> u32 {\n    2\n}\n");
    let blob = git(&clone, &["rev-parse", "HEAD:lib.rs"]);

    let index = home.join("code-index.sqlite");
    let holds = |sha: &str| {
        let db = std::fs::read(&index).unwrap_or_default();
        db.windows(sha.len()).any(|w| w == sha.as_bytes())
    };
    assert!(!holds(&blob), "the head was never summarized");
    call(&["diff", "report", "--pr", "o/r#1", "--head", &head]);
    assert!(holds(&blob), "indexed by the report");
}
