//! ST-218: the guard `Tmp` of the CLI tests and the detector `scripts/check-tmp-guard.sh`.
mod support;

use std::collections::HashSet;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::process::Command;

use support::*;

const ROOT: &str = env!("CARGO_TARGET_TMPDIR");

fn names_with(prefix: &str) -> Vec<String> {
    fs::read_dir(ROOT)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.starts_with(prefix))
        .collect()
}

fn pid() -> u32 {
    std::process::id()
}

/// Removes its paths when dropped, so a failed assertion leaves nothing behind.
struct Sweep(Vec<PathBuf>);

impl Drop for Sweep {
    fn drop(&mut self) {
        for p in &self.0 {
            let _ = fs::remove_dir_all(p);
        }
    }
}

#[test]
fn the_guard_derefs_to_a_path_and_prints_its_name() {
    let t = tmp_guard("st218deref");
    fn is_dir(p: &Path) -> bool {
        p.is_dir()
    }
    fn is_dir_as_ref(p: impl AsRef<Path>) -> bool {
        p.as_ref().is_dir()
    }
    assert!(is_dir(&t));
    assert!(is_dir_as_ref(&t));
    let child = t.join("a");
    assert_eq!(child.parent().unwrap(), &*t);
    assert_eq!(
        t.display().to_string(),
        t.to_path_buf().display().to_string()
    );
    assert!(format!("{t:?}").contains("anvil-st03-st218deref-"), "{t:?}");
}

#[test]
fn a_guard_lies_under_cargo_target_tmpdir() {
    let t = tmp_guard("st218root");
    assert_eq!(t.parent().unwrap(), Path::new(ROOT));
    let name = t.file_name().unwrap().to_str().unwrap();
    assert!(
        name.starts_with(&format!("anvil-st03-st218root-{}-", pid())),
        "{name}"
    );
    assert!(t.is_dir());
}

#[test]
fn removes_the_tree() {
    let t = tmp_guard("st218tree");
    let p = t.to_path_buf();
    fs::create_dir_all(p.join("a/b/c")).unwrap();
    fs::write(p.join("a/b/c/f.txt"), "x").unwrap();
    let ro = p.join("a/ro.txt");
    fs::write(&ro, "r").unwrap();
    fs::set_permissions(&ro, fs::Permissions::from_mode(0o444)).unwrap();
    let objects = p.join(".git/objects/ab");
    fs::create_dir_all(&objects).unwrap();
    for i in 0..5 {
        let o = objects.join(format!("obj{i}"));
        fs::write(&o, "o").unwrap();
        fs::set_permissions(&o, fs::Permissions::from_mode(0o444)).unwrap();
    }
    assert!(p.join("a/b/c/f.txt").exists());
    drop(t);
    assert!(!p.exists(), "{p:?} is still there");
}

#[test]
fn removes_after_panic() {
    let mut p = PathBuf::new();
    let r = catch_unwind(AssertUnwindSafe(|| {
        let t = tmp_guard("st218panic");
        p = t.to_path_buf();
        fs::write(t.join("f"), "x").unwrap();
        panic!("boom");
    }));
    assert!(r.is_err());
    assert!(p.starts_with(ROOT), "{p:?}");
    assert!(!p.exists(), "{p:?} survived the panic");
}

#[test]
fn does_not_follow_symlinks() {
    let outside = tmp_guard("st218out");
    fs::write(outside.join("keep.txt"), "k").unwrap();
    let t = tmp_guard("st218link");
    symlink(&*outside, t.join("dirlink")).unwrap();
    symlink(outside.join("keep.txt"), t.join("filelink")).unwrap();
    let p = t.to_path_buf();
    drop(t);
    assert!(!p.exists(), "{p:?} is still there");
    assert_eq!(fs::read_to_string(outside.join("keep.txt")).unwrap(), "k");
    assert!(outside.is_dir());
}

fn counter_of(p: &Path) -> usize {
    p.file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .rsplit('-')
        .next()
        .unwrap()
        .parse()
        .unwrap()
}

#[test]
fn never_deletes_a_preexisting_directory() {
    let probe = tmp_guard("st218win");
    let n = counter_of(&probe);
    drop(probe);
    let window: Vec<PathBuf> = (n + 1..=n + 256)
        .map(|i| Path::new(ROOT).join(format!("anvil-st03-st218win-{}-{i}", pid())))
        .collect();
    let _sweep = Sweep(window.clone());
    for w in &window {
        fs::create_dir(w).unwrap();
        fs::write(w.join("keep"), "k").unwrap();
    }
    let t = tmp_guard("st218win");
    let p = t.to_path_buf();
    assert!(!window.contains(&p), "{p:?} is a pre-existing directory");
    assert!(p.is_dir());
    drop(t);
    for w in &window {
        assert_eq!(fs::read_to_string(w.join("keep")).unwrap(), "k", "{w:?}");
    }
}

fn twenty() -> Vec<Tmp> {
    (0..20).map(|_| tmp_guard("st218par")).collect()
}

#[test]
fn names_are_unique_across_threads() {
    let handles: Vec<_> = (0..8).map(|_| std::thread::spawn(twenty)).collect();
    let guards: Vec<Tmp> = handles
        .into_iter()
        .flat_map(|h| h.join().unwrap())
        .collect();
    let paths: Vec<PathBuf> = guards.iter().map(|g| g.to_path_buf()).collect();
    assert_eq!(paths.iter().collect::<HashSet<_>>().len(), 160);
    assert!(paths.iter().all(|p| p.is_dir()));
    drop(guards);
    assert_eq!(paths.iter().filter(|p| p.exists()).count(), 0);
}

#[test]
fn drop_after_manual_removal_does_not_panic() {
    let t = tmp_guard("st218gone");
    fs::remove_dir_all(&*t).unwrap();
    assert!(!t.exists());
    drop(t);
}

#[test]
fn drop_with_an_undeletable_entry_does_not_panic() {
    let t = tmp_guard("st218stuck");
    let p = t.to_path_buf();
    let sub = p.join("sub");
    fs::create_dir(&sub).unwrap();
    fs::write(sub.join("f"), "x").unwrap();
    fs::set_permissions(&sub, fs::Permissions::from_mode(0o555)).unwrap();
    drop(t);
    fs::set_permissions(&sub, fs::Permissions::from_mode(0o755)).ok();
    let _ = fs::remove_dir_all(&p);
}

#[test]
fn a_scope_leaves_no_directory_behind() {
    let prefix = format!("anvil-st03-st218run-{}-", pid());
    assert_eq!(names_with(&prefix).len(), 0);
    {
        let mut live = Vec::new();
        for i in 0..30 {
            let t = tmp_guard("st218run");
            if i % 3 == 0 {
                fs::write(t.join("f"), "x").unwrap();
            }
            live.push(t);
        }
        let r = catch_unwind(AssertUnwindSafe(|| {
            let g = tmp_guard("st218run");
            assert!(g.is_dir());
            panic!("boom");
        }));
        assert!(r.is_err());
        assert_eq!(names_with(&prefix).len(), 30);
    }
    assert_eq!(names_with(&prefix).len(), 0);
}

#[test]
fn a_sibling_with_the_same_prefix_survives() {
    let sibling = Path::new(ROOT).join(format!("anvil-st03-st218sib-{}-keep", pid()));
    let _sweep = Sweep(vec![sibling.clone()]);
    fs::create_dir(&sibling).unwrap();
    fs::write(sibling.join("f"), "k").unwrap();
    let t = tmp_guard("st218sib");
    drop(t);
    assert_eq!(fs::read_to_string(sibling.join("f")).unwrap(), "k");
}

#[test]
fn the_outside_guard_has_no_repository_ancestor_and_is_removed_on_drop() {
    let t = outside_repo_in(std::env::temp_dir(), "st218out2");
    let p = t.to_path_buf();
    assert!(p.starts_with(std::env::temp_dir()), "{p:?}");
    assert!(
        !p.ancestors().skip(1).any(|a| a.join(".git").exists()),
        "{p:?}"
    );
    drop(t);
    assert!(!p.exists(), "{p:?} is still there");
}

#[test]
fn the_outside_check_fires_inside_a_repository() {
    let fixture = tmp_guard("st218repo");
    fs::create_dir(fixture.join(".git")).unwrap();
    let r = catch_unwind(AssertUnwindSafe(|| {
        outside_repo_in(fixture.to_path_buf(), "st218in")
    }));
    let err = r.expect_err("a directory under a .git must be refused");
    let msg = err.downcast_ref::<String>().cloned().unwrap_or_default();
    assert!(msg.contains("is inside a repository"), "{msg:?}");
    let left: Vec<_> = fs::read_dir(&*fixture)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.starts_with("anvil-st03-st218in-"))
        .collect();
    assert_eq!(left, Vec::<String>::new());
}

#[test]
fn the_exclusion_list_names_the_two_tests() {
    let list = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/tmp-outside-repo.txt");
    let text = fs::read_to_string(list).unwrap();
    let keys: Vec<&str> = text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| l.split_whitespace().next().unwrap())
        .collect();
    assert_eq!(
        keys,
        [
            "diff.rs::a8_module_off_outside_repository_and_subdirectory",
            "agents_exec.rs::a_copy_git_cannot_read_decides_nothing"
        ]
    );
}

fn detector(dir: &Path, args: &[&str]) -> (i32, Vec<String>, Vec<String>) {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/check-tmp-guard.sh");
    let out = Command::new("bash")
        .arg(script)
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let heads = lines
        .iter()
        .map(|l| l.splitn(3, ": ").take(2).collect::<Vec<_>>().join(": "))
        .collect();
    (out.status.code().unwrap(), heads, lines)
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/tmp-guard")
}

#[test]
fn the_detector_flags_every_category_with_its_line() {
    let (code, heads, lines) = detector(&fixtures(), &["--list", "list.txt", "."]);
    assert_eq!(
        heads,
        [
            "./allowed.rs:2: chained",
            "./chained.rs:2: chained",
            "./chained.rs:7: chained",
            "./discarded.rs:2: discarded",
            "./discarded.rs:6: discarded",
            "./moved.rs:7: moved",
            "./moved.rs:12: moved",
            "./outside.rs:12: outside-unlisted",
            "./outside.rs:16: outside-missing",
            "./returned.rs:2: returned",
        ]
    );
    assert_eq!(code, 1);
    assert!(
        lines[1].ends_with("tmp_guard(\"a\").join(\"anvil.db\");"),
        "{}",
        lines[1]
    );
}

#[test]
fn the_allow_list_silences_only_its_function() {
    let (code, heads, _) = detector(
        &fixtures(),
        &["--list", "list.txt", "--allow", "allow.txt", "."],
    );
    assert_eq!(heads.len(), 9, "{heads:?}");
    assert!(
        heads.iter().all(|h| !h.starts_with("./allowed.rs")),
        "{heads:?}"
    );
    assert_eq!(code, 1);
}

#[test]
fn the_detector_is_silent_on_clean_code_and_skips_fixtures_dirs() {
    let dir = tmp_guard("st218det");
    fs::copy(fixtures().join("clean.rs"), dir.join("clean.rs")).unwrap();
    fs::create_dir(dir.join("fixtures")).unwrap();
    fs::copy(
        fixtures().join("chained.rs"),
        dir.join("fixtures/chained.rs"),
    )
    .unwrap();
    let (code, heads, _) = detector(&dir, &["."]);
    assert_eq!(heads, Vec::<String>::new());
    assert_eq!(code, 0);
}
