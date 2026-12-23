//! ST-208 T-10 to T-13 and T-15 on real git: the change of a PR, its carry across a base move, and
//! what a merge brought in. The hostile configurations of `CANON` are tested in `anvil-diff`.

use std::path::{Path, PathBuf};
use std::process::Command;

use anvil_agents::change::{Change, PrChange};
use anvil_core::{Anchor, Carried};
use sha2::{Digest, Sha256};

use super::change::{EMPTY, carry_anchors, merged_change, pr_change, read_change};
use super::session::hex;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "git {args:?}: {err}");
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

fn repo(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("anvil-change-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    git(&d, &["init", "-q", "-b", "main"]);
    d
}

fn put(d: &Path, path: &str, body: impl AsRef<[u8]>) {
    std::fs::write(d.join(path), body).unwrap();
}

fn commit(d: &Path) -> String {
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "--allow-empty", "-m", "c"]);
    git(d, &["rev-parse", "HEAD"])
}

/// Sixty different lines, those of `edits` replaced.
fn text(edits: &[(usize, &str)]) -> String {
    let line = |n| match edits.iter().find(|(l, _)| *l == n) {
        Some((_, t)) => format!("{t}\n"),
        None => format!("line {n}\n"),
    };
    (1..=60).map(line).collect()
}

/// `main` holds `a.txt`; `pr` changes its line 42. Leaves `pr` checked out.
struct Pr {
    dir: PathBuf,
    base: String,
    head: String,
    old: Change,
}

fn pr(tag: &str) -> Pr {
    let dir = repo(tag);
    put(&dir, "a.txt", text(&[]));
    let base = commit(&dir);
    git(&dir, &["switch", "-q", "-c", "pr"]);
    put(&dir, "a.txt", text(&[(42, "forty-two")]));
    let head = commit(&dir);
    let old = read_change(&dir, &base, &head).expect("readable");
    Pr {
        dir,
        base,
        head,
        old,
    }
}

impl Pr {
    /// Commits `edit` on `main`, merges it into `pr`: the new target and head.
    fn main_moves(&self, edit: impl Fn(&Path)) -> (String, String) {
        git(&self.dir, &["switch", "-q", "main"]);
        edit(&self.dir);
        let target = commit(&self.dir);
        git(&self.dir, &["switch", "-q", "pr"]);
        git(&self.dir, &["merge", "-q", "--no-edit", "main"]);
        (target, git(&self.dir, &["rev-parse", "HEAD"]))
    }

    fn now(&self, target: &str, head: &str) -> PrChange {
        pr_change(&self.dir, target, head, Some(&self.old)).expect("readable")
    }
}

fn range(line: u32) -> Anchor {
    Anchor::Range {
        start: line,
        end: line,
    }
}

/// The two halves of `patch_differs`.
fn verdict(old: &Change, now: &PrChange) -> (bool, bool) {
    let at: Vec<Carried> = now
        .change
        .anchors
        .iter()
        .map(|a| Carried::Mapped(a.anchor))
        .collect();
    (old.patch == now.change.patch, now.carried == at)
}

#[test]
fn st208_a_change_is_its_merge_base_its_patch_and_its_anchors() {
    let p = pr("read");
    assert_eq!(p.old.merge_base, p.base);
    let said = "diff --git a/a.txt b/a.txt\n--- a/a.txt\n+++ b/a.txt\n@@\n-line 42\n+forty-two\n";
    assert_eq!(p.old.patch, hex(&Sha256::digest(said)));
    let at: Vec<_> = p
        .old
        .anchors
        .iter()
        .map(|a| (a.path.as_str(), a.anchor))
        .collect();
    assert_eq!(at, [("a.txt", range(42))]);
    // from the merge base, not from the tip of the target
    git(&p.dir, &["switch", "-q", "main"]);
    put(&p.dir, "other.txt", "x\n");
    let target = commit(&p.dir);
    assert_eq!(read_change(&p.dir, &target, &p.head), Ok(p.old.clone()));
    // nothing changed
    let none = read_change(&p.dir, &p.base, &p.base).unwrap();
    assert_eq!((none.patch.as_str(), none.anchors.len()), (EMPTY, 0));
}

#[test]
fn st208_unreadable_is_an_error() {
    let p = pr("unreadable");
    let gone = "1".repeat(40);
    for (target, head) in [
        (p.base.as_str(), gone.as_str()),
        (gone.as_str(), p.head.as_str()),
        ("main", p.head.as_str()),
        (p.base.as_str(), "pr"),
        (p.base.as_str(), &p.head[..12]),
        ("--output=x", p.head.as_str()),
    ] {
        assert!(
            read_change(&p.dir, target, head).is_err(),
            "{target} {head}"
        );
    }
    git(&p.dir, &["switch", "-q", "--orphan", "alone"]);
    let alone = commit(&p.dir);
    assert!(read_change(&p.dir, &p.base, &alone).is_err(), "no ancestor");
    std::fs::create_dir_all(p.dir.join(".git/info")).unwrap();
    put(&p.dir, ".git/info/attributes", "* -diff\n");
    assert!(read_change(&p.dir, &p.base, &p.head).is_err(), "attributes");
    assert!(pr_change(&p.dir, &p.base, &p.head, Some(&p.old)).is_err());
}

#[test]
fn st208_a_main_that_moves_elsewhere_keeps_the_change() {
    // three lines away, then lines inserted above: the change sits lower
    let p = pr("shift");
    let (target, head) = p.main_moves(|d| {
        put(d, "a.txt", format!("top\ntop\n{}", text(&[(46, "main")])));
    });
    let now = p.now(&target, &head);
    assert_eq!(now.head, head);
    assert_eq!(now.change.merge_base, target);
    assert_eq!(now.change.anchors[0].anchor, range(44));
    assert_eq!(verdict(&p.old, &now), (true, true));
    // not merged into the PR yet: same merge base, same anchors
    let before = p.now(&target, &p.head);
    assert_eq!(before.carried, [Carried::Mapped(range(42))]);
    assert_eq!(verdict(&p.old, &before), (true, true));
    // no validated change to carry
    let first = pr_change(&p.dir, &target, &head, None).unwrap();
    assert_eq!((first.change, first.carried), (now.change, vec![]));
}

#[test]
fn st208_the_same_edit_on_another_line_is_seen() {
    let dir = repo("moved");
    let same = [(42, "same"), (46, "same")];
    put(&dir, "a.txt", text(&same));
    let base = commit(&dir);
    put(&dir, "a.txt", text(&[(42, "new"), (46, "same")]));
    let one = commit(&dir);
    git(&dir, &["reset", "-q", "--hard", &base]);
    put(&dir, "a.txt", text(&[(42, "same"), (46, "new")]));
    let two = commit(&dir);
    let old = read_change(&dir, &base, &one).unwrap();
    let now = pr_change(&dir, &base, &two, Some(&old)).unwrap();
    assert_eq!(verdict(&old, &now), (true, false));
}

#[test]
fn st208_a_file_renamed_by_main_is_not_followed_and_a_copied_one_stays() {
    let rename = |d: &Path| {
        git(d, &["mv", "a.txt", "b.txt"]);
    };
    let p = pr("rename");
    let (target, head) = p.main_moves(rename);
    assert_eq!(p.now(&target, &head).carried, [Carried::Unmapped]);
    let p = pr("copy");
    let (target, head) = p.main_moves(|d| put(d, "b.txt", text(&[])));
    assert_eq!(verdict(&p.old, &p.now(&target, &head)), (true, true));
}

#[test]
fn st208_an_unreadable_base_move_carries_nothing() {
    let p = pr("carry");
    let anchors = [p.old.anchors.clone(), p.old.anchors.clone()].concat();
    let gone = "1".repeat(40);
    let got = carry_anchors(&p.dir, &p.base, &gone, &anchors);
    assert_eq!(got, [Carried::Unmapped, Carried::Unmapped]);
    // the same commit needs no diff
    let got = carry_anchors(&p.dir, &gone, &gone, &p.old.anchors);
    assert_eq!(got, [Carried::Mapped(range(42))]);
}

#[test]
fn st208_every_kind_of_change_moves_the_patch() {
    let d = repo("kinds");
    put(&d, "a.txt", "one\ntwo\n");
    put(&d, "bin", [0u8, 1, 2]);
    let base = commit(&d);
    let read = |what: &str, edit: &dyn Fn()| {
        git(&d, &["reset", "-q", "--hard", &base]);
        edit();
        let c = read_change(&d, &base, &commit(&d)).expect(what);
        (what.to_string(), c.patch)
    };
    let all = [
        read("nothing", &|| ()),
        read("text", &|| put(&d, "a.txt", "one\n2\n")),
        read("space", &|| put(&d, "a.txt", "one\ntwo \n")),
        read("crlf", &|| put(&d, "a.txt", "one\ntwo\r\n")),
        read("no newline", &|| put(&d, "a.txt", "one\ntwo")),
        read("latin-1 e", &|| put(&d, "a.txt", b"one\n\xe9\n")),
        read("latin-1 e grave", &|| put(&d, "a.txt", b"one\n\xe8\n")),
        read("mode", &|| {
            git(&d, &["update-index", "--chmod=+x", "a.txt"]);
            git(&d, &["commit", "-q", "-m", "mode"]);
            git(&d, &["reset", "-q", "--hard"]);
        }),
        read("empty file", &|| put(&d, "new", "")),
        read("binary", &|| put(&d, "bin", [0u8, 9])),
        read("another binary", &|| put(&d, "bin", [0u8, 8])),
        read("rename", &|| {
            git(&d, &["mv", "a.txt", "z.txt"]);
        }),
        read("deleted", &|| {
            std::fs::remove_file(d.join("a.txt")).unwrap()
        }),
    ];
    for (i, (a, x)) in all.iter().enumerate() {
        for (b, y) in &all[i + 1..] {
            assert_ne!(x, y, "{a} and {b}");
        }
    }
    let again = read("binary", &|| put(&d, "bin", [0u8, 9]));
    assert!(all.contains(&again), "same content, same patch");
}

#[test]
fn st208_a_merge_is_read_as_what_it_brought_in() {
    let p = pr("merged");
    let merge = |extra: bool| {
        git(&p.dir, &["switch", "-q", "main"]);
        git(&p.dir, &["reset", "-q", "--hard", &p.base]);
        put(&p.dir, "a.txt", format!("top\n{}", text(&[])));
        commit(&p.dir);
        git(&p.dir, &["merge", "-q", "--no-ff", "--no-commit", "pr"]);
        if extra {
            put(&p.dir, "extra.txt", "slipped in\n");
        }
        let merged = commit(&p.dir);
        put(&p.dir, "later.txt", "later\n");
        (merged, commit(&p.dir))
    };
    let (merged, target) = merge(false);
    for at in [&merged, &target] {
        let now = merged_change(&p.dir, at, &p.head, Some(&p.old)).expect("merged");
        assert_eq!(now.head, p.head);
        assert_eq!(now.change.anchors[0].anchor, range(43));
        assert_eq!(verdict(&p.old, &now), (true, true));
    }
    // a line added while merging is part of what came in
    let (_, target) = merge(true);
    let now = merged_change(&p.dir, &target, &p.head, Some(&p.old)).expect("merged");
    assert_eq!(verdict(&p.old, &now), (false, true));
}

#[test]
fn st208_a_squash_a_fast_forward_or_no_merge_cannot_be_read_as_one() {
    let p = pr("squash");
    let read = |target: &str| merged_change(&p.dir, target, &p.head, Some(&p.old));
    assert!(read(&p.base).is_err(), "not merged");
    assert!(read(&p.head).is_err(), "fast-forward");
    git(&p.dir, &["switch", "-q", "main"]);
    git(&p.dir, &["merge", "-q", "--squash", "pr"]);
    let squashed = commit(&p.dir);
    assert!(read(&squashed).is_err(), "squash");
    // the PR's head as first parent: `main` merged into it, not the reverse
    git(&p.dir, &["switch", "-q", "pr"]);
    git(&p.dir, &["merge", "-q", "-s", "ours", "--no-edit", "main"]);
    let reverse = git(&p.dir, &["rev-parse", "HEAD"]);
    assert!(read(&reverse).is_err(), "reverse");
}

// `release` took the same head first, with one more line, and `main` merged `release` after.
#[test]
fn st208_the_merge_read_is_the_one_made_on_the_target() {
    let p = pr("twice");
    let merge_pr = |on: &[&str], extra: bool| {
        git(&p.dir, &[&["switch", "-q"], on].concat());
        put(&p.dir, "own.txt", on.concat());
        commit(&p.dir);
        git(&p.dir, &["merge", "-q", "--no-ff", "--no-commit", "pr"]);
        if extra {
            put(&p.dir, "extra.txt", "slipped in\n");
        }
        commit(&p.dir)
    };
    let on_release = merge_pr(&["-c", "release", "main"], true);
    let on_main = merge_pr(&["main"], false);
    git(
        &p.dir,
        &["merge", "-q", "-X", "ours", "--no-edit", "release"],
    );
    let target = git(&p.dir, &["rev-parse", "HEAD"]);
    let read = |at: &str| merged_change(&p.dir, at, &p.head, Some(&p.old)).expect("merged");
    let first = |m: &str| git(&p.dir, &["rev-parse", &format!("{m}^1")]);
    assert_eq!(read(&target).change.merge_base, first(&on_main));
    assert_eq!(verdict(&p.old, &read(&target)), (true, true));
    assert_eq!(read(&on_release).change.merge_base, first(&on_release));
    assert_eq!(verdict(&p.old, &read(&on_release)), (false, true));
}

#[test]
fn st208_only_full_commit_ids_are_read() {
    let p = pr("ids");
    let short = &p.head[..12];
    for (target, head) in [("main", &*p.head), (&*p.base, short), (short, &*p.head)] {
        let e = merged_change(&p.dir, target, head, None).unwrap_err();
        assert!(e.contains("not a full commit id"), "{target} {head}: {e}");
        assert_eq!(read_change(&p.dir, target, head).unwrap_err(), e);
    }
}

#[test]
fn st208_one_anchor_that_cannot_be_carried_leaves_the_others() {
    let p = pr("one-bad");
    let (target, _) = p.main_moves(|d| put(d, "a.txt", format!("top\n{}", text(&[]))));
    let good = p.old.anchors[0].clone();
    let mut bad = good.clone();
    bad.anchor = Anchor::Range { start: 5, end: 0 };
    let got = carry_anchors(&p.dir, &p.base, &target, &[bad, good]);
    assert_eq!(got, [Carried::Unmapped, Carried::Mapped(range(43))]);
}
