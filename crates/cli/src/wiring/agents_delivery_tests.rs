//! ST-244: the questions of the pilot reach the session of the change, on a real store. The tick is
//! `agents.session.refresh`; Review is played by `Sim` (the real reader: `diff_port_tests.rs`).

use std::cell::RefCell;
use std::rc::Rc;

use anvil_agents::delivery::{Asked, Reply};
use anvil_agents::launcher::SimLauncher;
use anvil_core::{Author, Module, ModuleStore, Principal, ProjectRef, SimForge, SimRepo, conforms};

use super::super::chantier::tests::{Fx, STD_X, fx, fx_builtin, refused, txt, val};
use super::super::end::{Closed, Merged, close_merged};
use super::super::wake::pushes;
use super::super::work::tests::prove;
use super::super::*;
use super::ANSWER;
use crate::modules::review_port::{Answered, Answering, OfPr, Reviews, StoreReviews};
use crate::store::block_on;

const PR: &str = "acme/app#7";
const LISTED: &str = "agents.chantier.list";
const SHOWN: &str = "agents.chantier.show";

/// What Review holds, played by the test.
#[derive(Clone, Default)]
struct Sim(Rc<RefCell<Held>>);

#[derive(Default)]
struct Held {
    prs: Vec<(String, OfPr)>,
    broken: bool,
    /// `pr request event responder`.
    answers: Vec<String>,
}

impl Reviews for Sim {
    fn prs(&self) -> Result<Vec<String>, String> {
        let h = self.0.borrow();
        if h.broken {
            return Err("review-log cannot be read".into());
        }
        Ok(h.prs.iter().map(|p| p.0.clone()).collect())
    }

    fn of(&self, pr: &str) -> Result<OfPr, String> {
        let h = self.0.borrow();
        if h.broken {
            return Err("review-log cannot be read".into());
        }
        let hit = h.prs.iter().find(|p| p.0.eq_ignore_ascii_case(pr));
        Ok(hit.map(|p| p.1.clone()).unwrap_or_default())
    }

    fn answer(&self, a: &Answering<'_>) -> Result<Answered, ActionError> {
        let mut h = self.0.borrow_mut();
        if !h
            .prs
            .iter()
            .any(|p| p.1.known.contains(&a.request.to_string()))
        {
            return Err(ActionError::refusal("request_not_found", "no such request"));
        }
        let line = format!("{} {} {} {}", a.pr, a.request, a.event, a.responder);
        let already = h.answers.contains(&line);
        if !already {
            h.answers.push(line);
        }
        Ok(Answered {
            already,
            applicable: true,
        })
    }
}

impl Sim {
    fn ask(&self, pr: &str, id: &str) {
        let mut h = self.0.borrow_mut();
        let at = match h.prs.iter().position(|p| p.0 == pr) {
            Some(n) => n,
            None => {
                h.prs.push((pr.into(), OfPr::default()));
                h.prs.len() - 1
            }
        };
        let of = &mut h.prs[at].1;
        of.known.push(id.into());
        of.asked.push(Asked {
            pr: pr.into(),
            id: id.into(),
            question: "Why this bound?".into(),
            about: "decision d-five".into(),
            files: vec!["src/a.rs".into()],
            at: 7,
        });
    }

    fn change(&self, pr: &str, f: impl FnOnce(&mut OfPr)) {
        let mut h = self.0.borrow_mut();
        f(&mut h.prs.iter_mut().find(|p| p.0 == pr).unwrap().1);
    }
}

/// The reader of Review is the test's; nothing may reach another store than this one.
fn played(mut f: Fx) -> (Fx, Sim) {
    let db = f.dir.join("s.db");
    // nextest runs each test in its own process
    unsafe { std::env::set_var("ANVIL_STORE", db) };
    let sim = Sim::default();
    let spare = Agents::new(SimRepo::default(), SimForge::default());
    let agents = std::mem::replace(&mut f.agents, spare);
    f.agents = agents.with_reviews(Box::new(sim.clone()));
    (f, sim)
}

/// Work item `c` on `acme/app#7`, held by the running session `s-1`.
fn scene(tag: &str) -> (Fx, Sim) {
    let (f, sim) = played(fx(tag));
    held(&f, "c", "s-1", PR);
    (f, sim)
}

fn held(f: &Fx, c: &str, session: &str, pr: &str) {
    f.open(c, "story-writer").unwrap();
    let mut rec = f.get(c);
    rec.review = pr.into();
    f.put(c, &rec);
    f.session(session, c, "story-writer");
    let attempt = f.get(c).attempt().to_string();
    f.put_field("session", session, "attempt", &attempt);
    let copy = f.wt(c, session).display().to_string();
    f.put_field("session", session, "copy", &copy);
}

/// The refresh tick, where the questions are delivered (RG-8).
fn round(f: &Fx) {
    f.run("agents.session.refresh", &[], &[]).unwrap();
}

/// `kind session state` of the pushes, in order.
fn sent(f: &Fx) -> Vec<String> {
    let ctx = f.ctx(None);
    let all = block_on(pushes(&ctx.store)).unwrap().unwrap();
    all.iter()
        .map(|p| {
            let kind = f.field("push", &p.id, "kind");
            format!("{kind} {} {}", p.session, p.state)
        })
        .collect()
}

fn condition(f: &Fx, c: &str) -> String {
    let v = f.run(SHOWN, &[("chantier", c)], &[]).unwrap();
    let Value::Object(o) = &v else { panic!() };
    o.get("blocking")
        .map(|b| txt(b, "condition"))
        .unwrap_or_default()
}

/// `agents.request.answer` through the module, as the dispatch calls it for `who`.
fn answer(f: &Fx, who: Principal, input: Value) -> Result<Value, ActionError> {
    let d = answer_descriptor(f);
    assert_eq!(conforms(&d.input, &input), Ok(()));
    let mut ctx = f.ctx(None);
    ctx.principal = who;
    let out = block_on(f.agents.execute(ANSWER, input, &ctx)).expect("store");
    if let Ok(v) = &out {
        assert_eq!(conforms(&d.output, v), Ok(()));
    }
    out
}

fn answer_descriptor(f: &Fx) -> anvil_core::ActionDescriptor {
    let all = Module::<anvil_sqlite::SqliteStore>::actions(&f.agents);
    all.into_iter().find(|d| d.name == ANSWER).unwrap()
}

fn session(id: &str) -> Principal {
    Principal::Agent {
        session: Some(id.into()),
    }
}

// ---- delivery

#[test]
fn a_question_is_queued_once_for_the_session_of_the_change() {
    let (f, sim) = scene("dlv-once");
    sim.ask(PR, "q-1");
    round(&f);
    round(&f);
    assert_eq!(sent(&f), ["request s-1 pending"]);
    let key = format!("{PR}/q-1");
    assert_eq!(f.field("delivery", &key, "delivered_to"), "s-1");
    assert_eq!(f.field("delivery", &key, "work_item"), "c");
    assert_eq!(f.field("delivery", &key, "project"), "p");
    assert!(!f.field("delivery", &key, "push").is_empty());
    let attempt = f.get("c").attempt().to_string();
    assert_eq!(f.field("delivery", &key, "attempt"), attempt);
    assert!(!f.field("delivery", &key, "at").is_empty());
}

#[test]
fn two_active_stories_get_only_their_own_questions() {
    let (f, sim) = scene("dlv-two");
    held(&f, "d", "s-2", "acme/app#8");
    sim.ask("acme/app#8", "q-1");
    round(&f);
    assert_eq!(sent(&f), ["request s-2 pending"]);
    sim.ask(PR, "q-1");
    round(&f);
    assert_eq!(sent(&f).len(), 2);
    assert!(sent(&f).contains(&"request s-1 pending".to_string()));
}

#[test]
fn a_session_of_an_old_attempt_or_a_released_one_gets_nothing_and_the_question_waits_in_sight() {
    let cases = [
        ("attempt", "999"),
        ("released", "1"),
        ("state", "not_found"),
    ];
    for (field, value) in cases {
        let (f, sim) = scene(&format!("dlv-old-{field}"));
        f.put_field("session", "s-1", field, value);
        sim.ask(PR, "q-1");
        round(&f);
        assert_eq!(sent(&f), [""; 0], "{field}");
        let v = f.run(SHOWN, &[("chantier", "c")], &[]).unwrap();
        let text = anvil_core::encode(&v);
        assert!(text.contains("request_open"), "{field}: {text}");
    }
}

#[test]
fn a_question_answered_before_it_left_is_withdrawn() {
    let (f, sim) = scene("dlv-skip");
    sim.ask(PR, "q-1");
    round(&f);
    sim.change(PR, |of| of.asked.clear());
    round(&f);
    assert_eq!(sent(&f), ["request s-1 skipped"]);
    let key = format!("{PR}/q-1");
    assert_eq!(f.field("delivery", &key, "delivered_to"), "s-1", "kept");
}

#[test]
fn an_answer_of_the_pilot_is_delivered_to_the_session_that_was_asked() {
    let (f, sim) = scene("dlv-reply");
    sim.ask(PR, "q-1");
    round(&f);
    sim.change(PR, |of| {
        of.asked.clear();
        of.replies.push(Reply {
            pr: PR.into(),
            request: "q-1".into(),
            event: "e-1".into(),
            text: "Keep it.".into(),
        });
    });
    round(&f);
    round(&f);
    let all = sent(&f);
    assert_eq!(all.len(), 2, "{all:?}");
    assert!(all.contains(&"answer s-1 pending".to_string()), "{all:?}");
}

#[test]
fn a_store_that_does_not_read_delivers_nothing_and_withdraws_nothing() {
    let (f, sim) = scene("dlv-broken");
    sim.ask(PR, "q-1");
    round(&f);
    sim.0.borrow_mut().broken = true;
    round(&f);
    assert_eq!(sent(&f), ["request s-1 pending"]);
    let v = f.run(SHOWN, &[("chantier", "c")], &[]).unwrap();
    assert!(anvil_core::encode(&v).contains("rejection_unknown"));
}

#[test]
fn a_question_without_one_work_item_is_listed_for_the_pilot_never_guessed() {
    let (f, sim) = scene("dlv-unrouted");
    sim.ask("acme/app#99", "q-1");
    round(&f);
    assert_eq!(sent(&f), [""; 0]);
    let v = f.run(LISTED, &[], &[]).unwrap();
    let Value::Object(o) = &v else { panic!() };
    let Some(Value::List(l)) = o.get("unrouted") else {
        panic!("{v:?}")
    };
    assert_eq!(l.len(), 1);
    assert_eq!(
        (txt(&l[0], "pr"), txt(&l[0], "request")),
        ("acme/app#99".into(), "q-1".into())
    );
    assert!(!anvil_core::encode(&l[0]).contains("bound"), "not its text");
    // two work items claim one pull request: nobody gets it
    held(&f, "d", "s-2", PR);
    sim.ask(PR, "q-2");
    round(&f);
    assert_eq!(sent(&f), [""; 0]);
}

#[test]
fn a_stopped_session_of_the_current_attempt_is_woken_for_the_question() {
    let (f, sim) = scene("dlv-stopped");
    f.put_field("session", "s-1", "state", "stopped");
    sim.ask(PR, "q-1");
    round(&f);
    let all = sent(&f);
    assert_eq!(all.len(), 1, "{all:?}");
    assert!(all[0].starts_with("request s-1 "), "{all:?}");
}

#[test]
fn a_session_of_another_project_never_gets_it() {
    let (mut f, sim) = scene("dlv-project");
    let one = |name: &str, repo: &str| ProjectRef {
        name: name.into(),
        repos: vec![repo.into()],
    };
    f.projects = vec![one("p", "/r"), one("q", "/q")];
    // a session of project q on a work item of the same name
    f.session("s-q", "c", "story-writer");
    f.put_field("session", "s-q", "repo", "/q");
    let attempt = f.get("c").attempt().to_string();
    f.put_field("session", "s-q", "attempt", &attempt);
    sim.ask(PR, "q-1");
    round(&f);
    assert_eq!(sent(&f), ["request s-1 pending"]);
    f.put_field("session", "s-1", "released", "1");
    sim.ask(PR, "q-2");
    round(&f);
    assert!(
        !sent(&f).iter().any(|p| p.contains("s-q")),
        "{:?}",
        sent(&f)
    );
}

#[test]
fn reconcile_delivers_too() {
    let (f, sim) = scene("dlv-reconcile");
    // launched: a reservation would be undone by the same run
    f.put_field("session", "s-1", "tool_ref", "fk");
    sim.ask(PR, "q-1");
    f.run("agents.reconcile", &[], &[]).unwrap();
    assert_eq!(sent(&f), ["request s-1 pending"]);
}

// ---- what the work item shows

#[test]
fn a_refusal_stays_on_the_work_item_until_review_lifts_it() {
    let (f, sim) = scene("dlv-refusal");
    sim.ask(PR, "q-1");
    sim.change(PR, |of| {
        of.asked.clear();
        of.rejections = Ok((vec!["d-five".into()], Some(3)));
    });
    assert_eq!(condition(&f, "c"), "rejection_outstanding");
    round(&f);
    assert_eq!(sent(&f), [""; 0], "a refusal launches and sends nothing");
    assert_eq!(f.sim.launched().len(), 0);
    // a new attempt of the work item: the refusal is still there
    let before = f.get("c").attempt();
    f.put_field("session", "s-1", "tool_ref", "t");
    f.put_field("session", "s-1", "state", "stopped");
    let kv = [("chantier", "c"), ("option", "resume"), ("note", "again")];
    f.run("agents.chantier.decide", &kv, &[("cites", &[])])
        .unwrap();
    assert_ne!(f.get("c").attempt(), before);
    assert_eq!(condition(&f, "c"), "rejection_outstanding");
    sim.change(PR, |of| {
        of.rejections = Err("a record cannot be read".into())
    });
    assert_eq!(condition(&f, "c"), "rejection_unknown");
    sim.change(PR, |of| of.rejections = Ok((vec![], None)));
    assert_ne!(condition(&f, "c"), "rejection_outstanding");
}

#[test]
fn a_delivery_that_failed_is_shown() {
    let (f, sim) = scene("dlv-failed");
    sim.ask(PR, "q-1");
    round(&f);
    let key = f.field("delivery", &format!("{PR}/q-1"), "push");
    assert!(!key.is_empty(), "no delivery was recorded");
    for state in ["failed", "unconfirmed"] {
        f.put_field("push", &key, "state", state);
        let v = f.run(SHOWN, &[("chantier", "c")], &[]).unwrap();
        assert!(
            anvil_core::encode(&v).contains("delivery_failed"),
            "{state}"
        );
    }
}

// ---- answers of a session

fn input(request: &str, event: &str) -> Value {
    val(
        &[("request", request), ("event", event), ("text", "Because.")],
        &[],
    )
}

#[test]
fn the_session_of_the_change_answers_under_its_own_name() {
    let (f, sim) = scene("ans-ok");
    sim.ask(PR, "q-1");
    prove(&f, "s-1");
    let out = answer(&f, session("s-1"), input("q-1", "e-1")).unwrap();
    assert_eq!(txt(&out, "result"), "recorded");
    let again = answer(&f, session("s-1"), input("q-1", "e-1")).unwrap();
    assert_eq!(txt(&again, "result"), "already");
    let want = format!("{PR} q-1 e-1 session:s-1");
    assert_eq!(sim.0.borrow().answers, [want]);
}

#[test]
fn nobody_else_answers_for_it() {
    let (f, sim) = scene("ans-no");
    held(&f, "d", "s-2", "acme/app#8");
    sim.ask(PR, "q-1");
    sim.ask("acme/app#8", "q-8");
    prove(&f, "s-1");
    prove(&f, "s-2");
    let no = |who, i: Value| refused(answer(&f, who, i));
    for who in [
        Principal::Pilot,
        Principal::LocalCli,
        Principal::Agent { session: None },
        session("ghost"),
    ] {
        assert_eq!(no(who, input("q-1", "e")), "identity_mismatch");
    }
    // the name of the session with a token that is not its own
    unsafe { std::env::set_var("ANVIL_SESSION_TOKEN", "another") };
    assert_eq!(no(session("s-1"), input("q-1", "e")), "identity_mismatch");
    prove(&f, "s-1");
    // the question of another story, then one that does not exist
    assert_eq!(no(session("s-2"), input("q-1", "e")), "request_other_story");
    assert_eq!(
        no(session("s-1"), input("q-none", "e")),
        "request_not_found"
    );
    f.put_field("session", "s-1", "attempt", "999");
    assert_eq!(no(session("s-1"), input("q-1", "e")), "session_fenced");
    assert_eq!(sim.0.borrow().answers, [""; 0]);
    // no pull request on its work item
    let mut rec = f.get("d");
    rec.review = String::new();
    f.put("d", &rec);
    assert_eq!(no(session("s-2"), input("q-8", "e")), "review_unmapped");
}

#[test]
fn an_answer_is_a_text_or_a_head_and_names_no_responder() {
    let (f, sim) = scene("ans-form");
    sim.ask(PR, "q-1");
    prove(&f, "s-1");
    let no = |i: Value| refused(answer(&f, session("s-1"), i));
    assert_eq!(
        no(val(&[("request", "q-1"), ("event", "e")], &[])),
        "input_invalid"
    );
    let head = "a".repeat(40);
    let both = [
        ("request", "q-1"),
        ("event", "e"),
        ("text", "x"),
        ("head", &head),
    ];
    assert_eq!(no(val(&both, &[])), "input_invalid");
    let bad = [("request", "q-1"), ("event", "e"), ("head", "HEAD")];
    assert_eq!(no(val(&bad, &[])), "input_invalid");
    let d = answer_descriptor(&f);
    let forged = val(
        &[
            ("request", "q-1"),
            ("event", "e"),
            ("text", "x"),
            ("responder", "pilot"),
        ],
        &[],
    );
    assert!(conforms(&d.input, &forged).is_err());
    assert!(!d.pilot_only && d.mutating);
}

#[test]
fn a_session_that_claims_the_pull_request_of_another_story_answers_nothing_there() {
    let (f, sim) = scene("ans-claimed");
    sim.ask(PR, "q-1");
    prove(&f, "s-1");
    held(&f, "d", "s-2", PR);
    let i = val(&[("request", "q-1"), ("event", "e"), ("text", "x")], &[]);
    assert_eq!(refused(answer(&f, session("s-1"), i)), "review_unmapped");
    assert!(sim.0.borrow().answers.is_empty());
}

#[test]
fn a_question_withdrawn_when_its_session_vanished_comes_back_with_it() {
    let (f, sim) = scene("dlv-back");
    sim.ask(PR, "q-1");
    round(&f);
    let all = block_on(pushes(&f.ctx(None).store)).unwrap().unwrap();
    f.put_field("push", &all[0].id, "state", "skipped");
    round(&f);
    assert_eq!(sent(&f), ["request s-1 pending"]);
}

// ---- citations and the launch

#[test]
fn a_correction_request_cites_what_review_knows() {
    let (f, sim) = scene("cite");
    sim.ask(PR, "q-1");
    sim.change(PR, |of| {
        of.revisions = [("d-five".to_string(), "r-now".to_string())].into();
    });
    let line =
        |d: &str, r: &str| format!(r#"{{"decision":"{d}","pr":"{PR}","review_revision":"{r}"}}"#);
    let resume = |cite: &str| {
        f.run(
            "agents.chantier.decide",
            &[("chantier", "c"), ("option", "resume"), ("note", "fix it")],
            &[("cites", &[cite])],
        )
    };
    f.put_field("session", "s-1", "tool_ref", "t");
    f.put_field("session", "s-1", "state", "stopped");
    assert_eq!(refused(resume(&line("d-none", "r-now"))), "cite_invalid");
    let stale = resume(&line("d-five", "r-old")).unwrap_err();
    assert_eq!(stale.id(), "cite_stale");
    assert_eq!(txt(stale.data().unwrap(), "review_revision"), "r-now");
}

fn cite(decision: &str, revision: &str) -> String {
    format!(r#"{{"decision":"{decision}","pr":"{PR}","review_revision":"{revision}"}}"#)
}

fn on_pr(f: &Fx) {
    let mut rec = f.get("st-9");
    rec.review = PR.into();
    f.put("st-9", &rec);
}

#[test]
fn a_session_launched_by_hand_starts_with_the_open_questions() {
    let (f, sim) = played(fx_builtin("launch-hand"));
    f.packed_full();
    on_pr(&f);
    sim.ask(PR, "q-1");
    let root = f.root();
    let kv = [
        ("chantier", "st-9"),
        ("repo", root.as_str()),
        ("role", "codeur"),
        ("prompt", "Go.\n"),
    ];
    f.run("agents.session.launch", &kv, &[]).unwrap();
    let prompt = f.sent_prompt().expect("a launch");
    for part in ["q-1", "Why this bound?", "d-five", "src/a.rs", ANSWER] {
        assert!(prompt.contains(part), "{part}: {prompt}");
    }
}

#[test]
fn the_launch_after_a_correction_request_carries_the_note_then_the_citations() {
    let (f, sim) = played(fx_builtin("launch-back"));
    f.validated(STD_X, "light");
    on_pr(&f);
    sim.ask(PR, "q-1");
    sim.change(PR, |of| {
        of.revisions = [("d-five".to_string(), "r-now".to_string())].into();
    });
    let mut rec = f.get("st-9");
    rec = rec.submit_with("codeur", "s-2", "c4", &[], 9).unwrap().next;
    rec = rec.decide("validate", 10).unwrap().next;
    let next = rec.submit_with("reviewer", "s-3", "c5", &[], 11);
    f.put("st-9", &next.unwrap().next);
    let kv = [
        ("chantier", "st-9"),
        ("option", "back-code"),
        ("note", "cover the edge"),
    ];
    let line = cite("d-five", "r-now");
    f.run("agents.chantier.decide", &kv, &[("cites", &[&line])])
        .unwrap();
    let prompt = f.sent_prompt().expect("a launch");
    let note = prompt.find("cover the edge").expect("the note");
    let cited = prompt.find("r-now").unwrap_or_else(|| panic!("{prompt}"));
    assert!(
        note < cited && prompt[note..].contains("d-five"),
        "{prompt}"
    );
    assert!(prompt.contains("Why this bound?"), "{prompt}");
}

#[test]
fn a_launch_goes_on_when_review_cannot_be_read_and_says_so() {
    let (f, sim) = played(fx_builtin("launch-blind"));
    f.packed_full();
    on_pr(&f);
    sim.0.borrow_mut().broken = true;
    let root = f.root();
    let kv = [
        ("chantier", "st-9"),
        ("repo", root.as_str()),
        ("role", "codeur"),
    ];
    f.run("agents.session.launch", &kv, &[]).unwrap();
    let prompt = f.sent_prompt().expect("a launch");
    assert!(prompt.contains("could not be read"), "{prompt}");
}

// ---- the module as it is built

#[test]
fn the_built_module_reads_a_refusal_recorded_in_the_store() {
    let f = fx("real-records");
    let db = f.dir.join("s.db");
    // nothing here may reach another store
    unsafe { std::env::set_var("ANVIL_STORE", &db) };
    held(&f, "c", "s-1", PR);
    let old = anvil_diff::verdict::Review {
        decision: "d-old".into(),
        state: anvil_diff::verdict::State::Rejected,
        reason: None,
        head: "a".repeat(40),
        digest: "x".into(),
        summary: "Old".into(),
        at: 5,
        analysis: None,
    };
    let diff = ModuleStore::new(&f.store, "diff", Author::UiUser, &f.clock);
    let change = anvil_core::Change::field("body", &old.to_body());
    let key = anvil_diff::verdict::key(PR, "d-old");
    block_on(diff.apply(&[("review".into(), key, change)]))
        .unwrap()
        .unwrap();
    let reads = StoreReviews::at(db).of(PR).unwrap().rejections.unwrap();
    assert_eq!(reads.0, ["d-old"]);
    // the module built for production, not the one with a reader set by the test
    let built = Agents::new(SimRepo::default(), SimForge::default())
        .with_launcher(SimLauncher::new())
        .with_data(f.dir.clone());
    let ctx = f.ctx(None);
    let input = val(&[("chantier", "c")], &[]);
    let v = block_on(built.execute(SHOWN, input, &ctx))
        .unwrap()
        .unwrap();
    let text = anvil_core::encode(&v);
    assert!(text.contains("rejection_outstanding"), "{text}");
}

// ---- ST-245: a work item finds its own pull request (.ctdd/stories/ST-245/01_sheet.md)

const BRANCH: &str = "an/c/s-1";

/// What `prs.refresh` stored for `env`, read by the account `login`.
fn listed_as(f: &Fx, env: &str, login: &str, status: &str, truncated: bool, rows: &[Value]) {
    let view = ModuleStore::new(&f.store, "prs", Author::UiUser, &f.clock);
    let body = anvil_core::encode(&object([
        ("viewer", Value::Str(login.into())),
        ("truncated", Value::Bool(truncated)),
        ("prs", Value::List(rows.to_vec())),
    ]));
    let fields = [
        ("body", body.as_str()),
        ("fetched_at", "1"),
        ("attempted_at", "1"),
        ("version", "1"),
        ("status", status),
        ("account", login),
    ];
    let changes: Vec<_> = fields
        .iter()
        .map(|(k, v)| {
            let c = anvil_core::Change::field(k, v.as_bytes());
            ("snapshot".to_string(), env.to_string(), c)
        })
        .collect();
    block_on(view.apply(&changes)).unwrap().unwrap();
}

/// The good list of the account `me` of the environment `personal`.
fn listed(f: &Fx, rows: &[Value]) {
    listed_as(f, "personal", "me", "ok", false, rows);
}

fn bind(f: &Fx, env: &str, login: &str) {
    let view = ModuleStore::new(&f.store, "prs", Author::UiUser, &f.clock);
    let c = anvil_core::Change::field("login", login.as_bytes());
    block_on(view.apply(&[("account".into(), env.into(), c)]))
        .unwrap()
        .unwrap();
}

fn row(locator: &str, head_ref: &str, fork: bool, state: &str) -> Value {
    let s = |x: &str| Value::Str(x.into());
    object([
        ("locator", s(locator)),
        ("head_ref", s(head_ref)),
        ("cross_repo", Value::Bool(fork)),
        ("state", s(state)),
        ("head", s("h1")),
        ("base", s("main")),
        ("base_oid", s("b0")),
    ])
}

fn open_pr(locator: &str, head_ref: &str) -> Value {
    row(locator, head_ref, false, "open")
}

/// The forge says `locator` is open.
fn on_forge(f: &Fx, locator: &str) {
    f.pull(locator, anvil_core::ForgeState::Open, Some("main"));
}

/// Session `id` of `c`, on the current attempt, on `branch`.
fn working(f: &Fx, c: &str, id: &str, branch: &str) {
    f.session(id, c, "story-writer");
    let attempt = f.get(c).attempt().to_string();
    f.put_field("session", id, "attempt", &attempt);
    f.put_field("session", id, "branch", branch);
}

/// Work item `c` without a review, in a clone of `acme/app` (environment `personal`), its session
/// `s-1` on `BRANCH`; the list and the forge hold `acme/app#7` from that branch.
fn unnamed(tag: &str) -> (Fx, Sim) {
    let (f, sim) = played(fx(tag));
    f.open("c", "story-writer").unwrap();
    let app = f.repo_at("app", "git@github.com:Acme/app.git");
    f.put_field("chantier", "c", "repo", &app);
    working(&f, "c", "s-1", BRANCH);
    let mem = anvil_memory::ops::Ctx::new(&f.clock, Author::UiUser, "declare");
    anvil_core::ready(anvil_memory::ops::set_project(
        &f.store,
        &mem,
        "p",
        "personal",
        &[app],
    ))
    .unwrap();
    bind(&f, "personal", "me");
    listed(&f, &[open_pr(PR, BRANCH)]);
    on_forge(&f, PR);
    (f, sim)
}

/// The session `by` hands over the current phase of `c`.
fn submitted(f: &Fx, c: &str, by: &str) {
    let rec = f.get(c);
    let role = rec.phases[rec.current().unwrap()].roles[0].clone();
    f.put(c, &rec.submit(&role, by, 1).unwrap().next);
}

/// `(review, rev, history length)`.
fn named(f: &Fx, c: &str) -> (String, u64, usize) {
    let rec = f.get(c);
    (rec.review.clone(), rec.rev(), rec.history.len())
}

/// One round after `change`: `(review of c, whether rev and history are the ones before)`.
fn after_round(tag: &str, change: impl FnOnce(&Fx)) -> (String, bool) {
    let (f, _) = unnamed(tag);
    change(&f);
    let before = named(&f, "c");
    round(&f);
    let after = named(&f, "c");
    (after.0.clone(), (after.1, after.2) == (before.1, before.2))
}

fn found(tag: &str, change: impl FnOnce(&Fx)) {
    assert_eq!(after_round(tag, change), (PR.to_string(), true), "{tag}");
}

fn not_found(tag: &str, change: impl FnOnce(&Fx)) {
    assert_eq!(after_round(tag, change), (String::new(), true), "{tag}");
}

#[test]
fn the_round_names_the_pull_request_of_the_sessions_branch_and_moves_no_rev() {
    let (f, _) = unnamed("find-ok");
    let before = named(&f, "c");
    round(&f);
    assert_eq!(named(&f, "c"), (PR.into(), before.1, before.2));
    round(&f);
    assert_eq!(named(&f, "c"), (PR.into(), before.1, before.2));
}

#[test]
fn a_stopped_session_of_the_current_attempt_counts() {
    found("find-stopped", |f| {
        f.put_field("session", "s-1", "state", "stopped");
    });
}

#[test]
fn the_last_submitter_counts_after_its_attempt() {
    found("find-last", |f| {
        submitted(f, "c", "s-1");
        f.put_field("session", "s-1", "attempt", "999");
    });
}

#[test]
fn an_old_attempt_that_submitted_nothing_last_does_not_count() {
    not_found("find-old", |f| {
        f.put_field("session", "s-1", "attempt", "999");
    });
}

#[test]
fn a_released_or_lost_session_does_not_count() {
    for flag in ["released", "lost"] {
        // the current attempt
        not_found(&format!("find-{flag}"), |f| {
            f.put_field("session", "s-1", flag, "1");
        });
        // the last submitter
        not_found(&format!("find-last-{flag}"), |f| {
            submitted(f, "c", "s-1");
            f.put_field("session", "s-1", flag, "1");
        });
    }
}

#[test]
fn two_open_pull_requests_of_one_branch_name_none() {
    not_found("find-two", |f| {
        listed(f, &[open_pr(PR, BRANCH), open_pr("acme/app#8", BRANCH)]);
        on_forge(f, "acme/app#8");
    });
}

#[test]
fn two_sessions_of_the_item_with_a_pull_request_each_name_none() {
    not_found("find-two-sessions", |f| {
        working(f, "c", "s-0", "an/c/s-0");
        f.put_field("session", "s-0", "attempt", "999");
        submitted(f, "c", "s-0");
        let other = open_pr("acme/app#8", "an/c/s-0");
        listed(f, &[open_pr(PR, BRANCH), other]);
        on_forge(f, "acme/app#8");
    });
}

#[test]
fn a_branch_of_two_work_items_names_neither() {
    let (f, _) = unnamed("find-shared");
    f.open("d", "story-writer").unwrap();
    let app = f.field("chantier", "c", "repo");
    f.put_field("chantier", "d", "repo", &app);
    working(&f, "d", "s-2", BRANCH);
    round(&f);
    assert_eq!(
        (f.get("c").review, f.get("d").review),
        ("".into(), "".into())
    );
}

#[test]
fn a_fork_a_closed_or_a_merged_pull_request_is_not_taken() {
    not_found("find-fork", |f| {
        listed(f, &[row(PR, BRANCH, true, "open")]);
    });
    for state in ["closed", "merged"] {
        not_found(&format!("find-row-{state}"), |f| {
            listed(f, &[row(PR, BRANCH, false, state)]);
        });
    }
    // the list is older than the forge
    for (tag, state) in [
        ("closed", anvil_core::ForgeState::Closed),
        ("merged", anvil_core::ForgeState::Merged),
    ] {
        not_found(&format!("find-since-{tag}"), |f| {
            f.pull(PR, state, Some("main"));
        });
    }
}

#[test]
fn a_candidate_the_forge_cannot_read_is_not_taken() {
    // `#9` is listed and unknown to the forge
    not_found("find-forge", |f| {
        listed(f, &[open_pr("acme/app#9", BRANCH)]);
    });
}

#[test]
fn the_same_branch_of_another_repository_is_not_taken() {
    not_found("find-other-repo", |f| {
        listed(f, &[open_pr("acme/other#7", BRANCH)]);
        on_forge(f, "acme/other#7");
    });
    found("find-both-repos", |f| {
        let other = open_pr("acme/other#7", BRANCH);
        listed(f, &[other, open_pr(PR, BRANCH)]);
        on_forge(f, "acme/other#7");
    });
}

#[test]
fn an_origin_that_cannot_be_read_names_nothing() {
    not_found("find-no-origin", |f| {
        let bare = f.repo_at("bare", "");
        f.put_field("chantier", "c", "repo", &bare);
        f.put_field("session", "s-1", "repo", &bare);
    });
}

#[test]
fn a_list_that_cannot_be_trusted_names_nothing() {
    let rows = [open_pr(PR, BRANCH)];
    not_found("find-list-failed", |f| {
        listed_as(
            f,
            "personal",
            "me",
            "failed:GitHub cannot be reached",
            false,
            &rows,
        );
    });
    not_found("find-list-cut", |f| {
        listed_as(f, "personal", "me", "ok", true, &rows);
    });
    not_found("find-list-account", |f| {
        // the environment is bound to another login since this list was read
        bind(f, "personal", "someone-else");
    });
    not_found("find-list-env", |f| {
        // only the other environment lists it
        listed(f, &[]);
        bind(f, "employer", "boss");
        listed_as(f, "employer", "boss", "ok", false, &rows);
    });
}

#[test]
fn a_pull_request_a_live_work_item_holds_is_not_taken() {
    not_found("find-held", |f| held(f, "d", "s-2", PR));
}

#[test]
fn an_ended_work_item_holds_nothing() {
    found("find-held-ended", |f| {
        held(f, "d", "s-2", PR);
        let mut rec = f.get("d");
        rec.end = anvil_agents::chantier::End::Ended;
        f.put("d", &rec);
    });
}

#[test]
fn a_review_already_set_stays() {
    let (f, _) = unnamed("find-kept");
    let kv = [("chantier", "c"), ("locator", "acme/app#3")];
    f.run("agents.chantier.review", &kv, &[]).unwrap();
    let before = named(&f, "c");
    assert_eq!(before.0, "acme/app#3", "the pilot's");
    round(&f);
    assert_eq!(named(&f, "c"), before);
}

#[test]
fn a_question_reaches_the_session_in_the_round_that_finds_its_pull_request() {
    let (f, sim) = unnamed("find-chain");
    sim.ask(PR, "q-1");
    round(&f);
    assert_eq!(f.get("c").review, PR);
    assert_eq!(sent(&f), ["request s-1 pending"]);
    assert_eq!(f.field("delivery", &format!("{PR}/q-1"), "work_item"), "c");
    let v = f.run(LISTED, &[], &[]).unwrap();
    let Value::Object(o) = &v else { panic!() };
    assert_eq!(o.get("unrouted"), Some(&Value::List(vec![])));
}

#[test]
fn the_work_item_found_by_the_round_closes_at_the_merge() {
    let (f, _) = unnamed("find-close");
    validated(&f);
    round(&f);
    assert_eq!(f.get("c").review, PR);
    f.pull(PR, anvil_core::ForgeState::Merged, Some("main"));
    let merged = Merged {
        target: PR,
        head_ref: BRANCH,
        fork: false,
    };
    let ctx = f.ctx(None);
    let closed = block_on(close_merged(&ctx, &f.dir, &merged, &f.reader())).unwrap();
    assert_eq!(closed, Closed::Ended("c".into()));
}

// ---- ST-245 review: a branch whose work item names something else

/// Every phase of `c` validated, its recorded change being what any pull request brings.
fn validated(f: &Fx) {
    while let Some(n) = f.get("c").current() {
        let rec = f.get("c");
        let role = rec.phases[n].roles[0].clone();
        let sent = rec.submit(&role, "s-1", 1).unwrap().next;
        f.put("c", &sent.decide("validate", 1).map_or(sent, |d| d.next));
    }
    let app = f.field("chantier", "c", "repo");
    f.records_a_change("c");
    f.put_field("session", "s", "repo", &app);
}

/// What `diff.gate` is told of the cycle of `pr`: `None` without a work item, else its refusals.
fn cycle(f: &Fx, pr: &str) -> Option<Vec<String>> {
    let input = object([("pr", Value::Str(pr.into()))]);
    let told = crate::modules::with_forge("diff.gate", input, &f.store);
    let Value::Object(told) = &told else { panic!() };
    let cycle = told.get("cycle").expect("a cycle");
    match txt(cycle, "state").as_str() {
        "none" => None,
        "item" => {
            let Value::Object(c) = cycle else { panic!() };
            let Some(Value::List(all)) = c.get("refusals") else {
                panic!("{cycle:?}")
            };
            let text = |r: &Value| match r {
                Value::Str(t) => t.clone(),
                other => panic!("{other:?}"),
            };
            Some(all.iter().map(text).collect())
        }
        _ => panic!("{cycle:?}"),
    }
}

/// Some refusal says each of `words`.
fn says(refusals: &Option<Vec<String>>, words: &[&str]) -> bool {
    let all = refusals.as_deref().unwrap_or_default();
    all.iter().any(|r| words.iter().all(|w| r.contains(w)))
}

const NEXT: &str = "acme/app#8";
const WAY_OUT: &str = "agents.chantier.review";

/// `c` names `#7`; `#7` is gone from the list and `#8` is opened from the same branch.
fn replaced(f: &Fx) {
    assert_eq!(f.get("c").review, PR);
    listed(f, &[open_pr(NEXT, BRANCH)]);
    on_forge(f, NEXT);
}

fn refused_until_the_pilot_names_it(f: &Fx) {
    let told = cycle(f, NEXT);
    assert!(says(&told, &[PR, WAY_OUT]), "{told:?}");
    let kv = [("chantier", "c"), ("locator", NEXT)];
    f.run("agents.chantier.review", &kv, &[]).unwrap();
    let told = cycle(f, NEXT);
    assert!(told.is_some() && !says(&told, &[WAY_OUT]), "{told:?}");
}

#[test]
fn another_pull_request_of_the_branch_is_refused_after_the_round_named_one() {
    let (f, _) = unnamed("next-round");
    round(&f);
    replaced(&f);
    refused_until_the_pilot_names_it(&f);
}

#[test]
fn another_pull_request_of_the_branch_is_refused_after_a_session_named_one() {
    let (f, _) = unnamed("next-session");
    prove(&f, "s-1");
    let args = val(&[("chantier", "c"), ("locator", PR)], &[]);
    f.run_as(Some("s-1"), "agents.chantier.review", args)
        .unwrap();
    replaced(&f);
    refused_until_the_pilot_names_it(&f);
}

#[test]
fn a_work_item_that_names_another_pull_request_holds_only_its_own_live_branch() {
    type Case = (&'static str, fn(&Fx));
    let cases: [Case; 4] = [
        ("next-ended", |f| {
            let mut rec = f.get("c");
            rec.end = anvil_agents::chantier::End::Ended;
            f.put("c", &rec);
        }),
        ("next-released", |f| {
            f.put_field("session", "s-1", "released", "1")
        }),
        ("next-branch", |f| {
            f.put_field("session", "s-1", "branch", "an/c/s-9")
        }),
        ("next-fork", |f| {
            listed(f, &[row(NEXT, BRANCH, true, "open")])
        }),
    ];
    for (tag, change) in cases {
        let (f, _) = unnamed(tag);
        round(&f);
        replaced(&f);
        change(&f);
        assert_eq!(cycle(&f, NEXT), None, "{tag}");
    }
}

#[test]
fn a_shared_branch_stays_refused_until_each_live_work_item_names_the_pull_request() {
    let (f, _) = unnamed("shared-one");
    validated(&f);
    round(&f);
    assert_eq!(f.get("c").review, PR);
    assert_eq!(cycle(&f, PR), Some(vec![]), "`c` alone is clean");
    f.open("st-beta", "story-writer").unwrap();
    let app = f.field("chantier", "c", "repo");
    f.put_field("chantier", "st-beta", "repo", &app);
    working(&f, "st-beta", "s-2", BRANCH);
    let told = cycle(&f, PR);
    assert!(says(&told, &["st-beta", WAY_OUT]), "{told:?}");
    // named on both: each is judged by its review
    let mut rec = f.get("st-beta");
    rec.review = PR.into();
    f.put("st-beta", &rec);
    let told = cycle(&f, PR);
    assert!(
        told.as_deref().is_some_and(|r| !r.is_empty()) && !says(&told, &[WAY_OUT]),
        "{told:?}"
    );
    rec.end = anvil_agents::chantier::End::Ended;
    rec.review = String::new();
    f.put("st-beta", &rec);
    assert_eq!(cycle(&f, PR), Some(vec![]));
}

#[test]
fn a_search_that_fails_stops_nothing_and_the_next_round_retries() {
    let (f, sim) = unnamed("find-error");
    held(&f, "st-held", "s-2", "acme/app#99");
    sim.ask("acme/app#99", "q-1");
    // the search opens the store by path: that path is not a database
    let good = std::env::var_os("ANVIL_STORE").unwrap();
    let broken = f.dir.join("broken.db");
    std::fs::write(&broken, "not a database, ".repeat(64)).unwrap();
    // nextest runs each test in its own process
    unsafe { std::env::set_var("ANVIL_STORE", &broken) };
    let out = f.run("agents.session.refresh", &[], &[]);
    assert!(out.is_ok(), "{out:?}");
    assert_eq!(sent(&f), ["request s-2 pending"]);
    assert_eq!(f.get("c").review, "");
    unsafe { std::env::set_var("ANVIL_STORE", good) };
    round(&f);
    assert_eq!(f.get("c").review, PR);
}
