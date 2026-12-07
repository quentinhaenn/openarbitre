//! Store-level tests of the shown word on `session list` (ST-70 T-3; matrix rows 8 to 12, 9b, 11).
//! Sessions are planted as in the wake tests (`W`); the last sign is scripted on the `SimLauncher`
//! and dated from the context clock.

use arbitre_core::{Position, StoredStatus};

use super::*;

const NOW: u64 = 100_000_000;
const MIN: u64 = 60_000;

/// A fixture at `NOW` with a baseline poll written.
fn at_now(tag: &str) -> W {
    let w = w_with(tag, SimLauncher::new());
    w.clock.set(NOW);
    w.refresh();
    w
}

/// An active session `id`, refreshed so that it carries the tool's conversation id.
fn active(w: &W, id: &str) {
    w.session(id, "c", BUSY);
    w.refresh();
}

fn ask(w: &W, id: &str, session: &str, form: &str, to: Recipient, verified: &str) {
    w.gesture(id, session, to, &[]);
    w.put(
        "gesture",
        id,
        vec![("form", form.into()), ("verified", verified.into())],
    );
}

fn word(w: &W, id: &str) -> String {
    txt(&w.session_row(id), "shown")
}

fn set_status(w: &W, id: &str, to: StoredStatus) {
    let ctx = w.ctx();
    let op = ItemOp::SetStatus { id: id.into(), to };
    block_on(ctx.store.apply_items(&[], &[op]))
        .unwrap()
        .unwrap();
}

/// A last sign `ms` before the clock of the next call (`ctx` advances it by 1).
fn sign(w: &W, name: &str, ms: u64) {
    w.sim.set_last_sign(name, w.clock.now() + 1 - ms);
}

#[test]
fn a_decision_waits_for_an_answer_until_it_is_answered_rows_8_9() {
    let w = at_now("decision");
    active(&w, "s-a");
    active(&w, "s-b");
    assert_eq!(word(&w, "s-a"), "working");
    ask(&w, "g-1", "s-a", "decision", Recipient::Pilot, "1");
    assert_eq!(word(&w, "s-a"), "waiting_answer");
    assert_eq!(word(&w, "s-b"), "working");
    set_status(&w, "g-1", StoredStatus::Done);
    assert_eq!(word(&w, "s-a"), "working");
}

#[test]
fn a_by_hand_step_waits_for_an_answer_row_8() {
    let w = at_now("by-hand");
    active(&w, "s-a");
    ask(&w, "g-1", "s-a", "by_hand", Recipient::Pilot, "1");
    assert_eq!(word(&w, "s-a"), "waiting_answer");
}

#[test]
fn an_authorize_waits_for_permission_until_the_go_or_the_send_back_row_9() {
    let w = at_now("authorize");
    active(&w, "s-a");
    ask(&w, "g-1", "s-a", "authorize", Recipient::Pilot, "1");
    assert_eq!(word(&w, "s-a"), "waiting_permission");
    w.regrant("g-1", 5);
    assert_eq!(word(&w, "s-a"), "working");
    w.regrant("g-1", 0);
    assert_eq!(word(&w, "s-a"), "waiting_permission");
    // sent back to the agent: the recipient changes
    let ctx = w.ctx();
    let op = ItemOp::SetRecipient {
        id: "g-1".into(),
        to: Recipient::Agent,
    };
    block_on(ctx.store.apply_items(&[], &[op]))
        .unwrap()
        .unwrap();
    assert_eq!(word(&w, "s-a"), "working");
}

#[test]
fn a_request_addressed_to_the_agent_is_no_ask_row_9() {
    let w = at_now("agent");
    active(&w, "s-a");
    ask(&w, "g-1", "s-a", "decision", Recipient::Agent, "1");
    assert_eq!(word(&w, "s-a"), "working");
}

#[test]
fn an_unproven_or_unnamed_depositor_gives_no_ask_row_10() {
    let w = at_now("unproven");
    active(&w, "s-a");
    ask(&w, "g-1", "s-a", "decision", Recipient::Pilot, "0");
    ask(&w, "g-2", "", "decision", Recipient::Pilot, "1");
    assert_eq!(word(&w, "s-a"), "working");
}

#[test]
fn an_answer_wins_over_a_permission_in_any_order_row_7() {
    let w = at_now("two");
    active(&w, "s-a");
    ask(&w, "g-1", "s-a", "authorize", Recipient::Pilot, "1");
    ask(&w, "g-2", "s-a", "decision", Recipient::Pilot, "1");
    assert_eq!(word(&w, "s-a"), "waiting_answer");
}

#[test]
fn a_failed_critical_run_asks_for_permission_again_row_9b() {
    let w = at_now("failed");
    active(&w, "s-a");
    ask(&w, "g-1", "s-a", "authorize", Recipient::Pilot, "1");
    w.regrant("g-1", 5);
    assert_eq!(word(&w, "s-a"), "working");
    // the run failed: the go is consumed, the item stays active
    w.regrant("g-1", 0);
    assert_eq!(word(&w, "s-a"), "waiting_permission");
}

#[test]
fn an_ended_session_shows_no_wait_even_with_an_ask_rows_5_6() {
    let w = at_now("ended");
    w.session("s-a", "c", STOPPED);
    w.refresh();
    ask(&w, "g-1", "s-a", "decision", Recipient::Pilot, "1");
    assert_eq!(word(&w, "s-a"), "finished");
}

#[test]
fn silence_after_thirty_minutes_with_its_age_row_11() {
    let w = at_now("silent");
    active(&w, "s-a");
    active(&w, "s-b");
    sign(&w, "oa-s-a", 31 * MIN);
    sign(&w, "oa-s-b", 29 * MIN);
    let (a, b) = (w.session_row("s-a"), w.session_row("s-b"));
    assert_eq!(
        (txt(&a, "shown"), txt(&b, "shown")),
        ("silent".into(), "working".into())
    );
    assert_eq!(num(&a, "silent_secs"), 1860);
    let Value::Object(b) = b else { panic!() };
    assert!(!b.contains_key("silent_secs"));
}

#[test]
fn the_threshold_is_exact_to_the_millisecond_row_2() {
    let w = at_now("edge");
    active(&w, "s-a");
    sign(&w, "oa-s-a", 30 * MIN);
    assert_eq!(word(&w, "s-a"), "working");
    sign(&w, "oa-s-a", 30 * MIN + 1);
    let row = w.session_row("s-a");
    assert_eq!(txt(&row, "shown"), "silent");
    assert_eq!(num(&row, "silent_secs"), 1800);
}

#[test]
fn no_readable_sign_or_a_future_one_is_never_silent_row_11() {
    let w = at_now("nosign");
    active(&w, "s-a");
    assert_eq!(word(&w, "s-a"), "working");
    w.sim.set_last_sign("oa-s-a", NOW * 2);
    assert_eq!(word(&w, "s-a"), "working");
}

#[test]
fn only_a_running_session_reads_its_sign_row_4() {
    let w = at_now("idle");
    w.session("s-a", "c", IDLE);
    w.refresh();
    w.sim.set_last_sign("oa-s-a", 1);
    assert_eq!(word(&w, "s-a"), "idle");
}

#[test]
fn the_list_changes_nothing_and_keeps_the_state_column_row_12() {
    let w = at_now("pure");
    active(&w, "s-a");
    ask(&w, "g-1", "s-a", "decision", Recipient::Pilot, "1");
    let writes = || {
        let all = block_on(w.store.writes_since(Position::START))
            .unwrap()
            .unwrap();
        all.len()
    };
    let (n, first) = (writes(), w.session_row("s-a"));
    assert_eq!(w.session_row("s-a"), first);
    assert_eq!(writes(), n);
    assert_eq!(txt(&first, "state"), "active");
}
