//! ST-70 T-2: the last sign of a conversation, from file times on a temp home (rows 11, 11c, 11d).

use std::fs::{File, FileTimes};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use arbitre_agents::adapters::claude_code::last_sign_in;
use arbitre_agents::launcher::{LaunchSpec, Launcher, SimLauncher};

/// Seconds since the epoch of the fixtures' reference "now".
const T: u64 = 1_800_000_000;

fn touch(path: &Path, secs: u64) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let f = File::create(path).unwrap();
    let at = UNIX_EPOCH + Duration::from_secs(secs);
    f.set_times(FileTimes::new().set_modified(at)).unwrap();
}

fn home(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("oa-sign-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn main_file(home: &Path) -> PathBuf {
    home.join("projects/-cwd/abc.jsonl")
}

fn sub_file(home: &Path) -> PathBuf {
    home.join("projects/-cwd/abc/subagents/agent-x.jsonl")
}

#[test]
fn the_main_transcript_time_in_ms() {
    let h = home("main");
    touch(&main_file(&h), T - 1860);
    assert_eq!(last_sign_in(&h, "abc"), Some((T - 1860) * 1000));
}

#[test]
fn a_newer_sub_agent_transcript_wins_and_an_older_one_does_not() {
    let h = home("sub");
    touch(&main_file(&h), T - 2400);
    touch(&sub_file(&h), T - 120);
    assert_eq!(last_sign_in(&h, "abc"), Some((T - 120) * 1000));
    touch(&sub_file(&h), T - 3000);
    assert_eq!(last_sign_in(&h, "abc"), Some((T - 2400) * 1000));
}

#[test]
fn only_jsonl_files_of_the_sub_agent_folder_count() {
    let h = home("ext");
    touch(&main_file(&h), T - 2400);
    touch(&h.join("projects/-cwd/abc/subagents/notes.txt"), T);
    assert_eq!(last_sign_in(&h, "abc"), Some((T - 2400) * 1000));
}

#[test]
fn no_file_no_home_or_an_odd_id_gives_none() {
    let h = home("none");
    assert_eq!(last_sign_in(&h, "abc"), None);
    touch(&main_file(&h), T);
    assert_eq!(last_sign_in(&h, "other"), None);
    assert_eq!(last_sign_in(&h, ""), None);
    // an id that climbs out of the project folder would find this file
    touch(&h.join("projects/escape.jsonl"), T);
    for id in ["../escape", "a/b", "a\\b", "."] {
        assert_eq!(last_sign_in(&h, id), None, "{id}");
    }
}

#[test]
fn a_time_in_the_future_is_returned_as_it_is() {
    let h = home("future");
    let ahead = SystemTime::now() + Duration::from_secs(3600);
    let secs = ahead.duration_since(UNIX_EPOCH).unwrap().as_secs();
    touch(&main_file(&h), secs);
    assert_eq!(last_sign_in(&h, "abc"), Some(secs * 1000));
}

#[test]
fn the_sim_gives_the_scripted_sign_and_none_for_the_others() {
    let sim = SimLauncher::new();
    let spec = LaunchSpec {
        name: "oa-s1".into(),
        ..LaunchSpec::default()
    };
    sim.launch(&spec).unwrap();
    assert_eq!(sim.last_sign("sim-sid-1"), None);
    sim.set_last_sign("oa-s1", 4_200);
    assert_eq!(sim.last_sign("sim-sid-1"), Some(4_200));
    assert_eq!(sim.last_sign("sim-sid-2"), None);
}
