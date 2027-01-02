//! ST-208 T-5, T-6: the pilot routes with `rev` and `digest`, replay, the two-step submit, the
//! fence, the closing push and `launch_gate` by attempt, on F-STORE profiles and hand-built
//! records (RG-208-6..26, 48, 49). Seams, not threads, order competing events. Red until phase 7.

use std::rc::Rc;

use anvil_agents::chantier::{Actor, Chantier, Cite, CiteTarget, Entry, Side};
use sha2::{Digest, Sha256};

use super::super::end::{Closed, Merged, close_merged};
use super::tests::{Fx, fx, fx_builtin, one_named, refused, val};
use super::*;
use crate::store::block_on;

#[path = "../../tests/support/mvp_store_snapshot.rs"]
mod snapshot;

// ---- helpers ----

/// `fx` with the repository `/r` known to the simulated Git, so a launch can copy it.
fn world(tag: &str) -> Fx {
    let f = fx(tag);
    f.agents.repo.add("/r", "main", "h0");
    f
}

fn world_builtin(tag: &str) -> Fx {
    let f = fx_builtin(tag);
    f.agents.repo.add("/r", "main", "h0");
    f
}

/// Session `id` proves itself by its token: a call as that session passes `caller`. The token
/// goes in the process environment: this suite runs under nextest (one process per test).
fn prove(f: &Fx, id: &str) {
    let token = "bound-token";
    f.put_field(
        "session",
        id,
        "digest",
        &super::session::token_digest(token),
    );
    unsafe { std::env::set_var("ANVIL_SESSION_TOKEN", token) };
}

/// A fixture whose registry owns the F-STORE repository, with the profile planted.
fn planted(tag: &str, profile: &str) -> Fx {
    let mut f = fx_builtin(tag);
    f.projects = one_named("p", vec![snapshot::REPO.into()]).to_vec();
    f.agents.repo.add(snapshot::REPO, "main", "h0");
    snapshot::plant(&f.store, "p", profile);
    snapshot::plant_sim(&f.sim, profile);
    f
}

fn get<'a>(v: &'a Value, k: &str) -> &'a Value {
    let Value::Object(o) = v else {
        panic!("object: {v:?}")
    };
    o.get(k).unwrap_or_else(|| panic!("no `{k}` in {v:?}"))
}

fn int(v: &Value, k: &str) -> i64 {
    match get(v, k) {
        Value::Int(n) => *n,
        other => panic!("{k}: {other:?}"),
    }
}

fn text(v: &Value, k: &str) -> String {
    match get(v, k) {
        Value::Str(s) => s.clone(),
        other => panic!("{k}: {other:?}"),
    }
}

fn flag(v: &Value, k: &str) -> bool {
    matches!(get(v, k), Value::Bool(true))
}

/// `name` with `kv` and an explicit `rev`.
fn at_rev(f: &Fx, name: &str, kv: &[(&str, &str)], rev: i64) -> Result<Value, ActionError> {
    let mut args = val(kv, &[]);
    if let Value::Object(o) = &mut args {
        o.insert("rev".into(), Value::Int(rev));
    }
    f.run_as(None, name, args)
}

fn len(f: &Fx, c: &str) -> i64 {
    f.get(c).history.len() as i64
}

fn lazy_digest(base: &str) -> String {
    hex(&Sha256::digest(format!("{base}\n")))
}

/// `(session id, attempt text)` of every session record of `c`.
fn sessions_of(f: &Fx, c: &str) -> Vec<(String, String)> {
    let ctx = f.ctx(None);
    let rows = block_on(ctx.store.records("session")).unwrap().unwrap();
    let mut out: Vec<(String, String)> = rows
        .into_iter()
        .filter(|(_, st)| st.text("chantier").as_deref() == Some(c))
        .map(|(id, st)| (id, st.text("attempt").unwrap_or_default()))
        .collect();
    out.sort();
    out
}

fn rec(f: &Fx, id: &str) -> Rec {
    let ctx = f.ctx(None);
    let all = block_on(recs(&ctx.store)).unwrap().unwrap();
    all.into_iter()
        .find(|r| anvil_agents::key::unscope(&r.id).1 == id)
        .unwrap_or_else(|| panic!("session {id}"))
}

fn submit(f: &Fx, id: &str, c: &str) -> Result<Value, ActionError> {
    let by = rec(f, id);
    let ctx = f.ctx(None);
    block_on(f.agents.submit_by(&by, c, &ctx)).expect("ready")
}

/// Pushes queued to session `id`: their texts.
fn pushes_to(f: &Fx, id: &str) -> Vec<String> {
    let ctx = f.ctx(None);
    let rows = block_on(ctx.store.records("push")).unwrap().unwrap();
    let to = |st: &anvil_core::RecordState| st.text("session").unwrap_or_default();
    rows.into_iter()
        .filter(|(_, st)| anvil_agents::key::unscope(&to(st)).1 == id || to(st) == id)
        .map(|(_, st)| st.text("text").unwrap_or_default())
        .collect()
}

/// A work item `c` of the legacy cycle with `n` phases validated and the next one handed over
/// (`to_validate`), history length returned.
fn handed(f: &Fx, c: &str, n: usize) -> i64 {
    f.up_to(c, n);
    let role = f.get(c).phases[n].roles[0].clone();
    f.hand_over(c, &role);
    len(f, c)
}

fn entry_of(kind: &str, phase: &str, by: &str, actor: Actor) -> Entry {
    Entry {
        at: 9,
        kind: kind.into(),
        phase: phase.into(),
        by: by.into(),
        actor,
        ..Entry::default()
    }
}

fn data_of(e: &ActionError) -> &Value {
    e.data().expect("error data")
}

// ---- T-5: pilot routes ----

#[test]
fn double_validate_gives_one_entry_and_one_launch() {
    let f = world("bound-double");
    let rev = handed(&f, "c", 1);
    let d = lazy_digest("");
    let kv = [
        ("chantier", "c"),
        ("option", "validate"),
        ("digest", d.as_str()),
    ];
    let first = at_rev(&f, DECIDE, &kv, rev).expect("accepted");
    assert!(!flag(&first, "already"));
    assert_eq!(int(&first, "rev"), rev + 1);
    assert_eq!(len(&f, "c"), rev + 1);
    assert_eq!(sessions_of(&f, "c").len(), 1, "one launch");
    let again = at_rev(&f, DECIDE, &kv, rev).expect("a replay is not an error");
    assert!(flag(&again, "already"));
    assert_eq!(int(&again, "rev"), rev + 1, "position of the keyed entry");
    assert_eq!(len(&f, "c"), rev + 1, "no second entry");
    assert_eq!(sessions_of(&f, "c").len(), 1, "no second launch");
    assert_eq!(f.get("c").history.last().unwrap().kind, "validated");
}

#[test]
fn stale_rev_via_the_route_returns_current_state() {
    let f = planted("bound-stale", "s2");
    assert_eq!(len(&f, "at-10"), 7);
    for stale in [6, 0] {
        let kv = [("chantier", "at-10"), ("phase", "code"), ("project", "p")];
        let e = at_rev(&f, REOPEN, &kv, stale).expect_err("stale");
        assert_eq!(e.id(), "rev_stale", "rev {stale}");
        assert_eq!(int(data_of(&e), "rev"), 7);
        assert_eq!(text(get(data_of(&e), "state"), "current"), "code");
    }
    assert_eq!(len(&f, "at-10"), 7, "nothing written");
}

#[test]
fn validate_with_old_digest_is_gesture_changed() {
    let f = world("bound-digest");
    let rev = handed(&f, "c", 1);
    let mut rec = f.get("c");
    rec.history.last_mut().unwrap().digest = "1".repeat(64);
    f.put("c", &rec);
    let kv = [
        ("chantier", "c"),
        ("option", "validate"),
        ("digest", &"2".repeat(64)),
    ];
    let e = at_rev(&f, DECIDE, &kv, rev).expect_err("changed");
    assert_eq!(e.id(), "gesture_changed");
    assert!(
        e.message().contains("gesture_changed): digest"),
        "{}",
        e.message()
    );
    assert_eq!(len(&f, "c"), rev);
    let kv = [
        ("chantier", "c"),
        ("option", "validate"),
        ("digest", &"1".repeat(64)),
    ];
    assert!(at_rev(&f, DECIDE, &kv, rev).is_ok());
}

#[test]
fn session_end_is_not_pilot_action_and_writes_nothing() {
    let f = world("bound-end");
    f.open("c", "story-writer").unwrap();
    f.session("s-1", "c", "story-writer");
    prove(&f, "s-1");
    let before = f.get("c");
    let mut args = val(&[("chantier", "c")], &[]);
    if let Value::Object(o) = &mut args {
        o.insert("rev".into(), Value::Int(1));
    }
    let r = f.run_as(Some("s-1"), "agents.chantier.end", args);
    assert_eq!(refused(r), "not_pilot_action");
    assert_eq!(f.get("c"), before);
}

/// `c`, every phase validated by sessions `s-0`, the last submit by `last`, branch `an/c/s-1`.
fn merged_ready(f: &Fx, c: &str) {
    f.open(c, "story-writer").unwrap();
    let mut rec = f.get(c);
    for i in 0..6 {
        let role = rec.phases[rec.current().unwrap()].roles[0].clone();
        let by = if i == 5 { "s-1" } else { "s-0" };
        rec = rec.submit(&role, by, 1).unwrap().next;
        rec = rec.decide("validate", 1).unwrap().next;
    }
    f.put(c, &rec);
    let app = f.repo_at("app", "https://github.com/acme/app.git");
    f.put_field("chantier", c, "repo", &app);
    f.session("s-1", c, "codeur");
    f.put_field("session", "s-1", "branch", &format!("an/{c}/s-1"));
}

#[test]
fn reconciler_end_needs_no_rev() {
    let f = world("bound-reconciler");
    merged_ready(&f, "c");
    let ctx = f.ctx(None);
    f.merged_as_validated("c");
    let merged = Merged {
        target: "acme/app#7",
        head_ref: "an/c/s-1",
        fork: false,
    };
    let forge = f.reader();
    let closed = block_on(close_merged(&ctx, &f.dir, &merged, &forge)).expect("ready");
    assert_eq!(closed, Closed::Ended("c".into()));
    let last = f.get("c").history.last().unwrap().clone();
    assert_eq!(last.kind, "ended");
    assert_eq!((last.actor, last.by.as_str()), (Actor::System, "system"));
    assert_eq!(last.event, "", "the system keeps no key");
}

#[test]
fn show_returns_rev_attempt_digest() {
    let f = world("bound-show");
    let rev = handed(&f, "c", 1);
    let shown = f.run(SHOW, &[("chantier", "c")], &[]).unwrap();
    assert_eq!(int(&shown, "rev"), rev);
    assert_eq!(rev, 4);
    assert_eq!(
        int(&shown, "attempt"),
        3,
        "created, submitted, validated: attempt 3"
    );
    assert_eq!(text(&shown, "digest"), lazy_digest(""));
    let listed = f.run(LIST, &[], &[]).unwrap();
    let Value::List(rows) = get(&listed, "chantiers") else {
        panic!()
    };
    let row = rows.iter().find(|r| text(r, "chantier") == "c").unwrap();
    assert_eq!(int(row, "rev"), 4);
}

#[test]
fn s1_item_without_stored_digest_validates_with_the_lazy_digest() {
    // at-12 holds `[created, submitted]`, the submitted entry with no digest (old shape). Its
    // sheet is not a story sheet, so the pilot reads the lazy digest through `show`.
    let f = planted("bound-s1", "s1");
    let shown = f
        .run(SHOW, &[("chantier", "at-12"), ("project", "p")], &[])
        .unwrap();
    assert_eq!((int(&shown, "rev"), int(&shown, "attempt")), (2, 1));
    let d = text(&shown, "digest");
    assert_eq!(d.len(), 64, "{d}");
    assert!(d.bytes().all(|b| b.is_ascii_hexdigit()), "{d}");
    assert_eq!(
        d,
        lazy_digest(""),
        "old entries hold the submitted head in `base`"
    );
}

#[test]
fn pilot_review_change_takes_rev_and_appends_an_entry() {
    let f = world("bound-review");
    f.open("c", "story-writer").unwrap();
    let kv = |l| [("chantier", "c"), ("locator", l)];
    at_rev(&f, REVIEW, &kv("acme/app#7"), 1).expect("accepted");
    let last = f.get("c").history.last().unwrap().clone();
    assert_eq!(f.get("c").history.len(), 2);
    assert_eq!(
        (last.kind.as_str(), last.by.as_str(), last.actor),
        ("reviewed", "pilot", Actor::Pilot)
    );
    assert!(last.event.starts_with("1:review:"), "{}", last.event);
    let e = at_rev(&f, REVIEW, &kv("acme/app#8"), 1).expect_err("stale");
    assert_eq!(e.id(), "rev_stale");
    assert_eq!(f.get("c").review, "acme/app#7");
}

#[test]
fn session_first_review_goes_through_session_fence() {
    let f = world("bound-review-fence");
    f.open("c", "story-writer").unwrap();
    f.session("s-1", "c", "story-writer");
    prove(&f, "s-1");
    let kv = [("chantier", "c"), ("locator", "acme/app#7")];
    let r = f.run_as(Some("s-1"), REVIEW, val(&kv, &[]));
    assert_eq!(
        refused(r),
        "session_fenced",
        "a session without an attempt holds none"
    );
    assert_eq!(f.get("c").review, "");
}

#[test]
fn amend_fences_old_sessions_and_launches_once() {
    let f = world("bound-amend");
    f.up_to("c", 3);
    assert_eq!(len(&f, "c"), 7);
    f.session("s3", "c", "devil-advocate");
    f.put_field("session", "s3", "attempt", "7");
    let list: &[&str] = &["da=devil-advocate", "code=skeleton,codeur"];
    let mut args = val(&[("chantier", "c")], &[("phase", list)]);
    if let Value::Object(o) = &mut args {
        o.insert("rev".into(), Value::Int(7));
    }
    f.run_as(None, AMEND, args).expect("accepted");
    assert_eq!(f.get("c").history.last().unwrap().kind, "amended");
    let shown = f.run(SHOW, &[("chantier", "c")], &[]).unwrap();
    assert_eq!(int(&shown, "attempt"), 8);
    let mine = sessions_of(&f, "c");
    assert_eq!(
        mine.iter().filter(|(_, a)| a == "8").count(),
        1,
        "one launch: {mine:?}"
    );
    assert_eq!(
        mine.iter().filter(|(_, a)| a == "7").count(),
        1,
        "s3 is untouched"
    );
    assert_eq!(refused(submit(&f, "s3", "c")), "session_fenced");
}

#[test]
fn reconciler_moved_item_then_pilot_resume_is_rev_stale_with_state() {
    let f = planted("bound-s4v12", "s4");
    let mut rec = f.get("at-10");
    assert_eq!(rec.history.len(), 7);
    rec.phases[3].state = anvil_agents::chantier::State::Validated;
    rec.phases[4].state = anvil_agents::chantier::State::InProgress;
    rec.history
        .push(entry_of("validated", "code", "system", Actor::System));
    f.put("at-10", &rec);
    let kv = [
        ("chantier", "at-10"),
        ("option", "resume"),
        ("project", "p"),
    ];
    let e = at_rev(&f, DECIDE, &kv, 7).expect_err("the item moved");
    assert_eq!(e.id(), "rev_stale");
    assert_eq!(int(data_of(&e), "rev"), 8);
    assert_eq!(text(get(data_of(&e), "state"), "current"), "review");
}

/// The same pilot payload sent twice at `rev`: the first lands, the second is a replay.
fn twice(
    f: &Fx,
    name: &str,
    kv: &[(&str, &str)],
    lists: &[(&str, &[&str])],
    rev: i64,
) -> (Value, Value) {
    let mut args = val(kv, lists);
    if let Value::Object(o) = &mut args {
        o.insert("rev".into(), Value::Int(rev));
    }
    let first = f.run_as(None, name, args.clone()).expect("accepted");
    let again = f
        .run_as(None, name, args)
        .expect("a replay is not an error");
    (first, again)
}

#[test]
fn reopen_replay_answers_already_with_the_keyed_rev_and_starts_nothing() {
    let f = world("bound-replay-reopen");
    f.up_to("c", 3);
    assert_eq!(len(&f, "c"), 7);
    let (first, again) = twice(&f, REOPEN, &[("chantier", "c"), ("phase", "da")], &[], 7);
    assert!(!flag(&first, "already"));
    assert_eq!(len(&f, "c"), 8);
    let launched = sessions_of(&f, "c").len();
    assert!(flag(&again, "already"));
    assert_eq!(int(&again, "rev"), 8, "position of the keyed entry");
    assert_eq!(len(&f, "c"), 8, "no second entry");
    assert_eq!(sessions_of(&f, "c").len(), launched, "no second launch");
}

#[test]
fn extend_cap_is_part_of_the_replay_key() {
    let f = world_builtin("bound-replay-extend-cap");
    f.open("c", "planner").unwrap();
    f.hand_over("c", "planner");
    let rev = len(&f, "c");
    let plain = [("chantier", "c"), ("option", "resume")];
    let first = at_rev(&f, DECIDE, &plain, rev).expect("accepted");
    assert!(!flag(&first, "already"));
    let again = at_rev(&f, DECIDE, &plain, rev).expect("replay");
    assert!(flag(&again, "already"), "same plain resume is a replay");
    let kv = [
        ("chantier", "c"),
        ("option", "resume"),
        ("extend_cap", "true"),
    ];
    let out = at_rev(&f, DECIDE, &kv, rev);
    assert_eq!(refused(out), "rev_stale", "another key: not a replay");
    assert_eq!(len(&f, "c"), rev + 1, "nothing written");
}

#[test]
fn amend_replay_answers_already_with_the_keyed_rev_and_starts_nothing() {
    let f = world("bound-replay-amend");
    f.up_to("c", 3);
    let list: &[&str] = &["da=devil-advocate", "code=skeleton,codeur"];
    let (first, again) = twice(&f, AMEND, &[("chantier", "c")], &[("phase", list)], 7);
    assert!(!flag(&first, "already"));
    assert_eq!(len(&f, "c"), 8);
    let launched = sessions_of(&f, "c").len();
    assert!(flag(&again, "already"));
    assert_eq!(int(&again, "rev"), 8, "position of the keyed entry");
    assert_eq!(len(&f, "c"), 8, "no second entry");
    assert_eq!(sessions_of(&f, "c").len(), launched, "no second launch");
}

#[test]
fn review_replay_gives_the_review_and_keyed_rev_without_already() {
    let f = world("bound-replay-review");
    f.open("c", "story-writer").unwrap();
    let kv = [("chantier", "c"), ("locator", "acme/app#7")];
    let (first, again) = twice(&f, REVIEW, &kv, &[], 1);
    assert!(!matches!(first, Value::Object(ref o) if o.contains_key("already")));
    assert_eq!(len(&f, "c"), 2);
    assert_eq!(text(&again, "review"), "acme/app#7");
    assert_eq!(int(&again, "rev"), 2, "position of the keyed entry");
    assert!(
        !matches!(again, Value::Object(ref o) if o.contains_key("already")),
        "a review replay carries no `already`"
    );
    assert_eq!(len(&f, "c"), 2, "no second entry");
    assert_eq!(f.get("c").review, "acme/app#7");
}

#[test]
fn review_replay_gives_the_keyed_locator_after_a_later_review_moved_it_f_7() {
    let f = world("bound-replay-review-moved");
    f.open("c", "story-writer").unwrap();
    let a = [("chantier", "c"), ("locator", "acme/app#7")];
    at_rev(&f, REVIEW, &a, 1).unwrap();
    at_rev(
        &f,
        REVIEW,
        &[("chantier", "c"), ("locator", "acme/app#8")],
        2,
    )
    .unwrap();
    let again = at_rev(&f, REVIEW, &a, 1).unwrap();
    assert_eq!(text(&again, "review"), "acme/app#7");
    assert_eq!(int(&again, "rev"), 2, "position of the keyed entry");
    assert_eq!(f.get("c").review, "acme/app#8", "nothing moved back");
    assert_eq!(len(&f, "c"), 3);
}

/// A `rev_stale` refusal of `c` claiming `rev` with the state `marker`, through `restate`.
fn restated(f: &Fx, rev: i64, input: &[(&str, &str)]) -> Value {
    let data = object([
        ("rev", Value::Int(rev)),
        ("state", Value::Str("marker".into())),
    ]);
    let err = ActionError::refusal("rev_stale", "stale").with_data(data);
    let ctx = f.ctx(None);
    let e = block_on(f.agents.restate(&ctx, &val(input, &[]), Err(err)))
        .unwrap()
        .expect_err("still refused");
    assert_eq!(e.id(), "rev_stale");
    get(e.data().unwrap(), "state").clone()
}

#[test]
fn restate_keeps_the_state_read_under_the_lock_unless_the_item_is_still_at_that_rev_f_6() {
    let f = world("bound-restate");
    f.up_to("c", 1);
    let now = f.get("c").rev() as i64;
    let moved = restated(&f, now - 1, &[("chantier", "c")]);
    assert_eq!(moved, Value::Str("marker".into()), "the item moved on");
    let unknown = restated(&f, now, &[("chantier", "nope")]);
    assert_eq!(unknown, Value::Str("marker".into()), "nothing to read");
    let same = restated(&f, now, &[("chantier", "c")]);
    assert_eq!(
        int(&same, "rev"),
        now,
        "the same snapshot, as `show` gives it"
    );
}

/// `name` as the pilot with `rev` and `cites` exactly as given (`None` sends no `cites`).
fn with_cites(f: &Fx, name: &str, cites: Option<Value>) -> Result<Value, ActionError> {
    let mut args = val(
        &[
            ("chantier", "at-10"),
            ("phase", "code"),
            ("option", "resume"),
            ("project", "p"),
        ],
        &[],
    );
    if let Value::Object(o) = &mut args {
        o.insert("rev".into(), Value::Int(7));
        if let Some(c) = cites {
            o.insert("cites".into(), c);
        }
    }
    let ctx = f.ctx(None);
    block_on(f.agents.execute(name, args, &ctx)).expect("ready")
}

#[test]
fn cites_is_required_on_decide_and_reopen_and_must_be_a_list_of_strings() {
    for name in [DECIDE, REOPEN] {
        let bad = [
            (None, "cites"),
            (Some(Value::Str("x".into())), "cites"),
            (Some(Value::List(vec![Value::Int(1)])), "cites[0]"),
        ];
        for (cites, field) in bad {
            let f = planted("bound-cites-required", "s2");
            let e = with_cites(&f, name, cites.clone()).expect_err("input_invalid");
            assert_eq!(e.id(), "input_invalid", "{name} {cites:?}");
            assert_eq!(text(data_of(&e), "field"), field, "{name} {cites:?}");
            assert_eq!(len(&f, "at-10"), 7, "nothing written");
        }
        let f = planted("bound-cites-empty", "s2");
        // an empty list passes the shape check: `reopen` is accepted, `decide resume` is
        // refused later by the table (the item is not waiting), never as `input_invalid`
        let r = with_cites(&f, name, Some(Value::List(vec![])));
        if name == REOPEN {
            r.expect("an empty list is valid");
            assert_eq!(len(&f, "at-10"), 8);
        } else {
            assert_eq!(refused(r), "phase_transition_refused");
        }
    }
}

/// One citation as the catalogue takes it: a JSON text per list item (an input list is scalar).
fn cite_value(pr: &str) -> Value {
    Value::Str(format!(
        r#"{{"pr":"{pr}","head":"H1","path":"src/share.rs","side":"head","lines":{{"start":40,"end":44}}}}"#
    ))
}

#[test]
fn reopen_code_with_citation_starts_new_attempt_against_h1() {
    let f = planted("bound-s2v13", "s2");
    let kv = [
        ("chantier", "at-10"),
        ("locator", "acme/app#33"),
        ("project", "p"),
    ];
    f.run(REVIEW, &kv, &[]).expect("the pilot gives the review");
    let rev = len(&f, "at-10");
    let mut args = val(
        &[("chantier", "at-10"), ("phase", "code"), ("project", "p")],
        &[],
    );
    if let Value::Object(o) = &mut args {
        o.insert("rev".into(), Value::Int(rev));
        o.insert("cites".into(), Value::List(vec![cite_value("acme/app#33")]));
    }
    f.run_as(None, REOPEN, args).expect("accepted");
    let last = f.get("at-10").history.last().unwrap().clone();
    assert_eq!(
        (last.kind.as_str(), last.phase.as_str()),
        ("reopened", "code")
    );
    assert_eq!(
        last.attempt as i64,
        rev + 1,
        "a new attempt starts at the entry"
    );
    assert!(
        last.event.starts_with(&format!("{rev}:reopen-code:")),
        "{}",
        last.event
    );
    let want = Cite {
        pr: "acme/app#33".into(),
        target: CiteTarget::Lines {
            head: "H1".into(),
            path: "src/share.rs".into(),
            side: Side::Head,
            start: 40,
            end: 44,
        },
    };
    assert_eq!(last.cites, vec![want]);
    let shown = f
        .run(SHOW, &[("chantier", "at-10"), ("project", "p")], &[])
        .unwrap();
    assert_eq!(int(&shown, "attempt"), rev + 1);
}

#[test]
fn released_session_submit_is_session_fenced_s1_v14() {
    let f = planted("bound-s1v14", "s1");
    f.put_field("session", "s-9", "released", "1");
    // fenced before the table speaks: the sheet is to_validate, a plain refusal would be
    // phase_transition_refused
    assert_eq!(refused(submit(&f, "s-9", "at-12")), "session_fenced");
    assert_eq!(len(&f, "at-12"), 2);
}

// ---- T-5: deterministic concurrency (seam, no threads) ----

#[test]
fn a_competing_validate_before_the_read_gives_already_or_rev_stale() {
    let f = Rc::new(world("bound-seam"));
    let rev = handed(&f, "c", 1);
    let d = lazy_digest("");
    let g = f.clone();
    let done = Rc::new(std::cell::Cell::new(false));
    let flag_done = done.clone();
    f.agents.set_seam(move |at| {
        if at == "locked" && !flag_done.replace(true) {
            // the competing tab wrote its validate before this request read the record
            let rec = g.get("c").decide("validate", 9).unwrap().next;
            g.put("c", &rec);
        }
    });
    let kv = [
        ("chantier", "c"),
        ("option", "validate"),
        ("digest", d.as_str()),
    ];
    let e = at_rev(&f, DECIDE, &kv, rev).expect_err("the item moved under the request");
    assert_eq!(e.id(), "rev_stale");
    assert_eq!(int(data_of(&e), "rev"), rev + 1);
    assert_eq!(len(&f, "c"), rev + 1, "only the competing entry");
}

// ---- T-6: session side ----

#[test]
fn attempt_1_session_submit_after_resume_is_session_fenced() {
    let f = world("bound-fence");
    f.open("c", "story-writer").unwrap();
    f.session("s-1", "c", "story-writer");
    f.put_field("session", "s-1", "attempt", "1");
    submit(&f, "s-1", "c").expect("the current attempt hands over");
    assert_eq!(len(&f, "c"), 2);
    let kv = [("chantier", "c"), ("option", "resume")];
    at_rev(&f, DECIDE, &kv, 2).expect("resume");
    assert_eq!(f.get("c").history.last().unwrap().kind, "resumed");
    let pushes = pushes_to(&f, "s-1").len();
    assert_eq!(refused(submit(&f, "s-1", "c")), "session_fenced");
    assert_eq!(len(&f, "c"), 3, "no entry");
    assert_eq!(pushes_to(&f, "s-1").len(), pushes, "no push");
}

#[test]
fn second_launch_of_same_attempt_is_the_same_launch() {
    let f = world_builtin("bound-same-launch");
    f.open("c", "planner").unwrap();
    let ctx = f.ctx(None);
    let go = || {
        block_on(
            f.agents
                .launch_machine("c", "/r", "planner", "", "go", Some(1), &ctx, None),
        )
    };
    go().expect("ready").expect("first launch");
    assert_eq!(
        sessions_of(&f, "c")
            .iter()
            .map(|s| s.1.as_str())
            .collect::<Vec<_>>(),
        ["1"]
    );
    let e = go().expect("ready").expect_err("same attempt");
    assert_eq!(e.id(), "launch_exists");
    assert_eq!(e.message(), "attempt 1 of c already has a session");
}

#[test]
fn resume_then_reopen_sheet_before_driver_gives_only_the_sheet_launch() {
    let f = world_builtin("bound-ac9");
    f.open("c", "planner").unwrap();
    f.hand_over("c", "planner");
    let ctx = f.ctx(None);
    let ask = Ask {
        option: "resume".into(),
        note: String::new(),
        project: String::new(),
        digest: String::new(),
        cycle: String::new(),
        size: String::new(),
        extend_cap: false,
        rev: 2,
        cites: Vec::new(),
    };
    let (_, n1, repo) = block_on(f.agents.decide_write("c", &ask, &ctx))
        .unwrap()
        .unwrap();
    assert_eq!(n1.history.len(), 3);
    let n2 = block_on(
        f.agents
            .transition(&ctx, "c", "", |r, now| r.reopen("sheet", now)),
    )
    .unwrap()
    .unwrap();
    assert_eq!(n2.history.len(), 4);
    let drive = |next: &Chantier| {
        let mut out = moved("c", next);
        block_on(f.agents.launch_next(&ctx, "c", &repo, next, &mut out)).unwrap();
        (text(&out, "launched"), text(&out, "launch_refused"))
    };
    let (launched, refused) = drive(&n1);
    assert_eq!(
        (launched.as_str(), refused.as_str()),
        ("", ""),
        "superseded: nothing to do"
    );
    assert!(sessions_of(&f, "c").is_empty());
    let (launched, _) = drive(&n2);
    assert!(!launched.is_empty(), "the sheet launch");
    let (launched, refused) = drive(&n2);
    assert_eq!(
        (launched.as_str(), refused.as_str()),
        ("", ""),
        "the same launch is no new one"
    );
    let mine = sessions_of(&f, "c");
    assert_eq!(mine.iter().map(|s| s.1.as_str()).collect::<Vec<_>>(), ["4"]);
}

#[test]
fn reopen_between_precheck_and_transition_is_phase_changed() {
    let f = Rc::new(world_builtin("bound-gap"));
    f.open("c", "planner").unwrap();
    f.session("s-1", "c", "planner");
    f.put_field("session", "s-1", "attempt", "1");
    let g = f.clone();
    f.agents.set_seam(move |at| {
        if at == "prechecked" {
            // an entry that starts no attempt lands between the two steps
            let mut rec = g.get("c");
            rec.history
                .push(entry_of("law_saved", "", "pilot", Actor::Pilot));
            g.put("c", &rec);
        }
    });
    let e = submit(&f, "s-1", "c").expect_err("the item moved");
    assert_eq!(e.id(), "phase_changed");
    assert_eq!(len(&f, "c"), 2, "no submitted entry");
    assert!(pushes_to(&f, "s-1").is_empty(), "no push");
}

#[test]
fn a_reopen_in_the_gap_fences_the_session_by_order() {
    let f = Rc::new(world_builtin("bound-gap-reopen"));
    f.open("c", "planner").unwrap();
    f.session("s-1", "c", "planner");
    f.put_field("session", "s-1", "attempt", "1");
    let g = f.clone();
    f.agents.set_seam(move |at| {
        if at == "prechecked" {
            let rec = g.get("c").reopen("sheet", 9).unwrap().next;
            g.put("c", &rec);
        }
    });
    assert_eq!(refused(submit(&f, "s-1", "c")), "session_fenced");
}

#[test]
fn accepted_submit_queues_exactly_one_closing_push() {
    let f = world_builtin("bound-push");
    f.open("c", "planner").unwrap();
    f.session("s-1", "c", "planner");
    f.put_field("session", "s-1", "attempt", "1");
    submit(&f, "s-1", "c").expect("accepted");
    let pushes = pushes_to(&f, "s-1");
    assert_eq!(pushes.len(), 1, "{pushes:?}");
    assert!(pushes[0].contains("handed over; stop"), "{}", pushes[0]);
    assert!(submit(&f, "s-1", "c").is_err(), "a second drive is refused");
    assert_eq!(pushes_to(&f, "s-1").len(), 1);
}

#[test]
fn refused_submit_queues_none() {
    let f = world_builtin("bound-push-none");
    f.open("c", "planner").unwrap();
    f.session("s-1", "c", "planner");
    f.put_field("session", "s-1", "attempt", "7");
    assert_eq!(refused(submit(&f, "s-1", "c")), "session_fenced");
    assert!(pushes_to(&f, "s-1").is_empty());
    assert_eq!(len(&f, "c"), 1);
}

#[test]
fn record_without_attempt_holds_no_attempt_and_is_fenced() {
    let f = planted("bound-noattempt", "s2");
    f.put_field("session", "s-7", "attempt", "");
    assert_eq!(rec(&f, "s-7").attempt, None);
    assert_eq!(refused(submit(&f, "s-7", "at-10")), "session_fenced");
    f.put_field("session", "s-7", "released", "1");
    // it does not count as holding the attempt: a launch for the current one is free
    let ctx = f.ctx(None);
    let gate = block_on(
        f.agents
            .launch_gate(&ctx, "at-10", snapshot::REPO, "codeur", Some(7)),
    )
    .unwrap()
    .expect("no record holds attempt 7");
    assert_eq!(gate.attempt, 7);
}

#[test]
fn old_shape_records_read_with_defaults() {
    for (profile, item, rev, attempt) in [("s2", "at-10", 7, 7), ("s4", "at-12", 1, 1)] {
        let f = planted(&format!("bound-old-{profile}"), profile);
        let who = if item == "at-10" { "s-7" } else { "s-9" };
        f.put_field("session", who, "attempt", "");
        assert_eq!(rec(&f, who).attempt, None, "{profile}");
        let shown = f
            .run(SHOW, &[("chantier", item), ("project", "p")], &[])
            .unwrap();
        assert_eq!(
            (int(&shown, "rev"), int(&shown, "attempt")),
            (rev, attempt),
            "{profile}"
        );
        let Value::List(h) = get(&shown, "history") else {
            panic!()
        };
        assert_eq!(text(&h[0], "kind"), "created");
    }
}

#[test]
fn launch_refuses_while_a_live_session_without_attempt_holds_the_item() {
    let gate = |f: &Fx| {
        let ctx = f.ctx(None);
        block_on(
            f.agents
                .launch_gate(&ctx, "at-10", snapshot::REPO, "codeur", Some(7)),
        )
        .unwrap()
    };
    // old shape, live, not released: refused, nothing started (RG-208-48)
    let f = planted("bound-gate-predates", "s2");
    f.put_field("session", "s-7", "attempt", "");
    let e = gate(&f).err().expect("predates the upgrade");
    assert_eq!(e.id(), "launch_exists");
    assert_eq!(
        e.message(),
        "a session of at-10 predates the attempt count: end it first"
    );
    // the same record released: free
    f.put_field("session", "s-7", "released", "1");
    assert_eq!(gate(&f).expect("released").attempt, 7);
    // a record with an attempt of another number is not this refusal
    let f = planted("bound-gate-attempted", "s2");
    f.put_field("session", "s-7", "attempt", "3");
    assert_eq!(gate(&f).expect("has an attempt").attempt, 7);
}

/// The machine's launch after a write: `launch_next` of the record `next`.
fn drive_launch(f: &Fx, next: &Chantier) -> Value {
    let ctx = f.ctx(None);
    let mut out = moved("c", next);
    block_on(
        f.agents
            .launch_next(&ctx, "c", f.repo_of("c").as_str(), next, &mut out),
    )
    .unwrap();
    out
}

#[test]
fn the_old_shape_refusal_reaches_the_pilot_through_the_machine_launch_rg_208_48() {
    let f = world_builtin("bound-f2");
    f.open("c", "planner").unwrap();
    f.hand_over("c", "planner");
    let ctx = f.ctx(None);
    let ask = Ask {
        option: "resume".into(),
        note: String::new(),
        project: String::new(),
        digest: String::new(),
        cycle: String::new(),
        size: String::new(),
        extend_cap: false,
        rev: 2,
        cites: Vec::new(),
    };
    let (_, next, _) = block_on(f.agents.decide_write("c", &ask, &ctx))
        .unwrap()
        .unwrap();
    f.session("old", "c", "planner"); // live, not released, no attempt
    let out = drive_launch(&f, &next);
    assert_eq!(text(&out, "launched"), "");
    assert_eq!(text(&out, "launch_refused"), "launch_exists");
    assert_eq!(
        text(&out, "launch_refused_message"),
        "a session of c predates the attempt count: end it first"
    );
    assert_eq!(sessions_of(&f, "c").len(), 1, "nothing started");
}

#[test]
fn a_dead_unreleased_session_without_attempt_does_not_hold_the_item_rg_208_48() {
    let f = planted("bound-gate-dead", "s2");
    f.put_field("session", "s-7", "attempt", "");
    f.put_field("session", "s-7", "state", "stopped");
    let ctx = f.ctx(None);
    let gate = block_on(
        f.agents
            .launch_gate(&ctx, "at-10", snapshot::REPO, "codeur", Some(7)),
    )
    .unwrap()
    .expect("a dead record does not block");
    assert_eq!(gate.attempt, 7);
}

#[test]
fn launch_gate_by_attempt_refuses_a_superseded_driver() {
    let f = planted("bound-gate-old", "s4");
    let ctx = f.ctx(None);
    let gate = |n| {
        block_on(
            f.agents
                .launch_gate(&ctx, "at-10", snapshot::REPO, "codeur", n),
        )
    };
    let e = gate(Some(5)).unwrap().err().expect("superseded");
    assert_eq!(e.id(), "phase_changed");
    assert!(e.message().contains("attempt"), "{}", e.message());
}

#[test]
fn launch_gate_by_attempt_sees_the_session_of_the_attempt() {
    let f = planted("bound-gate-exists", "s4");
    let ctx = f.ctx(None);
    for n in [Some(7), None] {
        let r = block_on(
            f.agents
                .launch_gate(&ctx, "at-10", snapshot::REPO, "codeur", n),
        );
        let e = r.unwrap().err().expect("s-7 holds attempt 7");
        assert_eq!(e.id(), "launch_exists", "{n:?}");
        assert_eq!(e.message(), "attempt 7 of at-10 already has a session");
    }
}

#[test]
fn launch_gate_by_attempt_gives_the_attempt_when_no_record_holds_it() {
    let f = planted("bound-gate-free", "s4");
    f.put_field("session", "s-4", "attempt", "");
    f.put_field("session", "s-4", "released", "1");
    let ctx = f.ctx(None);
    for n in [Some(7), None] {
        let r = block_on(
            f.agents
                .launch_gate(&ctx, "at-11", snapshot::REPO, "codeur", n),
        );
        let gate = r.unwrap().expect("free");
        assert_eq!(gate.attempt, 7, "{n:?}");
    }
}

#[test]
fn cites_go_through_the_catalogue_input_check_and_show_returns_them() {
    let f = planted("bound-cites-prod", "s2");
    let kv = [
        ("chantier", "at-10"),
        ("locator", "acme/app#33"),
        ("project", "p"),
    ];
    f.run(REVIEW, &kv, &[]).expect("the pilot gives the review");
    let rev = len(&f, "at-10");
    let mut input = val(
        &[("chantier", "at-10"), ("phase", "code"), ("project", "p")],
        &[],
    );
    if let Value::Object(o) = &mut input {
        o.insert("rev".into(), Value::Int(rev));
        o.insert("cites".into(), Value::List(vec![cite_value("acme/app#33")]));
    }
    // what every surface does before the handler: fill the defaults, then `conforms`
    let prepared = crate::dispatch::prepare(
        &crate::modules::all(),
        &anvil_core::Principal::Pilot,
        REOPEN,
        input,
    )
    .expect("the catalogue declares `cites`");
    f.run_as(None, REOPEN, prepared).expect("accepted");
    assert_eq!(f.get("at-10").history.last().unwrap().cites.len(), 1);
    let shown = f
        .run(SHOW, &[("chantier", "at-10"), ("project", "p")], &[])
        .unwrap();
    let Value::List(rows) = get(&shown, "history") else {
        panic!()
    };
    let Value::List(cites) = get(rows.last().unwrap(), "cites") else {
        panic!()
    };
    let canonical = r#"{"head":"H1","lines":{"end":44,"start":40},"path":"src/share.rs","pr":"acme/app#33","side":"head"}"#;
    assert_eq!(cites, &[Value::Str(canonical.into())]);
}

/// `resume` on `c` (legacy cycle, `specs` in progress, attempt 3) with the session records `recs`
/// `(id, attempt, state, released)` planted: the kind of the entry it wrote.
fn resume_with(tag: &str, recs: &[(&str, &str, &str, bool)]) -> Result<String, ActionError> {
    let f = world(tag);
    f.up_to("c", 1);
    assert_eq!(f.get("c").attempt(), 3);
    for (id, attempt, state, released) in recs {
        f.session(id, "c", "planner");
        f.put_field("session", id, "attempt", attempt);
        f.put_field("session", id, "tool_ref", "t");
        f.put_field("session", id, "state", state);
        if *released {
            f.put_field("session", id, "released", "1");
        }
    }
    let kv = [("chantier", "c"), ("option", "resume")];
    at_rev(&f, DECIDE, &kv, len(&f, "c"))?;
    Ok(f.get("c").history.last().unwrap().kind.clone())
}

#[test]
fn resume_idle_is_keyed_by_the_current_attempt_rg_208_13() {
    // RG-216-23: only a live record of the current attempt refuses
    let ok = |r: Result<String, ActionError>| assert_eq!(r.expect("accepted"), "resumed");
    ok(resume_with("idle-current", &[("a", "3", "stopped", false)]));
    ok(resume_with("idle-older", &[("a", "1", "stopped", false)]));
    ok(resume_with("idle-released", &[("a", "3", "stopped", true)]));
    ok(resume_with("idle-none", &[]));
    let e = resume_with("idle-live", &[("a", "3", "active", false)]).expect_err("live");
    assert_eq!(
        e.id(),
        "phase_transition_refused",
        "live of the current attempt"
    );
    ok(resume_with(
        "idle-fenced-live",
        &[("a", "3", "stopped", false), ("b", "1", "active", false)],
    ));
}

// ---- `rev` is required on every pilot write (pilot signature, point 1) ----

const PILOT_WRITES: [&str; 7] = [
    REBIND,
    DECIDE,
    REOPEN,
    AMEND,
    "agents.chantier.end",
    "agents.chantier.abandon",
    REVIEW,
];

/// `name` as the pilot with `rev` as given (`None`: the key is absent), bypassing the harness
/// that fills a missing `rev` in.
fn raw(f: &Fx, name: &str, rev: Option<Value>) -> Result<Value, ActionError> {
    let mut args = val(
        &[
            ("chantier", "c"),
            ("option", "resume"),
            ("phase", "specs"),
            ("locator", "acme/app#7"),
        ],
        &[],
    );
    if let Value::Object(o) = &mut args {
        o.insert("cites".into(), Value::List(vec![]));
        if let Some(r) = rev {
            o.insert("rev".into(), r);
        }
    }
    let ctx = f.ctx(None);
    block_on(f.agents.execute(name, args, &ctx)).expect("ready")
}

/// `c` opened with its history cleared: rev 0.
fn fresh_item(tag: &str) -> Fx {
    let f = world(tag);
    f.open("c", "story-writer").unwrap();
    let mut rec = f.get("c");
    rec.history.clear();
    f.put("c", &rec);
    f
}

/// Work item `c` in four states: fresh (rev 0), in progress, to validate, ended.
fn states(tag: &str) -> Vec<(&'static str, Fx)> {
    let fresh = fresh_item(&format!("{tag}-fresh"));
    let progress = world(&format!("{tag}-progress"));
    progress.up_to("c", 1);
    let waiting = world(&format!("{tag}-waiting"));
    handed(&waiting, "c", 1);
    let ended = world(&format!("{tag}-ended"));
    ended.open("c", "story-writer").unwrap();
    let mut rec = ended.get("c");
    rec.end = anvil_agents::chantier::End::Abandoned;
    ended.put("c", &rec);
    vec![
        ("fresh", fresh),
        ("progress", progress),
        ("waiting", waiting),
        ("ended", ended),
    ]
}

#[test]
fn absent_rev_is_input_invalid_for_every_pilot_write_in_every_state() {
    for (state, f) in states("rev-absent") {
        let before = f.get("c");
        for name in PILOT_WRITES {
            let e = raw(&f, name, None).expect_err("a refusal");
            assert_eq!(e.id(), "input_invalid", "{name} in {state}");
            assert_eq!(f.get("c"), before, "{name} in {state} wrote");
        }
    }
}

/// A `validate` of `c` at `rev` with `digest` exactly as given (`None`: key absent), bypassing
/// the harness that fills a missing `digest` in.
fn validate_raw(f: &Fx, rev: i64, digest: Option<Value>) -> Result<Value, ActionError> {
    let mut args = val(&[("chantier", "c"), ("option", "validate")], &[]);
    if let Value::Object(o) = &mut args {
        o.insert("cites".into(), Value::List(vec![]));
        o.insert("rev".into(), Value::Int(rev));
        if let Some(d) = digest {
            o.insert("digest".into(), d);
        }
    }
    let ctx = f.ctx(None);
    block_on(f.agents.execute(DECIDE, args, &ctx)).expect("ready")
}

#[test]
fn validate_requires_a_well_formed_digest_rg_208_8() {
    let f = world("digest-required");
    let rev = handed(&f, "c", 1);
    let before = f.get("c");
    let good = lazy_digest("");
    let bad = [
        None,
        Some(Value::Str("".into())),
        Some(Value::Str(good[..63].into())),
        Some(Value::Str(format!("{good}0"))),
        Some(Value::Str(good.to_uppercase())),
        Some(Value::Int(7)),
    ];
    for d in bad {
        let e = validate_raw(&f, rev, d.clone()).expect_err("a refusal");
        assert_eq!(e.id(), "input_invalid", "{d:?}");
        assert!(e.message().contains("digest"), "{d:?}: {}", e.message());
        assert_eq!(f.get("c"), before, "{d:?} wrote");
    }
    let wrong = "0".repeat(64);
    let e = validate_raw(&f, rev, Some(Value::Str(wrong))).expect_err("changed");
    assert_eq!(e.id(), "gesture_changed");
    assert_eq!(f.get("c"), before);
    validate_raw(&f, rev, Some(Value::Str(good))).expect("the right digest is accepted");
    assert_eq!(len(&f, "c"), rev + 1);
}

#[test]
fn negative_or_non_integer_rev_is_input_invalid() {
    let bad = [
        Value::Int(-1),
        Value::Str("2".into()),
        Value::Str("".into()),
        Value::Bool(true),
    ];
    for (state, f) in states("rev-bad") {
        let before = f.get("c");
        for name in PILOT_WRITES {
            for rev in &bad {
                let e = raw(&f, name, Some(rev.clone())).expect_err("a refusal");
                assert_eq!(e.id(), "input_invalid", "{name} in {state} with {rev:?}");
            }
        }
        assert_eq!(f.get("c"), before, "{state} wrote");
    }
}

#[test]
fn rev_zero_is_the_current_rev_only_of_a_rev_zero_item() {
    for (state, f) in states("rev-zero") {
        let rev = f.get("c").history.len();
        for name in PILOT_WRITES {
            // an accepted write moves the item off rev 0: each gets its own fresh item
            let own;
            let f = if rev == 0 {
                own = fresh_item(&format!("rev-zero-w-{}", name.replace('.', "-")));
                &own
            } else {
                &f
            };
            let r = raw(f, name, Some(Value::Int(0)));
            let id = r.as_ref().err().map(|e| e.id().to_string());
            if rev == 0 {
                assert!(
                    !matches!(id.as_deref(), Some("rev_stale" | "input_invalid")),
                    "{name} in {state}: rev 0 is current, got {id:?}"
                );
                if name == DECIDE {
                    // resume with no session ever run is accepted (RG-216-23)
                    assert_eq!(id, None, "{name} in {state}");
                    assert_eq!(f.get("c").history.len(), 1, "{name} in {state}");
                }
            } else if state != "ended" {
                // `end` of an item not yet ended answers first (specifics before `rev_stale`)
                let end = name == "agents.chantier.end";
                let want = if end {
                    "chantier_not_ended"
                } else {
                    "rev_stale"
                };
                assert_eq!(id.as_deref(), Some(want), "{name} in {state}");
            }
        }
    }
    let f = world("rev-zero-review");
    f.open("c", "story-writer").unwrap();
    let mut rec = f.get("c");
    rec.history.clear();
    f.put("c", &rec);
    raw(&f, REVIEW, Some(Value::Int(0))).expect("rev 0 is the rev of this item");
    assert_eq!(f.get("c").review, "acme/app#7");
}

#[test]
fn release_between_precheck_and_lock_is_refused_without_entry_or_push() {
    let f = Rc::new(world_builtin("bound-gap-release"));
    f.open("c", "planner").unwrap();
    f.session("s-1", "c", "planner");
    f.put_field("session", "s-1", "attempt", "1");
    let g = f.clone();
    f.agents.set_seam(move |at| {
        if at == "prechecked" {
            g.put_field("session", "s-1", "released", "1");
        }
    });
    assert_eq!(refused(submit(&f, "s-1", "c")), "session_fenced");
    assert_eq!(len(&f, "c"), 1, "no submitted entry");
    assert_eq!(
        pushes_to(&f, "s-1"),
        Vec::<String>::new(),
        "no notification"
    );
}
