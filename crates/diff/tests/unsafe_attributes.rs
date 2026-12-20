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

fn has_gpg() -> bool {
    Command::new("gpg")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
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

/// Throwaway key, fake archive, clearsigned sums: returns `(key fingerprint, serve dir)`.
fn signed_fixture(tag: &str) -> (String, PathBuf) {
    let home = eval_support::tmp(&format!("{tag}-gnupg"));
    fs::set_permissions(&home, fs::Permissions::from_mode(0o700)).unwrap();
    let gpg = |args: &[&str], stdin: Option<&Path>| {
        let mut c = Command::new("gpg");
        c.env("GNUPGHOME", &home)
            .args([
                "--batch",
                "--yes",
                "--pinentry-mode",
                "loopback",
                "--passphrase",
                "",
            ])
            .args(args);
        if let Some(p) = stdin {
            c.stdin(fs::File::open(p).unwrap());
        }
        let o = c.output().unwrap();
        assert!(
            o.status.success(),
            "gpg {args:?}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        String::from_utf8_lossy(&o.stdout).into_owned()
    };
    gpg(
        &[
            "--quick-generate-key",
            "st206 test <t@t.invalid>",
            "ed25519",
            "sign",
            "1d",
        ],
        None,
    );
    let colons = gpg(&["--list-keys", "--with-colons"], None);
    let fpr = colons
        .lines()
        .find(|l| l.starts_with("fpr:"))
        .unwrap()
        .split(':')
        .nth(9)
        .unwrap()
        .to_string();
    let dir = eval_support::tmp(&format!("{tag}-serve"));
    fs::write(dir.join("git-2.45.0.tar.xz"), b"not really a tarball").unwrap();
    let digest = Command::new("shasum")
        .args(["-a", "256"])
        .arg(dir.join("git-2.45.0.tar.xz"))
        .output()
        .unwrap();
    let hex = String::from_utf8_lossy(&digest.stdout)
        .split_whitespace()
        .next()
        .unwrap()
        .to_string();
    fs::write(dir.join("sums"), format!("{hex}  git-2.45.0.tar.xz\n")).unwrap();
    gpg(
        &[
            "--clearsign",
            "--local-user",
            &fpr,
            "--output",
            dir.join("sha256sums.asc").to_str().unwrap(),
            dir.join("sums").to_str().unwrap(),
        ],
        None,
    );
    fs::write(dir.join("gnupg-home"), home.to_str().unwrap()).unwrap();
    (fpr, dir)
}

fn verify_run(tag: &str, serve: &Path, fpr: &str) -> (bool, String, PathBuf) {
    let home = fs::read_to_string(serve.join("gnupg-home")).unwrap();
    let work = eval_support::tmp(&format!("{tag}-work"));
    let url = format!("file://{}", serve.display());
    // The throwaway key is imported by the script from `ANVIL_GIT245_KEYFILE` only when its fingerprint equals the pinned one.
    let keyfile = serve.join("key.asc");
    let o = Command::new("gpg")
        .env("GNUPGHOME", &home)
        .args(["--batch", "--armor", "--export", fpr])
        .output()
        .unwrap();
    fs::write(&keyfile, o.stdout).unwrap();
    let (ok, out) = run_script(
        &script_with(fpr, tag),
        &work,
        &["--verify-only"],
        &[
            ("ANVIL_GIT245_BASE_URL", &url),
            ("ANVIL_GIT245_KEYFILE", keyfile.to_str().unwrap()),
        ],
    );
    (ok, out, work)
}

#[test]
fn st206_build_script_verifies_a_good_archive_and_prints_digest_and_fingerprint() {
    if !has_gpg() {
        eprintln!("skipped: gpg is not installed (the verification paths need it)");
        return;
    }
    let (fpr, serve) = signed_fixture("bs-good");
    let (ok, out, _) = verify_run("bs-good", &serve, &fpr);
    assert!(ok, "{out}");
    assert!(out.contains(&fpr), "{out}");
    let hex = fs::read_to_string(serve.join("sums")).unwrap();
    assert!(
        out.contains(hex.split_whitespace().next().unwrap()),
        "{out}"
    );
}

#[test]
fn st206_build_script_refuses_a_corrupted_archive_before_any_extraction() {
    if !has_gpg() {
        eprintln!("skipped: gpg is not installed");
        return;
    }
    let (fpr, serve) = signed_fixture("bs-corrupt");
    let tar = serve.join("git-2.45.0.tar.xz");
    let mut b = fs::read(&tar).unwrap();
    b[0] ^= 1;
    fs::write(&tar, b).unwrap();
    let (ok, out, work) = verify_run("bs-corrupt", &serve, &fpr);
    assert!(!ok, "{out}");
    assert!(
        !work.join("git-2.45.0").exists() && !work.join("build").exists(),
        "extraction started"
    );
}

#[test]
fn st206_build_script_refuses_a_broken_signature_and_a_foreign_key() {
    if !has_gpg() {
        eprintln!("skipped: gpg is not installed");
        return;
    }
    let (fpr, serve) = signed_fixture("bs-sig");
    let asc = serve.join("sha256sums.asc");
    let text =
        fs::read_to_string(&asc)
            .unwrap()
            .replacen("git-2.45.0.tar.xz", "git-2.45.0.tar.xy", 1);
    fs::write(&asc, text).unwrap();
    let (ok, out, work) = verify_run("bs-sig", &serve, &fpr);
    assert!(!ok, "{out}");
    assert!(!work.join("git-2.45.0").exists());
    let (_, other) = signed_fixture("bs-other");
    let (ok2, out2, _) = verify_run("bs-foreign", &other, &"B".repeat(40));
    assert!(
        !ok2,
        "a key whose fingerprint is not the pinned one was accepted: {out2}"
    );
}
