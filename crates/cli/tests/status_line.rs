//! ST-43 T-3: the real `arbitre status-line` against a temporary store (specs RG-ST43-1.5;
//! matrix rows 20, 21). Command quoting and the launch settings are unit-tested in `src/`.

mod support;

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use support::agents::{NOW, ctx};

struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

/// `arbitre status-line --store <store>` with `input` on stdin, the clock pinned at `NOW`.
fn status_line(store: &Path, input: &str) -> Out {
    let mut c = Command::new(env!("CARGO_BIN_EXE_arbitre"));
    c.args(["status-line", "--store", store.to_str().unwrap()])
        .env("ARBITRE_TEST_NOW", NOW.to_string())
        .env_remove("ARBITRE_SESSION")
        .env_remove("ARBITRE_STORE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = c.spawn().unwrap();
    // a write error is an early exit, which the assertions report
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let o = child.wait_with_output().unwrap();
    Out {
        code: o.status.code().unwrap(),
        stdout: String::from_utf8(o.stdout).unwrap(),
        stderr: String::from_utf8(o.stderr).unwrap(),
    }
}

fn report(pct: f64) -> String {
    let resets = NOW / 1000 + 3 * 3600;
    format!(
        r#"{{"model":{{"id":"m"}},"rate_limits":{{"five_hour":{{"used_percentage":{pct},"resets_at":{resets}}}}}}}"#
    )
}

#[test]
fn a_good_report_is_stored_and_the_command_prints_one_empty_line_row_20() {
    let c = ctx("sl-good");
    let o = status_line(&c.store, &report(23.5));
    assert_eq!(
        (o.code, o.stdout.as_str(), o.stderr.as_str()),
        (0, "\n", "")
    );
    let shown = c.ok(&["agents", "limits", "show"]);
    assert_eq!(shown["gauges"]["five_hour"]["pct"], "23.5", "{shown}");
    assert_eq!(shown["gauges"]["seven_day"]["kind"], "unavailable");
}

#[test]
fn garbage_is_refused_with_one_stderr_line_and_exit_0_row_21() {
    let c = ctx("sl-garbage");
    let o = status_line(&c.store, "not json");
    assert_eq!((o.code, o.stdout.as_str()), (0, "\n"));
    assert_eq!(o.stderr.lines().count(), 1, "{}", o.stderr);
    assert!(o.stderr.starts_with("status-line: ") && o.stderr.contains("usage_invalid"));
    let shown = c.ok(&["agents", "limits", "show"]);
    assert_eq!(shown["gauges"]["five_hour"]["kind"], "unavailable");
}

#[test]
fn an_unreachable_store_is_one_stderr_line_and_exit_0_row_21() {
    let dir = support::tmp("sl-unreachable");
    let blocker = dir.join("blocker");
    std::fs::write(&blocker, "a file, not a directory").unwrap();
    let o = status_line(&blocker.join("s.db"), &report(10.0));
    assert_eq!((o.code, o.stdout.as_str()), (0, "\n"));
    assert_eq!(o.stderr.lines().count(), 1, "{}", o.stderr);
    assert!(o.stderr.starts_with("status-line: "));
}
