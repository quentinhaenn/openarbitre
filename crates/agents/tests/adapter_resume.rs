//! ST-221 T-1 (RG-221-1): the Claude adapter's resume outcome, with a fake executable standing
//! for `claude`. No real tool, no network.
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use anvil_agents::adapters::claude_code::ClaudeCode;
use anvil_agents::launcher::{LaunchError, Launcher, Resumed};

struct Fake {
    dir: PathBuf,
    exe: PathBuf,
}

impl Fake {
    /// `resume` runs for `claude --bg --resume <ref> ...`.
    fn new(tag: &str, resume: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("an-st221-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("claude");
        let script = format!("#!/bin/sh\ncase \"$2\" in\n  --resume) {resume} ;;\nesac\n");
        std::fs::write(&exe, script).unwrap();
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
        Fake { dir, exe }
    }

    fn adapter(&self) -> ClaudeCode {
        ClaudeCode::new(self.exe.display().to_string())
    }
}

impl Drop for Fake {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn a_timeout_after_start_is_delivery_unconfirmed_not_other() {
    let f = Fake::new("sleep", "sleep 3");
    let a = f.adapter().with_launch_timeout(Duration::from_millis(300));
    let t0 = Instant::now();
    let got = a.resume("fk1", Some("hello"), Default::default());
    assert!(t0.elapsed() < Duration::from_secs(2), "{:?}", t0.elapsed());
    match got {
        Err(LaunchError::DeliveryUnconfirmed(why)) => {
            assert!(why.contains("did not answer"), "{why}")
        }
        other => panic!("expected DeliveryUnconfirmed, got {other:?}"),
    }
}

#[test]
fn output_over_the_cap_after_start_is_delivery_unconfirmed() {
    let f = Fake::new("overcap", "head -c 1048577 /dev/zero | tr '\\0' a");
    match f.adapter().resume("fk1", Some("hello"), Default::default()) {
        Err(LaunchError::DeliveryUnconfirmed(why)) => assert!(why.contains("1048577"), "{why}"),
        other => panic!("expected DeliveryUnconfirmed, got {other:?}"),
    }
}

#[test]
fn exit_0_with_an_unrecognised_answer_is_delivery_unconfirmed() {
    let f = Fake::new("garbled", "echo something else");
    assert!(matches!(
        f.adapter().resume("fk1", Some("hello"), Default::default()),
        Err(LaunchError::DeliveryUnconfirmed(_))
    ));
}

#[test]
fn a_non_zero_exit_stays_the_tools_refusal() {
    let f = Fake::new("exit1", "echo boom >&2; exit 1");
    assert_eq!(
        f.adapter().resume("fk1", Some("hello"), Default::default()),
        Err(LaunchError::Refused("boom".into()))
    );
}

#[test]
fn a_missing_executable_is_other() {
    let f = Fake::new("missing", "exit 0");
    let gone = ClaudeCode::new(f.dir.join("no-such-claude").display().to_string());
    assert!(matches!(
        gone.resume("fk1", Some("hello"), Default::default()),
        Err(LaunchError::Other(_))
    ));
}

#[test]
fn a_recognised_answer_is_resumed() {
    let f = Fake::new("ok", "echo 'backgrounded · fk1 · woken'");
    assert_eq!(
        f.adapter().resume("fk1", Some("hello"), Default::default()),
        Ok(Resumed {
            tool_ref: "fk1".into(),
            copy: false
        })
    );
}
