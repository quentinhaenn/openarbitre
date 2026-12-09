//! ST-119 C4: `summarize` reads git trees without a checkout and without one process per file.
//! One test only: it puts a logging `git` first on `PATH` for the whole process.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

use arbitre_codegraph::extract_rust;
use arbitre_diff::summarize_with;

fn git(d: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .current_dir(d)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?}");
}

fn put(d: &Path, rel: &str, text: &str) {
    let p = d.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

/// 30 files, 10 story zones files, an invariants file; the PR changes one file.
fn repo(d: &Path) {
    git(d, &["init", "-q", "-b", "main"]);
    put(d, "Cargo.toml", "[package]\nname = \"fx\"\n");
    for n in 0..10 {
        put(d, &format!(".ctdd/stories/ST-{n}/zones.toml"), "Gen = []\n");
    }
    let mut lib = String::new();
    for i in 0..30 {
        put(d, &format!("src/m{i}.rs"), &format!("pub fn f{i}() {{}}\n"));
        lib += &format!("pub mod m{i};\n");
    }
    put(d, "src/lib.rs", &lib);
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "-m", "c"]);
    git(d, &["checkout", "-q", "-b", "pr"]);
    put(d, "src/m3.rs", "pub fn f3() -> u8 { 1 }\n");
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "-m", "c"]);
}

#[test]
fn summarize_spawns_no_worktree_and_no_per_file_process() {
    let d = std::env::temp_dir().join(format!("arbitre-st119-spawn-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    repo(&d);
    // a logging wrapper that then runs the real git
    let real = String::from_utf8(
        Command::new("sh")
            .args(["-c", "command -v git"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    let bin = d
        .join("../")
        .join(format!("arbitre-st119-bin-{}", std::process::id()));
    fs::create_dir_all(&bin).unwrap();
    let log = bin.join("log");
    let _ = fs::remove_file(&log);
    let script = format!(
        "#!/bin/sh\necho \"$@\" >> '{}'\nexec '{}' \"$@\"\n",
        log.display(),
        real.trim()
    );
    fs::write(bin.join("git"), script).unwrap();
    fs::set_permissions(bin.join("git"), fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    // SAFETY: the only test of this binary; nothing else reads the environment meanwhile.
    unsafe { std::env::set_var("PATH", path) };

    let s = summarize_with(&d, None, None, &extract_rust)
        .unwrap()
        .summary;
    assert_eq!(s.impact.expect("impact").untouched_callers, []);

    let calls: Vec<String> = fs::read_to_string(&log)
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    let with = |needle: &str| calls.iter().filter(|c| c.contains(needle)).count();
    assert_eq!(with("worktree add"), 0, "{calls:#?}");
    assert_eq!(with("cat-file blob"), 0, "{calls:#?}");
    // one batch reader per tree read (head, base, tip, the list blobs), never one process per file
    assert!(with("cat-file --batch") <= 8, "{calls:#?}");
}
