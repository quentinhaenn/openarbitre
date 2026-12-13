//! `agents.inbox.triage` on the simulated launcher (ST-94 RG-94-7, RG-94-8; DA B-1, B-7, B-8).

use std::path::PathBuf;

use anvil_agents::launcher::SimLauncher;
use anvil_core::{Author, LocalBoxFuture, Module, ModuleStore, SimClock, SimForge, SimRepo};

use super::*;
use crate::store::block_on;

const TRIAGE: &str = "agents.inbox.triage";

struct F {
    dir: PathBuf,
    store: anvil_sqlite::SqliteStore,
    clock: SimClock,
    sim: SimLauncher,
    agents: Agents<SimRepo>,
    /// Canonical path of the scratch repository.
    repo: String,
}

fn fixture(tag: &str) -> F {
    let dir = std::env::temp_dir().join(format!("anvil-triage-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("repo")).unwrap();
    let path = std::fs::canonicalize(dir.join("repo")).unwrap();
    let path = path.to_str().unwrap().to_string();
    let repo = SimRepo::default();
    repo.add(&path, "main", "h1");
    let sim = SimLauncher::new();
    let store = crate::store::open(&dir.join("s.db")).expect("store");
    super::super::chantier::tests::accept_cards(&store, &["p", "unassigned"]);
    F {
        repo: path,
        store,
        agents: Agents::new(repo, SimForge::default())
            .with_data(dir.clone())
            .with_launcher(sim.clone()),
        clock: SimClock::new(1_000_000),
        dir,
        sim,
    }
}

impl F {
    fn ctx(&self) -> Context<'_, anvil_sqlite::SqliteStore> {
        self.clock.advance(1);
        Context {
            projects: super::super::chantier::tests::one_world(vec![self.repo.clone()]),
            author: Author::UiUser,
            clock: &self.clock,
            store: ModuleStore::new(&self.store, "agents", Author::UiUser, &self.clock),
            ai: None,
            principal: anvil_core::Principal::Pilot,
        }
    }

    fn call(&self, name: &str, kv: &[(&str, &str)]) -> Result<Value, ActionError> {
        let input = object(kv.iter().map(|(k, v)| (*k, Value::Str((*v).into()))));
        let ctx = self.ctx();
        let run: LocalBoxFuture<'_, _> = self.agents.execute(name, input, &ctx);
        block_on(run).expect("ready")
    }

    fn triage(&self) -> Result<Value, ActionError> {
        self.call(TRIAGE, &[("repo", self.repo.as_str())])
    }

    fn field(&self, id: &str, k: &str) -> String {
        let st = block_on(self.ctx().store.state("session", id)).expect("ready");
        st.expect("loads")
            .and_then(|s| s.text(k))
            .unwrap_or_default()
    }

    fn settings_of(&self, spec: usize) -> serde_json::Value {
        let spec = &self.sim.launched()[spec];
        let text = std::fs::read_to_string(&spec.settings_file).unwrap();
        serde_json::from_str(&text).unwrap()
    }
}

impl Drop for F {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn refused<T: std::fmt::Debug>(r: Result<T, ActionError>) -> String {
    r.expect_err("a refusal").id().to_string()
}

#[test]
fn the_action_is_pilot_only_and_mutating() {
    let d = descriptors();
    let d = d.iter().find(|d| d.name == TRIAGE).unwrap();
    assert!(d.pilot_only && d.mutating);
}

#[test]
fn a_start_launches_one_confined_triager_with_no_built_in_tool() {
    let f = fixture("start");
    let out = f.triage().unwrap();
    let (session, chantier) = (
        input_text(&out, "session").unwrap().to_string(),
        input_text(&out, "chantier").unwrap().to_string(),
    );
    assert_eq!(chantier, anvil_agents::triage::chantier_of(&f.repo));
    let spec = &f.sim.launched()[0];
    assert_eq!(spec.tools.as_deref(), Some(""));
    let card = anvil_agents::card::card_of("inbox-triager", "").unwrap();
    assert_eq!(
        spec.prompt.as_deref().unwrap(),
        anvil_agents::card::launch_prompt(card, &anvil_agents::triage::prompt(&f.repo))
    );
    let settings = f.settings_of(0);
    let want =
        anvil_agents::card::allow_rules(anvil_agents::card::card_of("inbox-triager", "").unwrap());
    assert_eq!(settings["permissions"], serde_json::json!({"allow": want}));
    assert_eq!(f.field(&session, "role"), "inbox-triager");
    assert_eq!(f.field(&session, "repo"), f.repo);
    // not an orchestrator (B-1): no `orchestrates`, absent from the orchestrator list
    assert_eq!(f.field(&session, "orchestrates"), "");
    let listed = f.call("agents.orchestrator.list", &[]).unwrap();
    assert!(!format!("{listed:?}").contains(&session), "{listed:?}");
    // no work item of the cycle is created
    let chantiers = block_on(f.ctx().store.records("chantier"))
        .expect("ready")
        .expect("loads");
    assert!(chantiers.is_empty());
}

#[test]
fn a_second_start_while_one_lives_is_launch_exists_and_a_stopped_one_frees_the_place() {
    let f = fixture("exists");
    let first = input_text(&f.triage().unwrap(), "session")
        .unwrap()
        .to_string();
    assert_eq!(refused(f.triage()), "launch_exists");
    assert_eq!(f.sim.launched().len(), 1);
    f.call("agents.session.stop", &[("id", first.as_str())])
        .unwrap();
    f.triage().unwrap();
    assert_eq!(f.sim.launched().len(), 2);
}

#[test]
fn a_hand_launch_of_the_role_or_on_the_reserved_work_item_is_refused() {
    let f = fixture("hand");
    let role = [
        ("chantier", "plain"),
        ("repo", f.repo.as_str()),
        ("role", "inbox-triager"),
    ];
    assert_eq!(
        refused(f.call("agents.session.launch", &role)),
        "triage_forbidden"
    );
    let item = [
        ("chantier", "triage-abc"),
        ("repo", f.repo.as_str()),
        ("role", "x"),
    ];
    assert_eq!(
        refused(f.call("agents.session.launch", &item)),
        "chantier_invalid"
    );
    assert!(f.sim.launched().is_empty());
}

#[test]
fn an_undeclared_role_is_routed_and_a_declared_one_wins() {
    let f = fixture("model");
    let first = input_text(&f.triage().unwrap(), "session")
        .unwrap()
        .to_string();
    assert_eq!(f.sim.launched()[0].model.as_deref(), Some("haiku"));
    let kv = [("role", "inbox-triager"), ("model", "sonnet")];
    f.call("agents.role.set", &kv).unwrap();
    f.call("agents.session.stop", &[("id", first.as_str())])
        .unwrap();
    f.triage().unwrap();
    assert_eq!(f.sim.launched()[1].model.as_deref(), Some("sonnet"));
}

#[test]
fn the_settings_of_a_plain_and_a_setup_session_are_unchanged() {
    let f = fixture("settings");
    let plain = [
        ("chantier", "plain"),
        ("repo", f.repo.as_str()),
        ("role", "story-writer"),
    ];
    f.call("agents.session.launch", &plain).unwrap();
    let trust = [
        ("project", "acme"),
        ("repo", f.repo.as_str()),
        ("trusted", "yes"),
    ];
    f.call("agents.trust.set", &trust).unwrap();
    // RG-196-13: the dispatch joins the registry names; the repository is declared as `r`
    let mut input = object([
        ("project", Value::Str("acme".into())),
        ("repo", Value::Str(f.repo.clone())),
    ]);
    if let Value::Object(o) = &mut input {
        o.insert(
            "declared".into(),
            Value::List(vec![Value::Str(f.repo.clone())]),
        );
        o.insert("names".into(), Value::List(vec![Value::Str("r".into())]));
    }
    let ctx = f.ctx();
    let run: LocalBoxFuture<'_, _> = f.agents.execute("agents.setup.start", input, &ctx);
    block_on(run).expect("ready").unwrap();
    f.triage().unwrap();
    let (plain, setup, triage) = (f.settings_of(0), f.settings_of(1), f.settings_of(2));
    // every launch writes its card's rules (RG-192-3)
    let sw = anvil_agents::card::card_of("story-writer", "").unwrap();
    assert_eq!(
        plain["permissions"]["allow"],
        serde_json::json!(anvil_agents::card::allow_rules(sw))
    );
    assert_eq!(
        setup["permissions"]["allow"],
        serde_json::json!([
            "mcp__anvil__anvil_kg_search",
            "mcp__anvil__anvil_kg_read",
            "mcp__anvil__anvil_project_list",
            "mcp__anvil__agents_setup_submit",
            "mcp__anvil__agents_setup_show",
        ])
    );
    assert_eq!(
        triage["permissions"]["allow"],
        serde_json::json!([
            "mcp__anvil__agents_epic_list",
            "mcp__anvil__agents_progress_list",
            "mcp__anvil__inbox_list",
            "mcp__anvil__inbox_propose"
        ])
    );
    let keys = |v: &serde_json::Value| -> Vec<String> {
        v.as_object()
            .unwrap()
            .keys()
            .filter(|k| *k != "permissions")
            .cloned()
            .collect()
    };
    assert_eq!(keys(&plain), keys(&setup));
    assert_eq!(keys(&plain), keys(&triage));
    let specs = f.sim.launched();
    assert_eq!(specs[0].tools, None);
    assert_eq!(specs[1].tools.as_deref(), Some("Read,Grep,Glob"));
}

#[test]
fn the_triager_launches_tier_one() {
    let f = fixture("tier-one");
    let out = f.triage().unwrap();
    let id = input_text(&out, "session").unwrap().to_string();
    let spec = f.sim.launched().pop().unwrap();
    assert_eq!(
        (spec.model.as_deref(), spec.effort.as_deref()),
        (Some("haiku"), Some("medium"))
    );
    assert_eq!(f.field(&id, "model_source"), "router");
    assert_eq!(f.field(&id, "tier"), "1");
}

// ST-165 T-2 red tests: `agents.session.launch` refuses a story whose `after` stories are not done.

impl F {
    /// Epic `e` of stories `S-1`, `S-2`, `S-3` with `S-2` after `S-1` and `S-3` after `S-1`, `S-2`.
    fn epic_with_deps(&self, done: &[&str]) {
        let input = object([
            ("name", Value::Str("e".into())),
            ("title", Value::Str("E".into())),
            ("milestone", Value::Str("m".into())),
            ("repo", Value::Str(self.repo.clone())),
            (
                "story",
                Value::List(
                    ["S-1=a", "S-2=b", "S-3=c"]
                        .map(|x| Value::Str(x.into()))
                        .to_vec(),
                ),
            ),
            (
                "after",
                Value::List(
                    ["S-2=S-1", "S-3=S-1,S-2"]
                        .map(|x| Value::Str(x.into()))
                        .to_vec(),
                ),
            ),
        ]);
        let ctx = self.ctx();
        block_on(self.agents.execute("agents.epic.open", input, &ctx))
            .expect("ready")
            .unwrap();
        for id in ["S-1", "S-2", "S-3"] {
            let d = PathBuf::from(&self.repo).join(".ctdd/stories").join(id);
            std::fs::create_dir_all(&d).unwrap();
            let state = if done.contains(&id) {
                r#"{"phases":{"1_code":{"status":"done"}}}"#
            } else {
                r#"{"current_phase":"1_code","phases":{"1_code":{"status":"pending"}}}"#
            };
            std::fs::write(d.join("state.json"), state).unwrap();
            std::fs::write(d.join("zones.toml"), "Std = [\"a\"]\n").unwrap();
        }
    }

    fn launch_story(&self, chantier: &str) -> Result<Value, ActionError> {
        let kv = [
            ("chantier", chantier),
            ("repo", self.repo.as_str()),
            ("role", "story-writer"),
        ];
        self.call("agents.session.launch", &kv)
    }
}

#[test]
fn a_story_with_a_story_left_before_it_is_refused_story_blocked_naming_it() {
    let f = fixture("blocked");
    f.epic_with_deps(&[]);
    let e = f.launch_story("s-3").expect_err("blocked");
    assert_eq!(e.id(), "story_blocked");
    let m = e.message();
    assert!(m.contains("S-1") && m.contains("S-2"), "{m}");
    assert!(f.sim.launched().is_empty());
}

#[test]
fn only_the_stories_still_open_are_named() {
    let f = fixture("blocked-some");
    f.epic_with_deps(&["S-1"]);
    let e = f.launch_story("s-3").expect_err("blocked");
    assert_eq!(e.id(), "story_blocked");
    assert!(!e.message().contains("S-1"), "{}", e.message());
    assert!(e.message().contains("S-2"), "{}", e.message());
}

#[test]
fn a_story_whose_before_stories_are_done_or_with_none_declared_launches() {
    let f = fixture("unblocked");
    f.epic_with_deps(&["S-1", "S-2"]);
    f.launch_story("s-3").unwrap();
    f.launch_story("s-1").unwrap();
    assert_eq!(f.sim.launched().len(), 2);
}
