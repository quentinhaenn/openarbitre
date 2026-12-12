//! The pre-push hook run for real under `sh`, and its install (ST-64 T-3, RG-ST64-10; cases 31, 32, 36, INV-ST64-3).

use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

use anvil_diff::hook::{HookError, MARKER, State, install, script};

const SHA1: &str = "1111111111111111111111111111111111111111";
const SHA2: &str = "2222222222222222222222222222222222222222";
const ZERO: &str = "0000000000000000000000000000000000000000";

fn tmp(tag: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!(
        "anvil-hook-{}-{}-{tag}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

/// Writes an executable and waits until it can run (ETXTBSY-safe, as `crates/cli/tests/support`).
fn write_exec(path: &Path, body: &str) {
    fs::write(path, body).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    for _ in 0..100 {
        match Command::new(path).env_clear().arg("probe").output() {
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            _ => break,
        }
    }
}

struct Out {
    code: i32,
    stderr: String,
    runs: Vec<String>,
}

/// Runs the real script with `stdin`, pinned to a shim binary (absent when `exit` is `None`);
/// `PATH` holds a foreign `anvil` that must never run.
/// The shim reads one line of stdin first, as a careless child would.
fn push(stdin: &str, exit: Option<i32>) -> Out {
    let d = tmp("run");
    let bin = d.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let log = d.join("log");
    let foreign = format!("#!/bin/sh\necho foreign >> {}\n", log.display());
    write_exec(&bin.join("anvil"), &foreign);
    let ours = d.join("it's our bin");
    fs::create_dir_all(&ours).unwrap();
    let binary = ours.join("anvil");
    if let Some(code) = exit {
        let body = format!(
            "#!/bin/sh\nread -r _x\necho \"$@\" >> {}\nexit {code}\n",
            log.display()
        );
        write_exec(&binary, &body);
        let _ = fs::remove_file(&log);
    }
    let hook = d.join("pre-push");
    fs::write(&hook, script(&binary)).unwrap();
    let mut child = Command::new("/bin/sh")
        .arg(&hook)
        .env_clear()
        .env("PATH", &bin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    Out {
        code: out.status.code().unwrap(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        runs: fs::read_to_string(&log)
            .unwrap_or_default()
            .lines()
            .map(String::from)
            .collect(),
    }
}

fn line(lref: &str, sha: &str) -> String {
    format!("{lref} {sha} refs/heads/x {ZERO}\n")
}

#[test]
fn exits_zero_on_every_path() {
    let input = line("refs/heads/main", SHA1);
    for exit in [Some(0), Some(3), Some(4), None] {
        let o = push(&input, exit);
        assert_eq!(o.code, 0, "anvil exit {exit:?}");
    }
    assert_eq!(push("", Some(3)).code, 0);
    assert_eq!(push("garbage without newline", None).code, 0);
}

#[test]
fn warns_on_stderr() {
    let input = line("refs/heads/main", SHA1);
    let o = push(&input, Some(3));
    assert_eq!(
        o.stderr,
        "anvil: decision summary failed for 1111111 (the push goes on)\n"
    );
    let o = push(&input, None);
    assert_eq!(o.stderr, "anvil: not found, decision summary skipped\n");
    assert_eq!(push(&input, Some(0)).stderr, "");
}

#[test]
fn case36_skips_deleted_refs_and_tags() {
    let input = format!(
        "{}{}{}",
        line("(delete)", ZERO),
        line("refs/heads/gone", ZERO),
        line("refs/tags/x", SHA1)
    );
    let o = push(&input, Some(0));
    assert_eq!((o.code, o.runs.len()), (0, 0));
    assert_eq!(o.stderr, "");
    let o = push(&input, None);
    assert_eq!(o.stderr, "", "nothing to do, nothing said");
}

#[test]
fn two_branch_refs_run_twice_with_their_shas() {
    let input = format!(
        "{}{}",
        line("refs/heads/a", SHA1),
        line("refs/heads/b", SHA2)
    );
    let o = push(&input, Some(0));
    assert_eq!(
        o.runs,
        [
            format!("diff summarize --head {SHA1}"),
            format!("diff summarize --head {SHA2}")
        ]
    );
}

#[test]
fn script_text() {
    let s = script(Path::new("/opt/anvil"));
    assert_eq!(s.lines().nth(1), Some(MARKER));
    assert!(s.starts_with("#!/bin/sh\n"));
    assert_eq!(s.lines().last(), Some("exit 0"));
}

#[test]
fn case31_fresh_install_then_unchanged() {
    let dir = tmp("install").join("hooks");
    let first = install(&dir, Path::new("/opt/anvil")).unwrap();
    assert_eq!(
        (first.path.clone(), first.state),
        (dir.join("pre-push"), State::Installed)
    );
    assert_eq!(
        fs::read_to_string(&first.path).unwrap(),
        script(Path::new("/opt/anvil"))
    );
    assert_eq!(
        fs::metadata(&first.path).unwrap().permissions().mode() & 0o777,
        0o755
    );
    assert_eq!(
        install(&dir, Path::new("/opt/anvil")).unwrap().state,
        State::Unchanged
    );
}

#[test]
fn an_older_marked_hook_is_replaced() {
    let dir = tmp("old");
    let path = dir.join("pre-push");
    fs::write(&path, format!("#!/bin/sh\n{MARKER}\necho old\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(
        install(&dir, Path::new("/opt/anvil")).unwrap().state,
        State::Installed
    );
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        script(Path::new("/opt/anvil"))
    );
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o755
    );
}

#[test]
fn case32_foreign_hook_is_refused_untouched() {
    let dir = tmp("foreign");
    let path = dir.join("pre-push");
    fs::write(&path, "#!/bin/sh\necho mine\n").unwrap();
    assert_eq!(
        install(&dir, Path::new("/opt/anvil")),
        Err(HookError::Foreign(path.clone()))
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "#!/bin/sh\necho mine\n");
}
