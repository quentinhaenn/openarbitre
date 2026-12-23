//! ST-194: the `ended without returning` alert on `agents.session.list`.

use anvil_agents::chantier::{Chantier, builtin_full};

use super::*;

fn alert(w: &W, id: &str) -> String {
    txt(&w.session_row(id), "alert")
}

/// An idle session `id` of work item `c` in `role`; the work item has a record.
fn idle(w: &W, id: &str, c: &str, role: &str) {
    w.session(id, c, IDLE);
    w.set(id, "role", role);
    let rec = Chantier::create(&builtin_full(), "pilot", 1);
    w.put("chantier", c, rec.fields());
    w.refresh();
}

fn submitted_by(w: &W, c: &str, by: &str) {
    let rec = Chantier::create(&builtin_full(), "pilot", 1)
        .submit("story-writer", by, 5)
        .unwrap()
        .next;
    let mut fields = rec.fields();
    fields.push(("repo", "/w".into()));
    w.put("chantier", c, fields);
}

/// `alert` read with two projects: `p1` owns `/w`, `p2` owns `/x`.
fn alert_of_two(w: &W, id: &str) -> String {
    let p = |name: &str, repo: &str| anvil_core::ProjectRef {
        name: name.into(),
        repos: vec![repo.into()],
    };
    let ctx = Context {
        projects: Box::leak(vec![p("p1", "/w"), p("p2", "/x")].into_boxed_slice()),
        ..w.ctx()
    };
    let agents = w.agents();
    let run: LocalBoxFuture<'_, _> = agents.execute("agents.session.list", val(&[]), &ctx);
    let out = block_on(run).expect("ready").unwrap();
    let row = items(&out, "sessions")
        .into_iter()
        .find(|r| txt(r, "id") == id);
    txt(&row.expect("a row"), "alert")
}

/// A report point of `chantier`, deposited by `session`.
fn point_by(w: &W, id: &str, chantier: &str, session: &str) {
    let fields = vec![
        ("form", "point".into()),
        ("chantier", chantier.into()),
        ("session", session.into()),
    ];
    w.put("gesture", id, fields);
}

#[test]
fn a_submit_on_a_work_item_keyed_by_project_clears_it() {
    let w = w("ended-scoped");
    idle(&w, "s-a", "c", "story-writer");
    submitted_by(&w, &anvil_agents::key::scoped("p1", "c"), "s-a");
    assert_eq!(alert(&w, "s-a"), "");
}

#[test]
fn a_submit_on_a_homonym_of_another_project_does_not_clear_it() {
    let w = w("ended-homonym");
    idle(&w, "s-a", "c", "story-writer");
    submitted_by(&w, &anvil_agents::key::scoped("p2", "c"), "s-a");
    assert_eq!(alert(&w, "s-a"), "ended without returning");
}

#[test]
fn a_report_point_clears_it_only_from_its_own_project() {
    let w = w("ended-points");
    idle(&w, "s-a", "c", "story-writer");
    idle(&w, "s-b", "c", "story-writer");
    w.set("s-b", "repo", "/x");
    point_by(&w, "pt-b", "c", "s-b");
    assert_eq!(alert_of_two(&w, "s-a"), "ended without returning");
    idle(&w, "s-c", "c", "story-writer");
    point_by(&w, "pt-c", "c", "s-c");
    assert_eq!(alert_of_two(&w, "s-a"), "");
}

// CTDD: ST-194: a point that cannot be placed in a project proves nothing
#[test]
fn a_report_point_of_an_unknown_session_or_project_clears_nobody() {
    let w = w("ended-unplaced");
    idle(&w, "s-a", "c", "story-writer");
    point_by(&w, "pt-gone", "c", "s-gone");
    assert_eq!(alert_of_two(&w, "s-a"), "ended without returning");
    // no project owns `/nowhere`, for the depositor nor for its neighbour
    for id in ["s-x", "s-y"] {
        idle(&w, id, "c", "story-writer");
        w.set(id, "repo", "/nowhere");
    }
    point_by(&w, "pt-x", "c", "s-x");
    for id in ["s-a", "s-y"] {
        assert_eq!(alert_of_two(&w, id), "ended without returning", "{id}");
    }
}

#[test]
fn an_idle_session_that_returned_nothing_is_alerted_st194() {
    let w = w("ended-1");
    idle(&w, "s-a", "c", "story-writer");
    assert_eq!(alert(&w, "s-a"), "ended without returning");
}

#[test]
fn a_submit_of_its_own_clears_it_but_not_anothers_st194() {
    let w = w("ended-2");
    idle(&w, "s-a", "c", "story-writer");
    idle(&w, "s-b", "c", "story-writer");
    submitted_by(&w, "c", "s-a");
    assert_eq!(alert(&w, "s-a"), "");
    assert_eq!(alert(&w, "s-b"), "ended without returning");
}

#[test]
fn a_gesture_it_deposited_clears_it_st194() {
    let w = w("ended-3");
    idle(&w, "s-a", "c", "story-writer");
    w.gesture("g-1", "s-a", Recipient::Pilot, &[]);
    assert_eq!(alert(&w, "s-a"), "");
}

#[test]
fn a_stopped_or_confined_or_orchestrating_session_is_never_alerted_st194() {
    let w = w("ended-4");
    w.session("s-a", "c", STOPPED);
    idle(&w, "s-b", "c", "setup");
    idle(&w, "s-c", "c", "inbox-triager");
    idle(&w, "s-d", "c", "story-writer");
    w.set("s-d", "orchestrates", "p1");
    w.refresh();
    for id in ["s-a", "s-b", "s-c", "s-d"] {
        assert_eq!(alert(&w, id), "", "{id}");
    }
}

#[test]
fn a_busy_session_is_not_alerted_st194() {
    let w = w("ended-5");
    w.session("s-a", "c", BUSY);
    w.refresh();
    assert_eq!(alert(&w, "s-a"), "");
}

#[test]
fn a_report_point_of_its_work_item_clears_it_st194() {
    let w = w("ended-6");
    idle(&w, "s-a", "c", "story-writer");
    idle(&w, "s-b", "other", "story-writer");
    // `point` is a list input: `W::call` only builds strings.
    let mut input = val(&[("chantier", "c")]);
    if let Value::Object(o) = &mut input {
        o.insert(
            "point".into(),
            Value::List(vec![Value::Str("k=a point".into())]),
        );
    }
    let (agents, ctx) = (w.agents(), w.ctx());
    let run: LocalBoxFuture<'_, _> = agents.execute("agents.report", input, &ctx);
    block_on(run).expect("ready").unwrap();
    assert_eq!(alert(&w, "s-a"), "");
    assert_eq!(alert(&w, "s-b"), "ended without returning");
}
