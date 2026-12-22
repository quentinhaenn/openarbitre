//! ST-206 PR 1, T-18: git floor 2.45.0, the binary diagnostic and the canonical environment
//! (RG-ST206-54, 47 duty 7, 49). Stub `git` scripts live in the test's own scratch directory.
//! Process-wide checks (the once-per-process probe, the environment dump) run in a child copy of
//! this test binary: the probe is cached, so one process can see one `PATH` only.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use anvil_diff::checkout::{self, GitBinary, MIN_GIT, git_binary, parse_git_version, probe_git};
use anvil_diff::reads::{Content, ReadError, list_under, read_file};

fn tmp(tag: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!(
        "anvil-st206-floor-{}-{}-{tag}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p.canonicalize().unwrap()
}

/// An executable `git` in a fresh directory; `banner` is what `--version` prints, `real` (when
/// given) is the git every other call is handed to, after logging when `ST206_LOG` is set.
fn stub(tag: &str, banner: &str, real: Option<&Path>) -> PathBuf {
    let path = tmp(tag).join("git");
    let tail = match real {
        Some(r) => format!(
            "if [ -n \"$ST206_LOG\" ]; then\n  echo \"---CALL $*\" >> \"$ST206_LOG\"\n  env | grep '^GIT_' | LC_ALL=C sort >> \"$ST206_LOG\"\nfi\nexec '{}' \"$@\"\n",
            r.display()
        ),
        None => "exit 1\n".into(),
    };
    let body = format!(
        "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then\n  [ -n \"$ST206_VLOG\" ] && echo v >> \"$ST206_VLOG\"\n  printf '%s' '{banner}'\n  exit 0\nfi\n{tail}"
    );
    fs::write(&path, body).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    // A parallel test's fork can still hold the write fd (ETXTBSY): run it until it starts.
    for _ in 0..100 {
        match Command::new(&path)
            .arg("--version")
            .env_remove("ST206_VLOG")
            .output()
        {
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            _ => break,
        }
    }
    path
}

fn real_git() -> PathBuf {
    let out = Command::new("sh")
        .args(["-c", "command -v git"])
        .output()
        .unwrap();
    PathBuf::from(String::from_utf8(out.stdout).unwrap().trim())
}

// ---- parsing and the floor ---------------------------------------------------------------------

#[test]
fn st206_the_floor_is_2_45_0() {
    assert_eq!(MIN_GIT, (2, 45, 0));
}

#[test]
fn st206_parse_git_version_is_numeric_and_tolerates_suffixes() {
    for (out, want) in [
        ("git version 2.45.0", Some((2, 45, 0))),
        ("git version 2.45.0\n", Some((2, 45, 0))),
        ("git version 2.56.1", Some((2, 56, 1))),
        ("git version 2.39.5 (Apple Git-154)", Some((2, 39, 5))),
        ("git version 2.100.0", Some((2, 100, 0))),
        ("git version 2.9.0", Some((2, 9, 0))),
        ("git version 2.45.0.windows.1", Some((2, 45, 0))),
        ("git version 3.0.0", Some((3, 0, 0))),
        ("", None),
        ("junk", None),
        ("git version", None),
        ("git version x.y.z", None),
        ("version 2.45.0", None),
    ] {
        assert_eq!(parse_git_version(out), want, "{out:?}");
    }
}

#[test]
fn st206_the_floor_refuses_below_2_45_0_and_junk_and_accepts_from_2_45_0() {
    // (banner, accepted version)
    let table: [(&str, Option<&str>); 12] = [
        ("git version 2.44.0", None),
        ("git version 2.44.9", None),
        ("git version 2.45.0", Some("2.45.0")),
        ("git version 2.45.1", Some("2.45.1")),
        ("git version 2.56.1", Some("2.56.1")),
        ("git version 2.100.0", Some("2.100.0")),
        ("git version 3.0.0", Some("3.0.0")),
        ("git version 2.39.5 (Apple Git-154)", None),
        ("git version 2.9.0", None),
        ("git version 1.99.99", None),
        ("a banner without a version", None),
        ("", None),
    ];
    for (i, (banner, accepted)) in table.iter().enumerate() {
        let s = stub(&format!("floor{i}"), banner, None);
        match (probe_git(&s), accepted) {
            (Ok(b), Some(v)) => {
                assert_eq!(
                    b,
                    GitBinary {
                        path: s.clone(),
                        version: (*v).into()
                    },
                    "{banner:?}"
                );
            }
            (Err(ReadError::GitUnsupported(detail)), None) => {
                // The refusal names the binary used and what it said.
                assert!(detail.contains(&s.display().to_string()), "{detail}");
                if !banner.is_empty() {
                    assert!(
                        detail.contains(banner.trim_start_matches("git version ")),
                        "{detail}"
                    );
                }
            }
            (got, want) => panic!("{banner:?}: got {got:?}, wanted {want:?}"),
        }
    }
}

#[test]
fn st206_the_refusal_id_is_git_unsupported() {
    let s = stub("id", "git version 2.44.0", None);
    assert_eq!(probe_git(&s).unwrap_err().id(), "git_unsupported");
}

#[test]
fn st206_a_binary_that_cannot_run_is_refused_not_ignored() {
    let e = probe_git(Path::new("/nonexistent-dir/git")).unwrap_err();
    assert_eq!(e.id(), "git_unsupported");
}

#[test]
fn st206_the_git_on_path_is_probed_once_and_reported_with_path_and_version() {
    let b = git_binary().expect("the machine's git meets the floor");
    assert!(b.path.is_absolute(), "{:?}", b.path);
    assert!(b.path.is_file());
    let parsed = parse_git_version(&format!("git version {}", b.version)).expect("a version");
    assert!(parsed >= MIN_GIT, "{parsed:?}");
    assert!(
        std::ptr::eq(b, git_binary().unwrap()),
        "one probe per process"
    );
}

// ---- child scenarios (one PATH per process) -------------------------------------------------------

fn is_child(name: &str) -> bool {
    std::env::var("ST206_CHILD").is_ok_and(|v| v == name)
}

/// Runs scenario `name` in a copy of this binary: `PATH` starts with `first`'s directory, the
/// repository under test is `repo`, `extra` are added to its environment. Returns its stdout.
fn run_child(name: &str, first: &Path, repo: &Path, extra: &[(&str, String)]) -> String {
    let path = format!(
        "{}:{}",
        first.parent().unwrap().display(),
        std::env::var("PATH").unwrap()
    );
    let mut c = Command::new(std::env::current_exe().unwrap());
    c.args(["--exact", name, "--nocapture", "--test-threads=1"])
        .env("ST206_CHILD", name)
        .env("ST206_ROOT", repo)
        .env("PATH", path);
    for (k, v) in extra {
        c.env(k, v);
    }
    let o = c.output().unwrap();
    assert!(
        o.status.success(),
        "{name}: {}\n{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    let out = String::from_utf8_lossy(&o.stdout).into_owned();
    assert!(out.contains(&format!("test {name} ... ok")), "{out}");
    out
}

/// A repository with `a.txt` committed, built with the real git; `(root, commit)`.
fn fixture(tag: &str) -> (PathBuf, String) {
    let d = tmp(tag);
    let g = |args: &[&str]| {
        let o = Command::new("git")
            .current_dir(&d)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(o.status.success(), "{args:?}");
        String::from_utf8_lossy(&o.stdout).trim().to_string()
    };
    g(&["init", "-q", "-b", "main"]);
    fs::write(d.join("a.txt"), "a\n").unwrap();
    g(&["add", "-A"]);
    g(&["commit", "-q", "-m", "c"]);
    (d.clone(), g(&["rev-parse", "HEAD"]))
}

fn child_root() -> (PathBuf, String) {
    let root = PathBuf::from(std::env::var("ST206_ROOT").unwrap());
    let sha = fs::read_to_string(root.join(".git/refs/heads/main")).unwrap();
    (root, sha.trim().to_string())
}

#[test]
fn child_refuses_2_44() {
    if !is_child("child_refuses_2_44") {
        return;
    }
    let (root, sha) = child_root();
    let first = git_binary().unwrap_err();
    assert_eq!(first.id(), "git_unsupported");
    assert_eq!(
        git_binary().unwrap_err(),
        first,
        "the refusal is as stable as the probe"
    );
    // Never a degraded run: every read refuses.
    assert_eq!(
        read_file(&root, &sha, "a.txt").unwrap_err().id(),
        "git_unsupported"
    );
    assert_eq!(
        list_under(&root, &sha, "").unwrap_err().id(),
        "git_unsupported"
    );
    assert_eq!(
        checkout::list_files(&root, &sha).unwrap_err().id(),
        "git_unsupported"
    );
    if let ReadError::GitUnsupported(d) = first {
        let want = std::env::var("ST206_STUB").unwrap();
        assert!(d.contains(&want) && d.contains("2.44.0"), "{d}");
    }
}

#[test]
fn st206_git_2_44_on_path_refuses_every_read_and_names_the_binary() {
    let (root, _) = fixture("c244");
    let s = stub("c244s", "git version 2.44.0", Some(&real_git()));
    run_child(
        "child_refuses_2_44",
        &s,
        &root,
        &[("ST206_STUB", s.display().to_string())],
    );
}

#[test]
fn child_accepts_2_45() {
    if !is_child("child_accepts_2_45") {
        return;
    }
    let (root, sha) = child_root();
    let b = git_binary().expect("2.45.0 is accepted");
    assert_eq!(b.version, "2.45.0");
    assert_eq!(b.path, PathBuf::from(std::env::var("ST206_STUB").unwrap()));
    assert_eq!(
        read_file(&root, &sha, "a.txt").unwrap().content,
        Content::Text("a\n".into())
    );
}

#[test]
fn st206_git_2_45_on_path_is_accepted_and_reported() {
    let (root, _) = fixture("c245");
    let s = stub("c245s", "git version 2.45.0", Some(&real_git()));
    run_child(
        "child_accepts_2_45",
        &s,
        &root,
        &[("ST206_STUB", s.display().to_string())],
    );
}

#[test]
fn child_probes_once() {
    if !is_child("child_probes_once") {
        return;
    }
    let (root, sha) = child_root();
    for _ in 0..2 {
        git_binary().unwrap();
        read_file(&root, &sha, "a.txt").unwrap();
        list_under(&root, &sha, "").unwrap();
        assert!(checkout::has_commit(&root, &sha));
    }
}

#[test]
fn st206_the_version_is_read_once_per_process() {
    let (root, _) = fixture("once");
    let s = stub("oncest", "git version 2.56.1", Some(&real_git()));
    let log = tmp("oncelog").join("v.log");
    run_child(
        "child_probes_once",
        &s,
        &root,
        &[("ST206_VLOG", log.display().to_string())],
    );
    assert_eq!(
        fs::read_to_string(&log).unwrap(),
        "v\n",
        "one `git --version` for the whole process"
    );
}

#[test]
fn child_env_dump() {
    if !is_child("child_env_dump") {
        return;
    }
    let (root, sha) = child_root();
    let log = std::env::var("ST206_LOG").unwrap();
    let mark = |p: &str| {
        use std::io::Write;
        writeln!(
            fs::OpenOptions::new().append(true).open(&log).unwrap(),
            "---PHASE {p}"
        )
        .unwrap();
    };
    mark("generic");
    assert!(checkout::has_commit(&root, &sha));
    mark("reads");
    read_file(&root, &sha, "a.txt").unwrap();
    list_under(&root, &sha, "").unwrap();
}

/// `(phase, args line, sorted GIT_* lines)` of every logged call.
fn calls(log: &str) -> Vec<(String, String, Vec<String>)> {
    let mut out: Vec<(String, String, Vec<String>)> = Vec::new();
    let mut phase = String::new();
    for l in log.lines() {
        if let Some(p) = l.strip_prefix("---PHASE ") {
            phase = p.into();
        } else if let Some(a) = l.strip_prefix("---CALL ") {
            out.push((phase.clone(), a.into(), vec![]));
        } else if let Some(last) = out.last_mut() {
            last.2.push(l.into());
        }
    }
    out
}

#[test]
fn st206_canon_env_exact() {
    let (root, _) = fixture("env");
    let s = stub("envs", "git version 2.56.1", Some(&real_git()));
    let log = tmp("envlog").join("calls.log");
    fs::write(&log, "").unwrap();
    run_child(
        "child_env_dump",
        &s,
        &root,
        &[
            ("ST206_LOG", log.display().to_string()),
            // The caller's own git variables must not reach git.
            ("GIT_DIFF_OPTS", "--unified=99".into()),
            ("GIT_DIR", "/nonexistent/.git".into()),
            ("GIT_INDEX_FILE", "/nonexistent/index".into()),
            ("GIT_EXTERNAL_DIFF", "/bin/false".into()),
        ],
    );
    let all = calls(&fs::read_to_string(&log).unwrap());
    let base = [
        "GIT_ATTR_NOSYSTEM=1",
        "GIT_CONFIG_GLOBAL=/dev/null",
        "GIT_CONFIG_NOSYSTEM=1",
        "GIT_OPTIONAL_LOCKS=0",
    ];
    let generic: Vec<_> = all.iter().filter(|c| c.0 == "generic").collect();
    let reads: Vec<_> = all.iter().filter(|c| c.0 == "reads").collect();
    assert!(!generic.is_empty() && reads.len() >= 3, "{all:?}");
    for (_, args, env) in &generic {
        assert_eq!(env, &base, "{args}");
    }
    let mut with_reads: Vec<&str> = base.to_vec();
    with_reads.extend(["GIT_NO_LAZY_FETCH=1", "GIT_TERMINAL_PROMPT=0"]);
    with_reads.sort_unstable();
    for (_, args, env) in &reads {
        assert_eq!(env, &with_reads, "{args}");
        assert!(args.contains("--no-lazy-fetch"), "{args}");
    }
    let ls = reads
        .iter()
        .find(|c| c.1.contains("ls-tree"))
        .expect("an ls-tree call");
    assert!(ls.1.contains("--literal-pathspecs"), "{}", ls.1);
}

// ---- PR 2 review fixes: floor before attributes, flags on every comparison git call -----------------

#[test]
fn child_comparison_entry_on_2_44() {
    if !is_child("child_comparison_entry_on_2_44") {
        return;
    }
    use anvil_diff::blocks::{SegError, attributes_guard};
    use anvil_diff::comparison::build;
    let (root, sha) = child_root();
    assert!(matches!(
        attributes_guard(&root),
        Err(SegError::GitUnsupported(_))
    ));
    let e = build(&root, &sha, &sha, &[]).unwrap_err();
    assert_eq!(e.id(), "git_unsupported");
}

#[test]
fn st206_git_below_the_floor_is_git_unsupported_never_unsafe_attributes() {
    let (root, _) = fixture("c244b");
    let s = stub("c244bs", "git version 2.44.0", Some(&real_git()));
    run_child("child_comparison_entry_on_2_44", &s, &root, &[]);
}

#[test]
fn child_comparison_calls() {
    if !is_child("child_comparison_calls") {
        return;
    }
    use anvil_diff::comparison::build;
    let (root, sha) = child_root();
    build(&root, &sha, &sha, &[]).unwrap();
}

#[test]
fn st206_every_comparison_git_call_pins_no_lazy_fetch_and_no_replace_objects() {
    let (root, _) = fixture("cmpcalls");
    let s = stub("cmpcallss", "git version 2.56.1", Some(&real_git()));
    let log = tmp("cmplog").join("calls.log");
    fs::write(&log, "").unwrap();
    run_child(
        "child_comparison_calls",
        &s,
        &root,
        &[("ST206_LOG", log.display().to_string())],
    );
    let all = calls(&fs::read_to_string(&log).unwrap());
    for sub in ["rev-parse", "merge-base", " diff "] {
        let c: Vec<_> = all.iter().filter(|c| c.1.contains(sub)).collect();
        assert!(!c.is_empty(), "no `{sub}` call in {all:?}");
        for (_, args, _) in c {
            assert!(
                args.contains("--no-lazy-fetch") && args.contains("--no-replace-objects"),
                "{args}"
            );
        }
    }
}

// ---- R-7: the read cap kills the child ------------------------------------------------------------

#[test]
fn child_read_cap_kills_git() {
    if !is_child("child_read_cap_kills_git") {
        return;
    }
    let (root, sha) = child_root();
    let t = std::time::Instant::now();
    let err = anvil_diff::blocks::canon_diff_capped(&root, &sha, &sha, 10).unwrap_err();
    assert_eq!(err, anvil_diff::blocks::SegError::TooLarge);
    assert!(
        t.elapsed() < std::time::Duration::from_secs(10),
        "the read waited for the child instead of cutting at the cap"
    );
}

#[test]
fn st206_a_git_that_outputs_over_the_cap_is_killed_not_waited_for() {
    let (root, _) = fixture("capkill");
    let s = stub("capkills", "git version 2.56.1", None);
    let pid = tmp("capkillpid").join("pid");
    let body = "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then printf 'git version 2.56.1'; exit 0; fi\ncase \"$*\" in *rev-parse*) echo .git; exit 0;; *--list*) exit 0;; esac\necho $$ > \"$ST206_PID\"\nhead -c 100 /dev/zero\nexec sleep 30\n";
    fs::write(&s, body).unwrap();
    run_child(
        "child_read_cap_kills_git",
        &s,
        &root,
        &[("ST206_PID", pid.display().to_string())],
    );
    let pid = fs::read_to_string(&pid).unwrap();
    let alive = Command::new("kill")
        .args(["-0", pid.trim()])
        .output()
        .unwrap()
        .status
        .success();
    assert!(!alive, "git process {pid} survived the refusal");
}

// ---- ST-225: `diff check --base` reads the clone's state whatever the git version --------------------

#[test]
fn child_check_on_an_old_git() {
    if !is_child("child_check_on_an_old_git") {
        return;
    }
    let (root, sha) = child_root();
    assert_eq!(git_binary().unwrap_err().id(), "git_unsupported");
    let ran = anvil_diff::check_against(&root, Some(&sha));
    match std::env::var("ST225_PARTIAL") {
        Ok(_) => assert_eq!(ran.unwrap_err().id(), "partial_clone_unsupported"),
        Err(_) => assert!(ran.is_ok(), "{ran:?}"),
    }
}

#[test]
fn an_old_git_checks_a_complete_clone_and_refuses_a_partial_one() {
    let old = stub(
        "old-check",
        "git version 2.39.5 (Apple Git-154)",
        Some(&real_git()),
    );
    let (whole, _) = fixture("old-whole");
    run_child("child_check_on_an_old_git", &old, &whole, &[]);
    let (partial, _) = fixture("old-partial");
    let set = ["config", "remote.origin.promisor", "true"];
    let o = Command::new("git").current_dir(&partial).args(set).status();
    assert!(o.unwrap().success());
    let flag = [("ST225_PARTIAL", "1".to_string())];
    run_child("child_check_on_an_old_git", &old, &partial, &flag);
}
