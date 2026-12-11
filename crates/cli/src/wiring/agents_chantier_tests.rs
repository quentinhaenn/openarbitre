//! Store-level tests of the work item actions and gates (ST-39 T-5, T-6; matrix rows of US-1 to
//! US-3). Sessions are planted (their token cannot be presented in-process); the launch and the
//! hand-over of a real session are in `crates/cli/tests/agents_chantier.rs`.

use std::path::PathBuf;
use std::rc::Rc;

use arbitre_agents::adapters::docker::SimDocker;
use arbitre_agents::chantier::{Chantier, End, Spec, State as P, builtin_full, encode_specs};
use arbitre_agents::exec::Executing;
use arbitre_agents::launcher::{Capability, Mode, SimLauncher};
use arbitre_core::{
    Author, LocalBoxFuture, Module, ModuleStore, Problem, RecordId, SimClock, SimForge, SimRepo,
    check_pilot,
};

use super::*;
use crate::store::block_on;
use arbitre_core::Repo as _;

/// The forge a test keeps a handle on (the module owns a box).
pub(crate) struct Shared(pub Rc<SimForge>);

impl arbitre_core::Forge for Shared {
    fn read<'a>(
        &'a self,
        kind: arbitre_core::ForgeKind,
        locator: &'a str,
    ) -> LocalBoxFuture<'a, Result<arbitre_core::ForgeObject, arbitre_core::PortError>> {
        self.0.read(kind, locator)
    }
}

pub(crate) struct Fx {
    pub dir: PathBuf,
    pub store: arbitre_sqlite::SqliteStore,
    pub clock: SimClock,
    pub agents: Agents<SimRepo>,
    pub forge: Rc<SimForge>,
    pub docker: SimDocker,
    pub sim: SimLauncher,
    /// The registry the calls see (ST-134); empty until a test sets it.
    pub projects: Vec<arbitre_core::ProjectRef>,
    /// Repositories the calls named: owned by project `p` while `projects` is empty.
    pub seen: std::cell::RefCell<std::collections::BTreeSet<String>>,
}

/// A registry of one project `p` owning `repos` (leaked: a test's context borrows it).
pub(crate) fn one_world(repos: Vec<String>) -> &'static [arbitre_core::ProjectRef] {
    one_named("p", repos)
}

/// `one_world` under the name `name`.
pub(crate) fn one_named(name: &str, repos: Vec<String>) -> &'static [arbitre_core::ProjectRef] {
    let p = arbitre_core::ProjectRef {
        name: name.into(),
        repos,
    };
    Box::leak(vec![p].into_boxed_slice())
}

/// Every `repo` text of an input, a text or a list.
fn repos_of(v: &Value, out: &mut std::collections::BTreeSet<String>) {
    let Value::Object(o) = v else { return };
    match o.get("repo") {
        Some(Value::Str(s)) => drop(out.insert(s.clone())),
        Some(Value::List(l)) => {
            for x in l {
                if let Value::Str(s) = x {
                    out.insert(s.clone());
                }
            }
        }
        _ => {}
    }
}

/// The six-phase cycle these tests were written on (ST-39).
pub(crate) fn legacy_specs() -> Vec<Spec> {
    vec![
        Spec::new("story", &["story-writer"], true),
        Spec::new("specs", &["specificateur", "architecte"], true),
        Spec::new("plan", &["planner"], true),
        Spec::new("da", &["devil-advocate"], true),
        Spec::new("code", &["skeleton", "codeur"], true),
        Spec::new("review", &["reviewer"], true),
    ]
}

pub(crate) fn fx(tag: &str) -> Fx {
    let f = fx_builtin(tag);
    f.put_field("cycle", "default", "phases", &encode_specs(&legacy_specs()));
    f
}

/// A fixture with no stored cycle: new work items get the built-in one.
pub(crate) fn fx_builtin(tag: &str) -> Fx {
    let dir = std::env::temp_dir().join(format!("arbitre-chantier-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store = crate::store::open(&dir.join("s.db")).expect("store");
    let forge = Rc::new(SimForge::default());
    let docker = SimDocker::default();
    // the capabilities of the real tool
    let sim = SimLauncher::new()
        .without(Capability::UsageReport)
        .without(Capability::FreshReport);
    let agents = Agents::new(SimRepo::default(), Shared(forge.clone()))
        .with_docker(docker.clone())
        .with_launcher(sim.clone())
        .with_data(dir.clone());
    Fx {
        dir,
        store,
        clock: SimClock::new(1_000),
        agents,
        forge,
        docker,
        sim,
        projects: Vec::new(),
        seen: std::cell::RefCell::new(["/r".to_string()].into()),
    }
}

pub(crate) fn val(kv: &[(&str, &str)], lists: &[(&str, &[&str])]) -> Value {
    let strs = kv.iter().map(|(k, v)| (*k, Value::Str((*v).into())));
    let lists = lists.iter().map(|(k, v)| {
        let items = v.iter().map(|x| Value::Str((*x).into())).collect();
        (*k, Value::List(items))
    });
    object(strs.chain(lists))
}

pub(crate) fn txt(v: &Value, k: &str) -> String {
    input_text(v, k).unwrap_or_default().to_string()
}

pub(crate) fn refused<T: std::fmt::Debug>(r: Result<T, ActionError>) -> String {
    r.expect_err("a refusal").id().to_string()
}

impl Fx {
    pub fn ctx(&self, caller: Option<&str>) -> Context<'_, arbitre_sqlite::SqliteStore> {
        self.clock.advance(1);
        let author = Author::UiUser;
        let projects = if self.projects.is_empty() {
            one_world(self.seen.borrow().iter().cloned().collect())
        } else {
            &self.projects
        };
        Context {
            projects,
            author,
            clock: &self.clock,
            store: ModuleStore::new(&self.store, "agents", author, &self.clock),
            ai: None,
            principal: match caller {
                Some(c) => arbitre_core::Principal::Agent {
                    session: Some(c.into()),
                },
                None => arbitre_core::Principal::Pilot,
            },
        }
    }

    pub fn run_as(
        &self,
        caller: Option<&str>,
        name: &str,
        args: Value,
    ) -> Result<Value, ActionError> {
        repos_of(&args, &mut self.seen.borrow_mut());
        let ctx = self.ctx(caller);
        let run: LocalBoxFuture<'_, _> = self.agents.execute(name, args, &ctx);
        block_on(run).expect("ready")
    }

    pub fn run(
        &self,
        name: &str,
        kv: &[(&str, &str)],
        lists: &[(&str, &[&str])],
    ) -> Result<Value, ActionError> {
        self.run_as(None, name, val(kv, lists))
    }

    /// The first launch of `c` in `role`: the gate, then the writes it returns.
    pub fn open(&self, c: &str, role: &str) -> Result<(), ActionError> {
        let ctx = self.ctx(None);
        let w = block_on(self.agents.launch_gate(&ctx, c, "/r", role))
            .expect("ready")?
            .writes;
        block_on(ctx.store.apply(&w))
            .expect("ready")
            .expect("applied");
        Ok(())
    }

    pub fn get(&self, c: &str) -> Chantier {
        self.stored(c).rec
    }

    /// The key of `id`: its record under project `p` when one exists, else the bare name.
    pub fn at(&self, cat: &str, id: &str) -> String {
        let k = arbitre_agents::key::scoped("p", id);
        let view = ModuleStore::new(&self.store, "agents", Author::UiUser, &self.clock);
        let scoped = block_on(view.state(cat, &k)).ok().and_then(|r| r.ok());
        match scoped {
            Some(Some(st)) if st.status == arbitre_core::Status::Present => k,
            _ => id.to_string(),
        }
    }

    pub fn stored(&self, c: &str) -> Stored {
        let ctx = self.ctx(None);
        let st = block_on(load(&ctx.store, &self.at("chantier", c)))
            .expect("ready")
            .expect("loads");
        st.expect("a record")
    }

    /// Writes `rec` as the state of `c` (a state reached by the pilot's earlier work).
    pub fn put(&self, c: &str, rec: &Chantier) {
        let ctx = self.ctx(None);
        let k = self.at("chantier", c);
        let extra = if k == c {
            vec![]
        } else {
            vec![("project", "p".into())]
        };
        let w = writes(&k, rec, extra);
        block_on(ctx.store.apply(&w))
            .expect("ready")
            .expect("applied");
    }

    /// `c` with its first `n` phases validated.
    pub fn up_to(&self, c: &str, n: usize) -> Chantier {
        self.open(c, "story-writer").unwrap();
        let mut rec = self.get(c);
        for _ in 0..n {
            let role = rec.phases[rec.current().unwrap()].roles[0].clone();
            let sub = rec.submit(&role, "s", 1).unwrap().next;
            rec = sub.decide("validate", 1).unwrap().next;
        }
        self.put(c, &rec);
        rec
    }

    pub fn field(&self, cat: &str, id: &str, k: &str) -> String {
        let view = ModuleStore::new(&self.store, "agents", Author::UiUser, &self.clock);
        let st = block_on(view.state(cat, &self.at(cat, id)))
            .unwrap()
            .unwrap();
        st.and_then(|s| s.text(k)).unwrap_or_default()
    }

    pub fn put_field(&self, cat: &str, id: &str, k: &str, v: &str) {
        let ctx = self.ctx(None);
        if k == "repo" {
            self.seen.borrow_mut().insert(v.into());
        }
        let w = record(cat, &self.at(cat, id), vec![(k, v.into())]);
        block_on(ctx.store.apply(&w)).unwrap().unwrap();
    }

    pub fn items(&self) -> Vec<Item> {
        let ctx = self.ctx(None);
        block_on(ctx.store.items()).unwrap().unwrap().0
    }

    pub fn item_status(&self, id: &str) -> Option<StoredStatus> {
        self.items()
            .into_iter()
            .find(|i| i.id == id)
            .map(|i| i.stored)
    }

    /// The copy directory of session `s` of `c` in this one-project world.
    pub fn wt(&self, c: &str, s: &str) -> PathBuf {
        let data = self.dir.to_string_lossy();
        PathBuf::from(arbitre_agents::session::scoped_copy_path(&data, "p", c, s))
    }

    /// The repository of work item `c` (`/r` before it has a record).
    pub fn repo_of(&self, c: &str) -> String {
        let r = self.field("chantier", c, "repo");
        if r.is_empty() { "/r".into() } else { r }
    }

    /// A session record of `c` (planted: its token cannot be presented in-process).
    pub fn session(&self, id: &str, c: &str, role: &str) {
        let fields = vec![
            ("chantier", c.into()),
            ("repo", self.repo_of(c)),
            ("role", role.into()),
            ("state", "active".into()),
        ];
        let ctx = self.ctx(None);
        block_on(ctx.store.apply(&record("session", id, fields)))
            .unwrap()
            .unwrap();
    }

    /// Writes a hand-over as the action does, returns the id of its decision item.
    pub fn hand_over(&self, c: &str, role: &str) -> String {
        let step = self.get(c).submit(role, "s-1", 5).unwrap();
        let ctx = self.ctx(None);
        let st = self.stored(c);
        block_on(self.agents.write_step(&ctx, c, &self.dir, &st, &step))
            .unwrap()
            .unwrap();
        step.open.unwrap().item_id(&st.key)
    }
}

#[test]
fn the_first_launch_creates_the_list_from_the_builtin_cycle_row_1() {
    let f = fx_builtin("create");
    f.open("c", "story-writer").unwrap();
    let shown = f.run(SHOW, &[("chantier", "c")], &[]).unwrap();
    assert_eq!(txt(&shown, "cycle"), "enforced");
    assert_eq!(txt(&shown, "source"), "builtin");
    assert_eq!(txt(&shown, "current"), "sheet");
    let Value::Object(o) = &shown else { panic!() };
    let Some(Value::List(phases)) = o.get("phases") else {
        panic!()
    };
    assert_eq!(phases.len(), 5);
    let Some(Value::List(h)) = o.get("history") else {
        panic!()
    };
    assert_eq!(h.len(), 1);
    assert_eq!(f.stored("c").repo, "/r");
}

#[test]
fn the_launch_gate_rows_2_3_4_25() {
    let f = fx("gate");
    assert_eq!(refused(f.open("new", "codeur")), "phase_role_refused");
    // a refused first launch leaves no record at all (row 71, first half)
    let shown = f.run(SHOW, &[("chantier", "new")], &[]).unwrap();
    assert_eq!(txt(&shown, "cycle"), "no cycle");
    f.up_to("c", 2);
    assert_eq!(refused(f.open("c", "codeur")), "phase_role_refused");
    assert_eq!(f.open("c", "planner"), Ok(()));
    f.up_to("done", 6);
    assert_eq!(refused(f.open("done", "reviewer")), "phase_role_refused");
}

#[test]
fn a_changed_file_in_a_copy_changes_nothing_row_5() {
    let f = fx("file");
    f.open("c", "story-writer").unwrap();
    let before = f.get("c");
    let copy = f.dir.join("worktrees/c/s-1");
    std::fs::create_dir_all(&copy).unwrap();
    std::fs::write(copy.join("cycle.json"), r#"[{"name":"code"}]"#).unwrap();
    assert_eq!(f.get("c"), before);
    assert_eq!(refused(f.open("c", "codeur")), "phase_role_refused");
}

#[test]
fn the_repository_cycle_beats_the_default_which_beats_the_builtin_row_6() {
    let f = fx("cycles");
    let dflt = f
        .run(CYCLE_SET, &[], &[("phase", &["a=r1", "b=r2:auto"])])
        .unwrap();
    assert_eq!(txt(&dflt, "scope"), "default");
    f.open("d", "r1").unwrap();
    assert_eq!(f.stored("d").source, "default");
    assert!(!f.get("d").phases[1].pilot);
    let one: &[&str] = &["only=story-writer"];
    f.run(CYCLE_SET, &[("repo", "/r")], &[("phase", one)])
        .unwrap();
    f.open("e", "story-writer").unwrap();
    assert_eq!(f.stored("e").source, "repo");
    assert_eq!(f.get("e").phases.len(), 1);
    // existing work items are untouched by a later cycle-set
    assert_eq!(f.get("d").phases.len(), 2);
}

#[test]
fn a_corrupt_stored_cycle_gives_the_builtin_and_a_problem_row_7() {
    let f = fx("corrupt");
    f.put_field("cycle", "default", "phases", "[{\"name\":\"X\"}]");
    f.open("c", "story-writer").unwrap();
    assert_eq!(f.stored("c").source, "builtin");
    let records = vec![("cycle".to_string(), "default".to_string())];
    let view = ModuleStore::new(&f.store, "agents", Author::UiUser, &f.clock);
    let run: LocalBoxFuture<'_, _> =
        Module::<arbitre_sqlite::SqliteStore>::revalidate(&f.agents, &records, &view);
    let problems: Vec<Problem> = block_on(run).unwrap().unwrap();
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].id, "phase_cycle_invalid");
    let at = RecordId {
        module: "agents".into(),
        category: "cycle".into(),
        id: "default".into(),
    };
    assert_eq!(problems[0].record, at);
}

#[test]
fn a_malformed_cycle_is_refused_with_the_field_and_nothing_is_stored_row_8() {
    let f = fx_builtin("malformed");
    let many: Vec<String> = (0..13).map(|i| format!("p{i}=r")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let cases: [(&[&str], &str); 4] = [
        (&many, "phases"),
        (&["a=r", "a=r"], "phases[1].name"),
        (&["a="], "phases[0].roles"),
        (&["nonsense"], "phase[0]"),
    ];
    for (phases, field) in cases {
        let e = f.run(CYCLE_SET, &[], &[("phase", phases)]).unwrap_err();
        assert_eq!(e.id(), "phase_invalid", "{phases:?}");
        assert!(e.message().contains(field), "{} / {field}", e.message());
    }
    assert_eq!(f.field("cycle", "default", "phases"), "");
}

#[test]
fn resume_closes_the_item_and_answering_twice_writes_nothing_rows_14_16() {
    let f = fx("decide");
    f.up_to("c", 2);
    let item = f.hand_over("c", "planner");
    assert_eq!(f.item_status(&item), Some(StoredStatus::Active));
    let the_item = f.items().into_iter().find(|i| i.id == item).unwrap();
    let keys: Vec<&str> = the_item.options.iter().map(|o| o.0.as_str()).collect();
    assert_eq!(keys, ["validate", "resume", "back-story", "back-specs"]);
    assert_eq!(f.stored("c").decision, item);
    f.run(DECIDE, &[("chantier", "c"), ("option", "resume")], &[])
        .unwrap();
    assert_eq!(f.item_status(&item), Some(StoredStatus::Done));
    assert_eq!(f.get("c").phases[2].state, P::InProgress);
    assert_eq!(f.stored("c").decision, "");
    let before = f.field(CAT, "c", "history");
    let again = f.run(DECIDE, &[("chantier", "c"), ("option", "validate")], &[]);
    assert_eq!(refused(again), "phase_transition_refused");
    assert_eq!(f.field(CAT, "c", "history"), before);
}

#[test]
fn validate_opens_the_next_phase_and_back_reopens_rows_13_15() {
    let f = fx("decide2");
    f.up_to("c", 2);
    f.hand_over("c", "planner");
    f.run(DECIDE, &[("chantier", "c"), ("option", "validate")], &[])
        .unwrap();
    assert_eq!(f.get("c").current(), Some(3));
    f.hand_over("c", "devil-advocate");
    let back = f
        .run(DECIDE, &[("chantier", "c"), ("option", "back-specs")], &[])
        .unwrap();
    assert_eq!(txt(&back, "current"), "specs");
    let rec = f.get("c");
    let states: Vec<&str> = rec.phases.iter().map(|p| p.state.as_str()).collect();
    let want = [
        "validated",
        "in_progress",
        "closed",
        "closed",
        "closed",
        "closed",
    ];
    assert_eq!(states, want);
    assert_eq!(rec.history.last().unwrap().kind, "reopened");
}

#[test]
fn the_pilot_actions_are_pilot_only_and_absent_from_sessions_row_17() {
    let f = fx("pilot-only");
    let all = Module::<arbitre_sqlite::SqliteStore>::actions(&f.agents);
    for n in [DECIDE, REOPEN, AMEND, CYCLE_SET] {
        let a = all.iter().find(|a| a.name == n).expect(n);
        assert!(a.pilot_only && a.mutating, "{n}");
        assert_eq!(
            check_pilot(a, Author::CliUser).unwrap_err().id(),
            "pilot_only"
        );
        assert!(check_pilot(a, Author::UiUser).is_ok());
    }
    for n in [SHOW, LIST, SUBMIT, REVIEW] {
        let a = all.iter().find(|a| a.name == n).expect(n);
        assert!(!a.pilot_only, "{n}");
    }
}

#[test]
fn amend_replaces_the_unvalidated_suffix_and_supersedes_the_item_rows_18_to_22() {
    let f = fx("amend");
    f.up_to("c", 3);
    let item = f.hand_over("c", "devil-advocate");
    let phases: &[&str] = &["code=codeur", "review=reviewer"];
    let ok = f
        .run(AMEND, &[("chantier", "c")], &[("phase", phases)])
        .unwrap();
    assert_eq!(txt(&ok, "current"), "code");
    let rec = f.get("c");
    let names: Vec<String> = rec
        .phases
        .iter()
        .map(|p| format!("{}:{}", p.name, p.state.as_str()))
        .collect();
    let want = [
        "story:validated",
        "specs:validated",
        "plan:validated",
        "code:in_progress",
        "review:closed",
    ];
    assert_eq!(names, want);
    assert_eq!(f.item_status(&item), Some(StoredStatus::Done));
    let late = f.run(DECIDE, &[("chantier", "c"), ("option", "validate")], &[]);
    assert_eq!(refused(late), "phase_transition_refused");
    // 19: nothing validated, empty list
    let g = fx("amend2");
    g.up_to("d", 0);
    let empty = g.run(AMEND, &[("chantier", "d")], &[("phase", &[])]);
    assert_eq!(refused(empty), "phase_invalid");
    // 21: a name already validated
    let clash = f.run(AMEND, &[("chantier", "c")], &[("phase", &["specs=x"])]);
    assert_eq!(refused(clash), "phase_invalid");
}

#[test]
fn a_transition_after_the_end_is_refused_and_writes_nothing_row_72() {
    let f = fx("final");
    let rec = f.up_to("c", 6).finish(End::Ended, "pilot", 9);
    f.put("c", &rec);
    let before = f.field(CAT, "c", "history");
    let cases = [
        (REOPEN, vec![("chantier", "c"), ("phase", "review")]),
        (DECIDE, vec![("chantier", "c"), ("option", "validate")]),
        (REVIEW, vec![("chantier", "c"), ("locator", "o/r#1")]),
    ];
    for (name, kv) in cases {
        assert_eq!(refused(f.run(name, &kv, &[])), "chantier_ended", "{name}");
    }
    let amend = f.run(AMEND, &[("chantier", "c")], &[("phase", &["x=r"])]);
    assert_eq!(refused(amend), "chantier_ended");
    assert_eq!(refused(f.open("c", "reviewer")), "chantier_ended");
    assert_eq!(f.field(CAT, "c", "history"), before);
}

#[test]
fn an_unknown_work_item_is_refused_by_transitions_and_shown_without_cycle() {
    let f = fx("unknown");
    let r = f.run(REOPEN, &[("chantier", "ghost"), ("phase", "plan")], &[]);
    assert_eq!(refused(r), "chantier_unknown");
    let shown = f.run(SHOW, &[("chantier", "ghost")], &[]).unwrap();
    assert_eq!(txt(&shown, "cycle"), "no cycle");
}

#[test]
fn the_review_is_set_by_the_pilot_and_a_locator_is_checked() {
    let f = fx("review");
    f.open("c", "story-writer").unwrap();
    f.run(REVIEW, &[("chantier", "c"), ("locator", "acme/app#1")], &[])
        .unwrap();
    f.run(REVIEW, &[("chantier", "c"), ("locator", "acme/app#2")], &[])
        .unwrap();
    assert_eq!(f.get("c").review, "acme/app#2");
    let empty = f.run(REVIEW, &[("chantier", "c"), ("locator", "")], &[]);
    assert_eq!(refused(empty), "phase_invalid");
    let long = "x".repeat(201);
    let r = f.run(REVIEW, &[("chantier", "c"), ("locator", &long)], &[]);
    assert_eq!(refused(r), "phase_invalid");
    let ok = "x".repeat(200);
    assert!(
        f.run(REVIEW, &[("chantier", "c"), ("locator", &ok)], &[])
            .is_ok()
    );
}

#[test]
fn a_corrupted_phases_field_is_a_tool_error_and_a_problem_never_a_panic() {
    let f = fx("bad-phases");
    f.open("c", "story-writer").unwrap();
    f.put_field(CAT, "c", "phases", "{broken");
    let e = f.run(SHOW, &[("chantier", "c")], &[]).unwrap_err();
    assert_eq!(e.id(), "chantier_record_invalid");
    let records = vec![(CAT.to_string(), f.at(CAT, "c"))];
    let view = ModuleStore::new(&f.store, "agents", Author::UiUser, &f.clock);
    let run: LocalBoxFuture<'_, _> =
        Module::<arbitre_sqlite::SqliteStore>::revalidate(&f.agents, &records, &view);
    let problems = block_on(run).unwrap().unwrap();
    assert_eq!(problems[0].id, "chantier_record_invalid");
}

#[test]
fn the_output_of_show_has_the_fields_st_52_reads() {
    let f = fx("schema");
    f.open("c", "story-writer").unwrap();
    let shown = f.run(SHOW, &[("chantier", "c")], &[]).unwrap();
    let Value::Object(o) = &shown else { panic!() };
    let names: Vec<&str> = o.keys().map(String::as_str).collect();
    let want = [
        "alert",
        "chantier",
        "current",
        "cycle",
        "decision",
        "end",
        "freed",
        "history",
        "phases",
        "project",
        "proposal",
        "question",
        "review",
        "sheet_commit",
        "sheet_digest",
        "source",
        "warnings",
    ];
    assert_eq!(names, want);
    let Some(Value::List(phases)) = o.get("phases") else {
        panic!()
    };
    let Value::Object(p) = &phases[0] else {
        panic!()
    };
    let keys: Vec<&str> = p.keys().map(String::as_str).collect();
    assert_eq!(keys, ["name", "pilot", "roles", "round", "state"]);
    let all = Module::<arbitre_sqlite::SqliteStore>::actions(&f.agents);
    let d = all.iter().find(|a| a.name == SHOW).unwrap();
    let Schema::Object(props) = &d.output else {
        panic!("an object schema")
    };
    let mut doc: Vec<&str> = props.iter().map(|p| p.name.as_str()).collect();
    doc.sort();
    assert_eq!(doc, want);
}

// ---- merge gate (rows 24, 28 to 35, 69, 70) ----

impl Fx {
    /// A merge gesture deposited from `copy`, optionally declaring `chantier`.
    fn merge_gesture(&self, copy: &str, chantier: &str, scope: &str) -> String {
        self.agents.repo.add(copy, "main", "h1");
        let mut kv = vec![
            ("title", "Merge PR 36 of repo X"),
            ("tool", "t"),
            ("repo", "r"),
            ("copy", copy),
            ("command", "gh pr merge 36"),
            ("scope", scope),
        ];
        if !chantier.is_empty() {
            kv.push(("chantier", chantier));
        }
        let objects: &[&str] = &["code_review:acme/app#36"];
        let lists = [("unblocks", &[][..]), ("object", objects)];
        let r = self.run("agents.gesture.authorize", &kv, &lists).unwrap();
        txt(&r, "id")
    }

    fn grant(&self, id: &str) -> Result<Value, ActionError> {
        let fp = self.field("gesture", id, "fingerprint");
        self.run(
            "agents.gesture.grant",
            &[("id", id), ("fingerprint", &fp)],
            &[],
        )
    }

    fn marked(&self, c: &str, s: &str) -> String {
        arbitre_agents::session::scoped_copy_path(&self.dir.to_string_lossy(), "p", c, s)
    }
}

#[test]
fn a_merge_go_needs_every_phase_validated_rows_28_29() {
    let f = fx("go");
    f.up_to("c", 5);
    let id = f.merge_gesture(&f.marked("c", "s-1"), "", "merge");
    let e = f.grant(&id).unwrap_err();
    assert_eq!(e.id(), "phase_not_validated");
    assert!(
        e.message().contains("c: review is in_progress"),
        "{}",
        e.message()
    );
    assert_eq!(f.field("gesture", &id, "authorized"), "");
    f.up_to("d", 6);
    let ok = f.merge_gesture(&f.marked("d", "s-1"), "", "merge");
    assert!(f.grant(&ok).is_ok());
    assert_ne!(f.field("gesture", &ok, "authorized"), "");
}

#[test]
fn the_gate_holds_through_marker_declaration_and_verified_depositor_rows_30_31_69_70() {
    let f = fx("tied");
    f.up_to("c", 2);
    f.up_to("other", 6);
    // 30: the marker alone
    let id = f.merge_gesture(&f.marked("c", "s-1"), "", "merge");
    assert_eq!(refused(f.grant(&id)), "phase_not_validated");
    // 31: declares `other` (done) while the copy is in `c`: gated as `c`
    let id = f.merge_gesture(&f.marked("c", "s-2"), "other", "merge");
    assert_eq!(refused(f.grant(&id)), "phase_not_validated");
    // 69: a verified session of `c` deposits for the main repository, no declaration
    let id = f.merge_gesture("/main-repo", "", "merge");
    f.session("s-9", "c", "planner");
    f.put_field("gesture", &id, "session", "s-9");
    f.put_field("gesture", &id, "verified", "1");
    assert_eq!(refused(f.grant(&id)), "phase_not_validated");
    // 70: a verified session of `other` declares `c`: refused naming c
    let id = f.merge_gesture("/main-repo-2", "c", "merge");
    f.session("s-8", "other", "reviewer");
    f.put_field("gesture", &id, "session", "s-8");
    f.put_field("gesture", &id, "verified", "1");
    let e = f.grant(&id).unwrap_err();
    assert!(e.message().contains("c: "), "{}", e.message());
}

#[test]
fn an_unverified_session_claim_does_not_tie_a_gesture_row_32() {
    let f = fx("unverified");
    f.up_to("c", 2);
    let id = f.merge_gesture("/main-repo", "", "merge");
    f.session("s-9", "c", "planner");
    f.put_field("gesture", &id, "session", "s-9");
    // verified stays 0: the claim is a name, not a proof
    assert!(f.grant(&id).is_ok());
}

#[test]
fn foreign_copies_and_other_scopes_are_not_gated_rows_32_33() {
    let f = fx("free");
    f.up_to("c", 2);
    let foreign = f.merge_gesture("/w-foreign", "", "merge");
    assert!(
        f.grant(&foreign).is_ok(),
        "no work item with a record: not gated"
    );
    let preprod = f.merge_gesture(&f.marked("c", "s-1"), "", "preprod");
    assert!(f.grant(&preprod).is_ok(), "only merge is gated");
}

#[test]
fn a_go_given_then_a_phase_reopened_is_withdrawn_unless_it_is_running_rows_24_34_35() {
    let f = fx("withdraw");
    f.up_to("c", 6);
    let idle = f.merge_gesture(&f.marked("c", "s-1"), "", "merge");
    let running = f.merge_gesture(&f.marked("c", "s-2"), "", "merge");
    f.grant(&idle).unwrap();
    f.grant(&running).unwrap();
    let run = Executing {
        started: 1,
        pgid: None,
    }
    .encode();
    f.put_field("gesture", &running, "executing", &run);
    f.run(REOPEN, &[("chantier", "c"), ("phase", "review")], &[])
        .unwrap();
    assert_eq!(f.field("gesture", &idle, "authorized"), "", "go withdrawn");
    assert_ne!(
        f.field("gesture", &running, "authorized"),
        "",
        "a running go stays"
    );
    // the take re-checks: a go that survived (raced) is refused by the gate itself
    let ctx = f.ctx(None);
    let g = block_on(pilot::load(&ctx.store, &running))
        .unwrap()
        .unwrap()
        .unwrap();
    let e = block_on(f.agents.merge_gate(&ctx.store, &g.ext))
        .unwrap()
        .unwrap_err();
    assert_eq!(e.id(), "phase_not_validated");
}

#[test]
fn a_record_created_by_a_failed_launch_goes_unless_a_session_holds_it_row_71() {
    let f = fx("forget");
    f.open("gone", "story-writer").unwrap();
    let ctx = f.ctx(None);
    block_on(
        f.agents
            .forget_chantier(&ctx, &f.at("chantier", "gone"), &f.dir),
    )
    .unwrap()
    .unwrap();
    assert!(
        block_on(load(&ctx.store, &f.at("chantier", "gone")))
            .unwrap()
            .unwrap()
            .is_none()
    );
    f.open("kept", "story-writer").unwrap();
    f.session("s-1", "kept", "story-writer");
    block_on(
        f.agents
            .forget_chantier(&ctx, &f.at("chantier", "kept"), &f.dir),
    )
    .unwrap()
    .unwrap();
    assert!(
        block_on(load(&ctx.store, &f.at("chantier", "kept")))
            .unwrap()
            .unwrap()
            .is_some()
    );
}

#[test]
fn the_builtin_cycle_is_what_a_missing_cycle_gives() {
    let f = fx_builtin("builtin");
    f.open("c", "story-writer").unwrap();
    let names: Vec<String> = f.get("c").phases.iter().map(|p| p.name.clone()).collect();
    let want: Vec<String> = builtin_full().iter().map(|s| s.name.clone()).collect();
    assert_eq!(names, want);
}

// ---- ST-76 PR 2: alert kind, session key, caps, confirmation on the sheet digest ----

/// The commit of the copy once `SHEET` is committed (dates and identity are fixed).
const COMMIT: &str = "e71dd124532dfab714f41c1d54d2ce615ca78cd6";
/// SHA-256 of `COMMIT`, a newline and `SHEET`.
const DIGEST: &str = "63e0fff78e8fe7c64219c65d3ba5db3c4c32166ff99fdf3a14551b58f8ea6c4b";
const SHEET: &str =
    "**RG-9-1 x**\n**T-1 t**\n- Rules: RG-9-1\n- Files: crates/a/src/x.rs\n- Reuse: y\n";

fn git(dir: &std::path::Path, args: &[&str]) {
    let cfg = [
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "-c",
        "commit.gpgsign=false",
    ];
    let out = std::process::Command::new("git")
        .current_dir(dir)
        .env("GIT_AUTHOR_DATE", "2026-01-01T00:00:00Z")
        .env("GIT_COMMITTER_DATE", "2026-01-01T00:00:00Z")
        .args(cfg)
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
}

fn rev(dir: &std::path::Path) -> String {
    let out = std::process::Command::new("git")
        .current_dir(dir)
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    String::from_utf8(out.stdout).unwrap().trim().into()
}

impl Fx {
    /// Commit everything in the copy of `st-9` and make the repository port report it as head.
    fn commit_copy(&self, msg: &str) -> String {
        let copy = self.dir.join("copy");
        git(&copy, &["add", "-A"]);
        git(&copy, &["commit", "-q", "-m", msg]);
        let sha = rev(&copy);
        self.agents.repo.set_head(&copy.to_string_lossy(), &sha);
        sha
    }

    /// A session record with its launch key (planted, stopped).
    fn keyed(&self, id: &str, c: &str, role: &str, phase: &str, round: u32) {
        let fields = vec![
            ("chantier", c.into()),
            ("repo", self.repo_of(c)),
            ("role", role.into()),
            ("state", "stopped".into()),
            ("phase", phase.into()),
            ("round", round.to_string()),
        ];
        let ctx = self.ctx(None);
        block_on(ctx.store.apply(&record("session", id, fields)))
            .unwrap()
            .unwrap();
    }

    /// Work item `st-9` of a real repository (base zones `zones`), its sheet submitted by `s-1`
    /// from a clean copy at commit `c0ffee`; the pilot has yet to answer.
    fn sheeted(&self, zones: &str) {
        self.sheet_repo(zones);
        let step = self.get("st-9").submit("planner", "s-1", 5).unwrap();
        self.put("st-9", &step.next);
    }

    /// `sheeted` before the hand-over: the sheet is committed, its phase still `in_progress`.
    fn sheet_repo(&self, zones: &str) {
        let root = self.dir.join("repo");
        std::fs::create_dir_all(root.join(".ctdd/stories/ST-8")).unwrap();
        std::fs::create_dir_all(root.join("scripts")).unwrap();
        std::fs::write(root.join(".ctdd/stories/ST-8/zones.toml"), zones).unwrap();
        std::fs::write(
            root.join("scripts/full-paths.toml"),
            "Full = [\"crates/b/src/y.rs\"]\n",
        )
        .unwrap();
        std::fs::write(
            root.join("CONTRIBUTING.md"),
            "# C\n\n## Frozen contract (ST-04)\n\n- Tooling `crates/f/`.\n\n## Next\n",
        )
        .unwrap();
        git(&root, &["init", "-q", "-b", "main"]);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-q", "-m", "c"]);
        let copy = self.dir.join("copy");
        std::fs::create_dir_all(copy.join(".ctdd/stories/ST-9")).unwrap();
        std::fs::write(copy.join(".ctdd/stories/ST-9/01_story.md"), SHEET).unwrap();
        git(&copy, &["init", "-q", "-b", "main"]);
        git(&copy, &["add", "-A"]);
        git(&copy, &["commit", "-q", "-m", "sheet"]);
        let head = rev(&copy);
        let (root, copy) = (root.to_string_lossy(), copy.to_string_lossy());
        self.agents.repo.add(&copy, "main", &head);
        self.open("st-9", "planner").unwrap();
        self.put_field(CAT, "st-9", "repo", &root);
        self.keyed("s-1", "st-9", "planner", "sheet", 1);
        self.put_field("session", "s-1", "copy", &copy);
        self.agents.repo.add(&root, "main", "r0");
    }

    fn validate_sheet(&self, extra: &[(&str, &str)]) -> Result<Value, ActionError> {
        let base = [("chantier", "st-9"), ("option", "validate")];
        self.run(DECIDE, &[&base[..], extra].concat(), &[])
    }

    fn names(&self, c: &str) -> Vec<String> {
        self.get(c).phases.iter().map(|p| p.name.clone()).collect()
    }
}

#[test]
fn show_reads_the_sheet_digest_commit_and_the_proposal_with_size_l_until_given() {
    let f = fx_builtin("sheet-show");
    f.sheeted("Std = [\"crates/a/src/x.rs\"]\n");
    let shown = f.run(SHOW, &[("chantier", "st-9")], &[]).unwrap();
    assert_eq!(txt(&shown, "sheet_digest"), DIGEST);
    assert_eq!(txt(&shown, "sheet_commit"), COMMIT);
    let Value::Object(o) = &shown else { panic!() };
    let want = object([
        ("cycle", Value::Str("full".into())),
        ("reasons", Value::List(vec![Value::Str("size_l".into())])),
    ]);
    assert_eq!(o.get("proposal"), Some(&want));
}

#[test]
fn the_pilot_confirms_light_on_a_std_file_and_the_phase_base_is_stored() {
    let f = fx_builtin("sheet-light");
    f.sheeted("Std = [\"crates/a/src/x.rs\"]\n");
    let d = [("sheet_digest", DIGEST), ("cycle", "light"), ("size", "S")];
    let out = f.validate_sheet(&d).unwrap();
    assert_eq!(txt(&out, "current"), "code");
    assert_eq!(f.names("st-9"), ["sheet", "code", "review"]);
    let rec = f.get("st-9");
    let e = rec.history.iter().find(|e| e.kind == "validated").unwrap();
    assert_eq!((e.phase.as_str(), e.base.as_str()), ("sheet", COMMIT));
    assert_eq!(rec.alert, Alert::None);
    assert_eq!(f.field(CAT, "st-9", "lightened"), "");
    assert_eq!(f.field(CAT, "st-9", "size"), "S", "kept for the forecast");
    let shown = f.run(SHOW, &[("chantier", "st-9")], &[]).unwrap();
    let Value::Object(o) = &shown else { panic!() };
    let Some(Value::List(h)) = o.get("history") else {
        panic!()
    };
    assert!(h.iter().any(|r| txt(r, "base") == COMMIT));
}

#[test]
fn full_is_the_default_and_the_base_is_stored_too() {
    let f = fx_builtin("sheet-full");
    f.sheeted("Std = [\"crates/a/src/x.rs\"]\n");
    let out = f.validate_sheet(&[("sheet_digest", DIGEST)]).unwrap();
    assert_eq!(txt(&out, "current"), "da");
    assert_eq!(
        f.names("st-9"),
        ["sheet", "da", "skeleton", "code", "review"]
    );
    let rec = f.get("st-9");
    let e = rec.history.iter().find(|e| e.kind == "validated").unwrap();
    assert_eq!(e.base, COMMIT);
    assert_eq!(
        f.field(CAT, "st-9", "size"),
        "",
        "no size given, none stored"
    );
}

#[test]
fn light_against_a_full_proposal_is_the_pilots_and_raises_cycle_lightened() {
    let f = fx_builtin("sheet-lightened");
    // the file has no zone on the base: the proposal is Full, reason zone_not_on_base
    f.sheeted("Std = [\"crates/other/**\"]\n");
    let d = [("sheet_digest", DIGEST), ("cycle", "light"), ("size", "S")];
    f.validate_sheet(&d).unwrap();
    assert_eq!(f.names("st-9"), ["sheet", "code", "review"]);
    assert_eq!(f.get("st-9").alert, Alert::CycleLightened);
    assert_eq!(f.field(CAT, "st-9", "lightened"), "zone_not_on_base");
    let shown = f.run(SHOW, &[("chantier", "st-9")], &[]).unwrap();
    assert_eq!(txt(&shown, "alert"), "cycle_lightened");
    // the next pilot decision clears the alert
    let step = f.get("st-9").submit("codeur", "s-2", 9).unwrap();
    f.put("st-9", &step.next);
    f.run(DECIDE, &[("chantier", "st-9"), ("option", "validate")], &[])
        .unwrap();
    assert_eq!(f.get("st-9").alert, Alert::None);
}

#[test]
fn a_size_l_given_at_decide_keeps_the_proposal_full() {
    let f = fx_builtin("sheet-reasons");
    f.sheeted("Std = [\"crates/a/src/x.rs\"]\n");
    // a size given at decide is read: L keeps the proposal Full, light is then the pilot's call
    let d = [("sheet_digest", DIGEST), ("cycle", "light"), ("size", "L")];
    f.validate_sheet(&d).unwrap();
    assert_eq!(f.get("st-9").alert, Alert::CycleLightened);
    assert_eq!(f.field(CAT, "st-9", "lightened"), "size_l");
}

#[test]
fn a_stale_or_missing_digest_is_refused_gesture_changed_and_writes_nothing() {
    let f = fx_builtin("sheet-stale");
    f.sheeted("Std = [\"crates/a/src/x.rs\"]\n");
    let before = f.get("st-9");
    assert_eq!(
        refused(f.validate_sheet(&[("sheet_digest", "abc")])),
        "gesture_changed"
    );
    assert_eq!(refused(f.validate_sheet(&[])), "gesture_changed");
    // the sheet is edited and committed after `show`
    let path = f.dir.join("copy/.ctdd/stories/ST-9/01_story.md");
    std::fs::write(path, format!("{SHEET}one more line\n")).unwrap();
    f.commit_copy("edit");
    assert_eq!(
        refused(f.validate_sheet(&[("sheet_digest", DIGEST)])),
        "gesture_changed"
    );
    assert_eq!(f.get("st-9"), before);
}

#[test]
fn a_commit_of_another_file_after_show_changes_the_digest() {
    let f = fx_builtin("sheet-other-file");
    f.sheeted("Std = [\"crates/a/src/x.rs\"]\n");
    let shown = f.run(SHOW, &[("chantier", "st-9")], &[]).unwrap();
    let read = txt(&shown, "sheet_digest");
    std::fs::write(f.dir.join("copy/other.txt"), "x").unwrap();
    f.commit_copy("other");
    assert_eq!(
        refused(f.validate_sheet(&[("sheet_digest", &read)])),
        "gesture_changed"
    );
    assert_eq!(f.get("st-9").phases[0].state, P::ToValidate);
}

#[test]
fn an_untracked_sheet_is_not_read_and_validate_is_refused() {
    let f = fx_builtin("sheet-untracked");
    f.sheeted("Std = [\"crates/a/src/x.rs\"]\n");
    let copy = f.dir.join("copy");
    git(
        &copy,
        &["rm", "-q", "--cached", ".ctdd/stories/ST-9/01_story.md"],
    );
    std::fs::write(copy.join(".gitignore"), "01_story.md\n").unwrap();
    f.commit_copy("untrack");
    let shown = f.run(SHOW, &[("chantier", "st-9")], &[]).unwrap();
    assert_eq!(txt(&shown, "sheet_digest"), "");
    assert_eq!(
        refused(f.validate_sheet(&[("sheet_digest", DIGEST)])),
        "gesture_changed"
    );
}

#[test]
fn a_work_item_with_no_story_cannot_validate_a_sheet() {
    let f = fx_builtin("sheet-nostory");
    f.open("c", "planner").unwrap();
    f.keyed("s-1", "c", "planner", "sheet", 1);
    let step = f.get("c").submit("planner", "s-1", 5).unwrap();
    f.put("c", &step.next);
    let kv = [("chantier", "c"), ("option", "validate")];
    assert_eq!(refused(f.run(DECIDE, &kv, &[])), "phase_invalid");
    assert_eq!(f.get("c").phases[0].state, P::ToValidate);
}

#[test]
fn the_sheet_inputs_are_optional_and_the_action_stays_pilot_only() {
    let f = fx_builtin("sheet-session");
    f.sheeted("Std = [\"crates/a/src/x.rs\"]\n");
    // and the action stays pilot-only for every other author
    let all = Module::<arbitre_sqlite::SqliteStore>::actions(&f.agents);
    let a = all.iter().find(|a| a.name == DECIDE).unwrap();
    for who in [Author::CliUser, Author::Assistant, Author::System] {
        assert_eq!(check_pilot(a, who).unwrap_err().id(), "pilot_only");
    }
    let Schema::Object(props) = &a.input else {
        panic!("an object schema")
    };
    for k in ["cycle", "size", "sheet_digest", "extend_cap"] {
        assert!(props.iter().any(|p| p.name == k && !p.required), "{k}");
    }
}

#[test]
fn cycle_size_and_digest_are_validated_and_belong_to_the_sheet_only() {
    let f = fx_builtin("sheet-misuse");
    f.sheeted("Std = [\"crates/a/src/x.rs\"]\n");
    assert_eq!(
        refused(f.validate_sheet(&[("sheet_digest", DIGEST), ("cycle", "medium")])),
        "phase_invalid"
    );
    assert_eq!(
        refused(f.validate_sheet(&[("sheet_digest", DIGEST), ("size", "XL")])),
        "phase_invalid"
    );
    // resume with a cycle, and a later phase with a cycle
    let kv = [
        ("chantier", "st-9"),
        ("option", "resume"),
        ("cycle", "light"),
    ];
    assert_eq!(refused(f.run(DECIDE, &kv, &[])), "phase_invalid");
    let g = fx("misuse-legacy");
    g.up_to("c", 1);
    g.hand_over("c", "specificateur");
    let kv = [
        ("chantier", "c"),
        ("option", "validate"),
        ("cycle", "light"),
    ];
    assert_eq!(refused(g.run(DECIDE, &kv, &[])), "phase_invalid");
    assert_eq!(g.get("c").phases[1].state, P::ToValidate);
}

#[test]
fn the_alert_kinds_round_trip_through_the_record() {
    let f = fx_builtin("alert-kinds");
    f.open("c", "planner").unwrap();
    for (alert, text) in [
        (Alert::CapReached, "cap_reached"),
        (Alert::CycleLightened, "cycle_lightened"),
        (Alert::CycleBypassed, "cycle_bypassed"),
    ] {
        let mut rec = f.get("c");
        rec.alert = alert;
        f.put("c", &rec);
        assert_eq!(f.field(CAT, "c", "alert"), text);
        assert_eq!(f.get("c").alert, alert);
        let shown = f.run(SHOW, &[("chantier", "c")], &[]).unwrap();
        assert_eq!(txt(&shown, "alert"), text);
    }
    // a stored cycle_bypassed (ST-39) still reads back; an unknown kind does not decode
    f.put_field(CAT, "c", "alert", "cycle_bypassed");
    assert_eq!(f.get("c").alert, Alert::CycleBypassed);
    f.put_field(CAT, "c", "alert", "nonsense");
    assert_eq!(
        f.run(SHOW, &[("chantier", "c")], &[]).unwrap_err().id(),
        "chantier_record_invalid"
    );
}

#[test]
fn a_key_with_a_session_is_refused_launch_exists_also_when_it_ended() {
    let f = fx_builtin("key");
    f.open("c", "planner").unwrap();
    assert_eq!(f.keyed_gate("c", "planner"), ("sheet".to_string(), 1));
    f.keyed("s-1", "c", "planner", "sheet", 1);
    assert_eq!(refused(f.open("c", "planner")), "launch_exists");
    // after a hand-over the round, hence the key, is new
    let mut rec = f.get("c");
    rec.phases[0].round = 1;
    f.put("c", &rec);
    assert_eq!(f.keyed_gate("c", "planner"), ("sheet".to_string(), 2));
}

impl Fx {
    /// `(phase, round)` the gate gives a launch of `role`, `("", 0)` when refused.
    fn keyed_gate(&self, c: &str, role: &str) -> (String, u32) {
        let ctx = self.ctx(None);
        match block_on(self.agents.launch_gate(&ctx, c, "/r", role)).unwrap() {
            Ok(g) => (g.phase, g.round),
            Err(_) => (String::new(), 0),
        }
    }

    /// `c` with `da` current (round `round`), after a validated sheet.
    fn at_da(&self, c: &str, round: u32) {
        self.open(c, "planner").unwrap();
        let rec = self.get(c).submit("planner", "s", 1).unwrap().next;
        let mut rec = rec.decide("validate", 1).unwrap().next;
        rec.phases[1].round = round;
        self.put(c, &rec);
    }
}

#[test]
fn the_key_round_follows_the_hand_overs() {
    let f = fx_builtin("round");
    f.open("c", "planner").unwrap();
    f.keyed("s-1", "c", "planner", "sheet", 1);
    let rec = f.get("c").submit("planner", "s-1", 1).unwrap().next;
    let rec = rec.decide("resume", 2).unwrap().next;
    f.put("c", &rec);
    assert_eq!(f.keyed_gate("c", "planner"), ("sheet".to_string(), 2));
}

#[test]
fn the_fourth_da_launch_is_refused_cycle_cap_reached_and_alerts() {
    let f = fx_builtin("cap-da");
    f.at_da("c", 2);
    f.keyed("s-1", "c", "devil-advocate", "da", 1);
    f.keyed("s-2", "c", "devil-advocate", "da", 2);
    // two launches: a third is allowed
    assert_eq!(f.keyed_gate("c", "devil-advocate"), ("da".to_string(), 3));
    f.at_da("d", 3);
    for (i, r) in [1, 2, 3].into_iter().enumerate() {
        f.keyed(&format!("d-{i}"), "d", "devil-advocate", "da", r);
    }
    assert_eq!(refused(f.open("d", "devil-advocate")), "cycle_cap_reached");
    assert_eq!(f.get("d").alert, Alert::CapReached);
    let shown = f.run(SHOW, &[("chantier", "d")], &[]).unwrap();
    assert_eq!(txt(&shown, "alert"), "cap_reached");
    // a pilot decision clears it: resume needs every session ended, which they are
    f.run(DECIDE, &[("chantier", "d"), ("option", "resume")], &[])
        .unwrap();
    assert_eq!(f.get("d").alert, Alert::None);
}

#[test]
fn the_third_fix_round_of_code_is_refused_and_two_are_allowed() {
    let f = fx_builtin("cap-code");
    f.open("c", "planner").unwrap();
    let mut rec = f.get("c");
    for _ in 0..3 {
        let role = rec.phases[rec.current().unwrap()].roles[0].clone();
        rec = rec.submit(&role, "s", 1).unwrap().next;
        rec = rec.decide("validate", 1).unwrap().next;
    }
    assert_eq!(rec.phases[rec.current().unwrap()].name, "code");
    for n in 1..=3 {
        rec = rec.reopen("code", 5).unwrap().next;
        f.put("c", &rec);
        let want = if n <= 2 {
            ("code".to_string(), 1)
        } else {
            (String::new(), 0)
        };
        assert_eq!(f.keyed_gate("c", "codeur"), want, "reopened {n}");
    }
    assert_eq!(refused(f.open("c", "codeur")), "cycle_cap_reached");
    assert_eq!(f.get("c").alert, Alert::CapReached);
}

#[test]
fn resume_acts_on_an_in_progress_phase_whose_sessions_all_ended_and_bumps_the_round() {
    let f = fx_builtin("resume");
    f.open("c", "planner").unwrap();
    let resume = |note: &str| {
        f.run(
            DECIDE,
            &[("chantier", "c"), ("option", "resume"), ("note", note)],
            &[],
        )
    };
    // no session ever ran: nothing crashed
    assert_eq!(refused(resume("")), "phase_transition_refused");
    // a live session: refused
    f.session("s-live", "c", "planner");
    assert_eq!(refused(resume("")), "phase_transition_refused");
    assert_eq!(f.get("c").phases[0].round, 0);
    // every session ended, and released: still a new round
    f.put_field("session", "s-live", "state", "stopped");
    f.put_field("session", "s-live", "released", "1");
    resume("retry").unwrap();
    let rec = f.get("c");
    assert_eq!(
        (rec.phases[0].round, rec.phases[0].state),
        (1, P::InProgress)
    );
    let e = rec.history.last().unwrap();
    assert_eq!((e.kind.as_str(), e.note.as_str()), ("resumed", "retry"));
}

#[test]
fn back_takes_a_note_kept_on_the_reopened_entry() {
    let f = fx("back-note");
    f.up_to("c", 2);
    f.hand_over("c", "planner");
    let kv = [
        ("chantier", "c"),
        ("option", "back-specs"),
        ("note", "redo the specs"),
    ];
    f.run(DECIDE, &kv, &[]).unwrap();
    let rec = f.get("c");
    let e = rec.history.last().unwrap();
    assert_eq!(
        (e.kind.as_str(), e.phase.as_str(), e.note.as_str()),
        ("reopened", "specs", "redo the specs")
    );
    assert_eq!(rec.phases[1].state, P::InProgress);
}

// ---- ST-76 PR 3: the machine launches the next phase; prechecks at submit ----

const STD_X: &str = "Std = [\"crates/a/src/x.rs\"]\n";

impl Fx {
    fn root(&self) -> String {
        let r = self.dir.join("repo").to_string_lossy().into_owned();
        self.seen.borrow_mut().insert(r.clone());
        r
    }

    fn declare(&self, role: &str, model: &str) {
        let kv = [("role", role), ("model", model), ("effort", "")];
        self.run("agents.role.set", &kv, &[]).unwrap();
    }

    fn session_ids(&self) -> Vec<String> {
        let ctx = self.ctx(None);
        let all = block_on(recs(&ctx.store)).unwrap().unwrap();
        all.into_iter().map(|r| r.id).collect()
    }

    /// `st-9` validated on its sheet by the pilot (`cycle` light or full, size S).
    fn validated(&self, zones: &str, cycle: &str) -> Value {
        self.sheeted(zones);
        let d = [("sheet_digest", DIGEST), ("cycle", cycle), ("size", "S")];
        self.validate_sheet(&d).unwrap()
    }

    fn rec_of(&self, id: &str) -> Rec {
        let ctx = self.ctx(None);
        let all = block_on(recs(&ctx.store)).unwrap().unwrap();
        all.into_iter().find(|r| r.id == id).expect("a session")
    }

    fn submit_as(&self, id: &str) -> Result<Value, ActionError> {
        let by = self.rec_of(id);
        let ctx = self.ctx(None);
        block_on(self.agents.submit_by(&by, "st-9", &ctx)).expect("ready")
    }

    /// A code session `s-2` in the copy of `st-9`, its launch base the sheet commit.
    fn code_session(&self) {
        self.keyed("s-2", "st-9", "codeur", "code", 1);
        let copy = self.dir.join("copy").to_string_lossy().into_owned();
        self.put_field("session", "s-2", "copy", &copy);
        self.put_field("session", "s-2", "base", COMMIT);
    }

    fn write_copy(&self, file: &str, text: &str) {
        let path = self.dir.join("copy").join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

fn state_json(status: &str) -> String {
    format!(r#"{{"tasks": {{"T-1": {{"status": "{status}"}}}}}}"#)
}

#[test]
fn validating_the_sheet_launches_da_once_on_its_model_at_the_stored_base() {
    let f = fx_builtin("machine-da");
    f.declare("devil-advocate", "opus");
    let out = f.validated(STD_X, "full");
    let id = txt(&out, "launched");
    assert_eq!(txt(&out, "launch_refused"), "");
    let sent = f.sim.launched();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].model.as_deref(), Some("opus"));
    let prompt = sent[0].prompt.clone().unwrap();
    assert!(prompt.starts_with("Work item st-9, phase da, round 1, role devil-advocate.\n"));
    assert!(
        prompt.contains("- .ctdd/stories/ST-9/01_story.md\n"),
        "{prompt}"
    );
    assert_eq!(
        f.agents.repo.worktree_start(&f.root(), &sent[0].copy),
        Some(COMMIT.to_string())
    );
    let rec = f.rec_of(&id);
    assert_eq!(
        (rec.phase.as_str(), rec.round, rec.base.as_str()),
        ("da", 1, COMMIT)
    );
    assert_eq!(rec.role, "devil-advocate");
}

#[test]
fn a_restart_does_not_launch_a_second_time_launch_exists() {
    let f = fx_builtin("machine-restart");
    let out = f.validated(STD_X, "full");
    assert_ne!(txt(&out, "launched"), "");
    // a new process: fresh module state over the same store and data directory
    let again = Agents::new(SimRepo::default(), Shared(f.forge.clone()))
        .with_launcher(f.sim.clone())
        .with_data(f.dir.clone());
    let next = f.get("st-9");
    let mut out = object([]);
    let ctx = f.ctx(None);
    block_on(again.launch_next(&ctx, "st-9", &f.root(), &next, &mut out)).unwrap();
    assert_eq!(txt(&out, "launched"), "");
    assert_eq!(txt(&out, "launch_refused"), "launch_exists");
    assert_eq!(f.sim.launched().len(), 1);
    assert_eq!(f.session_ids().len(), 2);
}

#[test]
fn a_failed_launch_keeps_the_existing_copy_and_leaves_the_phase_in_progress() {
    let f = fx_builtin("machine-fail");
    f.sheet_repo(STD_X);
    block_on(f.agents.repo.worktree_add(&f.root(), "/base-copy", "b"))
        .unwrap()
        .unwrap();
    let step = f.get("st-9").submit("planner", "s-1", 5).unwrap();
    f.put("st-9", &step.next);
    f.sim.set_mode(Mode::Refuse("no".into()));
    let out = f.validate_sheet(&[("sheet_digest", DIGEST)]).unwrap();
    assert_eq!(txt(&out, "launched"), "");
    assert_eq!(txt(&out, "launch_refused"), "launch_refused");
    let listed = block_on(f.agents.repo.worktree_list(&f.root()))
        .unwrap()
        .unwrap();
    assert_eq!(listed, ["/base-copy"]);
    assert_eq!(f.session_ids(), ["s-1"]);
    let rec = f.get("st-9");
    let da = &rec.phases[1];
    assert_eq!((da.name.as_str(), da.state), ("da", P::InProgress));
    assert_eq!(f.sim.launched().len(), 0);
}

#[test]
fn a_reached_cap_launches_nothing_and_raises_the_alert() {
    let f = fx_builtin("machine-cap");
    f.sheeted(STD_X);
    for (i, round) in [7, 8, 9].into_iter().enumerate() {
        f.keyed(&format!("d-{i}"), "st-9", "devil-advocate", "da", round);
    }
    let out = f.validate_sheet(&[("sheet_digest", DIGEST)]).unwrap();
    assert_eq!(txt(&out, "launch_refused"), "cycle_cap_reached");
    assert_eq!(f.sim.launched().len(), 0);
    assert_eq!(f.get("st-9").alert, Alert::CapReached);
    let shown = f.run(SHOW, &[("chantier", "st-9")], &[]).unwrap();
    assert_eq!(txt(&shown, "alert"), "cap_reached");
}

#[test]
fn back_code_with_a_note_launches_codeur_round_2_on_the_branch_tip() {
    let f = fx_builtin("machine-back");
    f.validated(STD_X, "light");
    let mut rec = f.get("st-9");
    rec = rec.submit_with("codeur", "s-2", "c4", &[], 9).unwrap().next;
    rec = rec.decide("validate", 10).unwrap().next;
    rec = rec
        .submit_with("reviewer", "s-3", "c5", &[], 11)
        .unwrap()
        .next;
    f.put("st-9", &rec);
    let kv = [
        ("chantier", "st-9"),
        ("option", "back-code"),
        ("note", "cover the edge"),
    ];
    let out = f.run(DECIDE, &kv, &[]).unwrap();
    let sent = f.sim.launched();
    // the sheet's own launch is not here: validated() ran before the machine had a session
    let last = sent.last().unwrap();
    let prompt = last.prompt.clone().unwrap();
    assert!(prompt.starts_with("Work item st-9, phase code, round 2, role codeur.\n"));
    let note = "Pilot's note: cover the edge\nReview: .ctdd/stories/ST-9/07_review.md\n";
    assert!(prompt.contains(note), "{prompt}");
    let start = f.agents.repo.worktree_start(&f.root(), &last.copy);
    assert_eq!(start, Some("c5".to_string()));
    let made = f.rec_of(&txt(&out, "launched"));
    assert_eq!((made.phase.as_str(), made.round), ("code", 2));
}

#[test]
fn resume_with_a_note_launches_the_same_phase_in_its_next_round() {
    let f = fx_builtin("machine-resume");
    f.validated(STD_X, "light");
    let rec = f.get("st-9");
    let rec = rec.submit_with("codeur", "s-2", "c4", &[], 9).unwrap().next;
    f.put("st-9", &rec);
    let kv = [
        ("chantier", "st-9"),
        ("option", "resume"),
        ("note", "again"),
    ];
    let out = f.run(DECIDE, &kv, &[]).unwrap();
    let made = f.rec_of(&txt(&out, "launched"));
    let shape = (made.phase.as_str(), made.round, made.role.as_str());
    assert_eq!(shape, ("code", 2, "codeur"));
    let prompt = f.sim.launched().last().unwrap().prompt.clone().unwrap();
    assert!(prompt.contains("Pilot's note: again\n"), "{prompt}");
}

#[test]
fn resume_on_an_idle_in_progress_phase_launches_a_new_round() {
    let f = fx_builtin("machine-idle");
    f.validated(STD_X, "light");
    let first = f.session_ids().len();
    f.keyed("s-2", "st-9", "codeur", "code", 1);
    f.put_field("session", "s-2", "state", "stopped");
    for id in f.session_ids() {
        f.put_field("session", &id, "state", "stopped");
    }
    let kv = [("chantier", "st-9"), ("option", "resume"), ("note", "")];
    let out = f.run(DECIDE, &kv, &[]).unwrap();
    let made = f.rec_of(&txt(&out, "launched"));
    assert_eq!((made.phase.as_str(), made.round), ("code", 2));
    assert_eq!(f.session_ids().len(), first + 2);
}

#[test]
fn a_session_cannot_launch_the_next_phase_by_itself() {
    let f = fx_builtin("machine-agent");
    f.sheet_repo(STD_X);
    // handing the sheet over starts nothing: only the pilot's decision does
    f.submit_as("s-1").unwrap();
    assert_eq!(f.sim.launched().len(), 0);
    assert_eq!(f.get("st-9").phases[0].state, P::ToValidate);
    let all = Module::<arbitre_sqlite::SqliteStore>::actions(&f.agents);
    for name in [DECIDE, REOPEN] {
        let a = all.iter().find(|a| a.name == name).unwrap();
        for who in [Author::CliUser, Author::Assistant, Author::System] {
            let id = check_pilot(a, who).unwrap_err().id().to_string();
            assert_eq!(id, "pilot_only", "{name}");
        }
    }
    // a hand launch cannot start a copy at a chosen commit
    f.agents.repo.add("/h", "main", "h1");
    let kv = [
        ("chantier", "st-9"),
        ("repo", "/h"),
        ("role", "planner"),
        ("base", "abc"),
    ];
    let r = f.run("agents.session.launch", &kv, &[]);
    assert_eq!(refused(r), "base_unsupported");
}

#[test]
fn a_sheet_with_a_file_that_has_no_zone_is_refused_precheck_failed() {
    let f = fx_builtin("pre-sheet");
    f.sheet_repo("Std = [\"crates/other/**\"]\n");
    let why = f.submit_as("s-1").unwrap_err();
    assert_eq!(why.id(), "precheck_failed");
    let m = why.message();
    assert!(m.contains("file_without_zone crates/a/src/x.rs:2"), "{m}");
    let rec = f.get("st-9");
    assert_eq!(rec.phases[0].state, P::InProgress);
    assert!(rec.history.iter().all(|e| e.kind != "submitted"));
}

/// ST-132 T-5 (red): laws/ defines REF-01 and REF-02, the base has no `.spec`, the tasks cite REF-02 only.
#[test]
fn a_sheet_leaving_a_new_law_rule_unplanned_is_refused_rule_not_planned() {
    let f = fx_builtin("pre-sheet-law");
    f.sheet_repo(STD_X);
    let law = "\\domain pricing\n\n\\refusal REF-01 \"a\"\n\\when discount > 50%\n\\reject \\with x\n\n\\refusal REF-02 \"b\"\n\\when discount > 80%\n\\reject \\with y\n";
    f.write_copy("laws/pricing.law", law);
    f.write_copy(
        ".ctdd/stories/ST-9/01_story.md",
        "**T-1 t**\n- Rules: REF-02\n- Files: crates/a/src/x.rs\n- Reuse: y\n",
    );
    f.commit_copy("law");
    let why = f.submit_as("s-1").unwrap_err();
    assert_eq!(why.id(), "precheck_failed");
    let m = why.message();
    assert!(m.contains("rule_not_planned"), "{m}");
    assert!(m.contains("REF-01"), "{m}");
    assert!(!m.contains("REF-02"), "{m}");
}

#[test]
fn a_passing_sheet_stores_the_head_as_the_submit_base() {
    let f = fx_builtin("pre-sheet-ok");
    f.sheet_repo(STD_X);
    let out = f.submit_as("s-1").unwrap();
    assert_eq!(txt(&out, "state"), "to_validate");
    let rec = f.get("st-9");
    let e = rec.history.iter().find(|e| e.kind == "submitted").unwrap();
    assert_eq!((e.base.as_str(), e.warnings.len()), (COMMIT, 0));
}

#[test]
fn code_is_refused_for_an_unplanned_file_and_for_a_task_not_done() {
    let f = fx_builtin("pre-code");
    f.validated(STD_X, "light");
    f.code_session();
    f.write_copy(".ctdd/stories/ST-9/state.json", &state_json("todo"));
    f.write_copy("crates/a/src/x.rs", "fn x() {}\n");
    f.write_copy("crates/z/other.rs", "fn z() {}\n");
    f.commit_copy("code");
    let why = f.submit_as("s-2").unwrap_err();
    assert_eq!(why.id(), "precheck_failed");
    let m = why.message();
    assert!(
        m.contains("tasks_not_done .ctdd/stories/ST-9/state.json#T-1:0"),
        "{m}"
    );
    assert!(m.contains("file_not_planned crates/z/other.rs:0"), "{m}");
    assert_eq!(f.get("st-9").phases[1].state, P::InProgress);
}

#[test]
fn code_with_tasks_done_and_named_files_passes_and_an_ignore_is_found_at_its_line() {
    let f = fx_builtin("pre-code-ok");
    f.validated(STD_X, "light");
    f.code_session();
    f.write_copy(".ctdd/stories/ST-9/state.json", &state_json("done"));
    f.write_copy("crates/a/src/x.rs", "fn x() {}\n\n#[ignore]\nfn t() {}\n");
    f.commit_copy("code");
    let why = f.submit_as("s-2").unwrap_err();
    let m = why.message();
    assert!(
        m.contains("ignore_without_reason crates/a/src/x.rs:3"),
        "{m}"
    );
    f.write_copy("crates/a/src/x.rs", "fn x() {}\n");
    f.commit_copy("fix");
    let out = f.submit_as("s-2").unwrap();
    assert_eq!(txt(&out, "state"), "to_validate");
}

#[test]
fn a_full_file_in_a_cycle_the_pilot_lightened_warns_and_the_warning_is_shown() {
    let f = fx_builtin("pre-code-warn");
    // the file has no zone on the base (Full): the proposal is Full, the pilot lightens it
    f.validated("Std = [\"crates/other/**\"]\n", "light");
    f.code_session();
    f.write_copy(".ctdd/stories/ST-9/state.json", &state_json("done"));
    f.write_copy("crates/a/src/x.rs", "fn x() {}\n");
    f.commit_copy("code");
    let out = f.submit_as("s-2").unwrap();
    let Value::Object(o) = &out else { panic!() };
    let line = "full_zone_in_light crates/a/src/x.rs:0";
    let want = Value::List(vec![Value::Str(line.into())]);
    assert_eq!(o.get("warnings"), Some(&want));
    let shown = f.run(SHOW, &[("chantier", "st-9")], &[]).unwrap();
    let Value::Object(o) = &shown else { panic!() };
    assert_eq!(o.get("warnings"), Some(&want));
}

#[test]
fn a_legacy_work_item_is_never_light_at_code_submit() {
    let f = fx_builtin("pre-code-legacy");
    f.sheet_repo("Std = [\"crates/other/**\"]\n");
    let mut rec = Chantier::create(&legacy_specs(), "system", 1);
    for _ in 0..4 {
        let role = rec.phases[rec.current().unwrap()].roles[0].clone();
        rec = rec.submit(&role, "s", 1).unwrap().next;
        rec = rec.decide("validate", 1).unwrap().next;
    }
    assert_eq!(rec.phases[rec.current().unwrap()].name, "code");
    f.put("st-9", &rec);
    f.code_session();
    f.write_copy(".ctdd/stories/ST-9/state.json", &state_json("done"));
    f.write_copy("crates/a/src/x.rs", "fn x() {}\n");
    f.commit_copy("code");
    let out = f.submit_as("s-2").unwrap();
    assert_eq!(txt(&out, "state"), "to_validate");
}

#[test]
fn the_diff_reader_skips_a_deleted_file_and_keeps_a_plus_plus_line_as_content() {
    let f = fx_builtin("diff-reader");
    f.sheet_repo(STD_X);
    f.write_copy("old.rs", "a\n");
    let before = f.commit_copy("old");
    std::fs::remove_file(f.dir.join("copy/old.rs")).unwrap();
    f.write_copy("n.rs", "x\n++ y\n");
    let after = f.commit_copy("new");
    let copy = f.dir.join("copy");
    let got = added_lines(&copy, &before, &after).unwrap();
    let seen: Vec<_> = got
        .iter()
        .map(|c| (c.path.as_str(), c.added.clone()))
        .collect();
    let lines = vec![(1, "x".to_string()), (2, "++ y".to_string())];
    assert_eq!(seen, [("n.rs", lines)]);
}

/// `st-9` at `da`, three `da` launches already spent, the launch of the fourth refused.
fn at_the_da_cap(tag: &str) -> Fx {
    let f = fx_builtin(tag);
    f.sheeted(STD_X);
    for (i, round) in [7, 8, 9].into_iter().enumerate() {
        f.keyed(&format!("d-{i}"), "st-9", "devil-advocate", "da", round);
    }
    let out = f.validate_sheet(&[("sheet_digest", DIGEST)]).unwrap();
    assert_eq!(txt(&out, "launch_refused"), "cycle_cap_reached");
    f
}

#[test]
fn a_plain_resume_at_the_cap_is_refused_again_and_extend_cap_launches() {
    let f = at_the_da_cap("cap-extend");
    let kv = [("chantier", "st-9"), ("option", "resume")];
    let out = f.run(DECIDE, &kv, &[]).unwrap();
    assert_eq!(txt(&out, "launch_refused"), "cycle_cap_reached");
    assert_eq!(f.get("st-9").alert, Alert::CapReached);
    let kv = [
        ("chantier", "st-9"),
        ("option", "resume"),
        ("extend_cap", "true"),
    ];
    let out = f.run(DECIDE, &kv, &[]).unwrap();
    assert_eq!(txt(&out, "launch_refused"), "");
    let made = f.rec_of(&txt(&out, "launched"));
    assert_eq!(made.phase, "da");
    assert_eq!(f.get("st-9").alert, Alert::None);
}

#[test]
fn extend_cap_goes_with_resume_or_back_only_and_never_with_a_session() {
    let f = at_the_da_cap("cap-extend-misuse");
    let kv = [
        ("chantier", "st-9"),
        ("option", "validate"),
        ("extend_cap", "true"),
    ];
    assert_eq!(refused(f.run(DECIDE, &kv, &[])), "phase_invalid");
    let all = Module::<arbitre_sqlite::SqliteStore>::actions(&f.agents);
    let a = all.iter().find(|a| a.name == DECIDE).unwrap();
    for who in [Author::CliUser, Author::Assistant, Author::System] {
        assert_eq!(check_pilot(a, who).unwrap_err().id(), "pilot_only");
    }
}

// ---- ST-163: the skeleton lock and the code-submit check (red until the coder) ----

mod lock {
    use super::super::{code_violations, lock_from_json, seal_skeleton, store_lock};
    use super::{git, rev};
    use arbitre_codegraph::{extract_rust, rust::items::sha256_hex};
    use arbitre_ctdd::lock::{Kind, Lock, Ran, RunResult, Sealed, Violation};
    use std::path::{Path, PathBuf};

    const LAW: &str = include_str!("../../../ctdd/tests/laws/pricing.law");
    const SPEC: &str = include_str!("../../../ctdd/tests/laws/pricing.spec");
    const TEST_FILE: &str = "crates/a/tests/t.rs";
    const TEST_SRC: &str =
        "// CTDD: REF-01\n#[test]\nfn discount_above_half_is_refused() {\n    assert!(false);\n}\n";
    const SYMBOL: &str = "crates/a/tests/t.rs#discount_above_half_is_refused";
    const STATE: &str = "{\"tasks\": {\"T-1\": {\"status\": \"done\"}}}\n";

    fn repo(tag: &str, files: &[(&str, &str)]) -> PathBuf {
        let d = std::env::temp_dir().join(format!("arbitre-st163-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        git(&d, &["init", "-q", "-b", "main"]);
        commit(&d, files, "base");
        d
    }

    fn commit(d: &Path, files: &[(&str, &str)], msg: &str) -> String {
        for (rel, text) in files {
            let p = d.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        git(d, &["add", "-A"]);
        git(d, &["commit", "-q", "-m", msg]);
        rev(d)
    }

    /// The body hash codegraph gives the test `name` of `src`.
    fn body_hash(src: &str, name: &str) -> String {
        let idx = extract_rust(src);
        let sym = idx
            .symbols
            .iter()
            .find(|s| s.symbol_id == name)
            .expect("symbol");
        sym.body_hash.clone()
    }

    fn cited() -> Vec<String> {
        vec!["REF-01".into()]
    }

    fn skeleton_files() -> [(&'static str, &'static str); 4] {
        [
            ("laws/pricing.law", LAW),
            ("laws/pricing.spec", SPEC),
            (TEST_FILE, TEST_SRC),
            (".ctdd/stories/ST-9/state.json", STATE),
        ]
    }

    fn viol(subject: &str, kind: Kind, detail: &str) -> Violation {
        Violation {
            subject: subject.into(),
            kind,
            detail: detail.into(),
        }
    }

    #[test]
    fn a_skeleton_with_a_passing_sealed_test_is_refused_vacuous_red() {
        let d = repo("vacuous", &skeleton_files());
        let head = rev(&d);
        let passes = |_: &Path, t: &[Sealed]| {
            t.iter()
                .map(|s| RunResult {
                    test: s.symbol.clone(),
                    outcome: Ran::Passed,
                })
                .collect()
        };
        let got = seal_skeleton(&d, &head, &cited(), &passes).unwrap_err();
        assert_eq!(got, [viol(SYMBOL, Kind::VacuousRed, "")]);
    }

    #[test]
    fn an_all_red_skeleton_is_sealed_with_real_body_hashes_and_file_hashes() {
        let d = repo("red", &skeleton_files());
        let head = rev(&d);
        let fails = |_: &Path, t: &[Sealed]| {
            t.iter()
                .map(|s| RunResult {
                    test: s.symbol.clone(),
                    outcome: Ran::Failed,
                })
                .collect()
        };
        let got = seal_skeleton(&d, &head, &cited(), &fails).unwrap();
        let hash = body_hash(TEST_SRC, "discount_above_half_is_refused");
        assert_eq!(
            got.tests,
            [Sealed {
                symbol: SYMBOL.into(),
                body_hash: hash
            }]
        );
        let files = [
            ("laws/pricing.law".to_string(), sha256_hex(LAW.as_bytes())),
            ("laws/pricing.spec".to_string(), sha256_hex(SPEC.as_bytes())),
        ];
        assert_eq!(got.files, files);
    }

    #[test]
    fn lock_round_trips_through_json() {
        let d = repo("round", &[(".ctdd/stories/ST-9/state.json", STATE)]);
        let lock = Lock {
            tests: vec![Sealed {
                symbol: SYMBOL.into(),
                body_hash: "h1".into(),
            }],
            files: vec![("laws/pricing.law".into(), "h2".into())],
        };
        let path = d.join(".ctdd/stories/ST-9/state.json");
        store_lock(&d, "ST-9", &lock).unwrap();
        let once = std::fs::read_to_string(&path).unwrap();
        store_lock(&d, "ST-9", &lock).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), once);
        assert_eq!(lock_from_json(&once), Some(lock));
        assert!(once.contains("\"T-1\""), "{once}");
    }

    fn law_repo(tag: &str) -> (PathBuf, String) {
        let files = [
            ("laws/chantier.law", "one\n"),
            ("crates/a/src/x.rs", "fn x() {}\n"),
        ];
        let d = repo(tag, &files);
        let base = rev(&d);
        (d, base)
    }

    fn lock_of_law() -> Lock {
        Lock {
            tests: vec![],
            files: vec![("laws/chantier.law".into(), sha256_hex(b"one\n"))],
        }
    }

    #[test]
    fn the_law_is_locked() {
        let (d, base) = law_repo("law");
        let head = commit(&d, &[("laws/chantier.law", "two\n")], "edit the law");
        let allowed = ["crates/a/src/x.rs".to_string()];
        let got = code_violations(&d, "ST-9", &lock_of_law(), (&base, &head), &allowed);
        assert_eq!(got, [viol("laws/chantier.law", Kind::LawLocked, "")]);
    }

    #[test]
    fn outside_the_plan() {
        let (d, base) = law_repo("outside");
        let changes = [
            ("crates/b/src/y.rs", "fn y() {}\n"),
            ("crates/a/src/x.rs", "fn x() { 1; }\n"),
            (".ctdd/stories/ST-9/state.json", STATE),
            ("Cargo.lock", "# lock\n"),
        ];
        let head = commit(&d, &changes, "code");
        let allowed = ["crates/a/src/x.rs".to_string()];
        let got = code_violations(&d, "ST-9", &lock_of_law(), (&base, &head), &allowed);
        assert_eq!(got, [viol("crates/b/src/y.rs", Kind::FileOutside, "")]);
    }

    #[test]
    fn an_edited_sealed_test_is_found_by_its_body_hash_in_the_head() {
        let d = repo("edited", &skeleton_files());
        let base = rev(&d);
        let lock = Lock {
            tests: vec![Sealed {
                symbol: SYMBOL.into(),
                body_hash: body_hash(TEST_SRC, "discount_above_half_is_refused"),
            }],
            files: vec![],
        };
        let edited = TEST_SRC.replace("assert!(false)", "assert!(true)");
        let head = commit(&d, &[(TEST_FILE, &edited)], "weaken the test");
        let allowed = [TEST_FILE.to_string()];
        let got = code_violations(&d, "ST-9", &lock, (&base, &head), &allowed);
        let now = body_hash(&edited, "discount_above_half_is_refused");
        let detail = format!("{} -> {now}", lock.tests[0].body_hash);
        assert_eq!(got, [viol(SYMBOL, Kind::SealedChanged, &detail)]);
    }
}
