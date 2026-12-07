//! ST-38a T-2: the simulator behaves as scripted; PROP-ST38a-1 (permission wait alerted in
//! under 60 s) against the sim and the pure rules.

use std::time::Duration;

use arbitre_agents::launcher::*;
use arbitre_agents::session::*;
use proptest::prelude::*;

const T: Duration = Duration::from_secs(8);

fn spec(name: &str) -> LaunchSpec {
    LaunchSpec {
        name: name.into(),
        copy: "/c".into(),
        ..LaunchSpec::default()
    }
}

#[test]
fn accept_lists_the_session_and_records_the_spec() {
    let sim = SimLauncher::new();
    let r = sim.launch(&spec("oa-s-1")).unwrap();
    assert_eq!(r, "sim-1");
    let seen = sim.read(T).unwrap();
    assert_eq!(seen.len(), 1);
    assert_eq!(
        (seen[0].tool_ref.as_str(), seen[0].name.as_str()),
        ("sim-1", "oa-s-1")
    );
    assert_eq!(sim.launched()[0].copy, "/c");
}

#[test]
fn refuse_and_untrusted_launch_nothing() {
    let sim = SimLauncher::new();
    sim.set_mode(Mode::Refuse("no".into()));
    assert_eq!(
        sim.launch(&spec("a")),
        Err(LaunchError::Refused("no".into()))
    );
    sim.set_mode(Mode::Untrusted);
    assert_eq!(sim.launch(&spec("a")), Err(LaunchError::Untrusted));
    assert_eq!(sim.read(T).unwrap(), vec![]);
    assert_eq!(sim.launched(), vec![]);
}

#[test]
fn a_hung_read_fails_and_the_next_one_works() {
    let sim = SimLauncher::new();
    sim.launch(&spec("a")).unwrap();
    sim.set_read_error(Some(ReadError::Timeout));
    assert_eq!(sim.read(T), Err(ReadError::Timeout));
    sim.set_read_error(None);
    assert_eq!(sim.read(T).unwrap().len(), 1);
}

#[test]
fn script_vanish_and_stop_follow_the_clock() {
    let sim = SimLauncher::new();
    sim.set_now(1_000);
    sim.launch(&spec("a")).unwrap();
    sim.script("a", 5_000, "waiting", "blocked", "permission prompt");
    sim.vanish("a", 9_000);
    sim.set_now(4_999);
    assert_eq!(sim.read(T).unwrap()[0].status.as_deref(), Some("busy"));
    sim.set_now(5_000);
    assert_eq!(
        sim.read(T).unwrap()[0].waiting_for.as_deref(),
        Some("permission prompt")
    );
    sim.set_now(9_000);
    assert_eq!(sim.read(T).unwrap(), vec![]);
    let sim = SimLauncher::new();
    sim.launch(&spec("b")).unwrap();
    sim.stop("sim-1").unwrap();
    let o = &sim.read(T).unwrap()[0];
    assert_eq!(o.state.as_deref(), Some("stopped"));
    assert_eq!(sim.stopped(), ["sim-1"]);
    assert!(sim.stop("nope").is_err());
}

#[test]
fn capabilities_can_be_removed() {
    let sim = SimLauncher::new().without(Capability::Restrict);
    assert!(sim.capabilities().contains(&Capability::Launch));
    assert!(!sim.capabilities().contains(&Capability::Restrict));
}

/// Polls every `P_SESSION` until the alert is raised; returns the time of the poll.
fn first_alert(wait_at: u64, offset: u64, fail_first: u32) -> Option<u64> {
    let sim = SimLauncher::new();
    sim.launch(&spec("a")).unwrap();
    sim.script("a", wait_at, "waiting", "blocked", "permission prompt");
    let mut tracked = Tracked {
        id: "s".into(),
        tool_ref: Some("sim-1".into()),
        state: None,
        vocabulary_unknown: false,
        resuming: false,
    };
    let (mut now, mut n) = (offset, 0);
    while now <= wait_at + 120_000 {
        sim.set_now(now);
        sim.set_read_error((n < fail_first).then_some(ReadError::Timeout));
        n += 1;
        for u in plan_poll(std::slice::from_ref(&tracked), &sim.read(T)) {
            if u.alert == Some(Alert::WaitingPermission) {
                return Some(now);
            }
            tracked.state = Some(u.state);
            tracked.vocabulary_unknown = u.vocabulary_unknown;
        }
        now += P_SESSION_SECS * 1000;
    }
    None
}

proptest! {
    // PROP-ST38a-1: wait at t, alert at the first good poll after t: within P + T_READ < 60 s.
    #[test]
    fn a_permission_wait_is_alerted_within_sixty_seconds(wait_at in 0u64..1_000_000, offset in 0u64..10_000) {
        let at = first_alert(wait_at, offset, 0).expect("alerted");
        prop_assert!(at >= wait_at);
        prop_assert!(at - wait_at < (P_SESSION_SECS + T_READ_SECS) * 1000);
        prop_assert!(at - wait_at <= 60_000);
    }
}

#[test]
fn one_failed_read_delays_the_alert_by_one_period_only() {
    let at = first_alert(100_000, 100_000, 1).expect("alerted");
    assert_eq!(at, 110_000);
}

#[test]
fn attach_is_offered_only_once_scripted() {
    let sim = SimLauncher::new();
    assert_eq!(sim.attach("sim-1"), None);
    sim.set_attach("/bin/cat", &["-u"]);
    assert_eq!(
        sim.attach("sim-1"),
        Some((
            "/bin/cat".to_string(),
            vec!["-u".to_string(), "sim-1".to_string()]
        ))
    );
}
