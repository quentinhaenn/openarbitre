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
        let mut input = val(kv);
        if JOINED.contains(&name) {
            self.declare(&mut input);
        }
        self.call_input(name, input)
    }

    /// The dispatch joins the registry (`with_declared`): the repository is declared as `r`.
    fn declare(&self, input: &mut Value) {
        if let Value::Object(o) = input {
            o.insert(
                "declared".into(),
                Value::List(vec![Value::Str(self.repo.clone())]),
            );
            o.insert("names".into(), Value::List(vec![Value::Str("r".into())]));
        }
    }

    fn call_input(&self, name: &str, input: Value) -> Result<Value, ActionError> {
        let ctx = self.ctx();
        let run: LocalBoxFuture<'_, _> = self.agents.execute(name, input, &ctx);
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

/// ST-243 step 0 R-2: `setup.show` reads, so on a copy it releases nothing.
#[test]
fn show_on_a_copy_releases_no_ended_session() {
    let mut f = fixture("copy-show");
    f.trust(&f.repo, "yes").unwrap();
    let session = txt(&f.start().unwrap(), "session");
    f.end(&session);
    let old_copy = f.field("session", &session, "copy");
    let copy = f.dir.join("copy.db");
    f.store.backup_to(&copy).unwrap();
    let original = std::mem::replace(&mut f.store, crate::store::open(&copy).expect("copy"));
    f.call("agents.setup.show", &[("project", "acme")]).unwrap();
    assert_eq!(f.field("session", &session, "released"), "");
    assert!(f.worktrees().contains(&old_copy));
    // the control: the original releases it
    f.store = original;
    f.call("agents.setup.show", &[("project", "acme")]).unwrap();
    assert_eq!(f.field("session", &session, "released"), "1");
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
        ("rejected", list(&[])),
        ("nodes", list(&[])),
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

/// `n` epics with distinct titles: the unscoped session submits epics only (RG-196-27).
fn k(n: usize) -> String {
    let titles: Vec<String> = (0..n).map(|i| format!("Epic {i}")).collect();
    let refs: Vec<&str> = titles.iter().map(String::as_str).collect();
    epics(&refs)
}

/// A proposal of `n` knowledge candidates on `a.rs`.
fn know(n: usize) -> String {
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
    assert_eq!(f.ids_of(), ["e1", "e2", "e3"]);
    assert_eq!(int(&out, "remaining_epics"), 32);
    assert_eq!(int(&out, "remaining_knowledge"), 0);
    f.submit(&s1, &epics(&["Login"]), "yes").unwrap();
    f.end(&s1);
    let s2 = txt(&f.start().unwrap(), "session");
    assert_eq!(f.field("setup", &f.key(), "round_epics"), "0");
    f.submit(&s2, &k(1), "").unwrap();
    assert_eq!(f.ids_of(), ["e1", "e2", "e3", "e4", "e5"]);
}

#[test]
fn the_36th_epic_is_setup_full_and_stores_nothing() {
    let f = fixture("full");
    let s = f.trusted_start();
    f.submit(&s, &k(35), "").unwrap();
    let before = f.field("setup", &f.key(), "items");
    assert_eq!(refused(f.submit(&s, &k(1), "")), "setup_full");
    assert_eq!(f.field("setup", &f.key(), "items"), before);
    assert_eq!(f.ids_of().len(), 35);
}

#[test]
fn one_call_over_the_limit_is_refused_whole_and_dropped_do_not_count() {
    let f = fixture("whole");
    let s = f.trusted_start();
    assert_eq!(refused(f.submit(&s, &k(36), "")), "setup_full");
    assert_eq!(f.ids_of(), Vec::<String>::new());
    let bad = r#"{"title":"","milestone":"v1","stories":["S-1=x"]}"#;
    let good: Vec<String> = (0..34)
        .map(|i| format!(r#"{{"title":"E{i}","milestone":"v1","stories":["S-1=x"]}}"#))
        .collect();
    let all = [vec![bad.to_string(); 5], good].concat().join(",");
    let out = f
        .submit(&s, &format!(r#"{{"epics":[{all}]}}"#), "")
        .unwrap();
    assert_eq!(int(&out, "epics"), 34);
    assert_eq!(int(&out, "remaining_epics"), 1);
    assert_eq!(f.ids_of().len(), 34);
}

#[test]
fn a_new_round_accepts_35_more_epics_while_35_are_still_pending() {
    let f = fixture("carry");
    let s1 = f.trusted_start();
    f.submit(&s1, &k(35), "").unwrap();
    f.end(&s1);
    let s2 = txt(&f.start().unwrap(), "session");
    f.submit(&s2, &k(35), "").unwrap();
    assert_eq!(f.ids_of().len(), 70);
    assert_eq!(f.ids_of()[69], "e70");
}

// RG-196-27
#[test]
fn the_unscoped_session_cannot_submit_knowledge() {
    let f = fixture("no-knowledge");
    let s = f.trusted_start();
    let out = f.submit(&s, &know(3), "").unwrap();
    assert_eq!(int(&out, "knowledge"), 0);
    assert_eq!(int(&out, "remaining_knowledge"), 0);
    let why: Vec<&str> = list(&out, "dropped")
        .iter()
        .map(|r| field(r, "reason"))
        .collect();
    assert_eq!(why, ["kind_not_here"; 3]);
    assert_eq!(f.ids_of(), Vec::<String>::new());
}

#[test]
fn dropped_candidates_are_reported_with_their_reason_and_kept_on_the_record() {
    let f = fixture("drops");
    let s = f.trusted_start();
    let doc = r#"{"knowledge":[{"kind":"convention","text":"ok","files":["a"]}],
        "epics":[{"title":"","milestone":"v1","stories":["S-1=x"]},
                 {"title":"Login","milestone":"v1","stories":["S-1=x"]}]}"#;
    let out = f.submit(&s, doc, "").unwrap();
    assert_eq!(int(&out, "knowledge"), 0);
    assert_eq!(int(&out, "epics"), 1);
    let why: Vec<&str> = list(&out, "dropped")
        .iter()
        .map(|r| field(r, "reason"))
        .collect();
    assert_eq!(why, ["kind_not_here", "epic_invalid"]);
    assert!(
        f.field("setup", &f.key(), "dropped")
            .contains("kind_not_here")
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
    assert_eq!(f.ids_of(), ["e1"]);
    let ctx = f.ctx();
    let input = val(&[("proposal", &k(1))]);
    let out = block_on(f.agents.setup_submit(None, &input, &ctx));
    assert_eq!(refused(out.expect("ready")), "setup_unknown");
    f.end(&s1);
    let s2 = txt(&f.start().unwrap(), "session");
    assert_eq!(refused(f.submit(&s1, &k(1), "")), "setup_unknown");
    f.trust(&f.repo, "no").unwrap();
    assert_eq!(refused(f.submit(&s2, &k(1), "")), "repo_not_trusted");
    assert_eq!(f.ids_of(), ["e1"]);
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
    let out = f.mark(&["e1"]).unwrap();
    assert_eq!(int(&out, "pending"), 1);
    f.mark(&["e1"]).unwrap();
    let want = [("e1", "applied"), ("e2", "pending")];
    assert_eq!(f.items(), want.map(|(a, b)| (a.to_string(), b.to_string())));
    assert_eq!(refused(f.mark(&["e9"])), "setup_invalid");
    assert_eq!(refused(f.mark(&["e2", "e9"])), "setup_invalid");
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
    assert_eq!(refused(f.mark(&["e1"])), "setup_unknown");
    let s = txt(&f.start().unwrap(), "session");
    f.submit(&s, &k(1), "").unwrap();
    f.trust(&f.repo, "no").unwrap();
    f.mark(&["e1"]).unwrap();
    assert_eq!(f.items()[0].1, "applied");
}

#[test]
fn a_submit_between_two_marks_keeps_both_the_marks_and_the_appends() {
    let f = fixture("interleave");
    let s = f.trusted_start();
    f.submit(&s, &k(2), "").unwrap();
    f.mark(&["e1"]).unwrap();
    f.submit(&s, &k(1), "").unwrap();
    f.mark(&["e3"]).unwrap();
    let states: Vec<String> = f.items().into_iter().map(|(_, s)| s).collect();
    assert_eq!(states, ["applied", "pending", "applied"]);
}

#[test]
fn the_copy_goes_when_an_ended_session_has_nothing_pending() {
    let f = fixture("copy-show");
    let s = f.trusted_start();
    let copy = f.field("session", &s, "copy");
    f.submit(&s, &k(1), "yes").unwrap();
    f.mark(&["e1"]).unwrap();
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
    g.mark(&["e1"]).unwrap();
    assert!(g.worktrees().contains(&copy), "one item is still pending");
    g.mark(&["e2"]).unwrap();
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

// ===================== ST-196 PR 1: batches, ingest, mark, plan (red) =====================

use std::process::Command;

use anvil_memory::kg::fact::{self, By, Fact, NodeFact, TraceFact, TripleFact};

fn sh(dir: &str, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(["-C", dir])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.com")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.com")
        .output()
        .expect("git");
    assert!(out.status.success(), "{args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

/// `base`, then a comment filling the file to exactly `total` bytes.
fn pad(base: &str, total: usize) -> String {
    format!("{base}//{}\n", "x".repeat(total - base.len() - 3))
}

/// Five batches: (`.`, docs) 900 B, (`crates/x`, code) 4,000 B, (`crates/x`, config) 21 B,
/// (`docs`, docs) 2,000 B and (`docs`, specs) 1,000 B.
fn std_files() -> Vec<(&'static str, String)> {
    vec![
        ("README.md", pad("# r\n", 900)),
        (
            "crates/x/Cargo.toml",
            "[package]\nname = \"x\"\n".to_string(),
        ),
        (
            "crates/x/src/lib.rs",
            pad("pub fn answer() -> u32 {\n    42\n}\n", 4_000),
        ),
        ("docs/decisions/d1.md", pad("# D1\n", 2_000)),
        ("docs/contract/c.md", pad("# C\n", 1_000)),
    ]
}

/// The fixture with its repository a git repository holding `std_files`; the port reports its HEAD.
fn gitted(tag: &str) -> (F, String) {
    let f = fixture(tag);
    sh(&f.repo, &["init", "-q", "-b", "main"]);
    let head = f.track(&std_files(), "ST-1: first");
    (f, head)
}

fn item(id: &str, text: &str, files: &[&str], state: &str) -> Value {
    let files: Vec<String> = files.iter().map(|s| s.to_string()).collect();
    object([
        ("id", text_v(id)),
        ("kind", text_v("trap")),
        ("class", text_v("trap")),
        ("text", text_v(text)),
        ("files", strs(&files)),
        ("state", text_v(state)),
    ])
}

fn text_v(v: &str) -> Value {
    Value::Str(v.into())
}

fn cands(list: &[&str]) -> String {
    format!(r#"{{"knowledge":[{}]}}"#, list.join(","))
}

fn drops(out: &Value) -> Vec<(String, i64, String)> {
    list(out, "dropped")
        .iter()
        .map(|r| {
            (
                field(r, "what").to_string(),
                int(r, "index"),
                field(r, "reason").to_string(),
            )
        })
        .collect()
}

fn drop3(what: &str, index: i64, reason: &str) -> (String, i64, String) {
    (what.into(), index, reason.into())
}

impl F {
    /// Writes `files`, commits them, returns the new HEAD (the port reports it).
    fn track(&self, files: &[(&str, String)], msg: &str) -> String {
        for (p, body) in files {
            let full = std::path::Path::new(&self.repo).join(p);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(full, body).unwrap();
        }
        sh(&self.repo, &["add", "-A"]);
        sh(&self.repo, &["commit", "-q", "-m", msg]);
        let head = sh(&self.repo, &["rev-parse", "HEAD"]);
        self.agents.repo.set_head(&self.repo, &head);
        head
    }

    fn untrack(&self, path: &str, msg: &str) {
        sh(&self.repo, &["rm", "-q", path]);
        sh(&self.repo, &["commit", "-q", "-m", msg]);
    }

    fn bkey(&self, scope: &str, ftype: &str) -> String {
        anvil_agents::setup::record_key("acme", &self.repo, scope, ftype)
    }

    fn start_batch(&self, scope: &str, ftype: &str) -> Result<Value, ActionError> {
        let kv = [
            ("project", "acme"),
            ("repo", self.repo.as_str()),
            ("scope", scope),
            ("ftype", ftype),
        ];
        self.call("agents.setup.start", &kv)
    }

    /// A batch record as a finished run leaves it, with `items`.
    fn batch(
        &self,
        scope: &str,
        ftype: &str,
        state: &str,
        head: &str,
        items: Vec<Value>,
    ) -> String {
        let key = self.bkey(scope, ftype);
        let now = anvil_core::Clock::now(&self.clock).to_string();
        self.put(
            "setup",
            &key,
            vec![
                ("project", "acme".into()),
                ("repo", self.repo.clone()),
                ("repo_key", self.key()),
                ("scope", scope.into()),
                ("ftype", ftype.into()),
                ("state", state.into()),
                ("head", head.into()),
                ("started_at", now),
                ("round_knowledge", "0".into()),
                ("items", encode(&Value::List(items))),
            ],
        );
        key
    }

    fn ingest(&self, key: &str, doc: &str) -> Result<Value, ActionError> {
        let ctx = self.ctx();
        block_on(self.agents.setup_ingest(key, doc, &ctx))
            .expect("ready")
            .inspect(|v| conforms_to(SUBMIT, v))
    }

    fn items_of(&self, key: &str) -> Vec<(String, String)> {
        let raw = self.field("setup", key, "items");
        let Some(Value::List(l)) = anvil_core::decode(&raw) else {
            return Vec::new();
        };
        l.iter()
            .map(|i| (field(i, "id").to_string(), field(i, "state").to_string()))
            .collect()
    }

    fn stored(&self, key: &str) -> Vec<Value> {
        match anvil_core::decode(&self.field("setup", key, "items")) {
            Some(Value::List(l)) => l,
            _ => Vec::new(),
        }
    }

    fn mark_in(
        &self,
        key: Option<&str>,
        applied: &[&str],
        rejected: &[&str],
        nodes: &[&str],
    ) -> Result<Value, ActionError> {
        let l = |v: &[&str]| Value::List(v.iter().map(|x| text_v(x)).collect());
        let mut input = val(&[("project", "acme"), ("repo", &self.repo)]);
        if let Value::Object(o) = &mut input {
            o.insert("key".into(), text_v(key.unwrap_or("")));
            if key.is_none() {
                o.remove("key");
            }
            o.insert("applied".into(), l(applied));
            o.insert("rejected".into(), l(rejected));
            o.insert("nodes".into(), l(nodes));
        }
        let ctx = self.ctx();
        block_on(self.agents.setup_mark(&input, &ctx))
            .expect("ready")
            .inspect(|v| conforms_to(MARK, v))
    }

    fn row_of(&self, key: &str) -> Value {
        let out = self
            .call("agents.setup.show", &[("project", "acme")])
            .unwrap();
        conforms_to(SHOW, &out);
        list(&out, "repos")
            .iter()
            .find(|r| field(r, "key") == key)
            .unwrap_or_else(|| panic!("no row {key}: {out:?}"))
            .clone()
    }
}

// ---- T-4: start of a batch (RG-196-4, 5, 13, 25) ----

// RG-196-4
#[test]
fn a_batch_start_records_a_running_batch_with_its_head_and_launches_nothing() {
    let (f, head) = gitted("b-start");
    f.trust(&f.repo, "yes").unwrap();
    let out = f.start_batch("crates/x", "code").unwrap();
    let key = f.bkey("crates/x", "code");
    assert_eq!(txt(&out, "key"), key);
    assert_eq!(txt(&out, "project"), "acme");
    assert_eq!(f.ids("setup"), std::slice::from_ref(&key));
    for (k, v) in [
        ("scope", "crates/x"),
        ("ftype", "code"),
        ("state", "running"),
        ("repo_key", f.key().as_str()),
        ("repo", f.repo.as_str()),
        ("project", "acme"),
        ("head", head.as_str()),
    ] {
        assert_eq!(f.field("setup", &key, k), v, "{k}");
    }
    // a batch has no session, no work item, no copy
    assert!(f.ids("session").is_empty() && f.sim.launched().is_empty());
    assert!(f.worktrees().iter().all(|w| w == &f.repo));
    // the same batch again is the same record
    let again = f.start_batch("crates/x", "code").unwrap();
    assert_eq!(txt(&again, "key"), key);
    assert_eq!(f.ids("setup"), [key]);
}

#[test]
fn a_scope_or_file_type_that_is_not_in_the_plan_is_scope_invalid_and_stores_nothing() {
    let (f, _) = gitted("b-scope");
    f.trust(&f.repo, "yes").unwrap();
    for (scope, ftype) in [
        ("crates/y", "code"),
        ("crates/x", "docs"),
        ("crates/x", "video"),
        ("crates/x", ""),
        ("", "code"),
        ("crates", "code"),
        ("crates/x/src", "code"),
    ] {
        let e = f.start_batch(scope, ftype).unwrap_err();
        assert_eq!(e.id(), "scope_invalid", "{scope:?} {ftype:?}");
    }
    // the message names the nearest units
    let e = f.start_batch("crates/xx", "code").unwrap_err();
    assert!(e.message().contains("crates/x"), "{}", e.message());
    assert!(f.ids("setup").is_empty());
}

// RG-196-13
#[test]
fn a_repository_with_no_registry_name_cannot_be_set_up() {
    let (f, _) = gitted("b-unreg");
    f.trust(&f.repo, "yes").unwrap();
    let kv = [("project", "acme"), ("repo", f.repo.as_str())];
    let scoped = [
        ("project", "acme"),
        ("repo", f.repo.as_str()),
        ("scope", "crates/x"),
        ("ftype", "code"),
    ];
    for kv in [&kv[..], &scoped[..]] {
        let e = f.call_input("agents.setup.start", val(kv)).unwrap_err();
        assert_eq!(e.id(), "repo_unregistered");
    }
    assert!(f.ids("setup").is_empty() && f.sim.launched().is_empty());
}

// RG-196-5
#[test]
fn a_fourth_running_batch_is_refused_until_one_is_done_or_cut() {
    let (f, _) = gitted("b-par");
    f.trust(&f.repo, "yes").unwrap();
    for (s, t) in [(".", "docs"), ("crates/x", "code"), ("crates/x", "config")] {
        f.start_batch(s, t).unwrap();
    }
    let e = f.start_batch("docs", "docs").unwrap_err();
    assert_eq!(e.id(), "setup_parallel_full");
    assert!(e.message().contains('3'), "{}", e.message());
    assert!(!f.ids("setup").contains(&f.bkey("docs", "docs")));
    // a cut batch no longer counts
    f.put(
        "setup",
        &f.bkey("crates/x", "code"),
        vec![("state", "cut".into())],
    );
    f.start_batch("docs", "docs").unwrap();
    // nor does a done one
    f.put(
        "setup",
        &f.bkey(".", "docs"),
        vec![("state", "done".into())],
    );
    f.start_batch("docs", "specs").unwrap();
}

#[test]
fn a_running_batch_older_than_300_seconds_reads_as_cut() {
    let (f, _) = gitted("b-timeout");
    f.trust(&f.repo, "yes").unwrap();
    for (s, t) in [(".", "docs"), ("crates/x", "code"), ("crates/x", "config")] {
        f.start_batch(s, t).unwrap();
    }
    f.clock.advance(290_000);
    assert_eq!(
        f.start_batch("docs", "docs").unwrap_err().id(),
        "setup_parallel_full"
    );
    assert_eq!(field(&f.row_of(&f.bkey(".", "docs")), "state"), "running");
    f.clock.advance(12_000);
    assert_eq!(field(&f.row_of(&f.bkey(".", "docs")), "state"), "cut");
    f.start_batch("docs", "docs").unwrap();
}

// RG-196-25
#[test]
fn a_revoke_cancels_every_running_batch_and_a_later_submit_is_refused() {
    let (f, _) = gitted("b-revoke");
    f.trust(&f.repo, "yes").unwrap();
    f.start_batch("crates/x", "code").unwrap();
    f.start_batch("crates/x", "config").unwrap();
    let done = f.batch(
        "docs",
        "docs",
        "done",
        "h1",
        vec![item("k1", "t", &["README.md"], "pending")],
    );
    f.trust(&f.repo, "no").unwrap();
    for ftype in ["code", "config"] {
        let key = f.bkey("crates/x", ftype);
        assert_eq!(f.field("setup", &key, "state"), "cut", "{ftype}");
        assert_eq!(f.field("setup", &key, "reason"), "cancelled", "{ftype}");
    }
    // a finished batch is left as it was
    assert_eq!(f.field("setup", &done, "state"), "done");
    assert_eq!(
        f.items_of(&done),
        [("k1".to_string(), "pending".to_string())]
    );
    // nothing is accepted after the revoke, whichever record the run holds
    let key = f.bkey("crates/x", "code");
    let doc = cands(&[r#"{"kind":"trap","text":"t","files":["crates/x/src/lib.rs"]}"#]);
    assert_eq!(f.ingest(&key, &doc).unwrap_err().id(), "repo_not_trusted");
    assert!(f.items_of(&key).is_empty());
    assert_eq!(
        f.start_batch("crates/x", "code").unwrap_err().id(),
        "repo_not_trusted"
    );
}

#[test]
fn trust_is_read_with_the_repository_key_not_the_record_key() {
    let (f, _) = gitted("b-trust");
    f.trust(&f.repo, "yes").unwrap();
    f.start_batch("crates/x", "code").unwrap();
    // one trust record, under the repository key; none per batch
    assert_eq!(f.ids("trust"), [f.key()]);
    let doc = cands(&[r#"{"kind":"trap","text":"t","files":["crates/x/src/lib.rs"]}"#]);
    f.ingest(&f.bkey("crates/x", "code"), &doc).unwrap();
    // the batch row shows the repository as trusted
    assert_eq!(
        get(&f.row_of(&f.bkey("crates/x", "code")), "trusted"),
        &Value::Bool(true)
    );
}

// ---- T-4: ingest checks (RG-196-6 to 12, 17) ----

fn kinds_of(out: &Value) -> (i64, i64) {
    (int(out, "knowledge"), int(out, "epics"))
}

#[test]
fn a_file_that_is_not_tracked_is_dropped_and_an_item_left_with_none_is_files_missing() {
    let (f, _) = gitted("i-files");
    f.trust(&f.repo, "yes").unwrap();
    f.start_batch("crates/x", "code").unwrap();
    let key = f.bkey("crates/x", "code");
    let doc = cands(&[
        r#"{"kind":"trap","text":"one","files":["crates/x/src/lib.rs","crates/x/src/gone.rs"]}"#,
        r#"{"kind":"trap","text":"two","files":["crates/x/src/phantom.rs"]}"#,
        r#"{"kind":"finding","text":"three","files":["crates/x/src/lib.rs"]}"#,
    ]);
    let out = f.ingest(&key, &doc).unwrap();
    assert_eq!(kinds_of(&out), (2, 0));
    assert_eq!(
        drops(&out),
        [
            drop3("file", 0, "file_unknown"),
            drop3("file", 1, "file_unknown"),
            drop3("knowledge", 1, "files_missing"),
        ]
    );
    let stored = f.stored(&key);
    assert_eq!(stored.len(), 2);
    assert_eq!(list(&stored[0], "files"), [text_v("crates/x/src/lib.rs")]);
    assert_eq!(field(&stored[0], "state"), "pending");
    // a file that exists on disk but is not tracked is unknown
    std::fs::write(
        std::path::Path::new(&f.repo).join("crates/x/src/untracked.rs"),
        "x",
    )
    .unwrap();
    let one = cands(&[r#"{"kind":"trap","text":"four","files":["crates/x/src/untracked.rs"]}"#]);
    assert_eq!(
        drops(&f.ingest(&key, &one).unwrap()),
        [
            drop3("file", 0, "file_unknown"),
            drop3("knowledge", 0, "files_missing"),
        ]
    );
}

#[test]
fn a_symbol_is_checked_against_the_codegraph_and_can_anchor_an_item_alone() {
    let (f, _) = gitted("i-sym");
    f.trust(&f.repo, "yes").unwrap();
    f.start_batch("crates/x", "code").unwrap();
    let key = f.bkey("crates/x", "code");
    let doc = cands(&[
        r#"{"kind":"finding","text":"a","symbols":["rust:x::answer"]}"#,
        r#"{"kind":"finding","text":"b","files":["crates/x/src/lib.rs"],"symbols":["rust:x::nope"]}"#,
        r#"{"kind":"finding","text":"c","symbols":["rust:x::nope"]}"#,
    ]);
    let out = f.ingest(&key, &doc).unwrap();
    assert_eq!(kinds_of(&out), (2, 0));
    assert_eq!(
        drops(&out),
        [
            drop3("symbol", 1, "symbol_unknown"),
            drop3("symbol", 2, "symbol_unknown"),
            drop3("knowledge", 2, "files_missing"),
        ]
    );
    let stored = f.stored(&key);
    // a kept symbol adds its file to the item
    assert_eq!(list(&stored[0], "files"), [text_v("crates/x/src/lib.rs")]);
    assert_eq!(list(&stored[0], "symbols"), [text_v("rust:x::answer")]);
    assert!(list(&stored[1], "symbols").is_empty());
}

#[test]
fn a_commit_and_a_file_line_must_exist_and_a_transcript_is_not_checked() {
    let (f, head) = gitted("i-evid");
    f.trust(&f.repo, "yes").unwrap();
    f.start_batch("crates/x", "code").unwrap();
    let key = f.bkey("crates/x", "code");
    let lib = "crates/x/src/lib.rs";
    let one = |text: &str, ev: &str| {
        format!(r#"{{"kind":"trap","text":"{text}","files":["{lib}"],"evidence":[{ev}]}}"#)
    };
    let doc = cands(&[
        &one(
            "real commit",
            &format!(r#"{{"kind":"commit","ref":"{head}"}}"#),
        ),
        &one("absent commit", r#"{"kind":"commit","ref":"abc1234"}"#),
        &one(
            "real line",
            &format!(r#"{{"kind":"file_line","ref":"{lib}:2"}}"#),
        ),
        &one(
            "line past the end",
            &format!(r#"{{"kind":"file_line","ref":"{lib}:9999"}}"#),
        ),
        &one(
            "untracked file",
            r#"{"kind":"file_line","ref":"crates/x/src/gone.rs:1"}"#,
        ),
        &one(
            "a transcript",
            r#"{"kind":"transcript","ref":"session s-1"}"#,
        ),
        &format!(r#"{{"kind":"trap","text":"no evidence","files":["{lib}"]}}"#),
    ]);
    let out = f.ingest(&key, &doc).unwrap();
    assert_eq!(kinds_of(&out), (4, 0));
    assert_eq!(
        drops(&out),
        [
            drop3("knowledge", 1, "evidence_unknown"),
            drop3("knowledge", 3, "evidence_unknown"),
            drop3("knowledge", 4, "evidence_unknown"),
        ]
    );
    let shown = f.row_of(&key);
    let flags: Vec<(&str, bool)> = list(&shown, "knowledge")
        .iter()
        .map(|i| (field(i, "text"), get(i, "unverified") == &Value::Bool(true)))
        .collect();
    assert_eq!(
        flags,
        [
            ("real commit", false),
            ("real line", false),
            ("a transcript", true),
            ("no evidence", true)
        ]
    );
    let first = &list(&shown, "knowledge")[0];
    assert_eq!(field(&list(first, "evidence")[0], "kind"), "commit");
    assert_eq!(field(&list(first, "evidence")[0], "ref"), head);
}

#[test]
fn a_decision_stores_the_blob_of_its_document_at_the_batch_head() {
    let (f, head) = gitted("i-blob");
    f.trust(&f.repo, "yes").unwrap();
    f.start_batch("docs", "docs").unwrap();
    let key = f.bkey("docs", "docs");
    let doc = cands(&[
        r#"{"kind":"decision","text":"d","files":["docs/decisions/d1.md"],
            "evidence":[{"kind":"doc","ref":"docs/decisions/d1.md"}]}"#,
        r#"{"kind":"decision","text":"e","files":["docs/decisions/d1.md"],
            "evidence":[{"kind":"doc","ref":"docs/decisions/gone.md"}]}"#,
        r#"{"kind":"decision","text":"f","files":["docs/decisions/d1.md"]}"#,
        r#"{"kind":"trap","text":"g","files":["docs/decisions/d1.md"]}"#,
    ]);
    let out = f.ingest(&key, &doc).unwrap();
    assert_eq!(kinds_of(&out), (2, 0));
    assert_eq!(
        drops(&out),
        [
            drop3("knowledge", 1, "evidence_unknown"),
            drop3("knowledge", 2, "evidence_missing"),
        ]
    );
    let stored = f.stored(&key);
    let blob = sh(
        &f.repo,
        &["rev-parse", &format!("{head}:docs/decisions/d1.md")],
    );
    let Value::Object(blobs) = get(&stored[0], "doc_blobs") else {
        panic!("doc_blobs: an object path -> blob id")
    };
    assert_eq!(blobs.get("docs/decisions/d1.md"), Some(&text_v(&blob)));
    // a trap cites no document: nothing stored
    assert!(
        matches!(&stored[1], Value::Object(o) if o.get("doc_blobs").is_none_or(|v| *v == Value::Object(Default::default())))
    );
}

// RG-196-12
#[test]
fn a_duplicate_of_any_record_of_the_repository_is_dropped_whatever_its_state() {
    let (f, _) = gitted("i-dup");
    f.trust(&f.repo, "yes").unwrap();
    f.start_batch("crates/x", "code").unwrap();
    let key = f.bkey("crates/x", "code");
    let lib = "crates/x/src/lib.rs";
    f.batch(
        "docs",
        "docs",
        "done",
        "h1",
        vec![
            item("k1", "Never  retry", &[lib], "rejected"),
            item("k2", "Applied text", &[lib], "applied"),
            item("k3", "Other file", &["README.md"], "pending"),
        ],
    );
    let doc = cands(&[
        &format!(r#"{{"kind":"trap","text":"never retry","files":["{lib}"]}}"#),
        &format!(r#"{{"kind":"trap","text":"APPLIED TEXT","files":["{lib}"]}}"#),
        &format!(r#"{{"kind":"trap","text":"other file","files":["{lib}"]}}"#),
        &format!(r#"{{"kind":"trap","text":"fresh text","files":["{lib}"]}}"#),
    ]);
    let out = f.ingest(&key, &doc).unwrap();
    assert_eq!(kinds_of(&out), (2, 0));
    assert_eq!(
        drops(&out),
        [
            drop3("knowledge", 0, "duplicate"),
            drop3("knowledge", 1, "duplicate")
        ]
    );
    // a duplicate inside the same answer is dropped too
    let twice = cands(&[
        &format!(r#"{{"kind":"trap","text":"same","files":["{lib}"]}}"#),
        &format!(r#"{{"kind":"trap","text":"Same","files":["{lib}"]}}"#),
    ]);
    let key2 = f.bkey(".", "docs");
    f.start_batch(".", "docs").unwrap();
    let out = f.ingest(&key2, &twice.replace(lib, "README.md")).unwrap();
    assert_eq!(kinds_of(&out), (1, 0));
    assert_eq!(drops(&out), [drop3("knowledge", 1, "duplicate")]);
}

// RG-196-6, 17
#[test]
fn a_batch_keeps_20_items_a_round_takes_no_epic_and_a_second_call_is_setup_full() {
    let (f, _) = gitted("i-cap");
    f.trust(&f.repo, "yes").unwrap();
    f.start_batch("crates/x", "code").unwrap();
    let key = f.bkey("crates/x", "code");
    let lib = "crates/x/src/lib.rs";
    let many: Vec<String> = (0..21)
        .map(|i| format!(r#"{{"kind":"trap","text":"item {i}","files":["{lib}"]}}"#))
        .collect();
    let refs: Vec<&str> = many.iter().map(String::as_str).collect();
    let doc = cands(&refs).replace(
        "]}",
        r#"],"epics":[{"title":"E","milestone":"v1","stories":["S-1=x"]}]}"#,
    );
    let out = f.ingest(&key, &doc).unwrap();
    assert_eq!(kinds_of(&out), (20, 0));
    assert_eq!(
        drops(&out),
        [
            drop3("knowledge", 20, "over_cap"),
            drop3("epic", 0, "epics_not_here")
        ]
    );
    assert_eq!(int(&out, "remaining_knowledge"), 0);
    assert_eq!(f.field("setup", &key, "round_knowledge"), "20");
    let one = cands(&[&format!(
        r#"{{"kind":"trap","text":"more","files":["{lib}"]}}"#
    )]);
    assert_eq!(f.ingest(&key, &one).unwrap_err().id(), "setup_full");
    assert_eq!(f.items_of(&key).len(), 20);
}

#[test]
fn a_repository_holds_1000_pending_items_over_all_its_records() {
    let (f, _) = gitted("i-pending");
    f.trust(&f.repo, "yes").unwrap();
    f.start_batch("crates/x", "code").unwrap();
    let key = f.bkey("crates/x", "code");
    let lib = "crates/x/src/lib.rs";
    let many = |n: usize, state: &str| -> Vec<Value> {
        (0..n)
            .map(|i| item(&format!("k{i}"), &format!("old {i}"), &[lib], state))
            .collect()
    };
    let mut items = many(999, "pending");
    items.extend(
        many(500, "applied")
            .into_iter()
            .enumerate()
            .map(|(i, _)| item(&format!("a{i}"), &format!("applied {i}"), &[lib], "applied")),
    );
    f.batch("docs", "docs", "done", "h1", items);
    let doc = |t: &str| {
        cands(&[&format!(
            r#"{{"kind":"trap","text":"{t}","files":["{lib}"]}}"#
        )])
    };
    // 999 pending (applied and rejected ones do not count): one more fits
    f.ingest(&key, &doc("the 1000th")).unwrap();
    f.put("setup", &key, vec![("round_knowledge", "0".into())]);
    let before = f.field("setup", &key, "items");
    assert_eq!(
        f.ingest(&key, &doc("the 1001st")).unwrap_err().id(),
        "setup_full"
    );
    assert_eq!(f.field("setup", &key, "items"), before);
}

// ---- T-4: mark (RG-196-26) ----

fn two_records(f: &F) -> (String, String) {
    let a = f.batch(
        "crates/x",
        "code",
        "done",
        "h1",
        vec![
            item("k1", "a one", &["crates/x/src/lib.rs"], "pending"),
            item("k2", "a two", &["crates/x/src/lib.rs"], "pending"),
        ],
    );
    let b = f.batch(
        "docs",
        "docs",
        "done",
        "h1",
        vec![
            item("k1", "b one", &["README.md"], "pending"),
            item("k2", "b two", &["README.md"], "pending"),
        ],
    );
    (a, b)
}

fn pairs(v: &[(&str, &str)]) -> Vec<(String, String)> {
    v.iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
}

#[test]
fn the_same_item_id_in_two_records_is_marked_independently() {
    let (f, _) = gitted("m-keys");
    let (a, b) = two_records(&f);
    let out = f.mark_in(Some(&a), &["k1"], &[], &[]).unwrap();
    assert_eq!(list(&out, "marked"), [text_v("k1")]);
    assert_eq!(
        f.items_of(&a),
        pairs(&[("k1", "applied"), ("k2", "pending")])
    );
    assert_eq!(
        f.items_of(&b),
        pairs(&[("k1", "pending"), ("k2", "pending")])
    );
    f.mark_in(Some(&b), &["k2"], &["k1"], &[]).unwrap();
    assert_eq!(
        f.items_of(&b),
        pairs(&[("k1", "rejected"), ("k2", "applied")])
    );
    assert_eq!(
        f.items_of(&a),
        pairs(&[("k1", "applied"), ("k2", "pending")])
    );
}

#[test]
fn a_rejected_item_is_never_left_pending_and_the_pending_count_follows() {
    let (f, _) = gitted("m-reject");
    let (a, _) = two_records(&f);
    let out = f.mark_in(Some(&a), &["k1"], &["k2"], &[]).unwrap();
    assert_eq!(int(&out, "pending"), 0);
    assert_eq!(
        f.items_of(&a),
        pairs(&[("k1", "applied"), ("k2", "rejected")])
    );
    // only a pending item changes state: a rejected one is not applied afterwards
    let out = f.mark_in(Some(&a), &["k2"], &[], &[]).unwrap();
    assert!(list(&out, "marked").is_empty());
    assert_eq!(f.items_of(&a)[1].1, "rejected");
    // idempotent
    let out = f.mark_in(Some(&a), &[], &["k2"], &[]).unwrap();
    assert!(list(&out, "marked").is_empty());
}

#[test]
fn the_kg_node_of_an_applied_item_is_stored_with_it() {
    let (f, _) = gitted("m-nodes");
    let (a, _) = two_records(&f);
    f.mark_in(Some(&a), &["k1", "k2"], &[], &["k2=n7", "k1=n6"])
        .unwrap();
    let stored = f.stored(&a);
    assert_eq!(field(&stored[0], "node"), "n6");
    assert_eq!(field(&stored[1], "node"), "n7");
    // a node for an item that is not in `applied` changes nothing
    let (g, _) = gitted("m-nodes2");
    let (a2, _) = two_records(&g);
    assert_eq!(
        refused(g.mark_in(Some(&a2), &["k1"], &[], &["k2=n7"])),
        "setup_invalid"
    );
    assert_eq!(
        g.items_of(&a2),
        pairs(&[("k1", "pending"), ("k2", "pending")])
    );
}

#[test]
fn a_mark_refuses_an_unknown_id_a_double_listing_an_empty_call_and_a_foreign_key() {
    let (f, _) = gitted("m-refuse");
    let (a, b) = two_records(&f);
    let before = f.items_of(&a);
    assert_eq!(
        refused(f.mark_in(Some(&a), &["k9"], &[], &[])),
        "setup_invalid"
    );
    assert_eq!(
        refused(f.mark_in(Some(&a), &["k1"], &["k9"], &[])),
        "setup_invalid"
    );
    assert_eq!(
        refused(f.mark_in(Some(&a), &["k1"], &["k1"], &[])),
        "setup_invalid"
    );
    assert_eq!(refused(f.mark_in(Some(&a), &[], &[], &[])), "setup_invalid");
    assert_eq!(f.items_of(&a), before, "a refused call changes nothing");
    assert_eq!(
        refused(f.mark_in(Some("0123456789ab"), &["k1"], &[], &[])),
        "setup_unknown"
    );
    // a record of another project or repository is not this repository's
    f.put("setup", &b, vec![("project", "other".into())]);
    assert_eq!(
        refused(f.mark_in(Some(&b), &["k1"], &[], &[])),
        "setup_unknown"
    );
    f.put(
        "setup",
        &b,
        vec![("project", "acme".into()), ("repo", "/elsewhere".into())],
    );
    assert_eq!(
        refused(f.mark_in(Some(&b), &["k1"], &[], &[])),
        "setup_unknown"
    );
    // no key: the unscoped record, which does not exist here
    assert_eq!(refused(f.mark_in(None, &["k1"], &[], &[])), "setup_unknown");
}

// ---- T-5: plan, history, unread, stale (RG-196-3, 14, 15, 16, 24) ----

fn batch_rows(out: &Value, scope: &str) -> Vec<(String, String, i64, i64, i64, i64, i64)> {
    let u = list(out, "units")
        .iter()
        .find(|u| field(u, "scope") == scope)
        .expect(scope);
    list(u, "batches")
        .iter()
        .map(|b| {
            let e = get(b, "estimate");
            (
                field(b, "ftype").to_string(),
                field(b, "state").to_string(),
                int(b, "bytes"),
                int(b, "unread_bytes"),
                int(b, "files"),
                int(e, "low"),
                int(e, "high"),
            )
        })
        .collect()
}

#[test]
fn the_plan_lists_units_batches_and_estimates_from_the_repository_at_its_path() {
    let (f, _) = gitted("p-plan");
    let out = f
        .call(
            "agents.setup.plan",
            &[("project", "acme"), ("repo", &f.repo)],
        )
        .unwrap();
    conforms_to("agents.setup.plan", &out);
    let scopes: Vec<&str> = list(&out, "units")
        .iter()
        .map(|u| field(u, "scope"))
        .collect();
    assert_eq!(scopes, [".", "crates/x", "docs"]);
    let t = |ft: &str, bytes: i64, files: i64, low: i64, high: i64| {
        (
            ft.to_string(),
            "never".to_string(),
            bytes,
            bytes,
            files,
            low,
            high,
        )
    };
    assert_eq!(batch_rows(&out, "."), [t("docs", 900, 1, 12_225, 16_300)]);
    assert_eq!(
        batch_rows(&out, "crates/x"),
        [
            t("code", 4_000, 1, 13_000, 17_333),
            t("config", 21, 1, 12_005, 16_007)
        ]
    );
    assert_eq!(
        batch_rows(&out, "docs"),
        [
            t("docs", 2_000, 1, 12_500, 16_666),
            t("specs", 1_000, 1, 12_250, 16_333)
        ]
    );
    let total = get(&out, "total_estimate");
    assert_eq!((int(total, "low"), int(total, "high")), (61_980, 82_639));
    assert_eq!(get(&out, "truncated"), &Value::Bool(false));
    let u = &list(&out, "units")[1];
    assert_eq!(
        (field(u, "kind"), get(u, "off")),
        ("code", &Value::Bool(false))
    );
    assert_eq!(field(&list(&out, "units")[2], "kind"), "docs");
}

#[test]
fn the_plan_counts_a_done_batch_unread_only_for_files_changed_since_its_head() {
    let (f, first) = gitted("p-state");
    f.batch("crates/x", "code", "done", &first, vec![]);
    f.batch("docs", "docs", "cut", &first, vec![]);
    let kv = [("project", "acme"), ("repo", f.repo.as_str())];
    let out = f.call("agents.setup.plan", &kv).unwrap();
    let code = &batch_rows(&out, "crates/x")[0];
    assert_eq!((code.1.as_str(), code.2, code.3), ("done", 4_000, 0));
    let cut = &batch_rows(&out, "docs")[0];
    assert_eq!((cut.1.as_str(), cut.3), ("cut", 2_000));
    // done and nothing changed, nothing submitted: not in the total either
    let total = get(&out, "total_estimate");
    assert_eq!(
        (int(total, "low"), int(total, "high")),
        (61_980 - 13_000, 82_639 - 17_333)
    );
    f.track(
        &[(
            "crates/x/src/lib.rs",
            pad("pub fn answer() -> u32 {\n    43\n}\n", 4_000),
        )],
        "ST-2: change",
    );
    let out = f.call("agents.setup.plan", &kv).unwrap();
    let code = &batch_rows(&out, "crates/x")[0];
    assert_eq!((code.1.as_str(), code.3), ("done", 4_000));
    let total = get(&out, "total_estimate");
    assert_eq!((int(total, "low"), int(total, "high")), (61_980, 82_639));
}

/// Names the store of `f` for the handlers that open it by path (`store_path`); held by the
/// test, so that two of them never share the variable in one process.
fn named_store(f: &F) -> std::sync::MutexGuard<'static, ()> {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    // SAFETY: the writers are serialized by `ONE`.
    unsafe { std::env::set_var("ANVIL_STORE", f.dir.join("s.db")) };
    one
}

#[test]
fn the_unread_action_lists_unread_files_largest_first_with_no_ratio() {
    let (f, first) = gitted("p-unread");
    let _named = named_store(&f);
    f.batch("crates/x", "code", "done", &first, vec![]);
    f.batch("docs", "specs", "cut", &first, vec![]);
    f.track(
        &[(
            "crates/x/src/lib.rs",
            pad("pub fn answer() -> u32 {\n    43\n}\n", 4_000),
        )],
        "ST-2: change",
    );
    let out = f
        .call(
            "agents.setup.unread",
            &[("project", "acme"), ("repo", &f.repo)],
        )
        .unwrap();
    conforms_to("agents.setup.unread", &out);
    let rows: Vec<(String, i64, Vec<String>)> = list(&out, "units")
        .iter()
        .map(|u| {
            let files = list(u, "unread").iter().map(|x| match x {
                Value::Str(s) => s.clone(),
                _ => panic!(),
            });
            (
                field(u, "scope").to_string(),
                int(u, "unread_bytes"),
                files.collect(),
            )
        })
        .collect();
    let v = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    assert_eq!(
        rows,
        [
            (".".to_string(), 900, v(&["README.md"])),
            (
                "crates/x".to_string(),
                4_000 + 21,
                v(&["crates/x/src/lib.rs", "crates/x/Cargo.toml"])
            ),
            (
                "docs".to_string(),
                2_000 + 1_000,
                v(&["docs/decisions/d1.md", "docs/contract/c.md"])
            ),
        ]
    );
}

#[test]
fn history_returns_the_hot_files_of_a_scope_with_their_commits() {
    let (f, first) = gitted("p-hist");
    let lib = "crates/x/src/lib.rs";
    let second = f.track(
        &[(lib, pad("pub fn answer() -> u32 {\n    43\n}\n", 4_000))],
        "ST-2: change",
    );
    let third = f.track(
        &[
            (lib, pad("pub fn answer() -> u32 {\n    44\n}\n", 4_000)),
            ("docs/n.md", "n".into()),
        ],
        "ST-3: more",
    );
    let kv = [
        ("project", "acme"),
        ("repo", f.repo.as_str()),
        ("scope", "crates/x"),
    ];
    let out = f.call("agents.setup.history", &kv).unwrap();
    conforms_to("agents.setup.history", &out);
    let rows = list(&out, "rows");
    let files: Vec<&str> = rows.iter().map(|r| field(r, "file")).collect();
    assert_eq!(files, [lib, "crates/x/Cargo.toml"]);
    assert_eq!(int(&rows[0], "commits"), 3);
    assert!(int(&rows[0], "last") > 0);
    let shas: Vec<(&str, &str)> = list(&rows[0], "shas")
        .iter()
        .map(|c| (field(c, "sha"), field(c, "subject")))
        .collect();
    assert_eq!(
        shas,
        [
            (third.as_str(), "ST-3: more"),
            (second.as_str(), "ST-2: change"),
            (first.as_str(), "ST-1: first")
        ]
    );
    // another scope: only its files
    let kv = [
        ("project", "acme"),
        ("repo", f.repo.as_str()),
        ("scope", "docs"),
    ];
    let out = f.call("agents.setup.history", &kv).unwrap();
    let files: Vec<&str> = list(&out, "rows")
        .iter()
        .map(|r| field(r, "file"))
        .collect();
    assert_eq!(
        files,
        ["docs/contract/c.md", "docs/decisions/d1.md", "docs/n.md"]
    );
}

#[test]
fn stale_lists_accepted_decisions_whose_document_changed_or_is_gone_and_whose_node_is_active() {
    let (f, first) = gitted("p-stale");
    let d1 = "docs/decisions/d1.md";
    let blob = sh(&f.repo, &["rev-parse", &format!("{first}:{d1}")]);
    let decision = |id: &str, state: &str, node: &str| {
        let mut it = item(id, &format!("text {id}"), &[d1], state);
        if let Value::Object(o) = &mut it {
            o.insert("kind".into(), text_v("decision"));
            o.insert("node".into(), text_v(node));
            o.insert("doc_blobs".into(), object([(d1, text_v(&blob))]));
        }
        it
    };
    let key = f.batch(
        "docs",
        "docs",
        "done",
        &first,
        vec![
            decision("k1", "applied", "n1"),
            decision("k2", "applied", "n2"),
            decision("k3", "pending", ""),
            decision("k4", "applied", "n4"),
        ],
    );
    // n1 and n4 active, n2 withdrawn, n4 superseded by n5
    let node = |id: &str| {
        Fact::Node(NodeFact {
            id: id.into(),
            class: anvil_memory::kg::tbox::Class::Decision,
            scope: anvil_memory::kg::Scope::project("employer", "acme"),
            statement: format!("statement {id}"),
            polarity: None,
            name: None,
            by: By::Pilot,
        })
    };
    let facts = vec![node("n1"), node("n2"), node("n4"), node("n5")];
    block_on(fact::write(&f.store, 5_000_000, &facts, Author::UiUser))
        .expect("ready")
        .unwrap();
    let ends = vec![
        Fact::Triple(TripleFact {
            s: "n5".into(),
            p: anvil_memory::kg::tbox::Rel::Supersedes,
            o: "n4".into(),
            scope_s: Some(anvil_memory::kg::Scope::project("employer", "acme")),
            scope_o: Some(anvil_memory::kg::Scope::project("employer", "acme")),
            revision: Default::default(),
            by: By::Pilot,
        }),
        Fact::Trace(TraceFact {
            id: "t2".into(),
            node: "n2".into(),
            withdrawn: true,
            by: By::Pilot,
        }),
    ];
    block_on(fact::write(&f.store, 5_000_001, &ends, Author::UiUser))
        .expect("ready")
        .unwrap();
    let _named = named_store(&f);
    let kv = [("project", "acme"), ("repo", f.repo.as_str())];
    let stale = |f: &F| {
        let out = f.call("agents.setup.stale", &kv).unwrap();
        conforms_to("agents.setup.stale", &out);
        list(&out, "items")
            .iter()
            .map(|r| {
                (
                    field(r, "item").to_string(),
                    field(r, "doc").to_string(),
                    field(r, "reason").to_string(),
                )
            })
            .collect::<Vec<_>>()
    };
    assert!(stale(&f).is_empty(), "nothing changed yet");
    f.track(&[(d1, pad("# D1 changed\n", 2_000))], "ST-2: doc changed");
    assert_eq!(
        stale(&f),
        [(format!("{key}/k1"), d1.to_string(), "changed".to_string())]
    );
    f.untrack(d1, "ST-3: doc removed");
    assert_eq!(
        stale(&f),
        [(format!("{key}/k1"), d1.to_string(), "missing".to_string())]
    );
}

#[test]
fn the_new_read_actions_are_open_and_not_on_the_setup_card() {
    for n in [PLAN, HISTORY, UNREAD, STALE] {
        let d = descriptors().into_iter().find(|d| d.name == n).expect(n);
        assert!(!d.pilot_only && !d.mutating, "{n}");
        let card = anvil_agents::card::card_of("setup", "").unwrap();
        assert!(!card.actions.contains(&n), "{n}");
    }
    assert!(
        descriptors()
            .iter()
            .any(|d| d.name == START && !d.mutating || d.pilot_only)
    );
}

// ---- show: one row per record (RG-196-4, AC-13) ----

#[test]
fn show_has_a_row_per_batch_record_with_its_state_usage_and_limits() {
    let (f, _) = gitted("s-rows");
    f.trust(&f.repo, "yes").unwrap();
    let key = f.batch(
        "crates/x",
        "code",
        "done",
        "h1",
        vec![item("k1", "t", &["crates/x/src/lib.rs"], "pending")],
    );
    f.put(
        "setup",
        &key,
        vec![
            (
                "usage",
                encode(&object([
                    ("input", Value::Int(12_345)),
                    ("output", Value::Int(678)),
                ])),
            ),
            (
                "limits",
                encode(&object([
                    ("judge", Value::List(vec![text_v("no tests seen")])),
                    ("context", Value::List(vec![])),
                    ("should_have", Value::List(vec![text_v("a symbol map")])),
                ])),
            ),
        ],
    );
    let r = f.row_of(&key);
    for (k, v) in [
        ("scope", "crates/x"),
        ("ftype", "code"),
        ("state", "done"),
        ("repo", f.repo.as_str()),
        ("repo_key", f.key().as_str()),
        ("name", "r"),
    ] {
        assert_eq!(field(&r, k), v, "{k}");
    }
    assert_eq!(get(&r, "trusted"), &Value::Bool(true));
    assert_eq!(int(&r, "pending"), 1);
    let usage = get(&r, "usage");
    assert_eq!((int(usage, "input"), int(usage, "output")), (12_345, 678));
    let limits = get(&r, "limits");
    assert_eq!(list(limits, "judge"), [text_v("no tests seen")]);
    assert_eq!(list(limits, "should_have"), [text_v("a symbol map")]);
    // the unscoped row of the same repository stays, with no scope
    let unscoped = f.row_of(&f.key());
    assert_eq!(
        (field(&unscoped, "scope"), field(&unscoped, "state")),
        ("", "none")
    );
}
