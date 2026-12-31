//! ST-254 T-1, T-9: the red tests of the pure turn rules (RG-254-1..3). Red until the coder
//! writes the rules; each test is tagged `// CTDD: RG-254-<n>` directly above `#[test]`.

use std::path::PathBuf;

use anvil_agents::adapters::vibe::kept_env;
use anvil_agents::settings::TurnSettings;
use anvil_agents::turn::*;

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

// CTDD: RG-254-2
#[test]
fn only_an_exact_first_argument_is_fast() {
    for fast in [
        vec!["fmt"],
        vec!["fmt", "--check"],
        vec!["metadata"],
        vec!["--version"],
        vec!["tree"],
        vec!["tree", "-p", "anvil-agents"],
    ] {
        assert!(is_fast(&args(&fast)), "{fast:?}");
    }
    // da A7: every other shape takes a turn, the safe side
    for slow in [
        vec!["build"],
        vec!["test"],
        vec!["--quiet", "fmt"],
        vec!["fmtx"],
        vec!["m", "fmt"],
        vec![],
    ] {
        assert!(!is_fast(&args(&slow)), "{slow:?}");
    }
}

// CTDD: RG-254-1
#[test]
fn the_lock_files_are_named_per_lane_under_the_data_dir() {
    let data = PathBuf::from("/data");
    assert_eq!(
        lock_path(&data, 0),
        PathBuf::from("/data/turn/locks/0.lock")
    );
    assert_eq!(
        lock_path(&data, 2),
        PathBuf::from("/data/turn/locks/2.lock")
    );
    assert_eq!(
        lock_paths(&data, 3),
        vec![
            PathBuf::from("/data/turn/locks/0.lock"),
            PathBuf::from("/data/turn/locks/1.lock"),
            PathBuf::from("/data/turn/locks/2.lock"),
        ]
    );
    // red against the stub: no lane is ever free
    assert_eq!(first_free(&[true, true, true]), None);
    assert_eq!(first_free(&[false, true, false]), Some(0));
    assert_eq!(first_free(&[true, false, false]), Some(1));
    assert_eq!(first_free(&[]), None);
}

// CTDD: RG-254-1
#[test]
fn the_marker_survives_the_lease_scrub_and_marks_a_nested_cargo() {
    // the lease's launch removes every ANVIL_* variable (lease.rs); the marker must not be
    // one of them, or the nested cargo would not see it
    let scrubbed: Vec<&str> = holder_env()
        .iter()
        .map(|(k, _)| *k)
        .filter(|k| !k.starts_with("ANVIL_"))
        .collect();
    assert!(
        scrubbed.contains(&MARKER),
        "the marker survives the ANVIL_* scrub: {scrubbed:?}"
    );
    // red against the stub: the marker is never seen
    assert!(marked(Some("1")));
    assert!(!marked(None));
}

// CTDD: RG-254-3
#[test]
fn cargo_build_jobs_shares_the_processors_between_the_lanes() {
    assert_eq!(cargo_build_jobs(8, 1), 8);
    // red against the stub: the lanes are ignored
    assert_eq!(cargo_build_jobs(8, 2), 4);
    assert_eq!(cargo_build_jobs(8, 3), 2);
    assert_eq!(cargo_build_jobs(7, 2), 3);
    // at least 1
    assert_eq!(cargo_build_jobs(1, 4), 1);
    assert_eq!(cargo_build_jobs(0, 2), 1);
}

// CTDD: RG-254-3
#[test]
fn a_pilot_set_cargo_build_jobs_passes_through_the_session_environment() {
    // da A6: the kept environment carries a pilot-set CARGO_BUILD_JOBS, so the value the
    // pilot set is not overwritten at exec time
    // red against the stub: the name is not kept
    assert!(kept_env("CARGO_BUILD_JOBS"));
    assert!(kept_env("PATH"));
    assert!(!kept_env("GH_TOKEN"));
}

// CTDD: RG-254-1
#[test]
fn the_turn_lanes_read_the_pilot_setting_with_the_default_one() {
    // red against the stub: the stored value is ignored
    assert_eq!(TurnSettings::from_texts(Some("3")).turn_lanes, 3);
    assert_eq!(TurnSettings::from_texts(Some("1")).turn_lanes, 1);
    for bad in [None, Some("0"), Some("-1"), Some("x"), Some("")] {
        assert_eq!(TurnSettings::from_texts(bad).turn_lanes, 1, "{bad:?}");
    }
}
