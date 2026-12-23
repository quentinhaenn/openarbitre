//! Store-level tests of resume, attach, the answer scan, `send` and the delivery tick (ST-38b
//! T-5, T-6; matrix rows 19 to 62, 72 to 76). A `SimLauncher` plays the tool; sessions are planted
//! (their token cannot be presented in-process): the proven-caller rows and the two-process
//! rows are in `crates/cli/tests/agents_wake.rs`.

use std::path::PathBuf;

use anvil_agents::launcher::{Capability, LaunchSpec, Launcher, Mode, SimLauncher};
use anvil_agents::pilot::{Authorized, SentBack};
use anvil_core::{
    Actor, Author, Clock, ItemOp, ItemType, LocalBoxFuture, Module, ModuleStore, Recipient,
    SimClock, SimForge, SimRepo, apply_items,
};

use super::*;
use crate::store::block_on;

struct W {
    dir: PathBuf,
    store: anvil_sqlite::SqliteStore,
    clock: SimClock,
    sim: SimLauncher,
}

/// With the baseline written: what exists from now on is news (RG-ST38b-3.2).
fn w(tag: &str) -> W {
    let w = w_with(tag, SimLauncher::new());
    w.refresh();
    w
}

/// `w`, for a test that already holds a `w`.
fn fresh(tag: &str) -> W {
    w(tag)
}

fn w_with(tag: &str, sim: SimLauncher) -> W {
    let dir = std::env::temp_dir().join(format!("anvil-wake-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store = crate::store::open(&dir.join("s.db")).expect("store");
    super::super::chantier::tests::accept_cards(&store, &["p1", "unassigned"]);
    W {
        store,
        dir,
        clock: SimClock::new(1_000_000),
        sim,
    }
}

fn val(kv: &[(&str, &str)]) -> Value {
    object(kv.iter().map(|(k, v)| (*k, Value::Str((*v).into()))))
}

fn txt(v: &Value, k: &str) -> String {
    input_text(v, k).unwrap_or_default().to_string()
}

fn items(v: &Value, k: &str) -> Vec<Value> {
    match v {
        Value::Object(o) => match o.get(k) {
            Some(Value::List(l)) => l.clone(),
            other => panic!("{k}: {other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

fn num(v: &Value, k: &str) -> i64 {
    match v {
        Value::Object(o) => match o.get(k) {
            Some(Value::Int(n)) => *n,
            other => panic!("{k}: {other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

fn refused<T: std::fmt::Debug>(r: Result<T, ActionError>) -> String {
    r.expect_err("a refusal").id().to_string()
}

const IDLE: (&str, &str, &str) = ("idle", "done", "");
const BUSY: (&str, &str, &str) = ("busy", "blocked", "");
const STOPPED: (&str, &str, &str) = ("", "stopped", "");

/// The fingerprint of a gesture of work item `item`, in a repository of `project`.
fn sealed_for(item: &str, project: &str) -> String {
    let l = ["", "", "", "", "", "", "", item, project, ""];
    anvil_core::encode(&Value::List(l.map(|x| Value::Str(x.into())).into()))
}

impl W {
    fn agents(&self) -> Agents<SimRepo> {
        Agents::new(SimRepo::default(), SimForge::default())
            .with_data(self.dir.clone())
            .with_launcher(self.sim.clone())
    }

    fn ctx(&self) -> Context<'_, anvil_sqlite::SqliteStore> {
        self.clock.advance(1);
        let author = Author::UiUser;
        Context {
            projects: super::super::chantier::tests::one_named("p1", vec!["/w".into()]),
            author,
            clock: &self.clock,
            store: ModuleStore::new(&self.store, "agents", author, &self.clock),
            ai: None,
            principal: anvil_core::Principal::Pilot,
        }
    }

    fn call(&self, name: &str, kv: &[(&str, &str)]) -> Result<Value, ActionError> {
        let (agents, ctx) = (self.agents(), self.ctx());
        let args = super::super::chantier::tests::pilot_rev(&ctx, name, val(kv));
        let run: LocalBoxFuture<'_, _> = agents.execute(name, args, &ctx);
        block_on(run).expect("ready")
    }

    fn refresh(&self) -> Value {
        self.call("agents.session.refresh", &[]).expect("refresh")
    }

    fn put(&self, category: &str, id: &str, fields: Vec<(&str, String)>) {
        let ctx = self.ctx();
        block_on(ctx.store.apply(&record(category, id, fields)))
            .expect("ready")
            .expect("applied");
    }

    fn field(&self, category: &str, id: &str, k: &str) -> String {
        let ctx = self.ctx();
        let st = block_on(ctx.store.state(category, id)).expect("ready");
        st.expect("loads")
            .and_then(|s| s.text(k))
            .unwrap_or_default()
    }

    /// A started session of `chantier` that the tool lists with `words`; returns its reference.
    fn session(&self, id: &str, chantier: &str, words: (&str, &str, &str)) -> String {
        let copy = self.dir.join("work").join(chantier).join(id);
        std::fs::create_dir_all(&copy).unwrap();
        let name = format!("an-{id}");
        let spec = LaunchSpec {
            name: name.clone(),
            copy: copy.display().to_string(),
            ..LaunchSpec::default()
        };
        let tool_ref = self.sim.launch(&spec).unwrap();
        self.sim.script(&name, 0, words.0, words.1, words.2);
        let fields = vec![
            ("chantier", chantier.into()),
            ("role", "story-writer".into()),
            ("repo", "/w".into()),
            ("copy", copy.display().to_string()),
            ("tool", "claude".into()),
            ("tool_ref", tool_ref.clone()),
            ("digest", "d".into()),
        ];
        self.put("session", id, fields);
        tool_ref
    }

    /// The first launch of `chantier` in `role`: the gate, then the record it returns.
    fn open(&self, chantier: &str, role: &str) {
        let (agents, ctx) = (self.agents(), self.ctx());
        let writes = block_on(agents.launch_gate(&ctx, chantier, "/w", role, None))
            .unwrap()
            .unwrap();
        block_on(ctx.store.apply(&writes.writes)).unwrap().unwrap();
    }

    fn set(&self, id: &str, k: &str, v: &str) {
        self.put("session", id, vec![(k, v.into())]);
    }

    /// A gesture of the verified session `session`: the go given at `at`.
    fn go(&self, id: &str, session: &str, at: i64) {
        self.gesture(id, session, Recipient::Pilot, &[]);
        self.regrant(id, at);
    }

    fn regrant(&self, id: &str, at: i64) {
        let auth = Authorized {
            fingerprint: self.field("gesture", id, "fingerprint"),
            at,
            target_branch: String::new(),
            head: String::new(),
        };
        let v = if at == 0 {
            String::new()
        } else {
            auth.encode()
        };
        self.put("gesture", id, vec![("authorized", v)]);
    }

    fn gesture(&self, id: &str, session: &str, to: Recipient, options: &[(&str, &str)]) {
        let item = anvil_agents::key::scoped("p1", &self.field("session", session, "chantier"));
        let fields = vec![
            ("form", "authorize".into()),
            ("fingerprint", sealed_for(&item, "")),
            ("key", format!("k-{id}")),
            ("session", session.into()),
            ("verified", "1".into()),
            ("tool", "claude".into()),
            ("copy", "/c".into()),
        ];
        self.put("gesture", id, fields);
        let op = ItemOp::Create {
            id: Some(id.into()),
            kind: ItemType::Gesture,
            title: "g".into(),
            recipient: to,
            origin_object: None,
            parent: None,
            due: None,
            on_behalf_of_user: false,
            options: options
                .iter()
                .map(|(k, l)| (k.to_string(), l.to_string()))
                .collect(),
        };
        let ctx = self.ctx();
        block_on(ctx.store.apply_items(&[], &[op]))
            .unwrap()
            .unwrap();
    }

    fn choose(&self, id: &str, option: &str) {
        let op = ItemOp::Choose {
            id: id.into(),
            option: option.into(),
        };
        let ops = [op];
        let r = apply_items(
            &self.store,
            &self.clock,
            Author::CliUser,
            Actor::Pilot,
            vec![],
            &ops,
            &[],
        );
        block_on(r).unwrap().unwrap();
    }

    fn send_back(&self, id: &str, note: &str, at: i64) {
        let sb = SentBack {
            note: note.into(),
            at,
        };
        self.put(
            "gesture",
            id,
            vec![("sent_back", sb.encode()), ("authorized", String::new())],
        );
    }

    fn pushes(&self) -> Vec<Value> {
        items(&self.call("agents.push.list", &[]).unwrap(), "pushes")
    }

    fn gestures_dump(&self) -> String {
        let ctx = self.ctx();
        let rows = block_on(ctx.store.records("gesture")).unwrap().unwrap();
        format!("{rows:?}")
    }

    fn session_row(&self, id: &str) -> Value {
        let out = self.call("agents.session.list", &[]).unwrap();
        items(&out, "sessions")
            .into_iter()
            .find(|r| txt(r, "id") == id)
            .expect("a row")
    }
}

fn alerts_of_row(r: &Value) -> i64 {
    match r {
        Value::Object(o) => match o.get("alerts") {
            Some(Value::Int(n)) => *n,
            other => panic!("{other:?}"),
        },
        _ => panic!("object"),
    }
}

const GO_TEXT: &str =
    "the pilot gave the go on gesture g-1. go given; run it with agents gesture run --gesture <id>";

// ---- resume (rows 19 to 31, 76) -------------------------------------------------------------

#[test]
fn a_stopped_session_is_woken_with_its_reference_and_nothing_else_moves_rows_19_75() {
    let w = w("resume-same");
    let r = w.session("s-a", "c", STOPPED);
    w.refresh();
    w.go("g-1", "s-a", 1);
    w.go("g-2", "s-a", 2);
    let before = w.gestures_dump();
    let out = w.call("agents.session.resume", &[("id", "s-a")]).unwrap();
    assert_eq!(txt(&out, "via"), "same");
    assert_eq!(txt(&out, "tool_ref"), r);
    assert_eq!(w.sim.resumed(), vec![(r.clone(), None)]);
    assert_eq!(w.field("session", "s-a", "tool_ref"), r);
    assert_eq!(w.field("session", "s-a", "links"), "");
    assert_eq!(w.field("session", "s-a", "resuming"), "");
    assert_eq!(w.gestures_dump(), before);
    // the poll then shows it running and the rule "identity after a resume" is not shown
    w.refresh();
    let row = w.session_row("s-a");
    assert_eq!(txt(&row, "state"), "active");
    let watched = format!("{row:?}");
    assert!(!watched.contains("identity after a resume"), "{watched}");
}

#[test]
fn a_copy_is_one_link_and_the_gestures_still_name_the_same_session_rows_20_74() {
    let w = w("resume-copy");
    let r = w.session("s-a", "c", STOPPED);
    w.refresh();
    w.go("g-1", "s-a", 1);
    let before = w.gestures_dump();
    w.sim.set_force_copy(true);
    let out = w.call("agents.session.resume", &[("id", "s-a")]).unwrap();
    assert_eq!(txt(&out, "via"), "copy");
    let copy = txt(&out, "tool_ref");
    assert_ne!(copy, r);
    assert_eq!(w.field("session", "s-a", "tool_ref"), copy);
    assert_eq!(w.gestures_dump(), before);
    let row = w.session_row("s-a");
    let links = items(&row, "links");
    assert_eq!(links.len(), 1);
    assert_eq!(
        (
            txt(&links[0], "from"),
            txt(&links[0], "to"),
            txt(&links[0], "by")
        ),
        (r, copy, "launcher".to_string())
    );
    let watched = format!("{row:?}");
    assert!(watched.contains("identity after a resume"), "{watched}");
}

#[test]
fn a_running_session_is_never_resumed_and_the_tool_is_not_called_row_21() {
    let w = w("resume-running");
    for (id, words) in [
        ("s-a", BUSY),
        ("s-b", IDLE),
        ("s-c", ("waiting", "blocked", "permission prompt")),
    ] {
        w.session(id, id, words);
    }
    w.refresh();
    for id in ["s-a", "s-b", "s-c"] {
        assert_eq!(
            refused(w.call("agents.session.resume", &[("id", id)])),
            "session_running"
        );
    }
    // `unknown`: planted, never polled
    let w2 = w2_unknown();
    assert_eq!(
        refused(w2.call("agents.session.resume", &[("id", "s-a")])),
        "session_running"
    );
    assert_eq!(w.sim.resumed(), vec![]);
    assert_eq!(w2.sim.resumed(), vec![]);
}

fn w2_unknown() -> W {
    let w = w("resume-unknown");
    w.session("s-a", "c", STOPPED);
    w
}

#[test]
fn a_lost_session_the_tool_still_knows_is_woken_row_22() {
    let w = w("resume-lost");
    let r = w.session("s-a", "c", IDLE);
    w.sim.vanish("an-s-a", 0);
    w.refresh();
    assert_eq!(txt(&w.session_row("s-a"), "state"), "not_found");
    let out = w.call("agents.session.resume", &[("id", "s-a")]).unwrap();
    assert_eq!(txt(&out, "via"), "same");
    assert_eq!(w.sim.resumed(), vec![(r, None)]);
}

#[test]
fn a_refusing_tool_restores_the_state_and_leaves_no_link_rows_23_24() {
    let w = w("resume-refused");
    w.session("s-a", "c", STOPPED);
    w.refresh();
    w.sim.set_mode(Mode::Refuse("nope".into()));
    assert_eq!(
        refused(w.call("agents.session.resume", &[("id", "s-a")])),
        "resume_refused"
    );
    assert_eq!(w.field("session", "s-a", "state"), "stopped");
    assert_eq!(w.field("session", "s-a", "resuming"), "");
    assert_eq!(w.field("session", "s-a", "links"), "");
    w.sim.set_mode(Mode::Untrusted);
    let e = w
        .call("agents.session.resume", &[("id", "s-a")])
        .unwrap_err();
    assert_eq!(e.id(), "repo_not_trusted");
    assert!(e.message().contains("trust"), "{}", e.message());
    assert_eq!(w.field("session", "s-a", "state"), "stopped");
}

#[test]
fn the_cap_the_phase_the_copy_and_the_prompt_refuse_before_the_tool_rows_25_27_29_31() {
    let w = w("resume-checks");
    w.put("settings", "pilot", vec![("n_sessions", "2".into())]);
    w.session("s-a", "c", STOPPED);
    w.session("s-b", "c", BUSY);
    w.session("s-c", "c", BUSY);
    w.refresh();
    assert_eq!(
        refused(w.call("agents.session.resume", &[("id", "s-a")])),
        "session_cap_reached"
    );
    // the cap counts the others: one live of two leaves room
    w.set("s-c", "state", "stopped");
    w.sim.script("an-s-c", 0, "", "stopped", "");
    w.refresh();
    w.call("agents.session.resume", &[("id", "s-a")]).unwrap();
    // a prompt that starts with `-`
    assert_eq!(
        refused(w.call("agents.session.resume", &[("id", "s-c"), ("prompt", "--x")])),
        "prompt_invalid"
    );
    // a copy that is gone
    let copy = w.field("session", "s-c", "copy");
    std::fs::remove_dir_all(copy).unwrap();
    assert_eq!(
        refused(w.call("agents.session.resume", &[("id", "s-c")])),
        "copy_missing"
    );
    // a work item in `story` refuses a planner
    w.open("d", "story-writer");
    w.session("s-d", "d", STOPPED);
    w.set("s-d", "role", "codeur");
    w.refresh();
    assert_eq!(
        refused(w.call("agents.session.resume", &[("id", "s-d")])),
        "phase_role_refused"
    );
    assert_eq!(
        w.sim.resumed().len(),
        1,
        "the tool was called once, for s-a"
    );
}

#[test]
fn the_other_refusals_unknown_released_no_reference_and_a_tool_that_cannot_resume() {
    let w = w("resume-misc");
    assert_eq!(
        refused(w.call("agents.session.resume", &[("id", "s-x")])),
        "session_unknown"
    );
    w.session("s-a", "c", STOPPED);
    w.set("s-a", "released", "1");
    assert_eq!(
        refused(w.call("agents.session.resume", &[("id", "s-a")])),
        "session_unknown"
    );
    // stopped, without a tool reference
    w.put(
        "session",
        "s-n",
        vec![
            ("chantier", "c".into()),
            ("state", "stopped".into()),
            ("copy", "/tmp".into()),
        ],
    );
    assert_eq!(
        refused(w.call("agents.session.resume", &[("id", "s-n")])),
        "session_no_reference"
    );
    let weak = w_with(
        "resume-weak",
        SimLauncher::new().without(Capability::Resume),
    );
    weak.session("s-a", "c", STOPPED);
    assert_eq!(
        refused(weak.call("agents.session.resume", &[("id", "s-a")])),
        "launcher_cannot_resume"
    );
    assert_eq!(w.sim.resumed(), vec![]);
}

#[test]
fn a_poll_during_a_resume_leaves_the_reservation_and_the_stamp_expires_row_76() {
    let w = w("resume-poll");
    w.session("s-a", "c", STOPPED);
    w.refresh();
    // a resume reserved the session a moment ago
    let now = w.clock.now();
    w.set("s-a", "state", "unknown");
    w.set("s-a", "resuming", &now.to_string());
    w.refresh();
    assert_eq!(w.field("session", "s-a", "state"), "unknown");
    // 120 s later the stamp is ignored and the poll corrects the state
    w.clock.advance(120_000);
    w.refresh();
    assert_eq!(w.field("session", "s-a", "state"), "stopped");
}

// ---- unlinked and attach (rows 32 to 36, 60) -----------------------------------------------

fn candidate(w: &W, name: &str, copy: &str) -> String {
    let spec = LaunchSpec {
        name: name.into(),
        copy: copy.into(),
        ..LaunchSpec::default()
    };
    w.sim.launch(&spec).unwrap()
}

#[test]
fn unlinked_lists_the_tools_sessions_in_the_copy_that_no_record_claims_row_32() {
    let w = w("unlinked");
    w.session("s-a", "c", STOPPED);
    let copy = w.field("session", "s-a", "copy");
    let extra = candidate(&w, "an-other", &copy);
    candidate(&w, "elsewhere", "/somewhere/else");
    w.session("s-b", "c", BUSY);
    let out = w.call("agents.session.unlinked", &[("id", "s-a")]).unwrap();
    let rows = items(&out, "sessions");
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(
        (txt(&rows[0], "tool_ref"), txt(&rows[0], "name")),
        (extra, "an-other".into())
    );
    assert_eq!(
        refused(w.call("agents.session.unlinked", &[("id", "s-x")])),
        "session_unknown"
    );
}

#[test]
fn the_pilot_attaches_a_conversation_and_the_rules_hold_rows_33_to_36() {
    let w = w("attach");
    let old = w.session("s-a", "c", STOPPED);
    w.refresh();
    let copy = w.field("session", "s-a", "copy");
    let new = candidate(&w, "an-other", &copy);
    // a reference the tool does not list, a claimed one
    assert_eq!(
        refused(w.call(
            "agents.session.attach",
            &[("id", "s-a"), ("tool_ref", "nope")]
        )),
        "tool_ref_unknown"
    );
    w.session("s-b", "d", BUSY);
    let claimed = w.field("session", "s-b", "tool_ref");
    assert_eq!(
        refused(w.call(
            "agents.session.attach",
            &[("id", "s-a"), ("tool_ref", &claimed)]
        )),
        "tool_ref_claimed"
    );
    // a running session is not attached
    w.refresh();
    assert_eq!(
        refused(w.call(
            "agents.session.attach",
            &[("id", "s-b"), ("tool_ref", &new)]
        )),
        "session_running"
    );
    let out = w
        .call(
            "agents.session.attach",
            &[("id", "s-a"), ("tool_ref", &new)],
        )
        .unwrap();
    assert_eq!(txt(&out, "tool_ref"), new);
    assert_eq!(w.field("session", "s-a", "tool_ref"), new);
    assert_eq!(w.field("session", "s-a", "state"), "");
    let links = items(&w.session_row("s-a"), "links");
    assert_eq!(
        (
            txt(&links[0], "from"),
            txt(&links[0], "to"),
            txt(&links[0], "by")
        ),
        (old, new, "pilot".to_string())
    );
}

#[test]
fn only_the_pilot_may_attach_and_send_and_the_rest_is_open_rows_37_53() {
    let all = Module::<anvil_sqlite::SqliteStore>::actions(&w("flags").agents());
    let flags = |n: &str| {
        let a = all.iter().find(|a| a.name == n).expect(n);
        (a.pilot_only, a.mutating)
    };
    assert_eq!(flags(ATTACH), (true, true));
    assert_eq!(flags(SEND), (true, true));
    assert_eq!(flags(RESUME), (false, true));
    assert_eq!(flags(UNLINKED), (false, false));
    assert_eq!(flags(PUSH_LIST), (false, false));
}

// ---- the scan and the delivery (rows 39 to 62, 72) -----------------------------------------

#[test]
fn a_go_on_an_idle_session_is_queued_stopped_and_woken_with_the_text_row_39() {
    let w = w("go-idle");
    let r = w.session("s-a", "c", IDLE);
    w.go("g-1", "s-a", 1);
    w.refresh();
    let rows = w.pushes();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (
            txt(&rows[0], "state"),
            txt(&rows[0], "via"),
            txt(&rows[0], "origin")
        ),
        ("delivered".into(), "same".into(), "gesture:g-1".into())
    );
    let key = txt(&rows[0], "id");
    assert!(key.starts_with("push-") && key.len() == 21, "{key}");
    assert_eq!(w.sim.stopped(), vec![r.clone()]);
    let text = format!("Anvil: {GO_TEXT} [{key}]");
    assert_eq!(w.sim.resumed(), vec![(r.clone(), Some(text))]);
    assert_eq!(txt(&rows[0], "text"), format!("Anvil: {GO_TEXT} [{key}]"));
    // settled: the reference is the same, the session runs again, nothing is reserved
    assert_eq!(w.field("session", "s-a", "tool_ref"), r);
    assert_eq!(w.field("session", "s-a", "resuming"), "");
    assert_eq!(w.field("session", "s-a", "state"), "active");
    assert_eq!(w.field("session", "s-a", "links"), "");
}

#[test]
fn a_chosen_option_and_a_note_sent_back_wake_a_stopped_session_rows_40_54() {
    let w = w("answers");
    let r = w.session("s-a", "c", STOPPED);
    w.gesture(
        "g-2",
        "s-a",
        Recipient::Pilot,
        &[("a", "staging"), ("b", "production")],
    );
    w.choose("g-2", "b");
    w.refresh();
    let rows = w.pushes();
    assert_eq!(rows.len(), 1, "{rows:?}");
    let key = txt(&rows[0], "id");
    assert_eq!(
        txt(&rows[0], "text"),
        format!("Anvil: the pilot chose option b (production) on gesture g-2. [{key}]")
    );
    assert!(
        w.sim.stopped().is_empty(),
        "a stopped session is woken, not stopped"
    );
    assert_eq!(w.sim.resumed().len(), 1);
    // a second session, a note sent back
    w.sim.script("an-s-a", 0, "", "stopped", "");
    w.sim.stop(&r).unwrap();
    w.session("s-b", "d", STOPPED);
    w.gesture("g-3", "s-b", Recipient::Agent, &[]);
    w.send_back("g-3", "redo it", 5);
    w.refresh();
    let rows: Vec<_> = w
        .pushes()
        .into_iter()
        .filter(|p| txt(p, "session") == "s-b")
        .collect();
    assert_eq!(rows.len(), 1);
    assert!(
        txt(&rows[0], "text").starts_with("Anvil: the pilot sent gesture g-3 back: redo it. ["),
        "{}",
        txt(&rows[0], "text")
    );
}

#[test]
fn a_busy_session_waits_and_is_delivered_when_idle_rows_41_42_43() {
    let w = w("busy");
    w.session("s-a", "c", BUSY);
    w.session("s-b", "d", ("waiting", "blocked", "permission prompt"));
    w.session("s-c", "e", IDLE);
    w.session("s-d", "f", IDLE);
    w.sim.vanish("an-s-d", 0);
    w.session("s-e", "g", ("weird", "", ""));
    for (i, s) in ["s-a", "s-b", "s-d", "s-e"].iter().enumerate() {
        w.go(&format!("g-{i}"), s, 1);
    }
    w.refresh();
    let rows = w.pushes();
    assert_eq!(rows.len(), 4);
    assert!(
        rows.iter().all(|p| txt(p, "state") == "pending"),
        "{rows:?}"
    );
    assert_eq!((w.sim.stopped(), w.sim.resumed()), (vec![], vec![]));
    // the busy one turns idle: delivered at the next tick, the others still wait
    w.sim.script("an-s-a", 0, "idle", "done", "");
    w.refresh();
    let done: Vec<_> = w
        .pushes()
        .into_iter()
        .filter(|p| txt(p, "state") == "delivered")
        .collect();
    assert_eq!(done.len(), 1);
    assert_eq!(txt(&done[0], "session"), "s-a");
}

#[test]
fn idle_at_the_poll_and_busy_at_the_fresh_read_is_never_stopped_row_44() {
    let w = w("fresh-read");
    w.session("s-a", "c", IDLE);
    // read 1 is the poll (idle), read 2 the fresh one before the stop (busy)
    w.sim.script_after_reads("an-s-a", 2, "busy", "blocked", "");
    w.go("g-1", "s-a", 1);
    w.refresh();
    assert!(
        w.sim.stopped().is_empty(),
        "wrong case: a busy session was stopped"
    );
    assert_eq!(w.sim.resumed(), vec![]);
    let rows = w.pushes();
    assert_eq!(
        (rows.len(), txt(&rows[0], "state").as_str()),
        (1, "pending")
    );
    assert_eq!(txt(&rows[0], "error"), "");
    // the reservation is gone: the poll that followed shows what the tool says
    assert_eq!(w.field("session", "s-a", "resuming"), "");
    assert_eq!(w.field("session", "s-a", "state"), "active");
}

#[test]
fn an_answer_reaches_its_carrier_and_no_other_session_rows_45_46_72() {
    let w = w("carriers");
    let a = w.session("s-a", "c", IDLE);
    let b = w.session("s-b", "c", IDLE);
    w.session("s-gone", "c", IDLE);
    w.set("s-gone", "released", "1");
    w.go("g-1", "s-a", 1);
    // no carrier: a session that was never started, a claim that was not verified, a released one
    w.go("g-2", "s-ghost", 1);
    w.go("g-3", "s-gone", 1);
    w.go("g-4", "s-b", 1);
    w.put("gesture", "g-4", vec![("verified", String::new())]);
    w.refresh();
    let rows = w.pushes();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(txt(&rows[0], "session"), "s-a");
    assert_eq!(
        w.sim
            .resumed()
            .iter()
            .map(|r| r.0.clone())
            .collect::<Vec<_>>(),
        vec![a]
    );
    assert!(!w.sim.stopped().contains(&b));
}

#[test]
fn the_same_answer_scanned_ten_times_is_one_push_and_a_new_go_is_another_rows_47_48() {
    let w = w("once");
    w.session("s-a", "c", BUSY);
    w.go("g-1", "s-a", 1);
    for _ in 0..10 {
        w.refresh();
    }
    assert_eq!(w.pushes().len(), 1);
    // revoke, then a go at another time: a second push (same gesture, other stamp)
    w.regrant("g-1", 0);
    w.refresh();
    w.regrant("g-1", 2);
    w.refresh();
    let rows = w.pushes();
    assert_eq!(rows.len(), 2);
    assert_ne!(txt(&rows[0], "id"), txt(&rows[1], "id"));
    // the same go again at the same stamp is the first key
    w.regrant("g-1", 1);
    w.refresh();
    assert_eq!(w.pushes().len(), 2);
}

#[test]
fn a_go_given_for_another_project_is_never_announced() {
    let w = w("origin");
    w.session("s-a", "c", BUSY);
    w.gesture("g-1", "s-a", Recipient::Pilot, &[]);
    let own = anvil_agents::key::scoped("p1", "c");
    let other = anvil_agents::key::scoped("p2", "c");
    // its repository then belonged to `p2`; its work item then was the one of `p2`; before origins
    let old = [sealed_for(&own, "p2"), sealed_for(&other, ""), "F".into()];
    for (at, fp) in (1..).zip(old) {
        w.put("gesture", "g-1", vec![("fingerprint", fp)]);
        w.regrant("g-1", at);
        w.refresh();
        assert!(w.pushes().is_empty(), "go {at}");
        let shown = w.call("agents.gesture.show", &[("id", "g-1")]).unwrap();
        assert_eq!(txt(&shown, "state"), "stale", "go {at}");
        let all = items(&w.call("agents.gesture.list", &[]).unwrap(), "gestures");
        assert_eq!(txt(&all[0], "stale"), "yes", "go {at}");
        // the pilot's same go again is no longer "unchanged"
        let fp = w.field("gesture", "g-1", "fingerprint");
        let again = w.call(
            "agents.gesture.grant",
            &[("id", "g-1"), ("fingerprint", &fp)],
        );
        assert_eq!(refused(again), "gesture_revision_stale", "go {at}");
        assert_eq!(w.field("gesture", "g-1", "authorized"), "");
        let why = w.field("gesture", "g-1", "stale");
        assert!(why.contains("origin_changed"), "{why}");
        w.put("gesture", "g-1", vec![("stale", String::new())]);
    }
    let fp = sealed_for(&own, "");
    w.put("gesture", "g-1", vec![("fingerprint", fp)]);
    w.regrant("g-1", 9);
    w.refresh();
    assert_eq!(w.pushes().len(), 1);
}

#[test]
fn history_before_the_baseline_is_never_pushed_row_49() {
    let w = w_with("baseline", SimLauncher::new());
    w.session("s-a", "c", IDLE);
    for i in 1..=3 {
        w.go(&format!("g-{i}"), "s-a", i);
    }
    w.refresh();
    let rows = w.pushes();
    assert_eq!(rows.len(), 3);
    assert!(
        rows.iter().all(|p| txt(p, "state") == "skipped"),
        "{rows:?}"
    );
    assert_eq!((w.sim.stopped(), w.sim.resumed()), (vec![], vec![]));
    w.go("g-9", "s-a", 9);
    w.refresh();
    let last: Vec<_> = w
        .pushes()
        .into_iter()
        .filter(|p| txt(p, "origin") == "gesture:g-9")
        .collect();
    assert_eq!(txt(&last[0], "state"), "delivered");
}

#[test]
fn a_launcher_that_cannot_push_queues_nothing_and_shows_the_rule_row_50() {
    let w = w_with("no-push", SimLauncher::new().without(Capability::SendReply));
    w.session("s-a", "c", IDLE);
    w.go("g-1", "s-a", 1);
    w.refresh();
    w.refresh();
    assert_eq!(w.pushes().len(), 0);
    assert_eq!(w.field("push-since", "device", "at"), "");
    assert_eq!(w.sim.resumed(), vec![]);
    let watched = format!("{:?}", w.session_row("s-a"));
    assert!(watched.contains("push of a reply"), "{watched}");
    let refused_send = refused(w.call(SEND, &[("id", "s-a"), ("text", "hi")]));
    assert_eq!(refused_send, "launcher_cannot_push");
}

#[test]
fn a_free_message_is_queued_checked_and_delivered_rows_51_52() {
    let w = w("send");
    let r = w.session("s-a", "c", STOPPED);
    assert_eq!(
        refused(w.call(SEND, &[("id", "s-x"), ("text", "hi")])),
        "session_unknown"
    );
    assert_eq!(
        refused(w.call(SEND, &[("id", "s-a"), ("text", "")])),
        "text_invalid"
    );
    assert_eq!(
        refused(w.call(SEND, &[("id", "s-a"), ("text", &"x".repeat(1001))])),
        "text_invalid"
    );
    let out = w
        .call(SEND, &[("id", "s-a"), ("text", "hel\u{7}lo")])
        .unwrap();
    assert_eq!(txt(&out, "state"), "pending");
    w.refresh();
    let rows = w.pushes();
    assert_eq!(rows.len(), 1);
    let key = txt(&rows[0], "id");
    assert_eq!(
        w.sim.resumed(),
        vec![(
            r,
            Some(format!("Anvil: message from the pilot: hello [{key}]"))
        )]
    );
    assert_eq!(
        (txt(&rows[0], "origin"), txt(&rows[0], "state")),
        ("pilot".into(), "delivered".into())
    );
}

#[test]
fn a_wake_the_tool_answers_with_a_copy_records_the_link_and_the_way_row_55() {
    let w = w("push-copy");
    let r = w.session("s-a", "c", STOPPED);
    w.sim.set_force_copy(true);
    w.call(SEND, &[("id", "s-a"), ("text", "hi")]).unwrap();
    w.refresh();
    let rows = w.pushes();
    assert_eq!(txt(&rows[0], "via"), "copy");
    let now = w.field("session", "s-a", "tool_ref");
    assert_ne!(now, r);
    let links = items(&w.session_row("s-a"), "links");
    assert_eq!((txt(&links[0], "from"), txt(&links[0], "to")), (r, now));
}

#[test]
fn a_failing_tool_is_retried_five_times_then_the_push_fails_with_one_alert_row_56() {
    let w = w("failing");
    w.session("s-a", "c", STOPPED);
    w.call(SEND, &[("id", "s-a"), ("text", "hi")]).unwrap();
    w.sim.set_mode(Mode::Refuse("nope".into()));
    for n in 1..=4 {
        w.refresh();
        let rows = w.pushes();
        assert_eq!(txt(&rows[0], "state"), "pending", "try {n}");
        assert_eq!(num(&rows[0], "attempts"), n);
        assert!(txt(&rows[0], "error").contains("nope"), "{rows:?}");
    }
    assert_eq!(w.sim.resumed().len(), 4);
    assert_eq!(alerts_of_row(&w.session_row("s-a")), 0);
    w.refresh();
    let rows = w.pushes();
    assert_eq!(txt(&rows[0], "state"), "failed");
    assert_eq!(alerts_of_row(&w.session_row("s-a")), 1);
    w.refresh();
    assert_eq!(w.sim.resumed().len(), 5, "a failed push is not tried again");
    assert_eq!(alerts_of_row(&w.session_row("s-a")), 1);
    assert_eq!(w.field("session", "s-a", "state"), "stopped");
}

#[test]
fn a_reply_pending_ten_minutes_alerts_once_rows_57() {
    let w = w("late");
    w.session("s-a", "c", BUSY);
    w.call(SEND, &[("id", "s-a"), ("text", "hi")]).unwrap();
    let created: u64 = txt(&w.pushes()[0], "created_at").parse().unwrap();
    // the refresh below runs at `created + 599_999` (one tick per call): no alert yet
    w.clock.advance(created + 599_998 - w.clock.now());
    w.refresh();
    assert_eq!(alerts_of_row(&w.session_row("s-a")), 0);
    w.refresh();
    assert_eq!(alerts_of_row(&w.session_row("s-a")), 1);
    w.refresh();
    w.refresh();
    assert_eq!(alerts_of_row(&w.session_row("s-a")), 1);
}

#[test]
fn a_refused_check_never_stops_the_session_and_is_not_a_try_row_58() {
    let w = w("refused-check");
    w.put("settings", "pilot", vec![("n_sessions", "1".into())]);
    w.session("s-a", "c", IDLE);
    w.session("s-b", "c", BUSY);
    w.go("g-1", "s-a", 1);
    w.refresh();
    let rows = w.pushes();
    assert_eq!(txt(&rows[0], "state"), "pending");
    assert_eq!(txt(&rows[0], "error"), "session_cap_reached");
    assert_eq!(num(&rows[0], "attempts"), 0);
    assert_eq!((w.sim.stopped(), w.sim.resumed()), (vec![], vec![]));
    // out of phase: a work item in `story` and a planner
    let w2 = fresh("refused-phase");
    w2.open("c", "story-writer");
    w2.session("s-a", "c", IDLE);
    w2.set("s-a", "role", "codeur");
    w2.go("g-1", "s-a", 1);
    w2.refresh();
    assert_eq!(txt(&w2.pushes()[0], "error"), "phase_role_refused");
    assert_eq!((w2.sim.stopped(), w2.sim.resumed()), (vec![], vec![]));
}

#[test]
fn the_stop_of_a_push_ignores_the_go_authorized_in_that_copy_row_59() {
    let w = w("copy-in-use");
    let r = w.session("s-a", "c", IDLE);
    w.go("g-1", "s-a", 1);
    let copy = w.field("session", "s-a", "copy");
    let git = std::process::Command::new("git")
        .args(["init", "-q", &copy])
        .status();
    assert!(git.unwrap().success());
    w.put("gesture", "g-1", vec![("copy", copy)]);
    w.refresh();
    assert_eq!(w.sim.stopped(), vec![r]);
    assert_eq!(txt(&w.pushes()[0], "state"), "delivered");
}

#[test]
fn a_pending_push_is_delivered_once_the_session_is_attached_row_60() {
    let w = w("attach-deliver");
    w.session("s-a", "c", STOPPED);
    w.sim.vanish("an-s-a", 0);
    w.refresh();
    w.call(SEND, &[("id", "s-a"), ("text", "hi")]).unwrap();
    w.refresh();
    assert_eq!(txt(&w.pushes()[0], "state"), "pending");
    let copy = w.field("session", "s-a", "copy");
    let new = candidate(&w, "an-other", &copy);
    w.sim.script("an-other", 0, "idle", "done", "");
    w.call(
        "agents.session.attach",
        &[("id", "s-a"), ("tool_ref", &new)],
    )
    .unwrap();
    w.refresh();
    assert_eq!(txt(&w.pushes()[0], "state"), "delivered");
    assert_eq!(w.sim.stopped(), vec![new.clone()]);
    assert_eq!(w.sim.resumed()[0].0, new);
}

#[test]
fn a_delivery_reads_the_tool_again_and_a_quiet_tick_reads_it_once_row_61() {
    let w = w("loop-budget");
    w.session("s-a", "c", IDLE);
    w.refresh();
    let quiet = w.sim.reads();
    assert_eq!(quiet, 1, "one read, no tool call for nothing pending");
    w.go("g-1", "s-a", 1);
    w.refresh();
    // the poll, the fresh read before the stop, the poll again that renews the other states
    assert_eq!(w.sim.reads() - quiet, 3);
    assert_eq!(w.field("session", "s-a", "state"), "active");
}

#[test]
fn a_poll_never_reads_what_a_busy_scan_costs_when_nothing_can_push_row_50() {
    let w = w_with(
        "quiet-no-push",
        SimLauncher::new().without(Capability::Stop),
    );
    w.session("s-a", "c", IDLE);
    w.go("g-1", "s-a", 1);
    w.refresh();
    assert_eq!(w.sim.reads(), 1);
    assert_eq!(w.pushes().len(), 0);
}

#[test]
fn a_delivered_answer_is_not_delivered_again_by_the_next_scan_row_47() {
    let w = w("not-twice");
    w.session("s-a", "c", IDLE);
    w.go("g-1", "s-a", 1);
    w.refresh();
    // the session is idle again; the scan sees the same go
    w.sim.script("an-s-a", 0, "idle", "done", "");
    w.refresh();
    w.refresh();
    assert_eq!(w.sim.resumed().len(), 1);
    assert_eq!(w.pushes().len(), 1);
}

#[test]
fn a_lone_session_may_be_woken_at_a_cap_of_one_row_58() {
    let w = w("cap-self");
    w.put("settings", "pilot", vec![("n_sessions", "1".into())]);
    w.session("s-a", "c", IDLE);
    w.go("g-1", "s-a", 1);
    w.refresh();
    assert_eq!(txt(&w.pushes()[0], "state"), "delivered");
}

#[test]
fn a_delivery_planned_on_a_state_the_session_left_is_refused_before_the_tool() {
    let w = w("planned-state");
    w.session("s-a", "c", STOPPED);
    w.refresh();
    let (agents, ctx) = (w.agents(), w.ctx());
    let r = block_on(agents.reserve_resume(&ctx, "s-a", None, Plan::Push(State::Inactive)))
        .expect("ready");
    assert_eq!(refused(r), "session_running");
    assert_eq!(w.field("session", "s-a", "state"), "stopped");
    assert_eq!(w.field("session", "s-a", "resuming"), "");
}

// ---- ST-52 PR 3: the note of "Request changes" (cases 33, 34, 36, 38 to 40, 42, 43) ----

const DECIDE_NOTE: &str = "agents.chantier.decide";

/// Work item `c` with its plan handed over by `s-a` (a planner session, `words` for the tool) and
/// waiting for the pilot; returns the tool reference of `s-a`. `with_session` false plants none.
fn plan_waiting(w: &W, with_session: bool, words: (&str, &str, &str)) -> String {
    use super::super::chantier::tests::legacy_specs;
    use anvil_agents::chantier::Chantier;
    let tool_ref = if with_session {
        let r = w.session("s-a", "c", words);
        w.set("s-a", "role", "planner");
        r
    } else {
        String::new()
    };
    let mut rec = Chantier::create(&legacy_specs(), "system", 1);
    for _ in 0..2 {
        let role = rec.phases[rec.current().unwrap()].roles[0].clone();
        rec = rec.submit(&role, "s-1", 2).unwrap().next;
        rec = rec.decide("validate", 3).unwrap().next;
    }
    let step = rec.submit("planner", "s-a", 5).unwrap();
    let agents = w.agents();
    let ctx = w.ctx();
    let prior = super::super::chantier::writes("c", &rec, vec![]);
    block_on(ctx.store.apply(&prior)).unwrap().unwrap();
    let st = block_on(super::super::chantier::load(&ctx.store, "c"))
        .unwrap()
        .unwrap()
        .unwrap();
    block_on(agents.write_step(&ctx, "c", &w.dir, &st, &step))
        .unwrap()
        .unwrap();
    tool_ref
}

fn plan_state(w: &W) -> String {
    let shown = w
        .call("agents.chantier.show", &[("chantier", "c")])
        .unwrap();
    let phases = items(&shown, "phases");
    txt(&phases[2], "state")
}

fn changes(w: &W, note: &str) -> Result<Value, ActionError> {
    changes_in(w, note, "")
}

fn changes_in(w: &W, note: &str, project: &str) -> Result<Value, ActionError> {
    let kv = [
        ("chantier", "c"),
        ("option", "resume"),
        ("note", note),
        ("project", project),
    ];
    w.call(DECIDE_NOTE, &kv)
}

/// A session that orchestrates `project`, stopped (the pseudo work item of ST-50); returns its tool reference.
fn orchestrator(w: &W, id: &str, project: &str) -> String {
    let chantier = anvil_agents::orchestrator::chantier_of(project);
    let r = w.session(id, &chantier, STOPPED);
    w.set(id, "role", "orchestrator");
    w.set(id, "orchestrates", project);
    r
}

#[test]
fn a_note_is_stored_queued_for_the_submitter_and_delivered_cases_33_34_42() {
    let w = w("note");
    let r = plan_waiting(&w, true, STOPPED);
    let out = changes(&w, "tighten T-2").unwrap();
    let key = txt(&out, "push");
    assert!(key.starts_with("push-") && key.len() == 21, "{key}");
    assert_eq!(txt(&out, "sent_to"), "submitter");
    assert_eq!(
        (txt(&out, "chantier"), txt(&out, "current")),
        ("c".into(), "plan".into())
    );
    assert_eq!(plan_state(&w), "in_progress");
    let text = format!(
        "Anvil: message from the pilot: changes requested on the plan phase of c: tighten T-2 [{key}]"
    );
    let rows = w.pushes();
    assert_eq!(rows.len(), 1);
    let who = ["id", "session", "origin"].map(|k| txt(&rows[0], k));
    assert_eq!(who, [key.clone(), "s-a".into(), "pilot".into()]);
    assert_eq!(
        (txt(&rows[0], "state"), txt(&rows[0], "text")),
        ("pending".into(), text.clone())
    );
    // the history carries the note on the resumed row only
    let shown = w
        .call("agents.chantier.show", &[("chantier", "c")])
        .unwrap();
    let notes: Vec<(String, String)> = items(&shown, "history")
        .iter()
        .map(|e| (txt(e, "kind"), txt(e, "note")))
        .filter(|(_, n)| !n.is_empty())
        .collect();
    assert_eq!(
        notes,
        vec![("resumed".to_string(), "tighten T-2".to_string())]
    );
    // the existing delivery wakes the stopped session with that text
    w.refresh();
    assert_eq!(txt(&w.pushes()[0], "state"), "delivered");
    assert_eq!(w.sim.resumed(), vec![(r, Some(text))]);
}

#[test]
fn a_note_of_500_characters_reaches_the_tool_whole_case_36() {
    let w = w("note-500");
    let r = plan_waiting(&w, true, STOPPED);
    let note = "é".repeat(500);
    assert!(!txt(&changes(&w, &note).unwrap(), "push").is_empty());
    w.refresh();
    let sent = w.sim.resumed();
    assert_eq!(sent[0].0, r);
    assert!(sent[0].1.as_ref().unwrap().contains(&note));
}

#[test]
fn a_refused_note_writes_nothing_cases_36_38() {
    let w = w("note-refused");
    plan_waiting(&w, true, STOPPED);
    assert_eq!(refused(changes(&w, &"x".repeat(501))), "phase_invalid");
    let kv = [
        ("chantier", "c"),
        ("option", "validate"),
        ("note", "please"),
    ];
    assert_eq!(refused(w.call(DECIDE_NOTE, &kv)), "phase_invalid");
    let kv = [
        ("chantier", "c"),
        ("option", "back-specs"),
        ("note", &"x".repeat(501)),
    ];
    assert_eq!(refused(w.call(DECIDE_NOTE, &kv)), "phase_invalid");
    assert_eq!(plan_state(&w), "to_validate");
    assert_eq!(w.pushes().len(), 0);
    let kv = [("chantier", "c"), ("option", "validate"), ("note", "")];
    let ok = w.call(DECIDE_NOTE, &kv).unwrap();
    assert_eq!(txt(&ok, "push"), "");
}

#[test]
fn no_note_queues_no_push_and_a_second_answer_is_refused_cases_35_43() {
    let w1 = w("note-none");
    plan_waiting(&w1, true, STOPPED);
    assert_eq!(txt(&changes(&w1, " \n ").unwrap(), "push"), "");
    assert_eq!(w1.pushes().len(), 0);
    let w2 = w("note-twice");
    plan_waiting(&w2, true, STOPPED);
    changes(&w2, "once").unwrap();
    // the phase runs again (attempt 7) with a live session: a second answer is refused
    for (k, v) in [
        ("chantier", "c"),
        ("repo", "/w"),
        ("role", "planner"),
        ("state", "active"),
        ("tool_ref", "t"),
        ("attempt", "7"),
    ] {
        w2.set("s-b", k, v);
    }
    assert_eq!(refused(changes(&w2, "twice")), "phase_transition_refused");
    assert_eq!(w2.pushes().len(), 1);
}

#[test]
fn without_a_session_to_reach_the_note_stays_in_the_history_cases_39_40() {
    // the submitter has no record
    let w1 = w("note-norec");
    plan_waiting(&w1, false, STOPPED);
    assert_eq!(txt(&changes(&w1, "n").unwrap(), "push"), "");
    assert_eq!(plan_state(&w1), "in_progress");
    assert_eq!(w1.pushes().len(), 0);
    let shown = w1
        .call("agents.chantier.show", &[("chantier", "c")])
        .unwrap();
    assert!(
        items(&shown, "history")
            .iter()
            .any(|e| txt(e, "note") == "n")
    );
    // the submitter is released
    let w2 = w("note-released");
    plan_waiting(&w2, true, STOPPED);
    w2.set("s-a", "released", "1");
    assert_eq!(txt(&changes(&w2, "n").unwrap(), "push"), "");
    assert_eq!(w2.pushes().len(), 0);
    // a session of another work item with the submitter's id does not count
    let w3 = w("note-other");
    plan_waiting(&w3, true, STOPPED);
    w3.set("s-a", "chantier", "other");
    assert_eq!(txt(&changes(&w3, "n").unwrap(), "push"), "");
    // the launcher cannot push
    let sim = SimLauncher::new().without(Capability::SendReply);
    let w4 = w_with("note-nopush", sim);
    plan_waiting(&w4, true, STOPPED);
    assert_eq!(txt(&changes(&w4, "n").unwrap(), "push"), "");
    assert_eq!(plan_state(&w4), "in_progress");
    assert_eq!(w4.pushes().len(), 0);
}

#[test]
fn the_note_goes_to_the_orchestrator_of_the_project_and_not_to_the_submitter() {
    let w = w("note-orch");
    let sub = plan_waiting(&w, true, STOPPED);
    let orch = orchestrator(&w, "s-o", "p1");
    let out = changes_in(&w, "tighten T-2", "p1").unwrap();
    assert_eq!(txt(&out, "sent_to"), "orchestrator");
    let key = txt(&out, "push");
    let rows = w.pushes();
    assert_eq!((rows.len(), txt(&rows[0], "session")), (1, "s-o".into()));
    w.refresh();
    let text = format!(
        "Anvil: message from the pilot: changes requested on the plan phase of c: tighten T-2 [{key}]"
    );
    assert_eq!(w.sim.resumed(), vec![(orch, Some(text))]);
    assert!(w.sim.resumed().iter().all(|(r, _)| *r != sub));
}

#[test]
fn without_an_orchestrator_the_note_falls_back_to_the_submitter() {
    // no orchestrator at all, an empty project, an orchestrator of another project, a released one
    for (tag, project, others) in [
        ("none", "p1", vec![]),
        ("noproject", "", vec![("s-o", "p1", false)]),
        ("other", "p1", vec![("s-o", "p2", false)]),
        ("released", "p1", vec![("s-o", "p1", true)]),
    ] {
        let w = w(&format!("note-fallback-{tag}"));
        plan_waiting(&w, true, STOPPED);
        for (id, p, released) in others {
            orchestrator(&w, id, p);
            if released {
                w.set(id, "released", "1");
            }
        }
        let out = changes_in(&w, "n", project).unwrap();
        assert_eq!(txt(&out, "sent_to"), "submitter", "{tag}");
        let rows = w.pushes();
        assert_eq!(
            (rows.len(), txt(&rows[0], "session")),
            (1, "s-a".into()),
            "{tag}"
        );
    }
}

#[test]
fn an_orchestrator_is_reached_even_when_the_submitter_is_gone_and_nobody_means_no_push() {
    let w1 = w("note-orch-only");
    plan_waiting(&w1, false, STOPPED);
    orchestrator(&w1, "s-o", "p1");
    let out = changes_in(&w1, "n", "p1").unwrap();
    assert_eq!(
        (txt(&out, "sent_to"), w1.pushes().len()),
        ("orchestrator".into(), 1)
    );
    let w2 = w("note-nobody");
    plan_waiting(&w2, false, STOPPED);
    let out = changes_in(&w2, "n", "p1").unwrap();
    assert_eq!(
        (txt(&out, "sent_to"), txt(&out, "push")),
        (String::new(), String::new())
    );
}

#[test]
fn a_note_reaches_the_submitter_by_its_own_work_item_not_by_its_repository() {
    // (project the copy was cut for, repository, push recipient)
    for (project, repo, to) in [("p1", "/moved", "submitter"), ("p2", "/w", "")] {
        let w = w(&format!("note-moved-{project}"));
        plan_waiting(&w, true, STOPPED);
        let copy = anvil_agents::session::scoped_copy_path("/d", project, "c", "s-a");
        w.set("s-a", "copy", &copy);
        w.set("s-a", "repo", repo);
        let out = changes(&w, "tighten T-2").unwrap();
        assert_eq!(txt(&out, "sent_to"), to, "{project}");
    }
}

#[path = "agents_shown_tests.rs"]
mod shown_tests;

#[path = "agents_ended_tests.rs"]
mod ended_tests;

#[cfg(test)]
#[path = "agents_recovery_exit_tests.rs"]
mod recovery_exit_tests;

#[cfg(test)]
#[path = "agents_wake_unconfirmed_tests.rs"]
mod unconfirmed_tests;
