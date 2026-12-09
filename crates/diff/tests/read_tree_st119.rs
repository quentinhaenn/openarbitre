//! ST-119 C4: `checkout::read_tree` reads a git tree in memory (one `ls-tree`, one `cat-file --batch`),
//! with the readings the checkout path gave. Locked: a coder never edits them.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use arbitre_diff::checkout::{read_tree, with_checkout};
use arbitre_diff::facts::{FileProblem, Snapshot};
use arbitre_diff::repo;

fn git(d: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(d)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn put(d: &Path, rel: &str, bytes: &[u8]) {
    let p = d.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, bytes).unwrap();
}

/// Nested files, a non-UTF-8 file, an empty file, a symlink, a non-ASCII name.
fn fixture(tag: &str) -> (PathBuf, String) {
    let d = std::env::temp_dir().join(format!("arbitre-st119-tree-{}-{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    git(&d, &["init", "-q", "-b", "main"]);
    put(&d, "a.txt", b"one\n");
    put(&d, "core/b.rs", b"pub fn b() {}\n");
    put(&d, "deep/n/x.toml", b"k = 1\n");
    put(&d, "bin.dat", &[0xff, 0xfe, 0x00, 0x41]);
    put(&d, "empty", b"");
    put(&d, "\u{e9}.txt", b"e\n");
    std::os::unix::fs::symlink("a.txt", d.join("link")).unwrap();
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-q", "-m", "c"]);
    let sha = git(&d, &["rev-parse", "HEAD"]);
    (d, sha)
}

fn sorted(s: &Snapshot) -> Vec<String> {
    let mut p = s.paths.clone();
    p.sort();
    p
}

/// Non-UTF-8 stays what it was: the file is listed, reads as `NotUtf8` (a reader reports it
/// `unreadable`), and never fails the tree; a symlink reads as `Symlink`; an absent path as `CannotRead`.
#[test]
fn the_tree_in_memory_has_literal_paths_and_readings() {
    let (d, sha) = fixture("lit");
    // the disk moves on; the tree is the commit
    put(&d, "a.txt", b"dirty\n");
    put(&d, "untracked.txt", b"u\n");
    let s = read_tree(&d, &sha).unwrap();
    assert_eq!(
        sorted(&s),
        [
            "a.txt",
            "bin.dat",
            "core/b.rs",
            "deep/n/x.toml",
            "empty",
            "link",
            "\u{e9}.txt"
        ]
    );
    assert_eq!(s.read("a.txt"), Ok("one\n".into()));
    assert_eq!(s.read("deep/n/x.toml"), Ok("k = 1\n".into()));
    assert_eq!(s.read("empty"), Ok(String::new()));
    assert_eq!(s.read("\u{e9}.txt"), Ok("e\n".into()));
    assert_eq!(s.read("bin.dat"), Err(FileProblem::NotUtf8));
    assert_eq!(s.read("link"), Err(FileProblem::Symlink));
    assert_eq!(s.read("nope.txt"), Err(FileProblem::CannotRead));
    assert_eq!(s.read("core"), Err(FileProblem::CannotRead)); // a directory
}

/// The old reader (a checkout, `repo::list`, `repo::snapshot`) and the new one agree on everything.
#[test]
fn the_new_reader_equals_the_checkout_reader() {
    let (d, sha) = fixture("eq");
    let new = read_tree(&d, &sha).unwrap();
    with_checkout(&d, &sha, |tree| {
        let old = repo::snapshot(tree, repo::list(tree).unwrap());
        assert_eq!(sorted(&new), sorted(&old));
        for p in sorted(&old)
            .iter()
            .map(String::as_str)
            .chain(["nope", "core"])
        {
            assert_eq!(new.read(p), old.read(p), "{p}");
        }
    })
    .unwrap();
}

#[test]
fn a_bad_revision_is_an_error() {
    let (d, _) = fixture("bad");
    for bad in ["-x", "", &"f".repeat(40)] {
        assert!(read_tree(&d, bad).is_err(), "{bad:?}");
    }
}

/// A source guard: the summarize path has no worktree and no per-file `cat-file`.
#[test]
fn the_sources_have_no_checkout_on_the_summarize_path() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let read = |f: &str| fs::read_to_string(src.join(f)).unwrap();
    assert!(!read("lib.rs").contains("with_checkout"));
    let checkout = read("checkout.rs");
    assert!(!checkout.contains(r#""cat-file", "blob""#));
    assert!(checkout.contains("--batch"));
}
