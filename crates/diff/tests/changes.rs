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
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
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

    /// `path kind old_path file [mode]` of each change.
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
    let mode = if c.mode_changed { " mode" } else { "" };
    format!("{} {} {old} {}{mode}", c.path, c.kind.as_str(), c.file)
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
        "mode modified - true mode",
        "new added - true",
        "to renamed from true",
    ];
    assert_eq!(r.rows(&rev, &since, ""), want);
    // the comparison has a direction, and the same commit twice has no change
    let back = r.rows(&since, &rev, "");
    assert!(back.contains(&"gone added - true".to_string()), "{back:?}");
    assert!(
        back.contains(&"from renamed to true".to_string()),
        "{back:?}"
    );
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
fn the_two_trees_are_compared_directly_whatever_the_branches() {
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
}

#[test]
fn a_rename_too_different_is_a_deletion_and_an_addition() {
    let r = Repo::new("unlike");
    let since = r.commit();
    fs::remove_file(r.0.join("from")).unwrap();
    let half = body("from").lines().take(3).collect::<Vec<_>>().join("\n");
    r.write("to", &format!("{half}\n{}", body("other")));
    let rev = r.commit();
    let want = ["from deleted - true", "to added - true"];
    assert_eq!(r.rows(&rev, &since, ""), want);
}

#[test]
fn a_malformed_directory_and_a_partial_clone_are_refused() {
    let r = Repo::new("doors");
    let since = r.commit();
    r.write("dir/in", "x\n");
    let rev = r.commit();
    for under in ["dir/", "/dir", "..", "a//b"] {
        let e = changes(&r.0, &rev, &since, under).unwrap_err();
        assert_eq!(e.id(), "path_absent", "{under:?}");
    }
    git(&r.0, &["config", "remote.o.promisor", "true"]);
    assert_eq!(r.refused(&rev, &since), "partial_clone_unsupported");
}

#[test]
fn a_submodule_the_repository_asks_to_ignore_is_still_listed() {
    let r = Repo::new("ignore");
    let first = r.commit();
    let modules = "[submodule \"sub\"]\n\tpath = sub\n\turl = ./x\n\tignore = all\n";
    r.write(".gitmodules", modules);
    let at = |oid: &str| {
        git(&r.0, &["add", ".gitmodules"]);
        let cache = format!("160000,{oid},sub");
        git(&r.0, &["update-index", "--add", "--cacheinfo", &cache]);
        git(&r.0, &["commit", "-q", "-m", "c"]);
        git(&r.0, &["rev-parse", "HEAD"])
    };
    let since = at(&first);
    let rev = at(&since);
    assert_eq!(r.rows(&rev, &since, ""), ["sub modified - false"]);
}

#[test]
fn a_replaced_commit_is_read_as_it_was_written() {
    let r = Repo::new("replace");
    let since = r.commit();
    r.write("edit", "x\n");
    let rev = r.commit();
    git(&r.0, &["replace", &rev, &since]);
    assert_eq!(r.rows(&rev, &since, ""), ["edit modified - true"]);
}

#[test]
fn a_mode_that_changes_with_the_text_or_the_name_is_said() {
    let r = Repo::new("exec");
    let since = r.commit();
    r.write("edit", &body("edit").replace("line 3", "line three"));
    fs::rename(r.0.join("from"), r.0.join("to")).unwrap();
    for f in ["edit", "to"] {
        fs::set_permissions(r.0.join(f), fs::Permissions::from_mode(0o755)).unwrap();
    }
    let rev = r.commit();
    let want = ["edit modified - true mode", "to renamed from true mode"];
    assert_eq!(r.rows(&rev, &since, ""), want);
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
    for bad in [
        "refs/heads/main",
        "main",
        "HEAD",
        "",
        &"d".repeat(40),
        &sha[..12],
    ] {
        assert_eq!(r.refused(bad, &sha), "invalid_rev", "rev {bad:?}");
        assert_eq!(r.refused(&sha, bad), "invalid_rev", "since {bad:?}");
    }
    // a tree or a blob is not a commit
    let tree = git(&r.0, &["rev-parse", "HEAD^{tree}"]);
    assert_eq!(r.refused(&sha, &tree), "invalid_rev");
    // an annotated tag has its own id: it is not the commit asked for
    git(&r.0, &["tag", "-a", "-m", "t", "v1"]);
    let tag = git(&r.0, &["rev-parse", "v1"]);
    assert_eq!(r.refused(&tag, &sha), "invalid_rev");
    assert_eq!(r.refused(&sha, &tag), "invalid_rev");
}

#[test]
fn a_missing_object_the_comparison_needs_is_refused() {
    let lose = |r: &Repo, object: &str| {
        let oid = git(&r.0, &["rev-parse", object]);
        let file = r.0.join(".git/objects").join(&oid[..2]).join(&oid[2..]);
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
        fs::remove_file(&file).unwrap();
    };
    // the root tree, a changed directory
    for (tag, tree) in [("root", "HEAD^{tree}"), ("subtree", "HEAD:dir")] {
        let r = Repo::new(tag);
        let since = r.commit();
        r.write("dir/in", "changed\n");
        let rev = r.commit();
        lose(&r, tree);
        assert_eq!(r.refused(&rev, &since), "object_not_local", "{tag}");
    }
    // a text git compares to see a rename: the working copy that still holds it is not read
    let r = Repo::new("blob");
    let since = r.commit();
    fs::rename(r.0.join("from"), r.0.join("to")).unwrap();
    r.write("to", &body("from").replace("line 9", "line nine"));
    let rev = r.commit();
    lose(&r, "HEAD:to");
    assert_eq!(r.refused(&rev, &since), "object_not_local");
}

#[test]
fn a_missing_object_the_comparison_does_not_need_leaves_the_list_whole() {
    let r = Repo::new("unneeded");
    let since = r.commit();
    r.write("edit", "x\n");
    let rev = r.commit();
    let oid = git(&r.0, &["rev-parse", "HEAD:edit"]);
    let file = r.0.join(".git/objects").join(&oid[..2]).join(&oid[2..]);
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    fs::remove_file(&file).unwrap();
    assert_eq!(r.rows(&rev, &since, ""), ["edit modified - true"]);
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
    // the old name of a rename counts as much
    git(&r.0, &["rm", "-q", "--cached", "keep"]);
    git(&r.0, &["commit", "-q", "-m", "c"]);
    let only = git(&r.0, &["rev-parse", "HEAD"]);
    git(&r.0, &["read-tree", &since]);
    git(&r.0, &["commit", "-q", "-m", "c"]);
    let back = git(&r.0, &["rev-parse", "HEAD"]);
    assert_eq!(r.refused(&back, &only), "not_text");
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
    let over = grow(MAX_LIST + 1);
    assert_eq!(r.refused(&over, &since), "list_too_large");
    let below = changes(&r.0, &over, &since, "dir").unwrap_err();
    assert_eq!(below.id(), "list_too_large", "counted before `under`");
}
