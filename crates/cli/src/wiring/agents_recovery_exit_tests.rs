//! ST-216 T-9 (RG-216-20 wiring, scenarios 1 and 2): a session's exit or silence changes nothing
//! in the work item's W state. Guards on S-A1's behaviour; they go red if a poll or an alert
//! ever touches `phases`, `history` or `end`.

use anvil_agents::chantier::Chantier;

use super::*;

/// The decoded work item `c` as fields, whatever its key.
fn w_fields(w: &W, c: &str) -> Vec<(&'static str, String)> {
    let ctx = w.ctx();
    let rows = block_on(ctx.store.records("chantier")).unwrap().unwrap();
    let (_, st) = rows
        .into_iter()
        .find(|(k, _)| k == c || k.ends_with(&format!("/{c}")))
        .expect("the work item");
    Chantier::decode(|k| st.text(k))
        .unwrap()
        .expect("a record")
        .fields()
}

/// `c` open with a session `s-a` of its current attempt, seen by one poll.
fn world(tag: &str, words: (&str, &str, &str)) -> W {
    let w = w(tag);
    w.open("c", "story-writer");
    w.session("s-a", "c", words);
    w.set("s-a", "attempt", "1");
    w.set("s-a", "started_at", "0");
    w.refresh();
    w
}

fn resume(w: &W) -> Result<Value, ActionError> {
    w.call(
        "agents.chantier.decide",
        &[("chantier", "c"), ("option", "resume")],
    )
}

#[test]
fn session_dying_leaves_phase_and_history_equal_and_resume_accepted() {
    let w = world("exit-1", BUSY);
    let before = w_fields(&w, "c");
    assert_ne!(w.field("session", "s-a", "state"), "not_found");
    w.sim.vanish("an-s-a", 0);
    w.clock.advance(120_000); // past the listing grace (RG-216-30)
    w.refresh();
    assert_eq!(w.field("session", "s-a", "state"), "not_found");
    assert_eq!(w_fields(&w, "c"), before, "W is untouched by the exit");
    resume(&w).expect("every session of the attempt has ended");
    let after = w_fields(&w, "c");
    assert_ne!(after, before, "the resume itself is the only move");
}

#[test]
fn inactive_without_return_raises_alert_phase_unchanged() {
    let w = world("exit-2", IDLE);
    let before = w_fields(&w, "c");
    w.clock.advance(120_000);
    w.refresh();
    assert_eq!(
        txt(&w.session_row("s-a"), "alert"),
        "ended without returning"
    );
    assert_eq!(w_fields(&w, "c"), before, "the alert is not a W event");
    // the session is idle, not ended: S-A1's rule holds until it is stopped
    let e = resume(&w).expect_err("a live session of the attempt");
    assert_eq!(e.id(), "phase_transition_refused");
    assert_eq!(w_fields(&w, "c"), before);
    w.set("s-a", "state", "stopped");
    resume(&w).expect("stopped: every session has ended");
}
