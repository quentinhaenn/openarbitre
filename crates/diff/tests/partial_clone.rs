//! ST-206 PR 2, row 10 (pilot option C, RG-49): a partial clone is refused with `partial_clone_unsupported`
//! at `repo.files`, `repo.file`, `diff.excerpt` (through `read_file`) and the comparison, each of the four
//! signals alone, before anything is read or fetched.

use std::ffi::OsString;
use std::fs;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use anvil_diff::blocks::{SegError, canon_diff, section_count};
use anvil_diff::checkout::is_promisor_name;
use anvil_diff::comparison::{Outcome, build};
use anvil_diff::reads::{ReadError, list_under, read_file};

fn tmp(tag: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!(
        "anvil-st206-pc-{}-{}-{tag}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p.canonicalize().unwrap()
}

fn git(dir: &Path, args: &[&str]) -> String {
    static HOME: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    let home = HOME.get_or_init(|| tmp("home"));
    let out = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "protocol.file.allow=always",
        ])
        .args(args)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("HOME", home)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim_end().to_string()
}

struct Fx {
    origin: PathBuf,
    base: String,
    head: String,
}

/// An origin with two commits changing `t.txt`, filters allowed.
fn origin(tag: &str) -> Fx {
    let d = tmp(tag);
    git(&d, &["init", "-q", "-b", "main"]);
    git(&d, &["config", "uploadpack.allowFilter", "true"]);
    git(&d, &["config", "uploadpack.allowAnySHA1InWant", "true"]);
    fs::write(d.join("t.txt"), "one\n").unwrap();
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-q", "-m", "a"]);
    let base = git(&d, &["rev-parse", "HEAD"]);
    fs::write(d.join("t.txt"), "two\n").unwrap();
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-q", "-m", "b"]);
    let head = git(&d, &["rev-parse", "HEAD"]);
    Fx {
        origin: d,
        base,
        head,
    }
}

fn url(f: &Fx) -> String {
    format!("file://{}", f.origin.display())
}

/// A complete (not partial) clone of the origin.
fn normal_clone(f: &Fx, tag: &str) -> PathBuf {
    let c = tmp(tag);
    git(&c, &["clone", "-q", &url(f), "."]);
    c
}

/// A real partial clone: no blob is local.
fn partial_clone(f: &Fx, tag: &str) -> PathBuf {
    let c = tmp(tag);
    git(
        &c,
        &[
            "clone",
            "-q",
            "--no-checkout",
            "--filter=blob:none",
            &url(f),
            ".",
        ],
    );
    c
}

/// Every entry point refuses with the one id.
fn assert_refused_everywhere(root: &Path, f: &Fx) {
    let refused = ReadError::PartialCloneUnsupported;
    assert_eq!(refused.id(), "partial_clone_unsupported");
    assert_eq!(list_under(root, &f.head, "").unwrap_err(), refused);
    assert_eq!(read_file(root, &f.head, "t.txt").unwrap_err(), refused);
    let seg = SegError::PartialCloneUnsupported;
    assert_eq!(seg.id(), "partial_clone_unsupported");
    assert_eq!(canon_diff(root, &f.base, &f.head).unwrap_err(), seg);
    assert_eq!(section_count(root, &f.base, &f.head).unwrap_err(), seg);
    assert_eq!(build(root, &f.base, &f.head, &[]).unwrap_err(), seg);
}

/// Every entry point answers.
fn assert_served_everywhere(root: &Path, f: &Fx) {
    assert_eq!(list_under(root, &f.head, "").unwrap().files, ["t.txt"]);
    assert_eq!(read_file(root, &f.head, "t.txt").unwrap().size, 4);
    assert!(canon_diff(root, &f.base, &f.head).is_ok());
    assert!(matches!(
        build(root, &f.base, &f.head, &[]),
        Ok(Outcome::Built(_))
    ));
}

#[test]
fn st206_a_normal_clone_is_served() {
    let f = origin("n-origin");
    assert_served_everywhere(&normal_clone(&f, "n-clone"), &f);
}

#[test]
fn st206_a_linked_worktree_of_a_normal_clone_is_served() {
    let f = origin("w-origin");
    let c = normal_clone(&f, "w-clone");
    let w = tmp("w-tree").join("wt");
    git(
        &c,
        &["worktree", "add", "-q", "-b", "w", w.to_str().unwrap()],
    );
    assert_served_everywhere(&w, &f);
}

#[test]
fn st206_signal_a_extensions_partial_clone_alone_refuses() {
    let f = origin("a-origin");
    let c = normal_clone(&f, "a-clone");
    git(&c, &["config", "extensions.partialClone", "origin"]);
    assert_refused_everywhere(&c, &f);
}

#[test]
fn st206_signal_b_a_remote_promisor_true_alone_refuses() {
    let f = origin("b-origin");
    let c = normal_clone(&f, "b-clone");
    git(&c, &["config", "remote.origin.promisor", "true"]);
    assert_refused_everywhere(&c, &f);
}

#[test]
fn st206_signal_c_a_remote_partial_clone_filter_alone_refuses() {
    let f = origin("c-origin");
    let c = normal_clone(&f, "c-clone");
    git(
        &c,
        &["config", "remote.origin.partialclonefilter", "blob:none"],
    );
    assert_refused_everywhere(&c, &f);
}

#[test]
fn st206_signal_d_a_promisor_pack_file_alone_refuses() {
    let f = origin("d-origin");
    let c = normal_clone(&f, "d-clone");
    fs::write(c.join(".git/objects/pack/pack-abc.promisor"), "").unwrap();
    assert_refused_everywhere(&c, &f);
}

#[test]
fn st206_signal_d_a_near_miss_name_is_not_a_signal() {
    let f = origin("d2-origin");
    let c = normal_clone(&f, "d2-clone");
    let pack = c.join(".git/objects/pack");
    for near in [
        "pack-x.promisor.bak",
        "pack-x.promisors",
        "promiso",
        "x.promiso",
    ] {
        fs::write(pack.join(near), "").unwrap();
    }
    assert_served_everywhere(&c, &f);
}

/// The disk may refuse a non-UTF-8 name (APFS does), so the raw-byte match is tested on the name itself.
#[test]
fn st206_a_promisor_name_is_matched_on_raw_bytes() {
    let raw = |b: &[u8]| OsString::from_vec(b.to_vec());
    assert!(is_promisor_name(&raw(b"pack-\xff.promisor")));
    assert!(is_promisor_name(&raw(b"pack-a.promisor")));
    assert!(is_promisor_name(&raw(b".promisor")));
    assert!(!is_promisor_name(&raw(b"pack-\xff.promisor.bak")));
    assert!(!is_promisor_name(&raw(b"pack-a.promisors")));
}

#[test]
fn st206_signal_d_is_read_from_the_common_dir_of_a_linked_worktree() {
    let f = origin("d3-origin");
    let c = normal_clone(&f, "d3-clone");
    let w = tmp("d3-tree").join("wt");
    git(
        &c,
        &["worktree", "add", "-q", "-b", "w", w.to_str().unwrap()],
    );
    fs::write(c.join(".git/objects/pack/pack-abc.promisor"), "").unwrap();
    assert_refused_everywhere(&w, &f);
}

#[test]
fn st206_a_promisor_false_and_no_filter_is_not_a_signal() {
    let f = origin("f-origin");
    let c = normal_clone(&f, "f-clone");
    git(&c, &["config", "remote.origin.promisor", "false"]);
    assert_served_everywhere(&c, &f);
}

#[test]
fn st206_the_signals_are_read_from_a_second_remote_too() {
    let f = origin("r-origin");
    let c = normal_clone(&f, "r-clone");
    git(&c, &["config", "remote.up.stream.promisor", "true"]);
    assert_refused_everywhere(&c, &f);
}

fn counts(dir: &Path) -> String {
    git(dir, &["count-objects", "-v"])
}

#[test]
fn st206_a_real_partial_clone_is_refused_and_nothing_is_fetched() {
    let f = origin("p-origin");
    let c = partial_clone(&f, "p-clone");
    let (o, k) = (counts(&f.origin), counts(&c));
    assert_refused_everywhere(&c, &f);
    assert_eq!((counts(&f.origin), counts(&c)), (o, k), "a fetch ran");
}

#[test]
fn st206_a_partial_clone_with_every_blob_local_is_still_refused() {
    let f = origin("l-origin");
    let c = tmp("l-clone");
    // the default checkout fetches the blobs of HEAD: both reads are local afterwards
    git(&c, &["clone", "-q", "--filter=blob:none", &url(&f), "."]);
    assert_eq!(
        read_file(&c, &f.head, "t.txt").unwrap_err(),
        ReadError::PartialCloneUnsupported
    );
}

#[test]
fn st206_a_linked_worktree_of_a_partial_clone_is_refused() {
    let f = origin("lw-origin");
    let c = partial_clone(&f, "lw-clone");
    let w = tmp("lw-tree").join("wt");
    git(
        &c,
        &[
            "worktree",
            "add",
            "-q",
            "--no-checkout",
            "-b",
            "w",
            w.to_str().unwrap(),
        ],
    );
    assert_refused_everywhere(&w, &f);
}

#[test]
fn st206_a_malformed_revision_is_invalid_rev_before_the_partial_clone_guard() {
    let f = origin("o-origin");
    let c = partial_clone(&f, "o-clone");
    assert_eq!(
        read_file(&c, "HEAD", "t.txt").unwrap_err(),
        ReadError::InvalidRev
    );
    assert_eq!(
        list_under(&c, "main", "").unwrap_err(),
        ReadError::InvalidRev
    );
    assert_eq!(
        build(&c, "main", &f.head, &[]).unwrap_err(),
        SegError::InvalidRev
    );
}

#[test]
fn st206_a_malformed_path_is_path_absent_before_the_guard() {
    let f = origin("q-origin");
    let c = partial_clone(&f, "q-clone");
    assert_eq!(
        read_file(&c, &f.head, "../x").unwrap_err(),
        ReadError::PathAbsent
    );
}

#[test]
fn st206_a_bare_promisor_key_is_true() {
    let f = origin("bk-origin");
    let c = normal_clone(&f, "bk-clone");
    fs::OpenOptions::new()
        .append(true)
        .open(c.join(".git/config"))
        .and_then(|mut h| std::io::Write::write_all(&mut h, b"[remote \"bare\"]\n\tpromisor\n"))
        .unwrap();
    assert_refused_everywhere(&c, &f);
}

#[test]
fn st206_a_mixed_case_variable_name_is_a_signal() {
    let f = origin("mc-origin");
    let c = normal_clone(&f, "mc-clone");
    git(
        &c,
        &["config", "remote.origin.PartialCloneFilter", "blob:none"],
    );
    assert_refused_everywhere(&c, &f);
}

#[test]
fn st206_a_signal_in_an_included_config_file_refuses() {
    let f = origin("in-origin");
    let c = normal_clone(&f, "in-clone");
    let inc = tmp("in-inc").join("extra.cfg");
    fs::write(&inc, "[extensions]\n\tpartialClone = origin\n").unwrap();
    git(&c, &["config", "include.path", inc.to_str().unwrap()]);
    assert_refused_everywhere(&c, &f);
}

#[test]
fn st206_a_signal_in_the_worktree_config_refuses() {
    let f = origin("wc-origin");
    let c = normal_clone(&f, "wc-clone");
    git(&c, &["config", "extensions.worktreeConfig", "true"]);
    git(
        &c,
        &["config", "--worktree", "remote.origin.promisor", "true"],
    );
    assert_refused_everywhere(&c, &f);
}

#[test]
fn st206_section_count_counts_the_one_changed_file() {
    let f = origin("sc-origin");
    let c = normal_clone(&f, "sc-clone");
    assert_eq!(section_count(&c, &f.base, &f.head).unwrap(), 1);
}

/// Child half of the stdin test: runs only when the parent sets the variable.
#[test]
fn st206_stdin_child() {
    if std::env::var_os("ST206_STDIN_CHILD").is_none() {
        return;
    }
    let f = origin("si-origin");
    let c = normal_clone(&f, "si-clone");
    git(&c, &["config", "include.path", "/dev/stdin"]);
    assert_eq!(list_under(&c, &f.head, "").unwrap().files, ["t.txt"]);
}

/// A repository whose config includes `/dev/stdin` must not make a read wait on the caller's stdin.
#[test]
fn st206_the_reads_never_inherit_the_callers_stdin() {
    use std::process::Stdio;
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["st206_stdin_child", "--exact", "--nocapture"])
        .env("ST206_STDIN_CHILD", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let held_open = child.stdin.take();
    let t = std::time::Instant::now();
    let status = loop {
        if let Some(s) = child.try_wait().unwrap() {
            break Some(s);
        }
        if t.elapsed() > std::time::Duration::from_secs(20) {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    drop(held_open);
    assert!(
        status.is_some_and(|s| s.success()),
        "the read waited on stdin"
    );
}

#[test]
fn st206_build_refuses_a_partial_clone_before_unsafe_attributes_and_before_any_git_read() {
    let f = origin("ob-origin");
    let c = normal_clone(&f, "ob-clone");
    git(&c, &["config", "extensions.partialClone", "origin"]);
    fs::write(c.join(".git/info/attributes"), "* -diff\n").unwrap();
    let absent = "a".repeat(40);
    for base in [f.base.as_str(), absent.as_str()] {
        assert_eq!(
            build(&c, base, &f.head, &[]).unwrap_err(),
            SegError::PartialCloneUnsupported,
            "base {base}"
        );
    }
}

#[test]
fn st206_an_oversized_config_is_refused_not_buffered_and_not_list_too_large() {
    let f = origin("big-origin");
    let c = normal_clone(&f, "big-clone");
    let mut cfg = String::from("[big]\n");
    for i in 0..60_000 {
        cfg.push_str(&format!("\tk{i} = 0123456789\n"));
    }
    let mut h = fs::OpenOptions::new()
        .append(true)
        .open(c.join(".git/config"))
        .unwrap();
    std::io::Write::write_all(&mut h, cfg.as_bytes()).unwrap();
    let e = read_file(&c, &f.head, "t.txt").unwrap_err();
    assert!(
        matches!(e, ReadError::Git(ref m) if m.contains("config too large")),
        "{e:?}"
    );
}
