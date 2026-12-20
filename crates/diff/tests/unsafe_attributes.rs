//! ST-206 T-19: `unsafe_attributes` refusal (RG-ST206-55). Red until `attributes_guard` lands.

mod eval_support;

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;

use anvil_diff::blocks::{SegError, attributes_guard, canon_diff};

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
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim_end().to_string()
}

fn repo(tag: &str) -> PathBuf {
    let d = eval_support::tmp(tag);
    git(&d, &["init", "-q", "-b", "main"]);
    fs::write(d.join("t.txt"), "a\n").unwrap();
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-q", "-m", "c"]);
    d
}

fn attrs(d: &Path) -> PathBuf {
    d.join(".git/info/attributes")
}

#[test]
fn st206_absent_and_empty_info_attributes_pass() {
    let d = repo("ua-ok");
    let _ = fs::remove_file(attrs(&d));
    assert_eq!(attributes_guard(&d), Ok(()));
    fs::create_dir_all(d.join(".git/info")).unwrap();
    fs::write(attrs(&d), "").unwrap();
    assert_eq!(attributes_guard(&d), Ok(()));
}

#[test]
fn st206_a_one_byte_info_attributes_is_refused_and_left_untouched() {
    let d = repo("ua-one");
    fs::create_dir_all(d.join(".git/info")).unwrap();
    fs::write(attrs(&d), "\n").unwrap();
    assert_eq!(attributes_guard(&d), Err(SegError::UnsafeAttributes));
    assert_eq!(fs::read(attrs(&d)).unwrap(), b"\n");
    let content = b"* -diff\n";
    fs::write(attrs(&d), content).unwrap();
    assert_eq!(attributes_guard(&d), Err(SegError::UnsafeAttributes));
    assert_eq!(
        fs::read(attrs(&d)).unwrap(),
        content,
        "the file was modified"
    );
}

#[test]
fn st206_an_unreadable_info_attributes_is_refused_not_treated_as_empty() {
    let d = repo("ua-perm");
    fs::create_dir_all(d.join(".git/info")).unwrap();
    fs::write(attrs(&d), "* -diff\n").unwrap();
    fs::set_permissions(attrs(&d), fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(attrs(&d)).is_ok() {
        eprintln!("skipped: running as a user that ignores file modes");
        return;
    }
    assert_eq!(attributes_guard(&d), Err(SegError::UnsafeAttributes));
}

#[test]
fn st206_a_dangling_symlink_is_refused() {
    let d = repo("ua-dangling");
    fs::create_dir_all(d.join(".git/info")).unwrap();
    symlink("/nonexistent/anvil-st206", attrs(&d)).unwrap();
    assert_eq!(attributes_guard(&d), Err(SegError::UnsafeAttributes));
}

#[test]
fn st206_the_common_git_dir_is_checked_from_a_linked_worktree() {
    let d = repo("ua-linked");
    let wt = eval_support::tmp("ua-linked-wt").join("wt");
    git(
        &d,
        &["worktree", "add", "-q", wt.to_str().unwrap(), "-b", "side"],
    );
    fs::create_dir_all(d.join(".git/info")).unwrap();
    fs::write(attrs(&d), "* -diff\n").unwrap();
    assert_eq!(attributes_guard(&wt), Err(SegError::UnsafeAttributes));
    fs::write(attrs(&d), "").unwrap();
    assert_eq!(attributes_guard(&wt), Ok(()));
}

#[test]
fn st206_canon_diff_refuses_before_running_git_diff() {
    let d = repo("ua-canon");
    let base = git(&d, &["rev-parse", "HEAD"]);
    fs::write(d.join("t.txt"), "b\n").unwrap();
    git(&d, &["commit", "-q", "-am", "c2"]);
    let head = git(&d, &["rev-parse", "HEAD"]);
    fs::create_dir_all(d.join(".git/info")).unwrap();
    fs::write(attrs(&d), "* -diff\n").unwrap();
    assert_eq!(
        canon_diff(&d, &base, &head),
        Err(SegError::UnsafeAttributes)
    );
}

// ---- RG-ST206-56: scripts/build-git-245.sh fails closed ---------------------------------------------

fn script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/build-git-245.sh")
}

/// Runs `sh <script> <args>`; `(success, stdout+stderr)`.
fn run_script(script: &Path, work: &Path, extra: &[&str], envs: &[(&str, &str)]) -> (bool, String) {
    let out = Command::new("sh")
        .arg(script)
        .args(extra)
        .arg(work)
        .envs(envs.iter().copied())
        .output()
        .unwrap();
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

fn entries(d: &Path) -> usize {
    fs::read_dir(d).map_or(0, Iterator::count)
}

/// A copy of the script with the pinned fingerprint replaced by `fpr` (the tests' throwaway key).
fn script_with(fpr: &str, tag: &str) -> PathBuf {
    let text = fs::read_to_string(script()).unwrap();
    let line = text
        .lines()
        .find(|l| l.starts_with("PINNED_FINGERPRINT="))
        .expect("the script has a PINNED_FINGERPRINT= line");
    let p = eval_support::tmp(tag).join("build-git-245.sh");
    fs::write(
        &p,
        text.replace(line, &format!("PINNED_FINGERPRINT=\"{fpr}\"")),
    )
    .unwrap();
    p
}

#[test]
fn st206_build_script_fails_closed_when_the_pinned_fingerprint_is_empty() {
    let text = fs::read_to_string(script()).unwrap();
    // The repository ships the constant empty until the pilot pins it (RG-56): this test guards the empty path.
    let empty = text.lines().any(|l| l == "PINNED_FINGERPRINT=\"\"");
    let probe = if empty {
        script()
    } else {
        script_with("", "bs-empty")
    };
    let work = eval_support::tmp("bs-empty-work");
    let (ok, out) = run_script(
        &probe,
        &work,
        &[],
        &[("ANVIL_GIT245_BASE_URL", "file:///nonexistent/anvil")],
    );
    assert!(!ok, "{out}");
    assert!(out.to_lowercase().contains("fingerprint"), "{out}");
    assert_eq!(
        entries(&work),
        0,
        "something was written before the refusal"
    );
}

#[test]
fn st206_build_script_refuses_without_gpg() {
    let work = eval_support::tmp("bs-nogpg-work");
    let fpr = "A".repeat(40);
    let (ok, out) = run_script(
        &script_with(&fpr, "bs-nogpg"),
        &work,
        &[],
        &[
            ("ANVIL_GIT245_GPG", "/nonexistent/gpg"),
            ("ANVIL_GIT245_BASE_URL", "file:///nonexistent/anvil"),
        ],
    );
    assert!(!ok && out.to_lowercase().contains("gpg"), "{out}");
    assert_eq!(entries(&work), 0);
}

// A fake `gpg` stands in where the real one is absent: its "signature" file is `<sha256 of the signed file>\n<primary
// fingerprint>\n`; it reports a signing SUBKEY in field 3 of VALIDSIG and the primary in the last field, like gpg.
const SUBKEY: &str = "1843AEC22DD56B75E5543FEF86B76D5D833262C4";
const FAKE_GPG: &str = r#"#!/bin/sh
case "$*" in *--import*|*--recv-keys*) exit 0 ;; esac
[ "${FAKE_GPG_SILENT:-}" = 1 ] && exit 0
for a in "$@"; do before=$last; last=$a; done
want=$(sed -n 1p "$before"); primary=$(sed -n 2p "$before")
got=$(shasum -a 256 "$last" | cut -d' ' -f1)
if [ "$want" != "$got" ]; then echo "[GNUPG:] BADSIG 0000000000000000 fake"; exit 1; fi
[ "${FAKE_GPG_NOGOOD:-}" = 1 ] || echo "[GNUPG:] GOODSIG 0000000000000000 fake"
[ -n "${FAKE_GPG_EXTRA:-}" ] && echo "[GNUPG:] $FAKE_GPG_EXTRA 0000000000000000 fake"
echo "[GNUPG:] VALIDSIG __SUBKEY__ 2024-04-29 1714000000 0 4 0 22 10 00 $primary"
"#;

fn sha_of(b: &[u8]) -> String {
    let mut c = Command::new("shasum")
        .args(["-a", "256"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut c.stdin.take().unwrap(), b).unwrap();
    let o = c.wait_with_output().unwrap();
    String::from_utf8_lossy(&o.stdout)
        .split_whitespace()
        .next()
        .unwrap()
        .to_string()
}

fn xz(b: &[u8]) -> Vec<u8> {
    let mut c = Command::new("xz")
        .arg("-c")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("xz is needed by the script and by these tests");
    std::io::Write::write_all(&mut c.stdin.take().unwrap(), b).unwrap();
    c.wait_with_output().unwrap().stdout
}

/// Serve dir with `git-2.45.0.tar.xz` and `git-2.45.0.tar.sign`; the fake signature covers `signed` and names `primary`.
fn fixture(tag: &str, signed: &[u8], primary: &str) -> (PathBuf, PathBuf) {
    let tar = b"pretend this is an uncompressed tar".to_vec();
    let dir = eval_support::tmp(&format!("{tag}-serve"));
    fs::write(dir.join("git-2.45.0.tar.xz"), xz(&tar)).unwrap();
    let signed = if signed.is_empty() { &tar[..] } else { signed };
    fs::write(
        dir.join("git-2.45.0.tar.sign"),
        format!("{}\n{primary}\n", sha_of(signed)),
    )
    .unwrap();
    let gpg = eval_support::tmp(&format!("{tag}-bin")).join("gpg");
    fs::write(&gpg, FAKE_GPG.replace("__SUBKEY__", SUBKEY)).unwrap();
    fs::set_permissions(&gpg, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(dir.join("key.asc"), "not a key; the fake gpg ignores it").unwrap();
    (dir, gpg)
}

fn verify(
    tag: &str,
    serve: &Path,
    gpg: &Path,
    pinned: &str,
    envs: &[(&str, &str)],
) -> (bool, String, PathBuf) {
    let work = eval_support::tmp(&format!("{tag}-work"));
    let url = format!("file://{}", serve.display());
    let key = serve.join("key.asc");
    let mut all = vec![
        ("ANVIL_GIT245_BASE_URL", url.as_str()),
        ("ANVIL_GIT245_GPG", gpg.to_str().unwrap()),
        ("ANVIL_GIT245_KEYFILE", key.to_str().unwrap()),
    ];
    all.extend_from_slice(envs);
    let (ok, out) = run_script(&script_with(pinned, tag), &work, &["--verify-only"], &all);
    (ok, out, work)
}

fn nothing_extracted(work: &Path) {
    assert!(
        !work.join("src").exists() && !work.join("install").exists(),
        "extraction or build started"
    );
}

const PRIMARY: &str = "96E07AF25771955980DAD10020D04E5A713660A7";

#[test]
fn st206_build_script_accepts_a_maintainer_signature_on_the_uncompressed_tar() {
    let (serve, gpg) = fixture("bs-good", b"", PRIMARY);
    let (ok, out, work) = verify("bs-good", &serve, &gpg, PRIMARY, &[]);
    assert!(ok, "{out}");
    assert!(out.contains(PRIMARY), "{out}");
    assert!(
        out.contains(&sha_of(b"pretend this is an uncompressed tar")),
        "{out}"
    );
    nothing_extracted(&work);
}

#[test]
fn st206_build_script_refuses_a_valid_signature_by_another_primary_key() {
    let other = "B8868C80BA62A1FFFAF5FDA9632D3A06589DA6B1";
    let (serve, gpg) = fixture("bs-foreign", b"", other);
    let (ok, out, work) = verify("bs-foreign", &serve, &gpg, PRIMARY, &[]);
    assert!(!ok, "{out}");
    nothing_extracted(&work);
}

#[test]
fn st206_build_script_matches_the_primary_fingerprint_not_the_signing_subkey() {
    // The signature is by a SUBKEY equal to the pinned value but under a different primary: refused.
    let (serve, gpg) = fixture("bs-subkey", b"", "B8868C80BA62A1FFFAF5FDA9632D3A06589DA6B1");
    let (ok, out, work) = verify("bs-subkey", &serve, &gpg, SUBKEY, &[]);
    assert!(!ok, "{out}");
    nothing_extracted(&work);
}

#[test]
fn st206_build_script_verifies_the_tar_not_the_compressed_archive() {
    // A signature over the .xz bytes is not the maintainer's signature of the .tar.
    let tar = b"pretend this is an uncompressed tar".to_vec();
    let (serve, gpg) = fixture("bs-xzsig", &xz(&tar), PRIMARY);
    let (ok, out, work) = verify("bs-xzsig", &serve, &gpg, PRIMARY, &[]);
    assert!(!ok, "{out}");
    nothing_extracted(&work);
}

#[test]
fn st206_build_script_refuses_a_corrupted_archive_and_a_broken_signature() {
    let (serve, gpg) = fixture("bs-corrupt", b"", PRIMARY);
    fs::write(serve.join("git-2.45.0.tar.xz"), xz(b"another tar entirely")).unwrap();
    let (ok, out, work) = verify("bs-corrupt", &serve, &gpg, PRIMARY, &[]);
    assert!(!ok, "{out}");
    nothing_extracted(&work);

    let (serve, gpg) = fixture("bs-undecodable", b"", PRIMARY);
    fs::write(serve.join("git-2.45.0.tar.xz"), b"not xz at all").unwrap();
    let (ok, out, work) = verify("bs-undecodable", &serve, &gpg, PRIMARY, &[]);
    assert!(!ok, "{out}");
    nothing_extracted(&work);

    let (serve, gpg) = fixture("bs-broken", b"", PRIMARY);
    let sig = serve.join("git-2.45.0.tar.sign");
    fs::write(&sig, format!("{}\n{PRIMARY}\n", "0".repeat(64))).unwrap();
    let (ok, out, work) = verify("bs-broken", &serve, &gpg, PRIMARY, &[]);
    assert!(!ok, "{out}");
    nothing_extracted(&work);
}

#[test]
fn st206_build_script_refuses_when_gpg_says_nothing_or_the_signature_is_missing() {
    let (serve, gpg) = fixture("bs-silent", b"", PRIMARY);
    let (ok, out, work) = verify(
        "bs-silent",
        &serve,
        &gpg,
        PRIMARY,
        &[("FAKE_GPG_SILENT", "1")],
    );
    assert!(
        !ok,
        "a gpg that exits 0 without VALIDSIG was accepted: {out}"
    );
    nothing_extracted(&work);

    let (serve, gpg) = fixture("bs-nosig", b"", PRIMARY);
    fs::remove_file(serve.join("git-2.45.0.tar.sign")).unwrap();
    let (ok, out, work) = verify("bs-nosig", &serve, &gpg, PRIMARY, &[]);
    assert!(!ok, "{out}");
    nothing_extracted(&work);
}

#[test]
fn st206_build_script_never_trusts_sha256sums() {
    // A signed-looking sha256sums.asc is on the server but the real signature is wrong: still refused.
    let (serve, gpg) = fixture("bs-sums", b"", PRIMARY);
    fs::write(serve.join("sha256sums.asc"), "anything").unwrap();
    fs::write(
        serve.join("git-2.45.0.tar.sign"),
        format!("{}\n{PRIMARY}\n", "1".repeat(64)),
    )
    .unwrap();
    let (ok, out, _) = verify("bs-sums", &serve, &gpg, PRIMARY, &[]);
    assert!(!ok, "{out}");
}

#[test]
fn st206_build_script_requires_goodsig_and_refuses_expired_or_revoked_keys() {
    for (tag, env) in [
        ("bs-nogood", ("FAKE_GPG_NOGOOD", "1")),
        ("bs-exp", ("FAKE_GPG_EXTRA", "EXPKEYSIG")),
        ("bs-rev", ("FAKE_GPG_EXTRA", "REVKEYSIG")),
        ("bs-expsig", ("FAKE_GPG_EXTRA", "EXPSIG")),
    ] {
        let (serve, gpg) = fixture(tag, b"", PRIMARY);
        let (ok, out, work) = verify(tag, &serve, &gpg, PRIMARY, &[env]);
        assert!(!ok, "{tag}: {out}");
        nothing_extracted(&work);
    }
}

#[test]
fn st206_a_fifo_info_attributes_is_refused() {
    let d = repo("ua-fifo");
    fs::create_dir_all(d.join(".git/info")).unwrap();
    assert!(
        Command::new("mkfifo")
            .arg(attrs(&d))
            .status()
            .unwrap()
            .success()
    );
    assert_eq!(attributes_guard(&d), Err(SegError::UnsafeAttributes));
}
