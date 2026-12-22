//! ST-224 T-2: who writes, in which project, what is stored and listed (S-1 to S-17).

use anvil_agents::key::scoped;
use anvil_core::{Principal, ProjectRef, conforms};

use super::super::chantier::tests::{Fx, fx, refused, txt, val};
use super::super::session::{lock, recs};
use super::*;
use crate::store::block_on;

const PLACE: &str = "review:acme/app#7";

/// Projects `p` and `q`, each owning one repository; session `s-p` works in `p`, `s-q` in `q`,
/// `s-x` in a repository of no project.
fn two(tag: &str) -> Fx {
    let mut f = fx(tag);
    let dirs = ["rp", "rq", "rx"].map(|d| {
        let d = f.dir.join(d);
        std::fs::create_dir_all(&d).unwrap();
        d.to_str().unwrap().to_string()
    });
    for (id, repo) in [("s-p", &dirs[0]), ("s-q", &dirs[1]), ("s-x", &dirs[2])] {
        for (k, v) in [
            ("repo", repo.as_str()),
            ("role", "coder"),
            ("state", "active"),
        ] {
            f.put_field("session", id, k, v);
        }
    }
    let own = |name: &str, repo: &str| ProjectRef {
        name: name.into(),
        repos: vec![repo.into()],
    };
    f.projects = vec![own("p", &dirs[0]), own("q", &dirs[1])];
    f
}

enum As {
    Pilot,
    Local,
    /// An agent that names a session Anvil did not start.
    Unstarted,
    /// An agent that names no session (MCP without a name).
    Nameless,
    Session(&'static str),
}
use As::*;

/// One call through the handler; the input is checked against the declared schema first, the
/// output after.
fn call(f: &Fx, who: &As, name: &str, input: Value) -> Result<Value, ActionError> {
    let d = descriptors().into_iter().find(|d| d.name == name).unwrap();
    assert_eq!(conforms(&d.input, &input), Ok(()));
    let mut ctx = f.ctx(None);
    let mut rec = None;
    match who {
        Pilot => {}
        Local => ctx.principal = Principal::LocalCli,
        Unstarted => {
            ctx.principal = Principal::Agent {
                session: Some("ghost".into()),
            }
        }
        Nameless => ctx.principal = Principal::Agent { session: None },
        Session(id) => {
            ctx.principal = Principal::Agent {
                session: Some((*id).into()),
            };
            let all = block_on(recs(&ctx.store)).unwrap().unwrap();
            rec = all.into_iter().find(|r| r.id == *id);
            assert!(rec.is_some());
        }
    }
    let out = block_on(f.agents.result_as(rec.as_ref(), name, &input, &ctx)).unwrap()?;
    assert_eq!(conforms(&d.output, &out), Ok(()));
    Ok(out)
}

fn ask(f: &Fx, who: &As, key: &str, project: &str) -> Result<Value, ActionError> {
    let mut kv = vec![("key", key), ("what", "the bench")];
    kv.extend((!project.is_empty()).then_some(("project", project)));
    call(f, who, AWAIT, val(&kv, &[]))
}

fn give(f: &Fx, who: &As, key: &str, result: &str, project: &str) -> Result<Value, ActionError> {
    let mut kv = vec![("key", key), ("result", result), ("where", PLACE)];
    kv.extend((!project.is_empty()).then_some(("project", project)));
    call(f, who, DELIVER, val(&kv, &[]))
}

fn close(f: &Fx, who: &As, key: &str, rev: i64, project: &str) -> Result<Value, ActionError> {
    let mut kv = vec![("key", key)];
    kv.extend((!project.is_empty()).then_some(("project", project)));
    let Value::Object(mut o) = val(&kv, &[]) else {
        unreachable!()
    };
    o.insert("rev".into(), Value::Int(rev));
    call(f, who, CLOSE, Value::Object(o))
}

/// `None` when the key is absent.
fn field_of(v: &Value, k: &str) -> Option<Value> {
    let Value::Object(o) = v else {
        panic!("object")
    };
    o.get(k).cloned()
}

fn int_of(v: &Value, k: &str) -> i64 {
    match field_of(v, k) {
        Some(Value::Int(n)) => n,
        other => panic!("{k}: {other:?}"),
    }
}

fn listed(f: &Fx, who: &As, project: &str) -> Vec<Value> {
    let kv: Vec<_> = (!project.is_empty())
        .then_some(("project", project))
        .into_iter()
        .collect();
    let out = call(f, who, LIST, val(&kv, &[])).unwrap();
    let Some(Value::List(l)) = field_of(&out, "results") else {
        panic!("results")
    };
    l
}

/// `project/key state rev` of each row.
fn lines(rows: &[Value]) -> Vec<String> {
    let line = |r: &Value| {
        let rev = int_of(r, "rev");
        format!(
            "{}/{} {} {rev}",
            txt(r, "project"),
            txt(r, "key"),
            txt(r, "state")
        )
    };
    rows.iter().map(line).collect()
}

fn changed(v: &Value) -> bool {
    field_of(v, "changed") == Some(Value::Bool(true))
}

#[test]
fn a_result_asked_by_the_pilot_and_delivered_by_a_session_is_first_in_the_list_s_1() {
    let f = two("res-1");
    ask(&f, &Pilot, "later", "p").unwrap();
    let out = ask(&f, &Pilot, "bench", "p").unwrap();
    assert_eq!(
        (txt(&out, "state"), int_of(&out, "rev"), changed(&out)),
        ("awaited".into(), 0, true)
    );
    let out = give(&f, &Session("s-p"), "bench", "12 s", "").unwrap();
    assert_eq!(
        (
            txt(&out, "project"),
            txt(&out, "state"),
            int_of(&out, "rev")
        ),
        ("p".into(), "ready".into(), 1)
    );
    let rows = listed(&f, &Pilot, "");
    assert_eq!(lines(&rows), ["p/bench ready 1", "p/later awaited 0"]);
    let got = |k: &str| txt(&rows[0], k);
    assert_eq!(
        (got("what"), got("result"), got("where")),
        ("the bench".into(), "12 s".into(), PLACE.into())
    );
    assert_eq!(
        (got("asked_by"), got("ready_by")),
        ("pilot".into(), "session:s-p".into())
    );
    assert!(int_of(&rows[0], "ready_at") > 1_000);
    assert_eq!(field_of(&rows[1], "ready_at"), None);
}

#[test]
fn the_same_delivery_twice_is_one_result_s_2() {
    let f = two("res-2");
    ask(&f, &Pilot, "bench", "p").unwrap();
    give(&f, &Pilot, "bench", "12 s", "p").unwrap();
    let at = field_of(&listed(&f, &Pilot, "")[0], "ready_at");
    let again = give(&f, &Pilot, "bench", "12 s", "p").unwrap();
    assert_eq!((changed(&again), int_of(&again, "rev")), (false, 1));
    let rows = listed(&f, &Pilot, "");
    assert_eq!((rows.len(), field_of(&rows[0], "ready_at")), (1, at));
}

#[test]
fn a_close_that_read_an_older_result_keeps_the_new_one_s_3() {
    let f = two("res-3");
    ask(&f, &Pilot, "bench", "p").unwrap();
    give(&f, &Pilot, "bench", "12 s", "p").unwrap();
    assert_eq!(refused(close(&f, &Pilot, "bench", 0, "p")), "rev_stale");
    give(&f, &Pilot, "bench", "14 s", "p").unwrap();
    assert_eq!(refused(close(&f, &Pilot, "bench", 1, "p")), "rev_stale");
    assert_eq!(lines(&listed(&f, &Pilot, "")), ["p/bench ready 2"]);
    close(&f, &Pilot, "bench", 2, "p").unwrap();
    assert!(listed(&f, &Pilot, "").is_empty());
}

#[test]
fn what_nobody_asked_for_writes_nothing_s_4() {
    let f = two("res-4");
    assert_eq!(
        refused(give(&f, &Pilot, "bench", "12 s", "p")),
        "result_not_awaited"
    );
    assert_eq!(
        refused(close(&f, &Pilot, "bench", 0, "p")),
        "result_unknown"
    );
    assert_eq!(f.field(CAT, &scoped("p", "bench"), "state"), "");
}

#[test]
fn a_closed_result_comes_back_only_when_corrected_s_5() {
    let f = two("res-5");
    ask(&f, &Pilot, "bench", "p").unwrap();
    give(&f, &Pilot, "bench", "12 s", "p").unwrap();
    close(&f, &Pilot, "bench", 1, "").unwrap();
    assert!(!changed(&give(&f, &Pilot, "bench", "12 s", "p").unwrap()));
    assert!(listed(&f, &Pilot, "").is_empty());
    assert_eq!(refused(ask(&f, &Pilot, "bench", "p")), "result_closed");
    give(&f, &Pilot, "bench", "14 s", "p").unwrap();
    assert_eq!(lines(&listed(&f, &Pilot, "")), ["p/bench ready 2"]);
}

#[test]
fn the_same_key_in_two_projects_never_meets_s_6() {
    let f = two("res-6");
    ask(&f, &Pilot, "bench", "p").unwrap();
    ask(&f, &Session("s-q"), "bench", "").unwrap();
    assert_eq!(
        refused(give(&f, &Session("s-q"), "bench", "mine", "p")),
        "result_invalid"
    );
    assert_eq!(
        refused(ask(&f, &Session("s-q"), "other", "p")),
        "result_invalid"
    );
    assert_eq!(
        refused(give(&f, &Pilot, "bench", "whose", "")),
        "name_ambiguous"
    );
    give(&f, &Session("s-q"), "bench", "mine", "q").unwrap();
    assert_eq!(
        lines(&listed(&f, &Pilot, "")),
        ["q/bench ready 1", "p/bench awaited 0"]
    );
    assert_eq!(lines(&listed(&f, &Pilot, "p")), ["p/bench awaited 0"]);
    assert_eq!(lines(&listed(&f, &Session("s-q"), "")), ["q/bench ready 1"]);
    let d = val(&[("project", "p")], &[]);
    assert_eq!(
        refused(call(&f, &Session("s-q"), LIST, d)),
        "result_invalid"
    );
    close(&f, &Pilot, "bench", 1, "q").unwrap();
    assert_eq!(lines(&listed(&f, &Pilot, "")), ["p/bench awaited 0"]);
}

#[test]
fn a_project_nobody_registered_is_refused_s_7() {
    let f = two("res-7");
    assert_eq!(refused(ask(&f, &Pilot, "bench", "typo")), "project_invalid");
    assert_eq!(refused(ask(&f, &Pilot, "bench", "")), "project_required");
    assert_eq!(
        refused(ask(&f, &Session("s-x"), "bench", "")),
        "project_required"
    );
    assert_eq!(f.field(CAT, &scoped("typo", "bench"), "state"), "");
    assert!(listed(&f, &Pilot, "").is_empty());
}

#[test]
fn only_the_pilot_or_a_proven_session_writes_s_8() {
    let f = two("res-8");
    ask(&f, &Pilot, "asked", "p").unwrap();
    ask(&f, &Pilot, "ready", "p").unwrap();
    give(&f, &Session("s-p"), "ready", "12 s", "").unwrap();
    for who in [Local, Unstarted, Nameless] {
        assert_eq!(refused(ask(&f, &who, "new", "p")), "identity_mismatch");
        assert_eq!(refused(ask(&f, &who, "new", "typo")), "identity_mismatch");
        assert_eq!(refused(ask(&f, &who, "asked", "p")), "identity_mismatch");
        for key in ["asked", "ready"] {
            let r = give(&f, &who, key, "forged", "p");
            assert_eq!(refused(r), "identity_mismatch");
        }
    }
    // reading stays open to a local command
    let rows = listed(&f, &Local, "");
    assert_eq!(lines(&rows), ["p/ready ready 1", "p/asked awaited 0"]);
    assert_eq!(txt(&rows[0], "result"), "12 s");
    let by = rows
        .iter()
        .map(|r| (txt(r, "asked_by"), txt(r, "ready_by")));
    let want = [("pilot", "session:s-p"), ("pilot", "")];
    assert!(by.eq(want.map(|(a, b)| (a.to_string(), b.to_string()))));
}

#[test]
fn close_is_the_pilot_s_alone_s_9() {
    let flags: Vec<_> = descriptors()
        .into_iter()
        .map(|d| (d.name, d.mutating, d.pilot_only))
        .collect();
    let want = [
        (AWAIT, true, false),
        (DELIVER, true, false),
        (CLOSE, true, true),
        (LIST, false, false),
    ];
    assert_eq!(flags, want.map(|(n, m, p)| (n.to_string(), m, p)));
}

#[test]
fn a_project_holds_twenty_open_results_s_10() {
    let f = two("res-10");
    for i in 0..20 {
        ask(&f, &Pilot, &format!("r-{i}"), "p").unwrap();
    }
    assert_eq!(refused(ask(&f, &Pilot, "one-more", "p")), "result_limit");
    assert!(!changed(&ask(&f, &Pilot, "r-3", "p").unwrap()));
    ask(&f, &Pilot, "r-3", "q").unwrap();
    close(&f, &Pilot, "r-3", 0, "p").unwrap();
    ask(&f, &Pilot, "one-more", "p").unwrap();
}

#[test]
fn a_correction_does_not_reopen_a_result_beyond_twenty_s_13() {
    let f = two("res-13");
    ask(&f, &Pilot, "old", "p").unwrap();
    give(&f, &Pilot, "old", "12 s", "p").unwrap();
    close(&f, &Pilot, "old", 1, "p").unwrap();
    for i in 0..20 {
        ask(&f, &Pilot, &format!("r-{i}"), "p").unwrap();
    }
    assert_eq!(
        refused(give(&f, &Pilot, "old", "14 s", "p")),
        "result_limit"
    );
    assert_eq!(listed(&f, &Pilot, "p").len(), 20);
    // the twenty themselves can still be delivered
    give(&f, &Pilot, "r-0", "ok", "p").unwrap();
    close(&f, &Pilot, "r-1", 0, "p").unwrap();
    give(&f, &Pilot, "old", "14 s", "p").unwrap();
    assert_eq!(listed(&f, &Pilot, "p").len(), 20);
}

#[test]
fn a_record_that_does_not_decode_hides_no_other_and_blocks_no_other_project_s_14() {
    let f = two("res-14");
    ask(&f, &Pilot, "bench", "q").unwrap();
    ask(&f, &Pilot, "good", "q").unwrap();
    ask(&f, &Pilot, "bench", "p").unwrap();
    let ctx = f.ctx(None);
    let bad = record(CAT, &scoped("q", "bench"), vec![("rev", "x".to_string())]);
    block_on(ctx.store.apply(&bad)).unwrap().unwrap();
    let unread = |who: &As| {
        let out = call(&f, who, LIST, val(&[], &[])).unwrap();
        let Some(Value::List(l)) = field_of(&out, "unreadable") else {
            panic!("unreadable")
        };
        l.iter()
            .map(|r| format!("{}/{}", txt(r, "project"), txt(r, "record")))
            .collect::<Vec<_>>()
    };
    let rows = lines(&listed(&f, &Pilot, ""));
    // oldest request first
    assert_eq!(rows, ["q/good awaited 0", "p/bench awaited 0"]);
    assert_eq!(unread(&Pilot), ["q/bench"]);
    assert_eq!(unread(&Session("s-p")), Vec::<String>::new());
    ask(&f, &Pilot, "next", "p").unwrap();
    ask(&f, &Pilot, "next", "q").unwrap();
    let e = give(&f, &Pilot, "bench", "12 s", "q").unwrap_err();
    assert_eq!(e.id(), "result_record_invalid");
}

#[test]
fn a_session_that_does_not_prove_itself_writes_nothing_s_15() {
    let f = two("res-15");
    let kv = [("key", "bench"), ("what", "the bench"), ("project", "p")];
    let r = f.run_as(Some("s-p"), AWAIT, val(&kv, &[]));
    assert_eq!(refused(r), "identity_mismatch");
    assert!(listed(&f, &Pilot, "").is_empty());
}

#[test]
fn a_reopened_store_lists_the_same_s_11() {
    let mut f = two("res-11");
    ask(&f, &Pilot, "bench", "p").unwrap();
    ask(&f, &Pilot, "later", "q").unwrap();
    give(&f, &Session("s-p"), "bench", "12 s\nwarm", "").unwrap();
    let before = listed(&f, &Pilot, "");
    f.store = crate::store::open(&f.dir.join("s.db")).unwrap();
    assert_eq!(listed(&f, &Pilot, ""), before);
    assert_eq!(before.len(), 2);
}

#[test]
fn a_delivery_does_not_wait_for_a_work_item_being_ended_s_16() {
    let f = two("res-16");
    ask(&f, &Pilot, "bench", "p").unwrap();
    // what `agents.chantier.end` holds while it returns containers
    let held = lock(&f.agents.data().unwrap()).unwrap();
    let (done, waits) = std::sync::mpsc::channel();
    let end = std::thread::spawn(move || {
        let first = waits.recv_timeout(std::time::Duration::from_secs(5));
        drop(held);
        first.is_ok()
    });
    give(&f, &Pilot, "bench", "12 s", "p").unwrap();
    done.send(()).ok();
    assert!(end.join().unwrap(), "the delivery waited for the lock");
}

#[test]
fn an_unreadable_record_counts_unless_it_is_closed_s_17() {
    let f = two("res-17");
    let ctx = f.ctx(None);
    let bad = |key: &str, state: &str| {
        let fields = vec![("state", state.to_string()), ("rev", "x".to_string())];
        let w = record(CAT, &scoped("p", key), fields);
        block_on(ctx.store.apply(&w)).unwrap().unwrap();
    };
    bad("open", "awaited");
    bad("gone", "closed");
    for i in 0..19 {
        ask(&f, &Pilot, &format!("r-{i}"), "p").unwrap();
    }
    assert_eq!(refused(ask(&f, &Pilot, "one-more", "p")), "result_limit");
    let out = call(&f, &Pilot, LIST, val(&[], &[])).unwrap();
    let Some(Value::List(l)) = field_of(&out, "unreadable") else {
        panic!("unreadable")
    };
    let named: Vec<_> = l.iter().map(|r| txt(r, "record")).collect();
    assert_eq!(named, ["open"]);
}
