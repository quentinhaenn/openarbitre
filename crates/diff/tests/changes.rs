//! ST-239 R-10: every path that differs between two exact commits, or a refusal (`reads::changes`).
use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;

use anvil_diff::checkout::MAX_LIST;
use anvil_diff::reads::{Change, changes};

struct Repo(PathBuf);

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// Ten lines no other file shares, so that a rename is recognised by its content only.
fn body(tag: &str) -> String {
    (0..10).map(|i| format!("{tag} line {i}\n")).collect()
}

impl Repo {
    fn new(tag: &str) -> Repo {
        let dir = std::env::temp_dir().join(format!("anvil-st239-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("dir")).unwrap();
        git(&dir, &["init", "-q", "-b", "main"]);
        for f in ["keep", "edit", "gone", "from", "mode", "dir/in"] {
            fs::write(dir.join(f), body(f)).unwrap();
        }
        Repo(dir)
    }

    fn write(&self, path: &str, text: &str) {
        fs::write(self.0.join(path), text).unwrap();
    }

    fn commit(&self) -> String {
        git(&self.0, &["add", "-A"]);
        git(&self.0, &["commit", "-q", "--allow-empty", "-m", "c"]);
        git(&self.0, &["rev-parse", "HEAD"])
    }

    /// `path kind old_path file` of each change.
    fn rows(&self, rev: &str, since: &str, under: &str) -> Vec<String> {
        let c = changes(&self.0, rev, since, under).unwrap();
        assert_eq!((c.rev.as_str(), c.since.as_str()), (rev, since));
        c.changes.iter().map(row).collect()
    }

    fn refused(&self, rev: &str, since: &str) -> &'static str {
        changes(&self.0, rev, since, "").unwrap_err().id()
    }
}

fn row(c: &Change) -> String {
    let old = c.old_path.as_deref().unwrap_or("-");
    format!("{} {} {old} {}", c.path, c.kind.as_str(), c.file)
}

#[test]
fn every_kind_is_listed_once_sorted_with_the_old_path_of_a_rename() {
    let r = Repo::new("kinds");
    let since = r.commit();
    r.write("edit", &body("edit").replace("line 3", "line three"));
    r.write("new", &body("new"));
    fs::remove_file(r.0.join("gone")).unwrap();
    fs::rename(r.0.join("from"), r.0.join("to")).unwrap();
    r.write("to", &body("from").replace("line 9", "line nine"));
    fs::set_permissions(r.0.join("mode"), fs::Permissions::from_mode(0o755)).unwrap();
    symlink("keep", r.0.join("link")).unwrap();
    let rev = r.commit();
    let want = [
        "edit modified - true",
        "gone deleted - true",
        "link added - false",
        "mode modified - true",
        "new added - true",
        "to renamed from true",
    ];
    assert_eq!(r.rows(&rev, &since, ""), want);
    // the comparison has a direction, and the same commit twice has no change
    let back = r.rows(&since, &rev, "");
    assert!(back.contains(&"gone added - true".to_string()), "{back:?}");
    assert!(back.contains(&"from renamed to true".to_string()), "{back:?}");
    assert_eq!(r.rows(&rev, &rev, ""), Vec::<String>::new());
}

#[test]
fn a_file_turned_into_a_link_is_modified_and_a_submodule_is_not_a_file() {
    let r = Repo::new("types");
    let since = r.commit();
    fs::remove_file(r.0.join("edit")).unwrap();
    symlink("keep", r.0.join("edit")).unwrap();
    let cache = format!("160000,{since},sub");
    git(&r.0, &["add", "-A"]);
    git(&r.0, &["update-index", "--add", "--cacheinfo", &cache]);
    git(&r.0, &["commit", "-q", "-m", "c"]);
    let rev = git(&r.0, &["rev-parse", "HEAD"]);
    assert_eq!(
        r.rows(&rev, &since, ""),
        ["edit modified - false", "sub added - false"]
    );
}

#[test]
fn the_two_trees_are_compared_directly_whatever_the_branches_or_the_settings() {
    let r = Repo::new("direct");
    let start = r.commit();
    r.write("edit", "side\n");
    let side = r.commit();
    git(&r.0, &["checkout", "-q", "-b", "other", &start]);
    r.write("keep", "other\n");
    let other = r.commit();
    // against the merge base only `keep` would show
    let want = ["edit modified - true", "keep modified - true"];
    assert_eq!(r.rows(&other, &side, ""), want);
    git(&r.0, &["config", "diff.renames", "false"]);
    git(&r.0, &["config", "diff.orderFile", "/nonexistent"]);
    git(&r.0, &["config", "diff.ignoreSubmodules", "all"]);
    fs::rename(r.0.join("from"), r.0.join("to")).unwrap();
    let moved = r.commit();
    assert_eq!(r.rows(&moved, &other, ""), ["to renamed from true"]);
}

#[test]
fn under_keeps_a_rename_seen_from_either_side() {
    let r = Repo::new("under");
    let since = r.commit();
    fs::rename(r.0.join("dir/in"), r.0.join("out")).unwrap();
    r.write("edit", "x\n");
    r.write("directory", "not below dir\n");
    let rev = r.commit();
    assert_eq!(r.rows(&rev, &since, "dir"), ["out renamed dir/in true"]);
    assert_eq!(r.rows(&rev, &since, "nowhere"), Vec::<String>::new());
}

#[test]
fn a_commit_that_is_absent_or_not_exact_is_refused() {
    let r = Repo::new("revs");
    let sha = r.commit();
    for bad in ["refs/heads/main", "main", "HEAD", "", &"d".repeat(40), &sha[..12]] {
        assert_eq!(r.refused(bad, &sha), "invalid_rev", "rev {bad:?}");
        assert_eq!(r.refused(&sha, bad), "invalid_rev", "since {bad:?}");
    }
    // a tree or a blob is not a commit
    let tree = git(&r.0, &["rev-parse", "HEAD^{tree}"]);
    assert_eq!(r.refused(&sha, &tree), "invalid_rev");
}

#[test]
fn a_missing_object_is_refused_never_skipped() {
    let r = Repo::new("missing");
    let since = r.commit();
    r.write("dir/in", "changed\n");
    let rev = r.commit();
    let tree = git(&r.0, &["rev-parse", &format!("{rev}:dir")]);
    let object = r.0.join(".git/objects").join(&tree[..2]).join(&tree[2..]);
    fs::set_permissions(&object, fs::Permissions::from_mode(0o644)).unwrap();
    fs::remove_file(&object).unwrap();
    assert_eq!(r.refused(&rev, &since), "object_not_local");
}

#[test]
fn a_path_that_is_not_text_is_refused_never_left_out() {
    let r = Repo::new("bytes");
    let since = r.commit();
    // written through the index: macOS refuses such a file name on disk
    let blob = git(&r.0, &["rev-parse", "HEAD:keep"]);
    let mut entry = format!("100644,{blob},").into_bytes();
    entry.extend(b"b\xff");
    let out = Command::new("git")
        .current_dir(&r.0)
        .args(["update-index", "--add", "--cacheinfo"])
        .arg(OsStr::from_bytes(&entry))
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    git(&r.0, &["commit", "-q", "-m", "c"]);
    let rev = git(&r.0, &["rev-parse", "HEAD"]);
    assert_eq!(r.refused(&rev, &since), "not_text");
    assert_eq!(r.refused(&since, &rev), "not_text");
}

/// The trees are written by git from its own input: no file is created.
#[test]
fn the_limit_is_a_refusal_and_the_last_allowed_list_is_whole() {
    let r = Repo::new("limit");
    let since = r.commit();
    let blob = git(&r.0, &["rev-parse", "HEAD:keep"]);
    let grow = |n: usize| {
        let list: String = (0..n)
            .map(|i| format!("100644 {blob}\tmany/{i:06}\n"))
            .collect();
        fs::write(r.0.join(".git/list"), list).unwrap();
        git(&r.0, &["read-tree", &since]);
        let out = Command::new("git")
            .current_dir(&r.0)
            .args(["update-index", "--add", "--index-info"])
            .stdin(fs::File::open(r.0.join(".git/list")).unwrap())
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let tree = git(&r.0, &["write-tree"]);
        git(&r.0, &["commit-tree", &tree, "-p", &since, "-m", "many"])
    };
    assert_eq!(r.rows(&grow(MAX_LIST), &since, "").len(), MAX_LIST);
    assert_eq!(r.refused(&grow(MAX_LIST + 1), &since), "list_too_large");
}
