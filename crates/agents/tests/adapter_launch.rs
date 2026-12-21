//! ST-216 T-5 (RG-216-14): the Claude adapter's launch outcome, with a fake executable standing
//! for `claude`. No real tool, no network.
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use anvil_agents::adapters::claude_code::ClaudeCode;
use anvil_agents::launcher::{LaunchError, LaunchSpec, Launcher};

/// A scratch directory holding a fake `claude`; removed on drop.
struct Fake {
    dir: PathBuf,
    exe: PathBuf,
}

impl Fake {
    /// `bg` runs for `claude --bg ...`, `list` for `claude agents --json --all`.
    fn new(tag: &str, bg: &str, list: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("an-st216-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("claude");
        let script =
            format!("#!/bin/sh\ncase \"$1\" in\n  --bg) {bg} ;;\n  agents) {list} ;;\nesac\n");
        std::fs::write(&exe, script).unwrap();
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
        Fake { dir, exe }
    }

    fn adapter(&self) -> ClaudeCode {
        ClaudeCode::new(self.exe.display().to_string())
    }

    fn spec(&self) -> LaunchSpec {
        LaunchSpec {
            name: "an-s-1".into(),
            copy: self.dir.display().to_string(),
            ..LaunchSpec::default()
        }
    }
}

impl Drop for Fake {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn exit_0_no_reference_empty_list_is_unconfirmed() {
    let f = Fake::new("noref", "exit 0", "echo '[]'");
    match f.adapter().launch(&f.spec()) {
        Err(LaunchError::Unconfirmed(why)) => {
            assert!(why.contains("no session reference"), "{why}")
        }
        other => panic!("expected Unconfirmed, got {other:?}"),
    }
}

#[test]
fn exit_0_with_an_unreadable_list_and_no_stdout_reference_is_unconfirmed() {
    let f = Fake::new("badlist", "echo started", "echo oops >&2; exit 1");
    assert!(matches!(
        f.adapter().launch(&f.spec()),
        Err(LaunchError::Unconfirmed(_))
    ));
}

#[test]
fn exit_1_is_the_tools_refusal_not_unconfirmed() {
    let f = Fake::new("exit1", "echo boom >&2; exit 1", "echo '[]'");
    assert_eq!(
        f.adapter().launch(&f.spec()),
        Err(LaunchError::Refused("boom".into()))
    );
}

#[test]
fn a_missing_executable_is_other_not_unconfirmed() {
    let f = Fake::new("missing", "exit 0", "echo '[]'");
    let gone = ClaudeCode::new(f.dir.join("no-such-claude").display().to_string());
    assert!(matches!(gone.launch(&f.spec()), Err(LaunchError::Other(_))));
}

#[test]
fn sleep_past_test_timeout_is_unconfirmed() {
    let f = Fake::new("sleep", "sleep 30", "echo '[]'");
    let adapter = f.adapter().with_launch_timeout(Duration::from_millis(300));
    let t0 = Instant::now();
    let got = adapter.launch(&f.spec());
    assert!(t0.elapsed() < Duration::from_secs(5), "{:?}", t0.elapsed());
    match got {
        Err(LaunchError::Unconfirmed(why)) => assert!(why.contains("did not answer"), "{why}"),
        other => panic!("expected Unconfirmed, got {other:?}"),
    }
}

#[test]
fn exit_0_with_reference_on_stdout_is_ok() {
    let f = Fake::new(
        "stdout",
        "echo 'backgrounded · abc12345 · an-s-1'",
        "echo '[]'",
    );
    assert_eq!(f.adapter().launch(&f.spec()), Ok("abc12345".to_string()));
}

#[test]
fn exit_0_found_by_name_is_ok() {
    let f = Fake::new(
        "byname",
        "exit 0",
        r#"echo '[{"id":"ref9","name":"an-s-1"},{"id":"other","name":"an-s-2"}]'"#,
    );
    assert_eq!(f.adapter().launch(&f.spec()), Ok("ref9".to_string()));
}

#[test]
fn output_over_the_cap_after_start_is_unconfirmed_not_other() {
    let f = Fake::new(
        "overcap",
        "head -c 1048577 /dev/zero | tr '\\0' a",
        "echo '[]'",
    );
    match f.adapter().launch(&f.spec()) {
        Err(LaunchError::Unconfirmed(why)) => assert!(why.contains("1048577"), "{why}"),
        other => panic!("expected Unconfirmed, got {other:?}"),
    }
}
