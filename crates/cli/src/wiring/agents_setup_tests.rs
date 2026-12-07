//! Trust, start, setup branch and resume refusal on the simulated launcher (ST-78 RG-78-1 to
//! RG-78-3; PR 1). The confinement itself is measured by `crates/cli/tests/agents_setup_live.rs`.

use std::path::PathBuf;

use arbitre_agents::launcher::{Mode, SimLauncher};
use arbitre_core::{
    Author, LocalBoxFuture, Module, ModuleStore, Repo, SimClock, SimForge, SimRepo,
};

use super::*;
use crate::store::block_on;

struct F {
    dir: PathBuf,
    /// Canonical path of the scratch repository.
    repo: String,
    store: arbitre_sqlite::SqliteStore,
    clock: SimClock,
    sim: SimLauncher,
    agents: Agents<SimRepo>,
}

fn fixture(tag: &str) -> F {
    let dir = std::env::temp_dir().join(format!("arbitre-setup-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("repo/sub")).unwrap();
    let repo = std::fs::canonicalize(dir.join("repo")).unwrap();
    let repo = repo.to_str().unwrap().to_string();
    let sim = SimLauncher::new();
    let sim_repo = SimRepo::default();
    sim_repo.add(&repo, "main", "h1");
    F {
        store: crate::store::open(&dir.join("s.db")).expect("store"),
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
    fn ctx(&self) -> Context<'_, arbitre_sqlite::SqliteStore> {
        self.clock.advance(1);
        Context {
            author: Author::UiUser,
            clock: &self.clock,
            store: ModuleStore::new(&self.store, "agents", Author::UiUser, &self.clock),
            ai: None,
            caller: None,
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
            .filter(|(_, st)| st.status == arbitre_core::Status::Present)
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
        arbitre_agents::setup::key("acme", &self.repo)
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
    for d in descriptors() {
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
        .fail_next("worktree_remove", arbitre_core::PortError::NotFound);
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
