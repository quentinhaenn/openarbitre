//! ST-34 T-3: the `gh` adapter against a fake `gh` script (RG-ST34-5.4, PROP-ST34-7).
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use anvil_core::*;
use anvil_sources::forge::{AccountForge, Gh, argv, locator_of_url, parse, pr_locator};

fn tmp() -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "anvil-gh-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Writes an executable script and waits until it can run. Linux: a parallel test's fork can
/// still hold the write fd (ETXTBSY, #149), so run it once (probe) and retry while busy; `logs`
/// are files the probe may have created, removed afterwards.
fn write_exec(path: &std::path::Path, body: &str, logs: &[&std::path::Path]) {
    std::fs::write(path, body).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    for _ in 0..100 {
        match std::process::Command::new(path).arg("probe").output() {
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            _ => break,
        }
    }
    for l in logs {
        let _ = std::fs::remove_file(l);
    }
}

/// A fake `gh`: records its arguments, then runs `body`.
fn fake(body: &str) -> (String, PathBuf) {
    let d = tmp();
    let p = d.join("gh");
    let script = format!("#!/bin/sh\necho \"$@\" >> '{}/args'\n{body}\n", d.display());
    write_exec(&p, &script, &[&d.join("args")]);
    (p.to_str().unwrap().into(), d)
}

fn say(json: &str) -> String {
    format!("cat <<'EOF'\n{json}\nEOF")
}

fn read(gh: &Gh, kind: ForgeKind, loc: &str) -> Result<ForgeObject, PortError> {
    ready(gh.read(kind, loc))
}

const MERGED: &str = r#"{"state":"closed","merged":true,"updated_at":"2026-12-01T10:00:00Z","head":{"sha":"abc123"}}"#;
const CLOSED: &str = r#"{"state":"closed","merged":false,"updated_at":"2026-12-01T10:00:00Z","head":{"sha":"abc123"}}"#;
const OPEN: &str = r#"{"state":"open","merged":false,"updated_at":"2026-12-01T11:00:00Z","head":{"sha":"def456"}}"#;

#[test]
fn pull_requests_map_to_merged_closed_open_with_a_version_that_follows_updates() {
    let m = parse(ForgeKind::Review, MERGED).unwrap();
    assert_eq!(
        (m.state, m.head.as_deref()),
        (ForgeState::Merged, Some("abc123"))
    );
    assert_eq!(
        parse(ForgeKind::Review, CLOSED).unwrap().state,
        ForgeState::Closed
    );
    let o = parse(ForgeKind::Review, OPEN).unwrap();
    assert_eq!(o.state, ForgeState::Open);
    assert_ne!(o.version, m.version);
    assert_eq!(m.version, parse(ForgeKind::Review, MERGED).unwrap().version);
}

// CTDD: ST-208 F5: without the branch, a retargeted pull request reads as unchanged
#[test]
fn a_pull_request_names_the_branch_it_merges_into_and_nothing_else_does() {
    let base = |kind, body: &str| parse(kind, body).unwrap().base;
    let on =
        |b: &str| format!(r#"{{"state":"open","updated_at":"t","head":{{"sha":"x"}},"base":{b}}}"#);
    let of = |b: &str| base(ForgeKind::Review, &on(b));
    assert_eq!(
        of(r#"{"ref":"release/1","sha":"y"}"#).as_deref(),
        Some("release/1")
    );
    assert_eq!(base(ForgeKind::Review, OPEN), None, "absent");
    assert_eq!(of(r#"{"ref":""}"#), None, "empty");
    assert_eq!(of(r#"{"ref":7}"#), None, "not a text");
    let run = r#"{"status":"queued","base":{"ref":"main"}}"#;
    assert_eq!(base(ForgeKind::CiRun, run), None);
}

#[test]
fn ci_runs_are_closed_only_when_completed_and_passed_only_on_success() {
    let run =
        |status: &str, concl: &str| {
            parse(ForgeKind::CiRun, &format!(
            r#"{{"status":"{status}","conclusion":{concl},"updated_at":"t","head_sha":"x"}}"#
        )).unwrap()
        };
    let ok = run("completed", r#""success""#);
    assert_eq!((ok.state, ok.passed), (ForgeState::Closed, true));
    let ko = run("completed", r#""failure""#);
    assert_eq!((ko.state, ko.passed), (ForgeState::Closed, false));
    for st in ["queued", "in_progress"] {
        let o = run(st, "null");
        assert_eq!((o.state, o.passed), (ForgeState::Open, false));
    }
}

#[test]
fn garbage_is_a_failure() {
    for body in ["", "not json", "{}", "[1]"] {
        assert!(
            matches!(parse(ForgeKind::Review, body), Err(PortError::Failed(_))),
            "{body:?}"
        );
        assert!(
            matches!(parse(ForgeKind::CiRun, body), Err(PortError::Failed(_))),
            "{body:?}"
        );
    }
}

#[test]
fn the_argument_vector_is_fixed_and_a_bad_locator_is_refused() {
    assert_eq!(
        argv(ForgeKind::Review, "o/r#12").unwrap(),
        vec!["api", "repos/o/r/pulls/12"]
    );
    assert_eq!(
        argv(ForgeKind::CiRun, "o/r.x/runs/9").unwrap(),
        vec!["api", "repos/o/r.x/actions/runs/9"]
    );
    for bad in [
        "o/../x#1",
        "o/r #1",
        "o/r#1;rm",
        "o/r#0",
        "../r#1",
        "o/r#",
        "o/r/runs/1",
    ] {
        assert!(
            matches!(argv(ForgeKind::Review, bad), Err(PortError::Failed(_))),
            "{bad}"
        );
    }
    for bad in ["o/r/runs/x", "o/../runs/1", "o/r/runs/1/../2", "o r/runs/1"] {
        assert!(
            matches!(argv(ForgeKind::CiRun, bad), Err(PortError::Failed(_))),
            "{bad}"
        );
    }
}

#[test]
fn a_bad_locator_never_spawns_anything() {
    let (bin, d) = fake("exit 0");
    let gh = Gh::with_bin(&bin, 2000);
    let e = read(&gh, ForgeKind::Review, "o/../x#1").unwrap_err();
    assert!(matches!(e, PortError::Failed(_)));
    assert!(!d.join("args").exists());
}

#[test]
fn a_read_runs_gh_api_with_the_fixed_arguments_and_parses_the_answer() {
    let (bin, d) = fake(&say(MERGED));
    let gh = Gh::with_bin(&bin, 2000);
    let o = read(&gh, ForgeKind::Review, "o/r#7").unwrap();
    assert_eq!(o.state, ForgeState::Merged);
    assert_eq!(
        std::fs::read_to_string(d.join("args")).unwrap(),
        "api repos/o/r/pulls/7\n"
    );
}

#[test]
fn errors_map_to_port_errors() {
    let missing = Gh::with_bin("/nonexistent/gh", 2000);
    assert_eq!(
        read(&missing, ForgeKind::Review, "o/r#1"),
        Err(PortError::Unreachable)
    );
    let (bin, _) = fake("echo 'gh: Not Found (HTTP 404)' >&2; exit 1");
    assert_eq!(
        read(&Gh::with_bin(&bin, 2000), ForgeKind::Review, "o/r#1"),
        Err(PortError::NotFound)
    );
    let (bin, _) = fake("echo 'gh: API rate limit exceeded (HTTP 403)' >&2; exit 1");
    let e = read(&Gh::with_bin(&bin, 2000), ForgeKind::Review, "o/r#1").unwrap_err();
    assert!(
        matches!(&e, PortError::Failed(m) if m.starts_with("rate limit")),
        "{e:?}"
    );
    let (bin, _) = fake("echo 'boom' >&2; exit 1");
    assert_eq!(
        read(&Gh::with_bin(&bin, 2000), ForgeKind::Review, "o/r#1"),
        Err(PortError::Failed("boom".into()))
    );
    let (bin, _) = fake("echo 'plain'");
    assert!(matches!(
        read(&Gh::with_bin(&bin, 2000), ForgeKind::Review, "o/r#1"),
        Err(PortError::Failed(_))
    ));
}

#[test]
fn a_hanging_gh_is_killed_after_the_timeout() {
    let (bin, _) = fake("sleep 30");
    let gh = Gh::with_bin(&bin, 300);
    let t = Instant::now();
    let e = read(&gh, ForgeKind::Review, "o/r#1").unwrap_err();
    assert!(
        matches!(&e, PortError::Failed(m) if m.contains("timeout")),
        "{e:?}"
    );
    assert!(t.elapsed().as_secs() < 5);
}

#[test]
fn a_large_answer_does_not_block_the_child() {
    let pad = "x".repeat(200_000);
    let body =
        format!(r#"{{"state":"open","merged":false,"updated_at":"t","head":{{"sha":"{pad}"}}}}"#);
    let (bin, _) = fake(&say(&body));
    let o = read(&Gh::with_bin(&bin, 5000), ForgeKind::Review, "o/r#1").unwrap();
    assert_eq!(o.state, ForgeState::Open);
}

#[test]
fn a_pull_request_url_gives_its_locator_and_nothing_else_does() {
    let ok = "https://github.com/Acme/app/pull/36";
    for tail in ["", "/", "/files", "/files?w=1", "?a=b", "#discussion_r1"] {
        let got = locator_of_url(&format!("{ok}{tail}"));
        assert_eq!(got.as_deref(), Some("Acme/app#36"), "{tail:?}");
    }
    for bad in [
        "acme/app#36",
        "http://github.com/acme/app/pull/36",
        "https://github.com.evil.io/acme/app/pull/36",
        "https://evil.io/https://github.com/acme/app/pull/36",
        "https://github.com/acme/app/issues/36",
        "https://github.com/acme/app/pull/",
        "https://github.com/acme/app/pull/036",
        "https://github.com/acme/../pull/36",
        "https://github.com/acme/app",
        "",
    ] {
        assert_eq!(locator_of_url(bad), None, "{bad:?}");
    }
}

#[test]
fn pr_locator_grammar() {
    assert_eq!(pr_locator("o/r#12"), Some(("o", "r", 12)));
    assert_eq!(pr_locator("Acme-1/r.x_y#7"), Some(("Acme-1", "r.x_y", 7)));
    for bad in [
        "a/b#0",
        "a/b#01",
        "a/../x#1",
        "a b/c#1",
        "a/b",
        "",
        "a/b#",
        "a/b#1x",
        "#1",
        "/b#1",
        "a/#1",
        "./b#1",
        "a/b#-1",
        "a/b/c#1",
        "a/b#99999999999999999999999",
    ] {
        assert_eq!(pr_locator(bad), None, "{bad:?}");
    }
}

fn read_as(f: &AccountForge, loc: &str) -> Result<ForgeObject, PortError> {
    ready(f.read(ForgeKind::Review, loc))
}

#[test]
fn account_forge_sets_only_its_token() {
    // ST-148 RG-148-1: GH_TOKEN is the account's, the other token variables are empty.
    let body = format!(
        "echo \"GH_TOKEN=$GH_TOKEN GITHUB_TOKEN=$GITHUB_TOKEN GH_ENTERPRISE_TOKEN=$GH_ENTERPRISE_TOKEN\" > \"$(dirname \"$0\")/env\"\n{}",
        say(OPEN)
    );
    let (bin, d) = fake(&body);
    read_as(&AccountForge::with_bin(&bin, 2000, "tok-p"), "o/r#7").unwrap();
    assert_eq!(
        std::fs::read_to_string(d.join("env")).unwrap(),
        "GH_TOKEN=tok-p GITHUB_TOKEN= GH_ENTERPRISE_TOKEN=\n"
    );
}

#[test]
fn account_forge_read_parses_state() {
    let (bin, d) = fake(&say(OPEN));
    let o = read_as(&AccountForge::with_bin(&bin, 2000, "tok-p"), "o/r#7").unwrap();
    assert_eq!(
        (o.state, o.head.as_deref()),
        (ForgeState::Open, Some("def456"))
    );
    assert_eq!(
        std::fs::read_to_string(d.join("args")).unwrap(),
        "api repos/o/r/pulls/7\n"
    );
}

#[test]
fn account_forge_failure_maps_like_gh() {
    let (bin, _) = fake("echo 'gh: Not Found (HTTP 404)' >&2; exit 1");
    assert_eq!(
        read_as(&AccountForge::with_bin(&bin, 2000, "tok-p"), "o/r#7"),
        Err(PortError::NotFound)
    );
    let (bin, d) = fake("exit 0");
    let e = read_as(&AccountForge::with_bin(&bin, 2000, "tok-p"), "o/../x#1").unwrap_err();
    assert!(matches!(e, PortError::Failed(_)));
    assert!(!d.join("args").exists());
}
