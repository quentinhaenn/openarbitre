//! Store-level tests of the orchestrator (ST-50 T-2 to T-5b; matrix rows of US-1 to US-3 and the
//! restart property). `SimLauncher` and `SimRepo` play the tool and git; a proven caller is built
//! with the token the launch handed the tool (`proof`). A proven caller through the real
//! environment, the command line and the deposit are in `crates/cli/tests/agents_orchestrator.rs`.

use std::path::PathBuf;

use anvil_agents::launcher::{Capability, Mode, SimLauncher};
use anvil_core::{Author, LocalBoxFuture, Module, ModuleStore, SimClock, SimForge, SimRepo};

use super::chantier::tests::{accept_cards, stale_card};
use super::session::{caller_with, token_digest};
use super::*;
use crate::store::block_on;

struct O {
    dir: PathBuf,
    store: anvil_sqlite::SqliteStore,
    clock: SimClock,
    sim: SimLauncher,
    agents: Agents<SimRepo>,
    // tokens read so far: a retire deletes the settings file that holds them
    tokens: std::cell::RefCell<std::collections::BTreeMap<String, String>>,
}

fn repo() -> SimRepo {
    let r = SimRepo::default();
    r.add("/r", "main", "h1");
    r
}

fn agents_on(dir: &std::path::Path, sim: &SimLauncher) -> Agents<SimRepo> {
    Agents::new(repo(), SimForge::default())
        .with_data(dir.to_path_buf())
        .with_launcher(sim.clone())
}

fn o(tag: &str) -> O {
    o_with(tag, SimLauncher::new())
}

fn o_with(tag: &str, sim: SimLauncher) -> O {
    let dir = std::env::temp_dir().join(format!("anvil-orch-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store = crate::store::open(&dir.join("s.db")).expect("store");
    super::super::chantier::tests::accept_cards(&store, &["p", "unassigned", "acme", "beta"]);
    O {
        store,
        agents: agents_on(&dir, &sim),
        clock: SimClock::new(1_000_000),
        dir,
        sim,
        tokens: Default::default(),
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

fn num(v: &Value, k: &str) -> Option<i64> {
    match v {
        Value::Object(o) => match o.get(k) {
            Some(Value::Int(n)) => Some(*n),
            None => None,
            other => panic!("{k}: {other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

fn refused<T: std::fmt::Debug>(r: Result<T, ActionError>) -> String {
    r.expect_err("a refusal").id().to_string()
}

impl O {
    fn ctx(&self) -> Context<'_, anvil_sqlite::SqliteStore> {
        self.clock.advance(1);
        let author = Author::UiUser;
        Context {
            projects: super::super::chantier::tests::one_world(vec!["/r".into()]),
            author,
            clock: &self.clock,
            store: ModuleStore::new(&self.store, "agents", author, &self.clock),
            ai: None,
            principal: anvil_core::Principal::Pilot,
        }
    }

    fn call(&self, name: &str, kv: &[(&str, &str)]) -> Result<Value, ActionError> {
        let ctx = self.ctx();
        let run: LocalBoxFuture<'_, _> = self.agents.execute(name, val(kv), &ctx);
        block_on(run).expect("ready")
    }

    fn ok(&self, name: &str, kv: &[(&str, &str)]) -> Value {
        self.call(name, kv)
            .unwrap_or_else(|e| panic!("{name}: {e:?}"))
    }

    fn start(&self, project: &str) -> Result<Value, ActionError> {
        self.call(
            "agents.orchestrator.start",
            &[("project", project), ("repo", "/r")],
        )
    }

    fn started(&self, project: &str) -> String {
        txt(&self.start(project).unwrap(), "session")
    }

    fn retire(&self, project: &str) -> Result<Value, ActionError> {
        self.call("agents.orchestrator.retire", &[("project", project)])
    }

    fn refresh(&self) -> Value {
        self.ok("agents.session.refresh", &[])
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

    fn ids(&self, category: &str) -> Vec<String> {
        let ctx = self.ctx();
        let rows = block_on(ctx.store.records(category)).expect("ready");
        let mut v: Vec<String> = rows
            .expect("loads")
            .into_iter()
            .filter(|(_, st)| st.status == anvil_core::Status::Present)
            .map(|(id, _)| id)
            .collect();
        v.sort();
        v
    }

    /// The token the launch gave the tool for `session`.
    fn token(&self, session: &str) -> String {
        // identity lives only in the settings file's `env` (RG-192-19)
        let mut known = self.tokens.borrow_mut();
        for s in self.sim.launched() {
            let Ok(t) = std::fs::read_to_string(&s.settings_file) else {
                continue;
            };
            let v: serde_json::Value = serde_json::from_str(&t).expect("json");
            let (id, tok) = (&v["env"]["ANVIL_SESSION"], &v["env"]["ANVIL_SESSION_TOKEN"]);
            if let (Some(id), Some(tok)) = (id.as_str(), tok.as_str()) {
                known.insert(id.to_string(), tok.to_string());
            }
        }
        known
            .get(session)
            .cloned()
            .expect("a launch of that session")
    }

    /// `say` as `session`, proven with its own token.
    fn say_as(&self, session: &str, kv: &[(&str, &str)]) -> Result<Value, ActionError> {
        self.say_with(session, &self.token(session), kv)
    }

    fn say_with(
        &self,
        session: &str,
        token: &str,
        kv: &[(&str, &str)],
    ) -> Result<Value, ActionError> {
        let ctx = self.ctx();
        let digest = token_digest(token);
        let by = block_on(caller_with(&ctx.store, session, Some(&digest))).expect("ready")?;
        let by = by.filter(|r| !r.orchestrates.is_empty());
        block_on(say(by, &val(kv), &ctx)).expect("ready")
    }

    fn list(&self) -> Vec<Value> {
        items(&self.ok("agents.orchestrator.list", &[]), "orchestrators")
    }

    fn thread(&self, project: &str) -> Vec<Value> {
        items(
            &self.ok("agents.orchestrator.thread", &[("project", project)]),
            "messages",
        )
    }

    /// A pilot push planted as `session.send` writes it.
    fn push(&self, key: &str, session: &str, state: &str, at: u64, text: &str) {
        let fields = vec![
            ("session", session.into()),
            ("origin", "pilot".into()),
            ("kind", "pilot".into()),
            ("text", text.into()),
            ("state", state.into()),
            ("attempts", "0".into()),
            ("created_at", at.to_string()),
        ];
        self.put("push", key, fields);
    }

    /// A hand-over of the work item's first phase, (a hand-over and a resume) so the next launch has a new attempt (RG-208-3).
    fn hand_over(&self, chantier: &str) {
        use super::super::chantier::{load, writes};
        let ctx = self.ctx();
        let key = anvil_agents::key::scoped("p", chantier);
        let Some(st) = block_on(load(&ctx.store, &key)).unwrap().unwrap() else {
            return;
        };
        let now = ctx.clock.now();
        let rec = st.rec.submit("story-writer", "s", now).unwrap().next;
        let rec = rec.decide("resume", now).unwrap().next;
        block_on(
            ctx.store
                .apply(&writes(&key, &rec, vec![("project", "p".into())])),
        )
        .unwrap()
        .unwrap();
    }

    fn story(&self, chantier: &str) -> Result<Value, ActionError> {
        self.hand_over(chantier);
        self.call(
            "agents.session.launch",
            &[
                ("chantier", chantier),
                ("repo", "/r"),
                ("role", "story-writer"),
            ],
        )
    }

    /// The copy exists on disk (SimRepo makes none), as a wake needs it.
    fn copy_exists(&self, session: &str) -> String {
        let copy = self.field("session", session, "copy");
        std::fs::create_dir_all(&copy).unwrap();
        copy
    }

    fn row(&self, project: &str) -> Value {
        self.list()
            .into_iter()
            .find(|r| txt(r, "project") == project)
            .expect("a row")
    }
}

const ACME: &str = "acme";
const ACME_ITEM: &str = "orch-0724d383f4f6";

// ---- start (rows 1 to 16, 63 to 66) -----------------------------------------------------------

#[test]
fn a_start_creates_the_session_with_its_fields_and_no_work_item_record_row_1() {
    let f = o("start");
    let out = f.start(ACME).unwrap();
    let id = txt(&out, "session");
    assert_eq!(txt(&out, "result"), "started");
    assert_eq!(txt(&out, "project"), ACME);
    assert_eq!(txt(&out, "chantier"), ACME_ITEM);
    assert_eq!(txt(&out, "memory"), "tools");
    for (k, want) in [
        ("role", "orchestrator"),
        ("orchestrates", ACME),
        ("chantier", ACME_ITEM),
        ("repo", "/r"),
        ("parent", ""),
        ("released", ""),
    ] {
        assert_eq!(f.field("session", &id, k), want, "{k}");
    }
    assert!(f.ids("chantier").is_empty(), "no work item record");
    // the lead first (output and question actions), then the prompt of the project; no memory line:
    // the orchestrator card lists no memory write (ST-192 RG-192-12)
    let spec = f.sim.launched().pop().unwrap();
    let prompt = spec.prompt.unwrap();
    let lead = "Your output action is mcp__anvil__agents_orchestrator_say. \
Your question action is mcp__anvil__agents_gesture_decide.\n\nYou are the orchestrator of the project acme. ";
    assert!(prompt.starts_with(lead), "{prompt}");
    assert!(prompt.contains("agents.orchestrator.say"));
    assert!(
        !prompt.contains(anvil_agents::session::MEMORY_LINE),
        "{prompt}"
    );
}

#[test]
fn a_second_start_is_refused_naming_the_first_live_or_stopped_rows_2_3() {
    let f = o("twice");
    let first = f.started(ACME);
    f.refresh();
    let e = f.start(ACME).unwrap_err();
    assert_eq!(e.id(), "orchestrator_exists");
    assert_eq!(
        e.message(),
        format!("{first} already orchestrates this project (active)")
    );
    f.ok("agents.session.stop", &[("id", &first)]);
    let e = f.start(ACME).unwrap_err();
    assert_eq!(e.id(), "orchestrator_exists");
    assert!(e.message().ends_with("(stopped)"), "{}", e.message());
    assert_eq!(f.sim.launched().len(), 1, "nothing was created");
    assert_eq!(f.ids("session"), [first]);
}

#[test]
fn another_project_starts_and_a_retired_one_frees_its_project_rows_4_5_70() {
    let f = o("again");
    let a1 = f.started(ACME);
    f.started("beta");
    f.refresh();
    f.retire(ACME).unwrap();
    let a2 = f.started(ACME);
    assert_ne!(a1, a2);
    assert_eq!(f.field("session", &a1, "released"), "1");
    assert_eq!(f.field("session", &a2, "orchestrates"), ACME);
}

#[test]
fn two_starts_at_once_leave_one_session_row_6() {
    let f = o("race");
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
    let run = |_n: usize| {
        let (dir, sim, b) = (f.dir.clone(), f.sim.clone(), barrier.clone());
        std::thread::spawn(move || {
            let store = crate::store::open(&dir.join("s.db")).unwrap();
            let clock = SimClock::new(1_000_000);
            let agents = agents_on(&dir, &sim);
            let author = Author::UiUser;
            let ctx = Context {
                projects: super::super::chantier::tests::one_world(vec!["/r".into()]),
                author,
                clock: &clock,
                store: ModuleStore::new(&store, "agents", author, &clock),
                ai: None,
                principal: anvil_core::Principal::Pilot,
            };
            b.wait();
            let input = val(&[("project", ACME), ("repo", "/r")]);
            let run: LocalBoxFuture<'_, _> =
                agents.execute("agents.orchestrator.start", input, &ctx);
            block_on(run)
                .expect("ready")
                .map_err(|e| e.id().to_string())
        })
    };
    let (a, b) = (run(0), run(1));
    let mut got = [a.join().unwrap(), b.join().unwrap()];
    got.sort_by_key(Result::is_err);
    assert!(got[0].is_ok(), "{got:?}");
    assert_eq!(got[1].as_ref().unwrap_err(), "orchestrator_exists");
    assert_eq!(f.ids("session").len(), 1);
}

#[test]
fn only_the_pilot_has_start_retire_and_thread() {
    let d = Module::<anvil_sqlite::SqliteStore>::actions(&o("catalogue").agents);
    let pilot_only = |n: &str| d.iter().find(|a| a.name == n).expect(n).pilot_only;
    assert!(pilot_only("agents.orchestrator.start"));
    assert!(pilot_only("agents.orchestrator.retire"));
    assert!(pilot_only("agents.orchestrator.thread"));
    for open in ["say", "list"] {
        assert!(
            !pilot_only(&format!("agents.orchestrator.{open}")),
            "{open}"
        );
    }
}

#[test]
fn the_plain_launch_refuses_the_role_and_the_reserved_names_rows_8_63() {
    let f = o("plain");
    let launch = |chantier: &str, role: &str| {
        f.call(
            "agents.session.launch",
            &[("chantier", chantier), ("repo", "/r"), ("role", role)],
        )
    };
    assert_eq!(
        refused(launch("alpha", "orchestrator")),
        "use_orchestrator_start"
    );
    assert_eq!(
        refused(launch(ACME_ITEM, "story-writer")),
        "chantier_invalid"
    );
    assert_eq!(refused(launch("orch-", "story-writer")), "chantier_invalid");
    assert!(f.ids("session").is_empty() && f.ids("chantier").is_empty());
    assert!(f.sim.launched().is_empty());
    launch("orch", "story-writer").unwrap();
    launch("orchestra", "story-writer").unwrap();
    assert_eq!(f.ids("session").len(), 2);
}

#[test]
fn a_session_cannot_launch_under_the_pseudo_work_item_row_63() {
    let f = o("forged");
    let id = f.started(ACME);
    f.refresh();
    // a proven orchestrator launching under its own name: the launch refuses before any caller read
    let e = f
        .call(
            "agents.session.launch",
            &[
                ("chantier", ACME_ITEM),
                ("repo", "/r"),
                ("role", "story-writer"),
            ],
        )
        .unwrap_err();
    assert_eq!(e.id(), "chantier_invalid");
    assert_eq!(f.ids("session"), [id]);
}

#[test]
fn a_wake_after_a_refused_forged_launch_is_not_phase_refused_row_64() {
    let f = o("wake-after-forge");
    let id = f.started(ACME);
    f.refresh();
    f.ok("agents.session.stop", &[("id", &id)]);
    f.copy_exists(&id);
    assert_eq!(
        refused(f.call(
            "agents.session.launch",
            &[
                ("chantier", ACME_ITEM),
                ("repo", "/r"),
                ("role", "developer")
            ],
        )),
        "chantier_invalid"
    );
    f.ok("agents.session.send", &[("id", &id), ("text", "hello")]);
    f.refresh();
    assert_eq!(f.sim.resumed().len(), 1, "woken");
    assert!(f.ids("chantier").is_empty());
}

#[test]
fn a_project_name_is_checked_before_anything_is_created_row_9() {
    let f = o("names");
    for bad in ["", &"a".repeat(65), "a\u{7}b"] {
        assert_eq!(refused(f.start(bad)), "project_invalid", "{bad:?}");
    }
    accept_cards(&f.store, &[&"a".repeat(64)]);
    f.started(&"a".repeat(64));
    assert_eq!(f.ids("session").len(), 1);
    assert_eq!(f.sim.launched().len(), 1);
}

#[test]
fn no_phase_and_no_cap_apply_to_it_and_it_counts_for_no_work_item_rows_10_11() {
    let f = o("cap");
    f.put("settings", "pilot", vec![("n_sessions", "2".into())]);
    // a work item at its cap and a recorded phase without the role orchestrator
    f.story("alpha").unwrap();
    f.story("alpha").unwrap();
    assert_eq!(refused(f.story("alpha")), "session_cap_reached");
    let id = f.started(ACME);
    assert_eq!(f.field("session", &id, "role"), "orchestrator");
    let alpha = anvil_agents::key::scoped("p", "alpha");
    assert_eq!(f.ids("chantier"), [alpha], "only the story has a record");
    // it is in no story's count: one more place in another work item
    f.story("beta").unwrap();
    f.story("beta").unwrap();
    assert_eq!(refused(f.story("beta")), "session_cap_reached");
}

#[test]
fn the_role_declaration_wins_and_an_undeclared_role_is_routed_without_alert_rows_12_13() {
    let f = o("role");
    f.start(ACME).unwrap();
    let spec = f.sim.launched().pop().unwrap();
    assert_eq!(spec.model.as_deref(), Some("sonnet"));
    let rows = items(&f.ok("agents.session.list", &[]), "sessions");
    assert_eq!(txt(&rows[0], "model_assigned"), "sonnet");
    assert_eq!(num(&rows[0], "alerts"), Some(0));
    f.ok(
        "agents.role.set",
        &[
            ("role", "orchestrator"),
            ("model", "sonnet"),
            ("effort", "high"),
        ],
    );
    let out = f.start("beta").unwrap();
    assert_eq!(txt(&out, "model"), "sonnet");
    let spec = f.sim.launched().pop().unwrap();
    assert_eq!(
        (spec.model.as_deref(), spec.effort.as_deref()),
        (Some("sonnet"), Some("high"))
    );
}

#[test]
fn an_untrusted_repository_leaves_nothing_row_15() {
    let f = o("untrusted");
    f.sim.set_mode(Mode::Untrusted);
    assert_eq!(refused(f.start(ACME)), "repo_not_trusted");
    assert!(f.ids("session").is_empty() && f.ids("chantier").is_empty());
}

#[test]
fn a_launcher_that_cannot_launch_refuses_row_16() {
    let f = o_with("nolaunch", SimLauncher::new().without(Capability::Launch));
    assert_eq!(refused(f.start(ACME)), "launcher_cannot_launch");
    assert!(f.ids("session").is_empty());
}

// ---- say and list (rows 17 to 35, 67) ---------------------------------------------------------

#[test]
fn the_list_has_a_row_per_orchestrator_with_its_line_rows_17_22() {
    let f = o("list");
    let b = f.started("beta");
    let a = f.started(ACME);
    f.refresh();
    f.say_as(&a, &[("doing", "reviewing ST-39")]).unwrap();
    f.clock.advance(120_000);
    f.refresh();
    let rows = f.list();
    assert_eq!(
        rows.iter().map(|r| txt(r, "project")).collect::<Vec<_>>(),
        ["acme", "beta"]
    );
    let r = &rows[0];
    assert_eq!(txt(r, "session"), a);
    assert_eq!(txt(r, "state"), "active");
    assert_eq!(txt(r, "doing"), "reviewing ST-39");
    assert_eq!(num(r, "doing_age_secs"), Some(120));
    assert_eq!(num(r, "pending_messages"), Some(0));
    assert_eq!(txt(r, "role_gap"), "no");
    assert_eq!(txt(r, "alert"), "");
    // never said: no line, no age
    assert_eq!(txt(&rows[1], "session"), b);
    assert_eq!(txt(&rows[1], "doing"), "");
    assert_eq!(num(&rows[1], "doing_age_secs"), None);
    // released: no row
    f.retire(ACME).unwrap();
    assert_eq!(f.list().len(), 1);
}

#[test]
fn a_stopped_session_shows_no_activity_and_keeps_the_stored_one_row_18() {
    let f = o("stopped-doing");
    let a = f.started(ACME);
    f.refresh();
    f.say_as(&a, &[("doing", "reviewing")]).unwrap();
    f.ok("agents.session.stop", &[("id", &a)]);
    let r = f.row(ACME);
    assert_eq!(txt(&r, "state"), "stopped");
    assert_eq!(txt(&r, "doing"), "");
    assert_eq!(num(&r, "doing_age_secs"), None);
    assert_eq!(f.field("session", &a, "doing"), "reviewing");
}

#[test]
fn an_aged_state_is_unknown_and_still_counts_as_live_row_23() {
    let f = o("aged");
    let a = f.started(ACME);
    f.refresh();
    f.say_as(&a, &[("doing", "waiting")]).unwrap();
    f.clock.advance(31_000);
    let r = f.row(ACME);
    assert_eq!(txt(&r, "state"), "unknown");
    assert_eq!(txt(&r, "doing"), "waiting");
}

#[test]
fn pending_messages_count_the_pilots_pending_pushes_of_that_session_row_20_25() {
    let f = o("pending");
    let a = f.started(ACME);
    let b = f.started("beta");
    f.refresh();
    f.push("push-1", &a, "pending", 1, "x");
    f.push("push-2", &a, "pending", 2, "x");
    f.push("push-3", &a, "delivered", 3, "x");
    f.push("push-4", &b, "pending", 4, "x");
    assert_eq!(num(&f.row(ACME), "pending_messages"), Some(2));
    assert_eq!(num(&f.row("beta"), "pending_messages"), Some(1));
    f.put(
        "push",
        "push-5",
        vec![
            ("session", a.clone()),
            ("origin", "gesture:g-1".into()),
            ("state", "pending".into()),
            ("created_at", "5".into()),
        ],
    );
    assert_eq!(num(&f.row(ACME), "pending_messages"), Some(2), "pilot only");
    // a launcher without the push capability: zero
    let g = o_with(
        "pending-nocap",
        SimLauncher::new().without(Capability::SendReply),
    );
    let a = g.started(ACME);
    g.push("push-1", &a, "pending", 1, "x");
    assert_eq!(num(&g.row(ACME), "pending_messages"), Some(0));
}

#[test]
fn the_gap_and_the_alert_words_come_from_the_session_rows_24_67() {
    let f = o("gap");
    let a = f.started(ACME);
    f.refresh();
    f.put("session", &a, vec![("gap", "1".into())]);
    assert_eq!(txt(&f.row(ACME), "role_gap"), "yes");
    // a stored alert history is not read
    f.put(
        "session",
        &a,
        vec![(
            "alerts",
            r#"[{"kind":"reply not delivered","at":1}]"#.into(),
        )],
    );
    assert_eq!(txt(&f.row(ACME), "alert"), "");
    let name = format!("an-{a}");
    f.sim.script(&name, 0, "", "blocked", "permission prompt");
    f.refresh();
    assert_eq!(txt(&f.row(ACME), "alert"), "waiting for permission");
    f.sim.vanish(&name, 0);
    // RG-216-30: NotFound is held for the listing grace after the launch
    f.clock.advance(61_000);
    f.refresh();
    let r = f.row(ACME);
    assert_eq!(
        (txt(&r, "state").as_str(), txt(&r, "alert").as_str()),
        ("not_found", "session introuvable")
    );
}

#[test]
fn say_writes_text_doing_or_both_and_nothing_else_rows_26_28() {
    let f = o("say");
    let a = f.started(ACME);
    f.refresh();
    let out = f.say_as(&a, &[("text", "Plan ready")]).unwrap();
    let m = txt(&out, "message");
    assert!(m.starts_with("m-"), "{m}");
    assert_eq!(m.len(), 2 + 13 + 1 + 6, "{m}");
    assert_eq!(txt(&out, "doing"), "");
    for (k, want) in [
        ("project", ACME),
        ("session", a.as_str()),
        ("text", "Plan ready"),
    ] {
        assert_eq!(f.field("chat", &m, k), want, "{k}");
    }
    assert_eq!(f.field("session", &a, "doing"), "");
    // doing only: no chat record
    let out = f.say_as(&a, &[("doing", "reviewing ST-39")]).unwrap();
    assert_eq!(
        (txt(&out, "message"), txt(&out, "doing")),
        (String::new(), "reviewing ST-39".into())
    );
    assert_eq!(f.ids("chat"), [m]);
    assert_eq!(f.field("session", &a, "doing"), "reviewing ST-39");
    assert_ne!(f.field("session", &a, "doing_at"), "");
    // both in one call
    let out = f.say_as(&a, &[("text", "t2"), ("doing", "d2")]).unwrap();
    let m2 = txt(&out, "message");
    assert_eq!(f.field("chat", &m2, "text"), "t2");
    assert_eq!(f.field("session", &a, "doing"), "d2");
}

#[test]
fn say_refuses_nothing_to_say_and_bad_bounds_and_writes_nothing_rows_29_32() {
    let f = o("say-bad");
    let a = f.started(ACME);
    f.refresh();
    let bad = |kv: &[(&str, &str)]| refused(f.say_as(&a, kv));
    assert_eq!(bad(&[]), "say_invalid");
    assert_eq!(bad(&[("text", "")]), "say_invalid");
    assert_eq!(bad(&[("text", &"a".repeat(4001))]), "say_invalid");
    assert_eq!(bad(&[("doing", &"a".repeat(141))]), "say_invalid");
    assert_eq!(
        bad(&[("text", "fine"), ("doing", &"a".repeat(141))]),
        "say_invalid"
    );
    assert!(f.ids("chat").is_empty(), "a bad part writes neither");
    f.say_as(
        &a,
        &[("text", &"a".repeat(4000)), ("doing", &"d".repeat(140))],
    )
    .unwrap();
    assert_eq!(f.ids("chat").len(), 1);
    // control characters and whitespace
    let out = f
        .say_as(&a, &[("text", "a\u{7}b\nc"), ("doing", "a\n  b")])
        .unwrap();
    assert_eq!(f.field("chat", &txt(&out, "message"), "text"), "ab\nc");
    assert_eq!(f.field("session", &a, "doing"), "a b");
}

#[test]
fn only_a_proven_orchestrator_says_rows_33_34() {
    let f = o("say-who");
    let a = f.started(ACME);
    let story = txt(&f.story("alpha").unwrap(), "session");
    f.refresh();
    // a story session with its own token, the pilot, an unproven id
    assert_eq!(
        refused(f.say_as(&story, &[("text", "x")])),
        "not_orchestrator"
    );
    let ctx = f.ctx();
    assert_eq!(
        refused(block_on(say(None, &val(&[("text", "x")]), &ctx)).unwrap()),
        "not_orchestrator"
    );
    let unproven = block_on(caller_with(&ctx.store, "s-nobody", Some("d")))
        .unwrap()
        .unwrap();
    assert!(unproven.is_none());
    // the token of a story session with the claim of the orchestrator
    let token = f.token(&story);
    assert_eq!(
        refused(f.say_with(&a, &token, &[("text", "x")])),
        "identity_mismatch"
    );
    assert!(f.ids("chat").is_empty());
    assert_eq!(f.field("session", &a, "doing"), "");
}

#[test]
fn each_orchestrator_writes_its_own_project_row_35() {
    let f = o("say-own");
    let (a, b) = (f.started(ACME), f.started("beta"));
    f.refresh();
    let ma = txt(&f.say_as(&a, &[("text", "from a")]).unwrap(), "message");
    let mb = txt(&f.say_as(&b, &[("text", "from b")]).unwrap(), "message");
    assert_eq!(f.field("chat", &ma, "project"), ACME);
    assert_eq!(f.field("chat", &mb, "project"), "beta");
}

// ---- thread (rows 36 to 44, 46 to 48, 68) -----------------------------------------------------

#[test]
fn the_thread_merges_the_pilots_pushes_and_the_orchestrators_words_in_time_order_row_36() {
    let f = o("thread");
    let a = f.started(ACME);
    f.refresh();
    f.push(
        "push-a",
        &a,
        "delivered",
        1_100_000,
        "Anvil: message from the pilot: first [push-a]",
    );
    f.put(
        "chat",
        "m-x",
        vec![
            ("project", ACME.into()),
            ("session", a.clone()),
            ("text", "answer".into()),
            ("at", "1_200_000".replace('_', "")),
        ],
    );
    f.push(
        "push-b",
        &a,
        "delivered",
        1_300_000,
        "Anvil: message from the pilot: second [push-b]",
    );
    let t = f.thread(ACME);
    let got: Vec<(String, String)> = t.iter().map(|m| (txt(m, "from"), txt(m, "text"))).collect();
    assert_eq!(
        got,
        [
            ("pilot".to_string(), "first".to_string()),
            ("orchestrator".into(), "answer".into()),
            ("pilot".into(), "second".into()),
        ]
    );
    assert_eq!(txt(&t[1], "session"), a);
    assert_eq!(txt(&t[0], "at"), "1100000");
}

#[test]
fn a_pending_message_says_what_it_waits_on_and_a_failed_one_its_error_rows_37_38() {
    let f = o("thread-state");
    let a = f.started(ACME);
    f.refresh();
    f.push(
        "push-1",
        &a,
        "pending",
        1,
        "Anvil: message from the pilot: p [push-1]",
    );
    f.push(
        "push-2",
        &a,
        "delivered",
        2,
        "Anvil: message from the pilot: d [push-2]",
    );
    f.put(
        "push",
        "push-3",
        vec![
            ("session", a.clone()),
            ("origin", "pilot".into()),
            ("text", "Anvil: message from the pilot: f [push-3]".into()),
            ("state", "failed".into()),
            ("attempts", "5".into()),
            ("error", "resume_failed".into()),
            ("created_at", "3".into()),
        ],
    );
    let t = f.thread(ACME);
    let row = |i: usize| {
        let m = &t[i];
        (
            txt(m, "state"),
            txt(m, "waiting_on"),
            num(m, "attempts").unwrap(),
            txt(m, "error"),
        )
    };
    assert_eq!(
        row(0),
        ("pending".into(), "active".into(), 0, String::new())
    );
    assert_eq!(
        row(1),
        ("delivered".into(), String::new(), 0, String::new())
    );
    assert_eq!(
        row(2),
        ("failed".into(), String::new(), 5, "resume_failed".into())
    );
}

#[test]
fn the_thread_keeps_the_last_200_rows_39_44() {
    let f = o("thread-200");
    let a = f.started(ACME);
    f.refresh();
    for i in 0..201u64 {
        f.put(
            "chat",
            &format!("m-{i:03}"),
            vec![
                ("project", ACME.into()),
                ("session", a.clone()),
                ("text", format!("t{i}")),
                ("at", (1_000 + i).to_string()),
            ],
        );
    }
    let t = f.thread(ACME);
    assert_eq!(t.len(), 200);
    assert_eq!(txt(&t[0], "id"), "m-001");
    assert_eq!(txt(&t[199], "id"), "m-200");
}

#[test]
fn only_the_pushes_and_chat_of_the_orchestrators_of_the_project_appear_row_40_43() {
    let f = o("thread-scope");
    let a = f.started(ACME);
    let b = f.started("beta");
    let story = txt(&f.story("alpha").unwrap(), "session");
    f.refresh();
    f.push(
        "push-a",
        &a,
        "delivered",
        1,
        "Anvil: message from the pilot: for a [push-a]",
    );
    f.push(
        "push-b",
        &b,
        "delivered",
        2,
        "Anvil: message from the pilot: for b [push-b]",
    );
    f.push(
        "push-s",
        &story,
        "delivered",
        3,
        "Anvil: message from the pilot: for s [push-s]",
    );
    f.put(
        "push",
        "push-g",
        vec![
            ("session", a.clone()),
            ("origin", "gesture:g-1".into()),
            ("text", "Anvil: the pilot gave the go [push-g]".into()),
            ("state", "delivered".into()),
            ("created_at", "4".into()),
        ],
    );
    let t = f.thread(ACME);
    assert_eq!(t.len(), 1);
    assert_eq!(txt(&t[0], "text"), "for a");
    assert!(f.thread("nobody").is_empty());
}

#[test]
fn the_pilots_text_reads_back_unwrapped_from_a_real_send_row_68() {
    let f = o("thread-unwrap");
    let a = f.started(ACME);
    f.refresh();
    f.ok(
        "agents.session.send",
        &[("id", &a), ("text", "where are we?")],
    );
    f.push("push-odd", &a, "delivered", 1, "a line without the prefix");
    let t = f.thread(ACME);
    let texts: Vec<String> = t.iter().map(|m| txt(m, "text")).collect();
    assert!(texts.contains(&"where are we?".to_string()), "{texts:?}");
    assert!(
        texts.contains(&"a line without the prefix".to_string()),
        "{texts:?}"
    );
}

#[test]
fn a_message_wakes_a_stopped_orchestrator_and_waits_for_a_working_one_rows_46_47() {
    let f = o("send");
    let a = f.started(ACME);
    f.refresh();
    // working: pending, waiting on active, the tool is not touched
    f.ok("agents.session.send", &[("id", &a), ("text", "busy?")]);
    f.refresh();
    let t = f.thread(ACME);
    assert_eq!(
        (txt(&t[0], "state"), txt(&t[0], "waiting_on")),
        ("pending".into(), "active".into())
    );
    assert!(f.sim.resumed().is_empty() && f.sim.stopped().is_empty());
    // stopped: the next tick wakes it
    f.ok("agents.session.stop", &[("id", &a)]);
    f.copy_exists(&a);
    f.refresh();
    assert_eq!(f.sim.resumed().len(), 1);
    assert_eq!(txt(&f.thread(ACME)[0], "state"), "delivered");
    assert_eq!(txt(&f.row(ACME), "state"), "active");
}

#[test]
fn a_send_without_the_push_capability_is_refused_row_48() {
    let f = o_with(
        "send-nocap",
        SimLauncher::new().without(Capability::SendReply),
    );
    let a = f.started(ACME);
    assert_eq!(
        refused(f.call("agents.session.send", &[("id", &a), ("text", "x")])),
        "launcher_cannot_push"
    );
    assert!(f.thread(ACME).is_empty());
}

// ---- retire (rows 4, 21, 41, 70 to 76) --------------------------------------------------------

#[test]
fn retire_stops_a_live_session_releases_it_and_keeps_the_copy_and_the_words_rows_70_76() {
    let f = o("retire");
    let a = f.started(ACME);
    f.refresh();
    let copy = f.copy_exists(&a);
    std::fs::write(format!("{copy}/notes.txt"), "kept").unwrap();
    f.say_as(&a, &[("text", "hello"), ("doing", "working")])
        .unwrap();
    f.ok("agents.session.send", &[("id", &a), ("text", "hi")]);
    let chat_before = f.ids("chat");
    let push_before = f.field("push", &f.ids("push")[0], "text");
    let out = f.retire(ACME).unwrap();
    assert_eq!(txt(&out, "result"), "retired");
    assert_eq!(txt(&out, "stopped"), "yes");
    assert_eq!(txt(&out, "session"), a);
    assert_eq!(txt(&out, "copy"), copy);
    assert_eq!(f.sim.stopped().len(), 1);
    assert_eq!(f.field("session", &a, "released"), "1");
    assert_eq!(f.field("session", &a, "state"), "stopped");
    assert!(
        !f.dir.join("sessions").join(&a).exists(),
        "private files gone"
    );
    assert_eq!(
        std::fs::read_to_string(format!("{copy}/notes.txt")).unwrap(),
        "kept"
    );
    assert_eq!(f.field("session", &a, "doing"), "working");
    assert_eq!(f.ids("chat"), chat_before);
    assert_eq!(f.field("push", &f.ids("push")[0], "text"), push_before);
    // the project is free, and the thread shows both sessions' words
    let b = f.started(ACME);
    assert_ne!(a, b);
    f.refresh();
    f.say_as(&b, &[("text", "second")]).unwrap();
    let texts: Vec<String> = f.thread(ACME).iter().map(|m| txt(m, "text")).collect();
    assert_eq!(texts, ["hello", "hi", "second"]);
}

#[test]
fn a_retired_orchestrator_with_its_token_no_longer_says_review_r1() {
    let f = o("say-retired");
    let a = f.started(ACME);
    f.refresh();
    f.say_as(&a, &[("text", "before")]).unwrap();
    f.retire(ACME).unwrap();
    assert_eq!(
        refused(f.say_as(&a, &[("text", "after")])),
        "not_orchestrator"
    );
    assert_eq!(f.ids("chat").len(), 1);
}

#[test]
fn retire_of_a_stopped_session_does_not_call_the_tool_row_71() {
    let f = o("retire-stopped");
    let a = f.started(ACME);
    f.refresh();
    f.ok("agents.session.stop", &[("id", &a)]);
    assert_eq!(f.sim.stopped().len(), 1);
    let out = f.retire(ACME).unwrap();
    assert_eq!(txt(&out, "stopped"), "no");
    assert_eq!(f.sim.stopped().len(), 1, "no second stop");
    assert_eq!(f.field("session", &a, "released"), "1");
}

#[test]
fn retire_with_none_or_only_a_released_one_is_refused_and_writes_nothing_rows_72_75() {
    let f = o("retire-none");
    assert_eq!(refused(f.retire(ACME)), "orchestrator_unknown");
    let a = f.started(ACME);
    f.refresh();
    f.retire(ACME).unwrap();
    let writes = f.field("session", &a, "released");
    assert_eq!(refused(f.retire(ACME)), "orchestrator_unknown");
    assert_eq!(refused(f.retire("beta")), "orchestrator_unknown");
    assert_eq!(f.field("session", &a, "released"), writes);
    assert_eq!(refused(f.retire("")), "project_invalid");
    assert_eq!(refused(f.retire(&"a".repeat(65))), "project_invalid");
}

#[test]
fn a_refused_stop_leaves_the_record_unreleased_row_74() {
    let f = o("retire-refused");
    let a = f.started(ACME);
    f.refresh();
    // a gesture authorized in its copy holds it
    let copy = f.field("session", &a, "copy");
    f.put(
        "gesture",
        "g-1",
        vec![
            ("copy", copy),
            ("authorized", "x".into()),
            ("form", "authorize".into()),
        ],
    );
    let ctx = f.ctx();
    let op = anvil_core::ItemOp::Create {
        id: Some("g-1".into()),
        kind: anvil_core::ItemType::Gesture,
        title: "g".into(),
        recipient: anvil_core::Recipient::Pilot,
        origin_object: None,
        parent: None,
        due: None,
        on_behalf_of_user: false,
        options: vec![],
    };
    block_on(ctx.store.apply_items(&[], &[op]))
        .unwrap()
        .unwrap();
    assert_eq!(refused(f.retire(ACME)), "copy_in_use");
    assert_eq!(f.field("session", &a, "released"), "");
    assert!(f.dir.join("sessions").join(&a).exists());
    assert!(f.sim.stopped().is_empty());
}

#[test]
fn a_push_to_a_retired_orchestrator_is_skipped_and_still_shown_rows_21_41() {
    let f = o("retire-skipped");
    let a = f.started(ACME);
    f.refresh();
    f.ok("agents.session.stop", &[("id", &a)]);
    f.ok("agents.session.send", &[("id", &a), ("text", "old news")]);
    f.retire(ACME).unwrap();
    assert!(f.list().is_empty(), "released: no row");
    f.refresh();
    let b = f.started(ACME);
    f.refresh();
    f.ok("agents.session.send", &[("id", &b), ("text", "new")]);
    let t = f.thread(ACME);
    let got: Vec<(String, String, String)> = t
        .iter()
        .map(|m| (txt(m, "text"), txt(m, "state"), txt(m, "session")))
        .collect();
    assert_eq!(
        got,
        [
            ("old news".to_string(), "skipped".to_string(), a),
            ("new".into(), "pending".into(), b),
        ]
    );
}

// ---- end to end and restart (PROP-ST50-1, row 45) ---------------------------------------------

#[test]
fn the_thread_survives_a_rebuilt_process_a_stop_and_wake_and_a_retire_and_restart_row_45() {
    let sim = SimLauncher::new();
    let mut f = o_with("e2e", sim);
    let a = f.started(ACME);
    f.refresh();
    f.copy_exists(&a);
    // three pilot messages and three words, interleaved
    for i in 0..3 {
        f.ok(
            "agents.session.send",
            &[("id", &a), ("text", &format!("q{i}"))],
        );
        f.say_as(
            &a,
            &[("text", &format!("a{i}")), ("doing", &format!("step {i}"))],
        )
        .unwrap();
    }
    let texts = |f: &O| -> Vec<String> { f.thread(ACME).iter().map(|m| txt(m, "text")).collect() };
    let before = texts(&f);
    assert_eq!(before.len(), 6);
    // the process is dropped and rebuilt on the same store
    f.agents = agents_on(&f.dir, &f.sim);
    assert_eq!(texts(&f), before);
    assert_eq!(txt(&f.row(ACME), "doing"), "step 2");
    // stopped, then woken by a push delivered on a tick
    f.ok("agents.session.stop", &[("id", &a)]);
    f.refresh();
    assert_eq!(
        f.sim.resumed().len(),
        1,
        "the oldest pending message wakes it"
    );
    let after_wake = texts(&f);
    assert_eq!(after_wake, before);
    // retired and restarted: the same rows plus the new
    f.retire(ACME).unwrap();
    let b = f.started(ACME);
    f.refresh();
    f.say_as(&b, &[("text", "I am new")]).unwrap();
    let mut want = before.clone();
    want.push("I am new".into());
    assert_eq!(texts(&f), want);
    // no step edited or deleted a message
    assert_eq!(f.ids("chat").len(), 4);
}

#[test]
fn a_failing_tool_stop_leaves_the_record_unreleased_row_74() {
    let f = o("retire-stop-fails");
    let a = f.started(ACME);
    f.refresh();
    f.put("session", &a, vec![("tool_ref", "gone".into())]);
    assert_eq!(refused(f.retire(ACME)), "stop_failed");
    assert_eq!(f.field("session", &a, "released"), "");
    assert!(f.dir.join("sessions").join(&a).exists());
}

#[test]
#[ignore = "timing of a 1000-message thread: run by hand, the figure goes in ST-50-orchestrator.md"]
fn timing_of_a_thread_of_1000_messages() {
    let f = o("timing");
    let a = f.started(ACME);
    f.refresh();
    for i in 0..1000u64 {
        f.put(
            "chat",
            &format!("m-{i:04}"),
            vec![
                ("project", ACME.into()),
                ("session", a.clone()),
                ("text", "t".into()),
                ("at", (1_000 + i).to_string()),
            ],
        );
    }
    let t0 = std::time::Instant::now();
    assert_eq!(f.thread(ACME).len(), 200);
    eprintln!("thread of 1000 chat records: {:?}", t0.elapsed());
}
impl O {
    fn say_obj(&self, session: &str, v: Value) -> Result<Value, ActionError> {
        let ctx = self.ctx();
        let digest = token_digest(&self.token(session));
        let by = block_on(caller_with(&ctx.store, session, Some(&digest))).expect("ready")?;
        block_on(say(by, &v, &ctx)).expect("ready")
    }
}

fn says(text: &str, cites: &[&str], relay: Option<(&str, &str)>) -> Value {
    let mut f = vec![
        ("text", Value::Str(text.into())),
        (
            "cites",
            Value::List(cites.iter().map(|c| Value::Str((*c).into())).collect()),
        ),
    ];
    if let Some((p, t)) = relay {
        f.push(("relay_project", Value::Str(p.into())));
        f.push(("relay_text", Value::Str(t.into())));
    }
    object(f)
}

#[test]
fn my_agent_proposes_a_relay_and_the_pilot_passes_it_once() {
    let f = o("my-agent");
    let me = f.started("my:agent");
    let a = f.started(ACME);
    f.refresh();
    let pushes = f.ids("push");
    let relay = Some((ACME, "3  points\nis fine"));
    let cites = ["k1@global:employer", "k2@acme"];
    let said = f.say_obj(&me, says("ok", &cites, relay)).unwrap();
    let id = txt(&said, "message");
    assert_eq!(f.ids("push"), pushes, "say writes no push");
    assert_eq!(
        f.ids("chantier"),
        Vec::<String>::new(),
        "no work item record"
    );
    let row = &f.thread("my:agent")[0];
    assert_eq!(txt(row, "relay_project"), ACME);
    assert_eq!(txt(row, "relay_text"), "3 points is fine");
    assert_eq!(txt(row, "relay_push"), "");
    assert_eq!(items(row, "cites").len(), 2);
    let r = f.say_obj(&a, says("x", &[], Some((ACME, "y"))));
    assert_eq!(refused(r), "say_invalid");
    let p = f.ok("agents.orchestrator.pass", &[("message", &id)]);
    assert_eq!(txt(&p, "result"), "passed");
    assert_eq!(txt(&p, "session"), a);
    let key = txt(&p, "push");
    assert_eq!(
        f.field("push", &key, "text"),
        format!("Anvil: message from the pilot: via my agent: 3 points is fine [{key}]")
    );
    let row = &f.thread("my:agent")[0];
    assert_eq!(txt(row, "relay_push"), key);
    assert_eq!(txt(row, "relay_state"), "pending");
    let again = f.call("agents.orchestrator.pass", &[("message", &id)]);
    assert_eq!(refused(again), "relay_done");
    assert_eq!(f.ids("push").len(), pushes.len() + 1, "one push only");
    let nope = f.call("agents.orchestrator.pass", &[("message", "m-nope")]);
    assert_eq!(refused(nope), "relay_unknown");
    let plain = txt(&f.say_obj(&me, says("hi", &[], None)).unwrap(), "message");
    let r = f.call("agents.orchestrator.pass", &[("message", &plain)]);
    assert_eq!(refused(r), "relay_unknown");
    let lone = f
        .say_obj(&me, says("hi", &[], Some(("nowhere", "z"))))
        .unwrap();
    let r = f.call(
        "agents.orchestrator.pass",
        &[("message", &txt(&lone, "message"))],
    );
    assert_eq!(refused(r), "orchestrator_unknown");
    assert_eq!(f.ids("push").len(), pushes.len() + 1);
}

#[test]
fn cites_and_relay_are_bounded_at_say() {
    let f = o("my-agent-bounds");
    let me = f.started("my:agent");
    let none = f.ids("chat");
    let many = ["a@p", "b@p", "c@p", "d@p", "e@p", "f@p"];
    let only_doing = object([
        ("doing", Value::Str("d".into())),
        ("cites", Value::List(vec![Value::Str("a@p".into())])),
    ]);
    for v in [
        says("x", &many, None),
        says("x", &["nobody"], None),
        says("x", &[], Some(("my:agent", "y"))),
        only_doing,
    ] {
        assert_eq!(refused(f.say_obj(&me, v)), "say_invalid");
    }
    assert_eq!(f.ids("chat"), none);
}

#[test]
fn the_orchestrator_launches_tier_two() {
    let f = o("tier-two");
    let id = f.started(ACME);
    let spec = f.sim.launched().pop().unwrap();
    assert_eq!(
        (spec.model.as_deref(), spec.effort.as_deref()),
        (Some("sonnet"), Some("medium"))
    );
    assert_eq!(f.field("session", &id, "model_source"), "router");
    assert_eq!(f.field("session", &id, "tier"), "2");
}

// CTDD: RG-192-10
#[test]
fn an_orchestrator_launch_reads_the_acceptance_of_the_project_it_orchestrates() {
    let f = o("card-orchestrator");
    stale_card(&f.store, "acme", "orchestrator");
    let e = f.start(ACME).unwrap_err();
    assert_eq!(e.id(), "permissions_not_accepted");
    assert_eq!(
        e.message(),
        "the orchestrator permissions are not accepted for project acme: accept them in Settings > Agents"
    );
    assert!(f.sim.launched().is_empty());
    assert!(
        f.start("beta").is_ok(),
        "another project's acceptance is its own"
    );
}

// CTDD: RG-192-10
#[test]
fn my_agent_is_read_under_unassigned_whatever_the_projects() {
    let f = o("card-my-agent");
    stale_card(&f.store, "unassigned", "my-agent");
    let e = f.start("my:agent").unwrap_err();
    assert_eq!(e.id(), "permissions_not_accepted");
    assert!(
        e.message()
            .contains("the my-agent permissions are not accepted for project unassigned:"),
        "{}",
        e.message()
    );
    assert!(
        f.start(ACME).is_ok(),
        "the orchestrator of acme is another card"
    );
}
