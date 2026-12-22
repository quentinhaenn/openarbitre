//! ST-141: the run ticket's checks and its single use, on a real store.

use anvil_core::{Author, Category, SimClock};

use super::exec_ticket::*;
use crate::store::block_on;

fn ticket() -> Ticket {
    Ticket {
        gesture: "g1".into(),
        pilot: true,
        session: "s1".into(),
        chantier: "c1".into(),
        item: "p-1/c1".into(),
        proven: true,
        expires_at: 31_000,
    }
}

fn id_of(e: &anvil_core::ActionError) -> (Category, &str) {
    (e.category(), e.id())
}

#[test]
fn check_accepts_only_a_live_ticket_for_its_gesture() {
    let t = ticket();
    assert!(check(Some(&t), "g1", 1_000).is_ok());
    assert!(check(Some(&t), "g1", 30_999).is_ok());
    let invalid = (Category::Refusal, "exec_ticket_invalid");
    assert_eq!(id_of(&check(Some(&t), "g1", 31_000).unwrap_err()), invalid);
    assert_eq!(id_of(&check(Some(&t), "g2", 1_000).unwrap_err()), invalid);
    assert_eq!(id_of(&check(None, "g1", 1_000).unwrap_err()), invalid);
}

#[test]
fn a_ticket_is_redeemed_once_with_its_fields() {
    let dir = std::env::temp_dir().join(format!("anvil-ticket-once-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let sqlite = crate::store::open(&dir.join("s.db")).expect("store");
    let clock = SimClock::new(1_000);
    let store = anvil_core::ModuleStore::new(&sqlite, "agents", Author::System, &clock);
    let id = block_on(issue(&store, &ticket())).unwrap().unwrap();
    assert_eq!(id.len(), 32);
    assert!(id.bytes().all(|b| b.is_ascii_hexdigit()), "{id}");
    let got = block_on(redeem(&store, &id, "g1", 1_000)).unwrap().unwrap();
    assert_eq!(got, ticket());
    let again = block_on(redeem(&store, &id, "g1", 1_000))
        .unwrap()
        .unwrap_err();
    assert_eq!(id_of(&again), (Category::Refusal, "exec_ticket_invalid"));
}

#[test]
fn a_refused_redeem_keeps_the_ticket_and_unknown_ids_are_refused() {
    let dir = std::env::temp_dir().join(format!("anvil-ticket-keep-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let sqlite = crate::store::open(&dir.join("s.db")).expect("store");
    let clock = SimClock::new(1_000);
    let store = anvil_core::ModuleStore::new(&sqlite, "agents", Author::System, &clock);
    let id = block_on(issue(&store, &ticket())).unwrap().unwrap();
    let invalid = (Category::Refusal, "exec_ticket_invalid");
    for (who, gesture, now) in [(&id, "g2", 1_000), (&id, "g1", 31_000)] {
        let e = block_on(redeem(&store, who, gesture, now))
            .unwrap()
            .unwrap_err();
        assert_eq!(id_of(&e), invalid, "{gesture} {now}");
    }
    let unknown = "0".repeat(32);
    let e = block_on(redeem(&store, &unknown, "g1", 1_000))
        .unwrap()
        .unwrap_err();
    assert_eq!(id_of(&e), invalid);
    // the refusals above did not spend it
    let got = block_on(redeem(&store, &id, "g1", 30_999))
        .unwrap()
        .unwrap();
    assert_eq!(got.gesture, "g1");
}

#[test]
fn two_tickets_get_different_ids() {
    let dir = std::env::temp_dir().join(format!("anvil-ticket-ids-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let sqlite = crate::store::open(&dir.join("s.db")).expect("store");
    let clock = SimClock::new(1_000);
    let store = anvil_core::ModuleStore::new(&sqlite, "agents", Author::System, &clock);
    let a = block_on(issue(&store, &ticket())).unwrap().unwrap();
    let b = block_on(issue(&store, &ticket())).unwrap().unwrap();
    assert_ne!(a, b);
}

#[test]
fn a_ticket_takes_pilot_and_session_from_the_principal_never_the_environment() {
    use anvil_core::Principal;
    let of = |p: &Principal| {
        let t = for_call(p, "g1", "c1", 1_000);
        (t.pilot, t.session, t.gesture, t.chantier, t.expires_at)
    };
    let s = |x: &str| x.to_string();
    assert_eq!(
        of(&Principal::Pilot),
        (true, s(""), s("g1"), s("c1"), 31_000)
    );
    let agent = Principal::Agent {
        session: Some("s1".into()),
    };
    assert_eq!(of(&agent), (false, s("s1"), s("g1"), s("c1"), 31_000));
    assert_eq!(
        of(&Principal::LocalCli),
        (false, s(""), s("g1"), s("c1"), 31_000)
    );
}
