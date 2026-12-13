//! Trust, start, setup branch and resume refusal on the simulated launcher (ST-78 RG-78-1 to
//! RG-78-3; PR 1). The confinement itself is measured by `crates/cli/tests/agents_setup_live.rs`.

use std::path::PathBuf;

use anvil_agents::launcher::{Mode, SimLauncher};
use anvil_core::{Author, LocalBoxFuture, Module, ModuleStore, Repo, SimClock, SimForge, SimRepo};

use super::*;
use crate::store::block_on;

struct F {
    dir: PathBuf,
    /// Canonical path of the scratch repository.
    repo: String,
    store: anvil_sqlite::SqliteStore,
    clock: SimClock,
    sim: SimLauncher,
    agents: Agents<SimRepo>,
}

fn fixture(tag: &str) -> F {
    let dir = std::env::temp_dir().join(format!("anvil-setup-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("repo/sub")).unwrap();
    let repo = std::fs::canonicalize(dir.join("repo")).unwrap();
    let repo = repo.to_str().unwrap().to_string();
    let sim = SimLauncher::new();
    let sim_repo = SimRepo::default();
    sim_repo.add(&repo, "main", "h1");
    let store = crate::store::open(&dir.join("s.db")).expect("store");
    super::super::chantier::tests::accept_cards(&store, &["p", "unassigned"]);
    F {
        store,
        agents: Agents::new(sim_repo, SimForge::default())
            .with_data(dir.join("data"))
            .with_launcher(sim.clone()),
        clock: SimClock::new(1_000_000),
        dir,
        repo,
        sim,
    }
}

impl Drop for F {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn val(kv: &[(&str, &str)]) -> Value {
    object(kv.iter().map(|(k, v)| (*k, Value::Str((*v).into()))))
}

fn txt(v: &Value, k: &str) -> String {
    input_text(v, k).unwrap_or_default().to_string()
}

fn refused<T: std::fmt::Debug>(r: Result<T, ActionError>) -> String {
    r.expect_err("a refusal").id().to_string()
}

impl F {
    fn ctx(&self) -> Context<'_, anvil_sqlite::SqliteStore> {
        self.clock.advance(1);
        Context {
            projects: super::super::chantier::tests::one_world(vec![
                self.repo.clone(),
                format!("{}/sub", self.repo),
            ]),
            author: Author::UiUser,
            clock: &self.clock,
            store: ModuleStore::new(&self.store, "agents", Author::UiUser, &self.clock),
            ai: None,
            principal: anvil_core::Principal::Pilot,
        }
    }

    fn call(&self, name: &str, kv: &[(&str, &str)]) -> Result<Value, ActionError> {
        let ctx = self.ctx();
        let run: LocalBoxFuture<'_, _> = self.agents.execute(name, val(kv), &ctx);
        block_on(run).expect("ready")
    }

    fn trust(&self, repo: &str, trusted: &str) -> Result<Value, ActionError> {
        let kv = [("project", "acme"), ("repo", repo), ("trusted", trusted)];
        self.call("agents.trust.set", &kv)
    }

    fn start(&self) -> Result<Value, ActionError> {
        let kv = [("project", "acme"), ("repo", self.repo.as_str())];
        self.call("agents.setup.start", &kv)
    }

    fn ids(&self, category: &str) -> Vec<String> {
        let rows = block_on(self.ctx().store.records(category)).expect("ready");
        let mut v: Vec<String> = rows
            .expect("loads")
            .into_iter()
            .filter(|(_, st)| st.status == anvil_core::Status::Present)
            .map(|(id, _)| id)
            .collect();
        v.sort();
        v
    }

    fn field(&self, category: &str, id: &str, k: &str) -> String {
        let st = block_on(self.ctx().store.state(category, id)).expect("ready");
        st.expect("loads")
            .and_then(|s| s.text(k))
            .unwrap_or_default()
    }

    fn put(&self, category: &str, id: &str, fields: Vec<(&str, String)>) {
        let ctx = self.ctx();
        block_on(ctx.store.apply(&record(category, id, fields)))
            .expect("ready")
            .expect("applied");
    }

    fn key(&self) -> String {
        anvil_agents::setup::key("acme", &self.repo)
    }

    /// The pilot stops the session: it is no longer live.
    fn end(&self, session: &str) {
        let kv = [("id", session)];
        self.call("agents.session.stop", &kv).expect("stopped");
    }

    fn worktrees(&self) -> Vec<String> {
        block_on(self.agents.repo.worktree_list(&self.repo))
            .expect("ready")
            .expect("listed")
    }
}

#[test]
fn trust_yes_then_no_leaves_no_record_and_yes_twice_leaves_one() {
    let f = fixture("trust");
    let out = f.trust(&f.repo, "yes").unwrap();
    assert_eq!(txt(&out, "key"), f.key());
    assert_eq!(txt(&out, "trusted"), "yes");
    f.trust(&f.repo, "yes").unwrap();
    assert_eq!(f.ids("trust"), [f.key()]);
    assert_eq!(f.field("trust", &f.key(), "project"), "acme");
    assert_eq!(f.field("trust", &f.key(), "repo"), f.repo);
    f.trust(&f.repo, "no").unwrap();
    assert_eq!(f.ids("trust"), Vec::<String>::new());
    // idempotent
    f.trust(&f.repo, "no").unwrap();
    assert_eq!(f.ids("trust"), Vec::<String>::new());
}

#[test]
fn a_trailing_slash_and_a_symlink_give_the_same_record() {
    let f = fixture("canon");
    f.trust(&format!("{}/", f.repo), "yes").unwrap();
    f.trust(&f.repo, "yes").unwrap();
    std::os::unix::fs::symlink(&f.repo, f.dir.join("link")).unwrap();
    f.trust(f.dir.join("link").to_str().unwrap(), "yes")
        .unwrap();
    assert_eq!(f.ids("trust"), [f.key()]);
}

#[test]
fn a_relative_dotdot_missing_or_file_path_is_trust_invalid() {
    let f = fixture("invalid");
    std::fs::write(f.dir.join("file"), "x").unwrap();
    for bad in [
        "repo",
        "",
        &format!("{}/sub/../sub", f.repo),
        &format!("{}/absent", f.repo),
        f.dir.join("file").to_str().unwrap(),
    ] {
        assert_eq!(refused(f.trust(bad, "yes")), "trust_invalid", "{bad:?}");
    }
    assert_eq!(f.ids("trust"), Vec::<String>::new());
}

#[test]
fn a_bad_project_is_project_invalid() {
    let f = fixture("project");
    let kv = [
        ("project", "  "),
        ("repo", f.repo.as_str()),
        ("trusted", "yes"),
    ];
    assert_eq!(refused(f.call("agents.trust.set", &kv)), "project_invalid");
    let kv = [("project", "a\nb"), ("repo", f.repo.as_str())];
    assert_eq!(
        refused(f.call("agents.setup.start", &kv)),
        "project_invalid"
    );
}

#[test]
fn the_trust_and_start_actions_are_pilot_only() {
    for d in descriptors()
        .into_iter()
        .filter(|d| d.name.contains("trust") || d.name.ends_with("start"))
    {
        assert!(d.pilot_only && d.mutating, "{}", d.name);
    }
}

#[test]
fn start_without_trust_is_refused_and_stores_nothing() {
    let f = fixture("untrusted");
    assert_eq!(refused(f.start()), "repo_not_trusted");
    assert_eq!(f.ids("setup"), Vec::<String>::new());
    assert_eq!(f.ids("session"), Vec::<String>::new());
    assert!(f.sim.launched().is_empty());
    // revoked trust is untrusted again
    f.trust(&f.repo, "yes").unwrap();
    f.trust(&f.repo, "no").unwrap();
    assert_eq!(refused(f.start()), "repo_not_trusted");
}

#[test]
fn a_trusted_start_launches_one_confined_session_of_role_setup() {
    let f = fixture("start");
    f.trust(&f.repo, "yes").unwrap();
    let out = f.start().unwrap();
    let (session, key) = (txt(&out, "session"), f.key());
    assert_eq!(txt(&out, "chantier"), format!("setup-{key}"));
    assert_eq!(txt(&out, "key"), key);
    assert_eq!(txt(&out, "old_copy"), "");
    let launched = f.sim.launched();
    assert_eq!(launched.len(), 1);
    assert_eq!(launched[0].model.as_deref(), Some("sonnet"));
    assert_eq!(launched[0].tools.as_deref(), Some("Read,Grep,Glob"));
    let settings = std::fs::read_to_string(&launched[0].settings_file).unwrap();
    let settings: serde_json::Value = serde_json::from_str(&settings).unwrap();
    let want = anvil_agents::card::allow_rules(anvil_agents::card::card_of("setup", "").unwrap());
    assert_eq!(settings["permissions"], serde_json::json!({"allow": want}));
    assert!(
        launched[0]
            .prompt
            .as_deref()
            .unwrap()
            .contains("You are the setup agent of the project acme")
    );
    assert_eq!(f.ids("session"), std::slice::from_ref(&session));
    assert_eq!(f.field("session", &session, "role"), "setup");
    assert_eq!(f.field("session", &session, "setup"), key);
    assert_eq!(f.field("session", &session, "model_source"), "role");
    assert_eq!(f.ids("setup"), std::slice::from_ref(&key));
    for (k, v) in [
        ("project", "acme"),
        ("repo", f.repo.as_str()),
        ("session", session.as_str()),
        ("final", ""),
        ("round_knowledge", "0"),
        ("round_epics", "0"),
    ] {
        assert_eq!(f.field("setup", &key, k), v, "{k}");
    }
    // no work item of the cycle is created
    assert_eq!(f.ids("chantier"), Vec::<String>::new());
}

#[test]
fn the_role_setup_declared_by_the_pilot_wins_over_the_alias() {
    let f = fixture("role");
    let kv = [("role", "setup"), ("model", "opus"), ("effort", "high")];
    f.put(
        "role",
        "setup",
        kv.map(|(k, v)| (k, v.to_string())).to_vec(),
    );
    f.trust(&f.repo, "yes").unwrap();
    f.start().unwrap();
    let spec = f.sim.launched().pop().unwrap();
    assert_eq!(spec.model.as_deref(), Some("opus"));
    assert_eq!(spec.effort.as_deref(), Some("high"));
}

#[test]
fn a_start_while_the_session_lives_is_launch_exists() {
    let f = fixture("exists");
    f.trust(&f.repo, "yes").unwrap();
    f.start().unwrap();
    assert_eq!(refused(f.start()), "launch_exists");
    assert_eq!(f.sim.launched().len(), 1);
    assert_eq!(f.ids("session").len(), 1);
}

#[test]
fn a_new_start_after_the_end_keeps_the_items_and_removes_the_old_copy() {
    let f = fixture("again");
    f.trust(&f.repo, "yes").unwrap();
    let first = txt(&f.start().unwrap(), "session");
    let key = f.key();
    // what a round left in the record: items, a counter, a final
    f.put(
        "setup",
        &key,
        vec![
            ("items", "THREE-PENDING".into()),
            ("final", "yes".into()),
            ("round_knowledge", "3".into()),
        ],
    );
    f.end(&first);
    let old_copy = f.field("session", &first, "copy");
    assert!(f.worktrees().contains(&old_copy));

    let out = f.start().unwrap();
    let second = txt(&out, "session");
    assert_ne!(second, first);
    assert_eq!(txt(&out, "old_copy"), "removed");
    assert_eq!(f.field("setup", &key, "session"), second);
    assert_eq!(f.field("setup", &key, "items"), "THREE-PENDING");
    assert_eq!(f.field("setup", &key, "final"), "");
    assert_eq!(f.field("setup", &key, "round_knowledge"), "0");
    assert_eq!(f.field("session", &first, "released"), "1");
    assert_eq!(f.field("session", &second, "released"), "");
    let copies = f.worktrees();
    assert!(!copies.contains(&old_copy), "{copies:?}");
    assert!(copies.contains(&f.field("session", &second, "copy")));
}

/// The inputs of `crates/web/ui/src/setup.ts` `plan` meet the descriptors (a missing list was `input_invalid`).
#[test]
fn the_validate_inputs_of_the_page_conform_to_their_descriptors() {
    let list = |v: &[&str]| Value::List(v.iter().map(|s| Value::Str((*s).into())).collect());
    let s = |v: &str| Value::Str(v.into());
    let epic = object([
        ("name", s("login")),
        ("title", s("Login")),
        ("milestone", s("v1")),
        ("repo", s("/r")),
        ("story", list(&["S-1=Form"])),
        ("after", list(&[])),
    ]);
    let mark = object([
        ("project", s("acme")),
        ("repo", s("/r")),
        ("applied", list(&["k1", "e1"])),
    ]);
    let all = [
        crate::foundation::memory::descriptors(),
        super::epic::descriptors(),
        descriptors(),
    ]
    .concat();
    for (name, input) in [("agents.epic.open", epic), ("agents.setup.mark", mark)] {
        let d = all.iter().find(|d| d.name == name).expect(name);
        anvil_core::conforms(&d.input, &input).unwrap_or_else(|m| panic!("{name}: {m}"));
    }
}

/// The tool reports the session `id` as `state`, read just now.
fn report(f: &F, id: &str, state: &str) {
    f.put("session", id, vec![("state", state.into())]);
    let now = anvil_core::Clock::now(&f.clock);
    super::session::write_read_at(&f.dir.join("data"), now).unwrap();
}

fn setup_state(f: &F) -> String {
    let shown = f.call("agents.setup.show", &[("project", "acme")]).unwrap();
    let Value::Object(o) = shown else { panic!() };
    let Some(Value::List(rows)) = o.get("repos") else {
        panic!()
    };
    txt(&rows[0], "state")
}

#[test]
fn an_idle_setup_session_does_not_block_a_new_start() {
    let f = fixture("idle");
    f.trust(&f.repo, "yes").unwrap();
    let first = txt(&f.start().unwrap(), "session");
    report(&f, &first, "active");
    assert_eq!(setup_state(&f), "running");
    assert_eq!(refused(f.start()), "launch_exists");
    report(&f, &first, "inactive");
    assert_eq!(setup_state(&f), "ended");
    let second = txt(&f.start().unwrap(), "session");
    assert_ne!(second, first);
    assert_eq!(f.field("session", &first, "released"), "1");
    assert_eq!(f.sim.stopped().len(), 1);
}

#[test]
fn a_hand_launch_on_a_setup_work_item_is_chantier_invalid() {
    let f = fixture("reserved");
    let kv = [
        ("chantier", "setup-abc"),
        ("repo", f.repo.as_str()),
        ("role", "story-writer"),
    ];
    assert_eq!(
        refused(f.call("agents.session.launch", &kv)),
        "chantier_invalid"
    );
    assert!(f.sim.launched().is_empty());
}

#[test]
fn a_failing_launch_leaves_no_session_and_no_setup_record() {
    let f = fixture("fails");
    f.trust(&f.repo, "yes").unwrap();
    f.sim.set_mode(Mode::Refuse("no".into()));
    assert_eq!(refused(f.start()), "launch_refused");
    assert_eq!(f.ids("session"), Vec::<String>::new());
    assert_eq!(f.ids("setup"), Vec::<String>::new());
    assert_eq!(f.worktrees(), Vec::<String>::new());
    assert_eq!(f.ids("trust"), [f.key()]);
}

#[test]
fn a_failing_restart_restores_the_record_of_the_last_round() {
    let f = fixture("restore");
    f.trust(&f.repo, "yes").unwrap();
    let first = txt(&f.start().unwrap(), "session");
    let key = f.key();
    f.put("setup", &key, vec![("round_knowledge", "3".into())]);
    f.end(&first);
    f.sim.set_mode(Mode::Refuse("no".into()));
    assert_eq!(refused(f.start()), "launch_refused");
    assert_eq!(f.field("setup", &key, "session"), first);
    assert_eq!(f.field("setup", &key, "round_knowledge"), "3");
    assert_eq!(f.field("session", &first, "released"), "");
    assert!(f.worktrees().contains(&f.field("session", &first, "copy")));
}

#[test]
fn trust_no_stops_the_live_setup_session_of_that_repository_only() {
    let f = fixture("revoke");
    f.trust(&f.repo, "yes").unwrap();
    let session = txt(&f.start().unwrap(), "session");
    let tool_ref = f.field("session", &session, "tool_ref");
    // another repository's trust revoked: nothing stops
    let other = f.dir.join("repo/sub");
    f.trust(other.to_str().unwrap(), "yes").unwrap();
    f.trust(other.to_str().unwrap(), "no").unwrap();
    assert!(f.sim.stopped().is_empty());
    f.trust(&f.repo, "no").unwrap();
    assert_eq!(f.sim.stopped(), [tool_ref]);
    assert_eq!(f.field("session", &session, "state"), "stopped");
    assert_eq!(f.ids("trust"), Vec::<String>::new());
}

#[test]
fn a_setup_session_is_neither_resumed_nor_pushed_to() {
    let f = fixture("noresume");
    f.trust(&f.repo, "yes").unwrap();
    let session = txt(&f.start().unwrap(), "session");
    f.end(&session);
    let kv = [("id", session.as_str())];
    assert_eq!(
        refused(f.call("agents.session.resume", &kv)),
        "setup_no_resume"
    );
    let kv = [("id", session.as_str()), ("text", "hello")];
    assert_eq!(
        refused(f.call("agents.session.send", &kv)),
        "setup_no_resume"
    );
    assert_eq!(f.ids("push"), Vec::<String>::new());
    assert!(f.sim.resumed().is_empty());
}

#[test]
fn a_setup_session_is_not_attached() {
    let f = fixture("attach");
    f.trust(&f.repo, "yes").unwrap();
    let session = txt(&f.start().unwrap(), "session");
    f.end(&session);
    let kv = [("id", session.as_str()), ("tool_ref", "by-hand")];
    assert_eq!(
        refused(f.call("agents.session.attach", &kv)),
        "setup_no_resume"
    );
    assert_ne!(f.field("session", &session, "tool_ref"), "by-hand");
}

#[test]
fn a_hand_launch_of_the_role_setup_is_refused() {
    let f = fixture("handrole");
    let kv = [
        ("chantier", "plain"),
        ("repo", f.repo.as_str()),
        ("role", "setup"),
    ];
    assert_eq!(
        refused(f.call("agents.session.launch", &kv)),
        "setup_forbidden"
    );
    assert!(f.sim.launched().is_empty());
    assert_eq!(f.ids("session"), Vec::<String>::new());
}

#[test]
fn a_dirty_old_copy_is_kept_not_forced() {
    let f = fixture("kept");
    f.trust(&f.repo, "yes").unwrap();
    let first = txt(&f.start().unwrap(), "session");
    f.end(&first);
    let old_copy = f.field("session", &first, "copy");
    f.agents
        .repo
        .fail_next("worktree_remove", anvil_core::PortError::NotFound);
    let out = f.start().unwrap();
    assert_eq!(txt(&out, "old_copy"), "kept");
    assert!(f.worktrees().contains(&old_copy));
    assert_eq!(f.field("session", &first, "released"), "1");
    assert_eq!(f.field("setup", &f.key(), "session"), txt(&out, "session"));
}

/// R-1: a failed start that read an older record never overwrites nor deletes the record of a
/// session that exists (the interleaving itself cannot be forced on the simulated ports).
#[test]
fn a_restore_leaves_the_record_of_an_existing_session() {
    let f = fixture("restore-live");
    f.trust(&f.repo, "yes").unwrap();
    let live = txt(&f.start().unwrap(), "session");
    let key = f.key();
    let data = f.dir.join("data");
    let ctx = f.ctx();
    let stale = block_on(ctx.store.state(SETUP, &key))
        .unwrap()
        .unwrap()
        .unwrap();
    // the record names a live session: neither a first-start delete nor a restore touches it
    block_on(restore_start(&ctx, &data, &key, None))
        .unwrap()
        .unwrap();
    f.put("setup", &key, vec![("round_knowledge", "2".into())]);
    block_on(restore_start(&ctx, &data, &key, Some(&stale)))
        .unwrap()
        .unwrap();
    assert_eq!(f.ids("setup"), std::slice::from_ref(&key));
    assert_eq!(f.field("setup", &key, "session"), live);
    assert_eq!(f.field("setup", &key, "round_knowledge"), "2");
    // the record names no existing session: the restore applies
    f.put("setup", &key, vec![("session", "s-gone".into())]);
    block_on(restore_start(&ctx, &data, &key, Some(&stale)))
        .unwrap()
        .unwrap();
    assert_eq!(f.field("setup", &key, "session"), live);
    assert_eq!(f.field("setup", &key, "round_knowledge"), "0");
    f.put("setup", &key, vec![("session", "s-gone".into())]);
    block_on(restore_start(&ctx, &data, &key, None))
        .unwrap()
        .unwrap();
    assert_eq!(f.ids("setup"), Vec::<String>::new());
}
use super::super::session::{caller_with, token_digest};

fn k(n: usize) -> String {
    let one = r#"{"kind":"trap","text":"t","files":["a.rs"]}"#;
    format!(r#"{{"knowledge":[{}]}}"#, vec![one; n].join(","))
}

fn epics(titles: &[&str]) -> String {
    let one = |t: &&str| format!(r#"{{"title":"{t}","milestone":"v1","stories":["S-1=Form"]}}"#);
    let all: Vec<String> = titles.iter().map(one).collect();
    format!(r#"{{"epics":[{}]}}"#, all.join(","))
}

impl F {
    /// The proven session caller of `session`.
    fn me(&self, session: &str) -> Option<Rec> {
        self.put("session", session, vec![("digest", token_digest("T"))]);
        let ctx = self.ctx();
        block_on(caller_with(&ctx.store, session, Some(&token_digest("T"))))
            .expect("ready")
            .expect("proven")
    }

    fn trusted_start(&self) -> String {
        self.trust(&self.repo, "yes").unwrap();
        txt(&self.start().unwrap(), "session")
    }

    fn submit(&self, session: &str, proposal: &str, last: &str) -> Result<Value, ActionError> {
        let mut kv = vec![("proposal", proposal)];
        if !last.is_empty() {
            kv.push(("final", last));
        }
        let me = self.me(session);
        let ctx = self.ctx();
        let out = block_on(self.agents.setup_submit(me, &val(&kv), &ctx)).expect("ready");
        out.inspect(|v| conforms_to(SUBMIT, v))
    }

    fn show(&self, me: Option<Rec>) -> Value {
        let ctx = self.ctx();
        let input = val(&[("project", "acme")]);
        let out = block_on(self.agents.setup_show(me, &input, &ctx));
        let v = out.expect("ready").expect("shown");
        conforms_to(SHOW, &v);
        v
    }

    fn mark(&self, ids: &[&str]) -> Result<Value, ActionError> {
        let ids = Value::List(ids.iter().map(|i| Value::Str((*i).into())).collect());
        let mut input = val(&[("project", "acme"), ("repo", &self.repo)]);
        if let Value::Object(o) = &mut input {
            o.insert("applied".into(), ids);
        }
        let ctx = self.ctx();
        block_on(self.agents.setup_mark(&input, &ctx)).expect("ready")
    }

    fn items(&self) -> Vec<(String, String)> {
        let raw = self.field("setup", &self.key(), "items");
        let Some(Value::List(l)) = anvil_core::decode(&raw) else {
            return Vec::new();
        };
        l.iter()
            .map(|i| (field(i, "id").to_string(), field(i, "state").to_string()))
            .collect()
    }

    fn ids_of(&self) -> Vec<String> {
        self.items().into_iter().map(|(i, _)| i).collect()
    }
}

/// The output matches its declared schema, as `call::settle` checks it.
fn conforms_to(name: &str, v: &Value) {
    let d = descriptors()
        .into_iter()
        .find(|d| d.name == name)
        .expect(name);
    anvil_core::conforms(&d.output, v).unwrap_or_else(|m| panic!("{name}: {m}"));
}

fn get<'a>(v: &'a Value, k: &str) -> &'a Value {
    let Value::Object(o) = v else {
        panic!("object")
    };
    o.get(k).unwrap_or_else(|| panic!("{k}"))
}

fn list<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    let Value::List(l) = get(v, k) else {
        panic!("{k}: list")
    };
    l
}

fn row(v: &Value) -> Value {
    let r = list(v, "repos");
    assert_eq!(r.len(), 1);
    r[0].clone()
}

fn int(v: &Value, k: &str) -> i64 {
    match get(v, k) {
        Value::Int(n) => *n,
        other => panic!("{k}: {other:?}"),
    }
}

#[test]
fn ids_are_global_and_stable_across_appends_and_rounds() {
    let f = fixture("ids");
    let s1 = f.trusted_start();
    f.submit(&s1, &k(2), "").unwrap();
    let out = f.submit(&s1, &k(1), "").unwrap();
    assert_eq!(f.ids_of(), ["k1", "k2", "k3"]);
    assert_eq!(int(&out, "remaining_knowledge"), 67);
    f.submit(&s1, &epics(&["Login"]), "yes").unwrap();
    f.end(&s1);
    let s2 = txt(&f.start().unwrap(), "session");
    assert_eq!(f.field("setup", &f.key(), "round_knowledge"), "0");
    f.submit(&s2, &k(1), "").unwrap();
    assert_eq!(f.ids_of(), ["k1", "k2", "k3", "e1", "k4"]);
}

#[test]
fn the_71st_knowledge_and_the_36th_epic_are_setup_full_and_store_nothing() {
    let f = fixture("full");
    let s = f.trusted_start();
    f.submit(&s, &k(70), "").unwrap();
    let before = f.field("setup", &f.key(), "items");
    assert_eq!(refused(f.submit(&s, &k(1), "")), "setup_full");
    assert_eq!(f.field("setup", &f.key(), "items"), before);
    assert_eq!(f.ids_of().len(), 70);
    let titles: Vec<String> = (0..35).map(|i| format!("Epic {i}")).collect();
    let refs: Vec<&str> = titles.iter().map(String::as_str).collect();
    f.submit(&s, &epics(&refs), "").unwrap();
    assert_eq!(refused(f.submit(&s, &epics(&["More"]), "")), "setup_full");
    assert_eq!(f.ids_of().len(), 105);
}

#[test]
fn one_call_over_the_limit_is_refused_whole_and_dropped_do_not_count() {
    let f = fixture("whole");
    let s = f.trusted_start();
    assert_eq!(refused(f.submit(&s, &k(71), "")), "setup_full");
    assert_eq!(f.ids_of(), Vec::<String>::new());
    let bad = r#"{"kind":"idea","text":"t","files":["a"]}"#;
    let good = r#"{"kind":"trap","text":"t","files":["a.rs"]}"#;
    let all = [vec![bad; 5], vec![good; 69]].concat().join(",");
    let out = f
        .submit(&s, &format!(r#"{{"knowledge":[{all}]}}"#), "")
        .unwrap();
    assert_eq!(int(&out, "knowledge"), 69);
    assert_eq!(int(&out, "remaining_knowledge"), 1);
    assert_eq!(f.ids_of().len(), 69);
}

#[test]
fn a_new_round_accepts_70_more_while_70_are_still_pending() {
    let f = fixture("carry");
    let s1 = f.trusted_start();
    f.submit(&s1, &k(70), "").unwrap();
    f.end(&s1);
    let s2 = txt(&f.start().unwrap(), "session");
    f.submit(&s2, &k(70), "").unwrap();
    assert_eq!(f.ids_of().len(), 140);
    assert_eq!(f.ids_of()[139], "k140");
}

#[test]
fn dropped_candidates_are_reported_with_their_reason_and_kept_on_the_record() {
    let f = fixture("drops");
    let s = f.trusted_start();
    let doc = r#"{"knowledge":[
        {"kind":"idea","text":"t","files":["a"]},
        {"kind":"trap","text":"t","files":["../x"]},
        {"kind":"trap","text":"t","files":[]},
        {"kind":"convention","text":"ok","files":["a"]}],
        "epics":[{"title":"","milestone":"v1","stories":["S-1=x"]}]}"#;
    let out = f.submit(&s, doc, "").unwrap();
    assert_eq!(int(&out, "knowledge"), 1);
    assert_eq!(int(&out, "epics"), 0);
    let why: Vec<&str> = list(&out, "dropped")
        .iter()
        .map(|r| field(r, "reason"))
        .collect();
    assert_eq!(
        why,
        [
            "kind_unknown",
            "file_outside",
            "files_missing",
            "files_missing",
            "epic_invalid"
        ]
    );
    assert!(
        f.field("setup", &f.key(), "dropped")
            .contains("kind_unknown")
    );
}

#[test]
fn a_submit_is_refused_after_final_from_the_pilot_from_an_old_session_and_after_revoke() {
    let f = fixture("refusals");
    let s1 = f.trusted_start();
    assert_eq!(refused(f.submit(&s1, "{}", "")), "setup_invalid");
    assert_eq!(refused(f.submit(&s1, "", "")), "setup_invalid");
    f.submit(&s1, &k(1), "yes").unwrap();
    assert_eq!(refused(f.submit(&s1, &k(1), "")), "setup_final");
    assert_eq!(f.ids_of(), ["k1"]);
    let ctx = f.ctx();
    let input = val(&[("proposal", &k(1))]);
    let out = block_on(f.agents.setup_submit(None, &input, &ctx));
    assert_eq!(refused(out.expect("ready")), "setup_unknown");
    f.end(&s1);
    let s2 = txt(&f.start().unwrap(), "session");
    assert_eq!(refused(f.submit(&s1, &k(1), "")), "setup_unknown");
    f.trust(&f.repo, "no").unwrap();
    assert_eq!(refused(f.submit(&s2, &k(1), "")), "repo_not_trusted");
    assert_eq!(f.ids_of(), ["k1"]);
}

#[test]
fn a_session_of_another_role_is_setup_unknown() {
    let f = fixture("role-other");
    f.trusted_start();
    let kv = [
        ("chantier", "work-1"),
        ("repo", f.repo.as_str()),
        ("role", "story-writer"),
    ];
    let other = txt(&f.call("agents.session.launch", &kv).unwrap(), "session");
    assert_eq!(refused(f.submit(&other, &k(1), "")), "setup_unknown");
}

#[test]
fn a_submit_writes_neither_memory_nor_epics() {
    let f = fixture("nowrite");
    let s = f.trusted_start();
    let doc = r#"{"summary":"s","knowledge":[{"kind":"trap","text":"t","files":["a"]}],
        "epics":[{"title":"Login","milestone":"v1","stories":["S-1=F"]}]}"#;
    f.submit(&s, doc, "").unwrap();
    assert_eq!(f.ids("epic"), Vec::<String>::new());
    assert_eq!(f.ids("fact"), Vec::<String>::new());
    assert_eq!(f.field("setup", &f.key(), "summary"), "s");
}

#[test]
fn epic_names_are_slugs_with_a_suffix_on_collision_and_titles_are_kept() {
    let f = fixture("slugs");
    let s = f.trusted_start();
    let titles = ["Login & Sign-up", "Login & Sign-up!"];
    f.submit(&s, &epics(&titles), "").unwrap();
    let r = row(&f.show(None));
    let e = list(&r, "epics");
    assert_eq!(field(&e[0], "name"), "login-sign-up");
    assert_eq!(field(&e[1], "name"), "login-sign-up-2");
    assert_eq!(field(&e[1], "title"), "Login & Sign-up!");
    assert_eq!(field(&e[0], "milestone"), "v1");
}

#[test]
fn show_flags_an_epic_declared_elsewhere_and_lists_a_trust_only_repository() {
    let f = fixture("show");
    f.trust(&f.repo, "yes").unwrap();
    let r = row(&f.show(None));
    assert_eq!(field(&r, "state"), "none");
    assert_eq!(field(&r, "repo"), f.repo);
    assert_eq!(get(&r, "trusted"), &Value::Bool(true));
    let s = txt(&f.start().unwrap(), "session");
    f.submit(&s, &epics(&["Login", "Billing"]), "").unwrap();
    let sub = f.dir.join("repo/sub");
    let kv = [
        ("name", "login"),
        ("title", "T"),
        ("milestone", "m"),
        ("repo", sub.to_str().unwrap()),
    ];
    let mut input = val(&kv);
    if let Value::Object(o) = &mut input {
        o.insert(
            "story".into(),
            Value::List(vec![Value::Str("S-1=x".into())]),
        );
    }
    let ctx = f.ctx();
    block_on(f.agents.execute("agents.epic.open", input, &ctx))
        .expect("ready")
        .unwrap();
    let r = row(&f.show(None));
    assert_eq!(field(&r, "state"), "running");
    assert_eq!(int(&r, "pending"), 2);
    let e = list(&r, "epics");
    assert_eq!(get(&e[0], "exists"), &Value::Bool(true));
    assert_eq!(get(&e[1], "exists"), &Value::Bool(false));
}

#[test]
fn a_setup_session_sees_only_its_own_row() {
    let f = fixture("own");
    let s = f.trusted_start();
    f.submit(&s, &k(1), "").unwrap();
    let kv = [("project", "acme"), ("repo", "/elsewhere"), ("at", "1")];
    f.put(
        "trust",
        "aaaaaaaaaaaa",
        kv.map(|(a, b)| (a, b.to_string())).to_vec(),
    );
    let ctx = f.ctx();
    let all = block_on(
        f.agents
            .setup_show(None, &val(&[("project", "acme")]), &ctx),
    );
    assert_eq!(list(&all.expect("ready").unwrap(), "repos").len(), 2);
    let mine = row(&f.show(f.me(&s)));
    assert_eq!(field(&mine, "key"), f.key());
}

#[test]
fn mark_is_idempotent_refuses_unknown_ids_and_keeps_pending_ones_after_a_new_start() {
    let f = fixture("mark");
    let s = f.trusted_start();
    f.submit(&s, &k(2), "").unwrap();
    let out = f.mark(&["k1"]).unwrap();
    assert_eq!(int(&out, "pending"), 1);
    f.mark(&["k1"]).unwrap();
    let want = [("k1", "applied"), ("k2", "pending")];
    assert_eq!(f.items(), want.map(|(a, b)| (a.to_string(), b.to_string())));
    assert_eq!(refused(f.mark(&["k9"])), "setup_invalid");
    assert_eq!(refused(f.mark(&["k2", "k9"])), "setup_invalid");
    assert_eq!(refused(f.mark(&[])), "setup_invalid");
    assert_eq!(f.items()[1].1, "pending");
    f.end(&s);
    f.start().unwrap();
    assert_eq!(int(&row(&f.show(None)), "pending"), 1);
}

#[test]
fn a_mark_without_a_record_is_setup_unknown_and_survives_a_revoked_trust() {
    let f = fixture("mark-unknown");
    f.trust(&f.repo, "yes").unwrap();
    assert_eq!(refused(f.mark(&["k1"])), "setup_unknown");
    let s = txt(&f.start().unwrap(), "session");
    f.submit(&s, &k(1), "").unwrap();
    f.trust(&f.repo, "no").unwrap();
    f.mark(&["k1"]).unwrap();
    assert_eq!(f.items()[0].1, "applied");
}

#[test]
fn a_submit_between_two_marks_keeps_both_the_marks_and_the_appends() {
    let f = fixture("interleave");
    let s = f.trusted_start();
    f.submit(&s, &k(2), "").unwrap();
    f.mark(&["k1"]).unwrap();
    f.submit(&s, &k(1), "").unwrap();
    f.mark(&["k3"]).unwrap();
    let states: Vec<String> = f.items().into_iter().map(|(_, s)| s).collect();
    assert_eq!(states, ["applied", "pending", "applied"]);
}

#[test]
fn the_copy_goes_when_an_ended_session_has_nothing_pending() {
    let f = fixture("copy-show");
    let s = f.trusted_start();
    let copy = f.field("session", &s, "copy");
    f.submit(&s, &k(1), "yes").unwrap();
    f.mark(&["k1"]).unwrap();
    assert!(
        f.worktrees().contains(&copy),
        "a live session keeps its copy"
    );
    f.end(&s);
    assert!(f.worktrees().contains(&copy), "nothing runs until a show");
    f.show(None);
    assert!(!f.worktrees().contains(&copy));

    let g = fixture("copy-mark");
    let s = g.trusted_start();
    let copy = g.field("session", &s, "copy");
    g.submit(&s, &k(2), "yes").unwrap();
    g.end(&s);
    g.mark(&["k1"]).unwrap();
    assert!(g.worktrees().contains(&copy), "one item is still pending");
    g.mark(&["k2"]).unwrap();
    assert!(!g.worktrees().contains(&copy));

    let h = fixture("copy-pending");
    let s = h.trusted_start();
    let copy = h.field("session", &s, "copy");
    h.submit(&s, &k(1), "yes").unwrap();
    h.end(&s);
    h.show(None);
    assert!(h.worktrees().contains(&copy));
}

#[test]
fn mark_is_pilot_only_and_submit_and_show_are_open_to_a_session() {
    let by = |n: &str| descriptors().into_iter().find(|d| d.name == n).unwrap();
    assert!(by("agents.setup.mark").pilot_only);
    assert!(!by("agents.setup.submit").pilot_only && by("agents.setup.submit").mutating);
    assert!(!by("agents.setup.show").pilot_only && !by("agents.setup.show").mutating);
}

#[test]
fn show_lists_the_declared_repositories_in_repo_order_with_their_trust() {
    let f = fixture("declared");
    let sub = format!("{}/sub", f.repo);
    let declared = Value::List([&sub, &f.repo].map(|r| Value::Str(r.clone())).to_vec());
    let mut input = val(&[("project", "acme")]);
    if let Value::Object(o) = &mut input {
        o.insert("declared".into(), declared);
    }
    let show = |f: &F| {
        let ctx = f.ctx();
        let out = block_on(f.agents.setup_show(None, &input, &ctx));
        list(&out.expect("ready").unwrap(), "repos").to_vec()
    };
    let rows = show(&f);
    let got: Vec<_> = rows
        .iter()
        .map(|r| (field(r, "repo").to_string(), field(r, "state").to_string()))
        .collect();
    assert_eq!(
        got,
        [
            (f.repo.clone(), "none".to_string()),
            (sub.clone(), "none".to_string())
        ]
    );
    assert!(
        rows.iter()
            .all(|r| get(r, "trusted") == &Value::Bool(false))
    );
    f.trust(&sub, "yes").unwrap();
    let rows = show(&f);
    assert_eq!(rows.len(), 2);
    assert_eq!(get(&rows[0], "trusted"), &Value::Bool(false));
    assert_eq!(field(&rows[1], "repo"), sub);
    assert_eq!(get(&rows[1], "trusted"), &Value::Bool(true));
}

#[test]
fn the_dispatch_joins_the_registry_names_in_declared_order() {
    let f = fixture("join-names");
    let ctx = anvil_memory::ops::Ctx::new(&f.clock, Author::UiUser, "");
    block_on(anvil_memory::ops::set_project(
        &f.store,
        &ctx,
        "acme",
        "employer",
        std::slice::from_ref(&f.repo),
    ))
    .expect("ready")
    .unwrap();
    let out = with_declared(SHOW, val(&[("project", "acme")]), &f.store);
    let base = std::path::Path::new(&f.repo)
        .file_name()
        .unwrap()
        .to_str()
        .unwrap();
    assert_eq!(strings(&out, "names"), vec![base.to_string()]);
}

#[test]
fn show_rows_carry_the_registry_name_of_their_repository() {
    let f = fixture("row-name");
    let mut input = val(&[("project", "acme")]);
    if let Value::Object(o) = &mut input {
        o.insert(
            "declared".into(),
            Value::List(vec![Value::Str(f.repo.clone())]),
        );
        o.insert(
            "names".into(),
            Value::List(vec![Value::Str("openarbitre".into())]),
        );
    }
    let ctx = f.ctx();
    let out = block_on(f.agents.setup_show(None, &input, &ctx));
    let rows = list(&out.expect("ready").unwrap(), "repos").to_vec();
    assert_eq!(field(&rows[0], "name"), "openarbitre");
}

#[test]
fn the_dispatch_joins_the_declared_repositories_of_the_project() {
    let f = fixture("join");
    let ctx = anvil_memory::ops::Ctx::new(&f.clock, Author::UiUser, "");
    let repos = vec![f.repo.clone()];
    block_on(anvil_memory::ops::set_project(
        &f.store, &ctx, "acme", "employer", &repos,
    ))
    .expect("ready")
    .unwrap();
    let out = with_declared(SHOW, val(&[("project", "acme")]), &f.store);
    assert_eq!(strings(&out, "declared"), repos);
    let other = with_declared(SHOW, val(&[("project", "zzz")]), &f.store);
    assert_eq!(strings(&other, "declared"), Vec::<String>::new());
}

#[test]
fn a_session_of_another_role_gets_its_cards_permissions() {
    let f = fixture("plain-settings");
    let kv = [
        ("chantier", "c1"),
        ("repo", f.repo.as_str()),
        ("role", "story-writer"),
    ];
    f.call("agents.session.launch", &kv).unwrap();
    let spec = f.sim.launched().pop().unwrap();
    let text = std::fs::read_to_string(&spec.settings_file).unwrap();
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    let sw = anvil_agents::card::card_of("story-writer", "").unwrap();
    assert_eq!(
        v["permissions"]["allow"],
        serde_json::json!(anvil_agents::card::allow_rules(sw))
    );
    assert_eq!(
        v["permissions"]["deny"],
        serde_json::json!(anvil_agents::card::deny_rules(sw))
    );
    assert_eq!(spec.tools, None);
}

#[test]
fn setup_stays_sonnet_whatever_the_tiers() {
    let f = fixture("tier-setup");
    let tier = object([
        ("tier", Value::Int(2)),
        ("model", Value::Str("opus".into())),
        ("effort", Value::Str("high".into())),
    ]);
    let ctx = f.ctx();
    block_on(f.agents.execute("agents.settings.tier", tier, &ctx))
        .expect("ready")
        .unwrap();
    f.trust(&f.repo, "yes").unwrap();
    let out = f.start().unwrap();
    let spec = f.sim.launched().pop().unwrap();
    assert_eq!(spec.model.as_deref(), Some("sonnet"));
    let id = txt(&out, "session");
    assert_eq!(f.field("session", &id, "model_source"), "role");
    assert_eq!(f.field("session", &id, "tier"), "");
}

// CTDD: RG-192-10
#[test]
fn a_setup_launch_reads_the_acceptance_of_unassigned_not_of_its_project() {
    let f = fixture("card-setup");
    f.trust(&f.repo, "yes").unwrap();
    super::super::chantier::tests::stale_card(&f.store, "unassigned", "setup");
    let e = f.start().unwrap_err();
    assert_eq!(e.id(), "permissions_not_accepted");
    assert!(
        e.message()
            .contains("the setup permissions are not accepted for project unassigned:"),
        "{}",
        e.message()
    );
    assert!(f.sim.launched().is_empty());
    assert!(f.ids("setup").is_empty(), "nothing left behind");
}
