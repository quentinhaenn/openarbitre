//! ST-251 T-4: red tests of the wiring of Vibe sessions (RG-2, 3, 5, 7, 8, 11). The tool is the
//! `SimLauncher`, the repository a `SimRepo`, the store a temporary one: no real tool, no
//! network, no real store. The fixture reuses the neighbours' helpers (`accept_cards`,
//! `one_world`, `txt`, `val`) and plants sessions as the wake tests do.

use std::path::{Path, PathBuf};

use anvil_agents::launcher::{LaunchSpec, Launcher, SimLauncher};
use anvil_agents::provider::{RunEnd, RunReport, Tokens};
use anvil_core::{Author, LocalBoxFuture, Module, Principal, SimClock, SimForge, SimRepo};

use super::super::chantier::tests::{accept_cards, one_world, txt, val};
use super::super::chantier::{SHOW, load, writes};
use super::super::end::release_session;
use super::*;
use crate::store::block_on;

const LAUNCH: &str = "agents.session.launch";
const LIST: &str = "agents.session.list";
const STOP: &str = "agents.session.stop";
const REFRESH: &str = "agents.session.refresh";
const ROLE_SET: &str = "agents.role.set";

/// A fixture: one project `p` owning `/r`, every card accepted, a simulated repository at `h1`
/// and a scripted tool.
struct F {
    dir: PathBuf,
    store: anvil_sqlite::SqliteStore,
    clock: SimClock,
    sim: SimLauncher,
    agents: Agents<SimRepo>,
}

fn fixture(tag: &str) -> F {
    fixture_with(tag, |_, _| {})
}

/// `fixture`, with the repositories `setup` adds to the `SimRepo` before it is moved.
fn fixture_with(tag: &str, setup: impl FnOnce(&SimRepo, &Path)) -> F {
    let dir = std::env::temp_dir().join(format!("anvil-run-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store = crate::store::open(&dir.join("s.db")).expect("store");
    accept_cards(&store, &["p", "unassigned"]);
    let repo = SimRepo::default();
    repo.add("/r", "main", "h1");
    setup(&repo, &dir);
    let sim = SimLauncher::new();
    let agents = Agents::new(repo, SimForge::default())
        .with_data(dir.clone())
        .with_launcher(sim.clone());
    F {
        dir,
        store,
        clock: SimClock::new(1_000_000),
        sim,
        agents,
    }
}

impl Drop for F {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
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

fn keys(v: &Value) -> &std::collections::BTreeMap<String, Value> {
    match v {
        Value::Object(o) => o,
        other => panic!("{other:?}"),
    }
}

/// A report with only `end` and `model` set: every absent fact stays absent.
fn bare(end: RunEnd) -> RunReport {
    RunReport {
        end,
        detail: String::new(),
        answer: String::new(),
        model: String::new(),
        runs: 1,
        tokens: None,
        cost_usd: None,
        ran_ms: None,
        denied: Vec::new(),
    }
}

impl F {
    fn ctx(&self, caller: Option<&str>) -> Context<'_, anvil_sqlite::SqliteStore> {
        self.clock.advance(1);
        let author = Author::UiUser;
        Context {
            projects: one_world(vec!["/r".into()]),
            author,
            clock: &self.clock,
            store: ModuleStore::new(&self.store, "agents", author, &self.clock),
            ai: None,
            principal: match caller {
                Some(c) => Principal::Agent {
                    session: Some(c.into()),
                },
                None => Principal::Pilot,
            },
        }
    }

    /// One call through the module, as the pilot or as an agent naming `caller`.
    fn call_as(
        &self,
        caller: Option<&str>,
        name: &str,
        input: Value,
    ) -> Result<Value, ActionError> {
        let ctx = self.ctx(caller);
        let run: LocalBoxFuture<'_, _> = self.agents.execute(name, input, &ctx);
        block_on(run).expect("ready")
    }

    fn call(&self, name: &str, kv: &[(&str, &str)]) -> Result<Value, ActionError> {
        self.call_as(None, name, val(kv, &[]))
    }

    fn launch(&self, kv: &[(&str, &str)]) -> Result<Value, ActionError> {
        self.call(LAUNCH, kv)
    }

    fn result(&self, id: &str) -> Result<Value, ActionError> {
        self.call(RESULT, &[("id", id)])
    }

    fn put(&self, category: &str, id: &str, fields: Vec<(&str, String)>) {
        let ctx = self.ctx(None);
        block_on(ctx.store.apply(&record(category, id, fields)))
            .expect("ready")
            .expect("applied");
    }

    fn field(&self, category: &str, id: &str, k: &str) -> String {
        let ctx = self.ctx(None);
        let st = block_on(ctx.store.state(category, id)).expect("ready");
        st.expect("loads")
            .and_then(|s| s.text(k))
            .unwrap_or_default()
    }

    /// A planted session `id` of chantier `c` on `tool`, in the copy `copy`: the tool lists it
    /// as `an-<id>`; returns its tool reference.
    fn plant(&self, id: &str, c: &str, tool: &str, copy: &str) -> String {
        std::fs::create_dir_all(copy).unwrap();
        let name = format!("an-{id}");
        let spec = LaunchSpec {
            name: name.clone(),
            copy: copy.into(),
            ..LaunchSpec::default()
        };
        let tool_ref = self.sim.launch(&spec).unwrap();
        self.sim.script(&name, 0, "busy", "blocked", "");
        self.put(
            "session",
            id,
            vec![
                ("chantier", c.into()),
                ("role", "story-writer".into()),
                ("repo", "/r".into()),
                ("copy", copy.into()),
                ("branch", format!("an/{c}/{id}")),
                ("base", "h1".into()),
                ("model", "sonnet".into()),
                ("model_source", "role".into()),
                ("tool", tool.into()),
                ("tool_ref", tool_ref.clone()),
                ("digest", "d".into()),
            ],
        );
        tool_ref
    }

    fn refresh(&self) {
        self.call(REFRESH, &[]).expect("refresh");
    }

    fn row(&self, id: &str) -> Value {
        let out = self.call(LIST, &[]).expect("list");
        let Value::List(rows) = keys(&out).get("sessions").expect("sessions") else {
            panic!("sessions")
        };
        rows.iter()
            .find(|r| txt(r, "id") == id)
            .expect("a row")
            .clone()
    }

    /// The work item `c` with its first `n` phases of the built-in cycle validated.
    fn up_to(&self, c: &str, n: usize) {
        let ctx = self.ctx(None);
        let gate = block_on(self.agents.launch_gate(&ctx, c, "/r", "story-writer", None))
            .expect("ready")
            .expect("gate");
        block_on(ctx.store.apply(&gate.writes))
            .expect("ready")
            .expect("applied");
        let key = anvil_agents::key::scoped("p", c);
        let st = block_on(load(&ctx.store, &key))
            .expect("ready")
            .expect("loads");
        let mut rec = st.expect("a record").rec;
        for _ in 0..n {
            let role = rec.phases[rec.current().unwrap()].roles[0].clone();
            let sub = rec.submit(&role, "s", 1).unwrap().next;
            rec = sub.decide("validate", 1).unwrap().next;
        }
        let w = writes(&key, &rec, vec![("project", "p".into())]);
        block_on(ctx.store.apply(&w))
            .expect("ready")
            .expect("applied");
    }
}

#[test]
fn an_explicit_model_overrides_the_declaration_and_is_stored_with_source_launch() {
    let f = fixture("model");
    f.call(
        ROLE_SET,
        &[
            ("role", "story-writer"),
            ("model", "sonnet"),
            ("effort", "low"),
        ],
    )
    .expect("declared");
    let out = f
        .launch(&[
            ("chantier", "c"),
            ("repo", "/r"),
            ("role", "story-writer"),
            ("model", "mistral-large-2"),
            ("effort", "xhigh"),
        ])
        .expect("started");
    let spec = f.sim.launched().pop().expect("a launch");
    assert_eq!(spec.model.as_deref(), Some("mistral-large-2"));
    assert_eq!(spec.effort.as_deref(), Some("xhigh"));
    let id = txt(&out, "session");
    assert_eq!(f.field("session", &id, "model"), "mistral-large-2");
    assert_eq!(f.field("session", &id, "model_source"), "launch");
    assert_eq!(f.field("session", &id, "effort"), "xhigh");
}

#[test]
fn an_invalid_model_is_refused_and_nothing_starts() {
    let f = fixture("model-bad");
    let long = "a".repeat(65);
    for (i, bad) in ["bad model", "-lead", long.as_str()].iter().enumerate() {
        let e = f
            .launch(&[
                ("chantier", &format!("c{i}")),
                ("repo", "/r"),
                ("role", "story-writer"),
                ("model", bad),
            ])
            .expect_err("a refusal");
        assert_eq!(e.id(), "model_invalid", "{bad:?}");
    }
    assert!(f.sim.launched().is_empty(), "nothing starts");
    let ctx = f.ctx(None);
    let n = block_on(ctx.store.records("session"))
        .expect("ready")
        .expect("loads")
        .len();
    assert_eq!(n, 0, "no session record");
}

#[test]
fn no_model_behaves_as_before() {
    let f = fixture("model-none");
    f.call(
        ROLE_SET,
        &[
            ("role", "story-writer"),
            ("model", "sonnet"),
            ("effort", "low"),
        ],
    )
    .expect("declared");
    let out = f
        .launch(&[("chantier", "c"), ("repo", "/r"), ("role", "story-writer")])
        .expect("started");
    let spec = f.sim.launched().pop().expect("a launch");
    assert_eq!(spec.model.as_deref(), Some("sonnet"));
    assert_eq!(spec.effort.as_deref(), Some("low"));
    let id = txt(&out, "session");
    assert_eq!(f.field("session", &id, "model"), "sonnet");
    assert_eq!(f.field("session", &id, "model_source"), "role");
    assert_eq!(f.field("session", &id, "tool"), "claude");
}

#[test]
fn the_record_tool_is_vibe_for_a_mistral_model_and_claude_otherwise() {
    // explicit
    let f = fixture("tool-explicit");
    let out = f
        .launch(&[
            ("chantier", "c"),
            ("repo", "/r"),
            ("role", "story-writer"),
            ("model", "mistral-large-2"),
        ])
        .expect("started");
    assert_eq!(f.field("session", &txt(&out, "session"), "tool"), "vibe");
    // declared
    let f = fixture("tool-declared");
    f.call(
        ROLE_SET,
        &[("role", "story-writer"), ("model", "mistral-medium-3")],
    )
    .expect("declared");
    let out = f
        .launch(&[("chantier", "c"), ("repo", "/r"), ("role", "story-writer")])
        .expect("started");
    assert_eq!(f.field("session", &txt(&out, "session"), "tool"), "vibe");
    // a Claude model, explicit
    let f = fixture("tool-claude");
    let out = f
        .launch(&[
            ("chantier", "c"),
            ("repo", "/r"),
            ("role", "story-writer"),
            ("model", "claude-sonnet-4"),
        ])
        .expect("started");
    assert_eq!(f.field("session", &txt(&out, "session"), "tool"), "claude");
}

#[test]
fn at_95_percent_a_mistral_launch_passes_and_a_claude_one_is_refused() {
    let f = fixture("quota");
    for (k, v) in [
        ("five_hour_pct", "95"),
        ("five_hour_resets", "9000000000000"),
        ("five_hour_at", "1000000"),
    ] {
        f.put("usage", "claude-code", vec![(k, v.into())]);
    }
    let agent = Some("s-agent");
    let out = f
        .call_as(
            agent,
            LAUNCH,
            val(
                &[
                    ("chantier", "c1"),
                    ("repo", "/r"),
                    ("role", "story-writer"),
                    ("model", "mistral-large-2"),
                ],
                &[],
            ),
        )
        .expect("the Mistral launch is not the Claude quota's");
    assert_eq!(txt(&out, "result"), "started");
    let e = f
        .call_as(
            agent,
            LAUNCH,
            val(
                &[
                    ("chantier", "c2"),
                    ("repo", "/r"),
                    ("role", "story-writer"),
                    ("model", "claude-sonnet-4"),
                ],
                &[],
            ),
        )
        .expect_err("a refusal");
    assert_eq!(e.id(), "quota_reserved");
}

#[test]
fn an_agent_may_name_a_mistral_model_only() {
    let f = fixture("agent-model");
    let agent = Some("s-agent");
    // a Claude model named by an agent is refused `model_reserved`, nothing starts
    let e = f
        .call_as(
            agent,
            LAUNCH,
            val(
                &[
                    ("chantier", "c1"),
                    ("repo", "/r"),
                    ("role", "story-writer"),
                    ("model", "claude-sonnet-4"),
                ],
                &[],
            ),
        )
        .expect_err("a refusal");
    assert_eq!(e.id(), "model_reserved");
    assert!(f.sim.launched().is_empty(), "no launch");
    {
        let ctx = f.ctx(None);
        let n = block_on(ctx.store.records("session"))
            .expect("ready")
            .expect("loads")
            .len();
        assert_eq!(n, 0, "no session record");
    }
    // a Mistral model named by an agent starts
    let out = f
        .call_as(
            agent,
            LAUNCH,
            val(
                &[
                    ("chantier", "c2"),
                    ("repo", "/r"),
                    ("role", "story-writer"),
                    ("model", "mistral-large-2"),
                ],
                &[],
            ),
        )
        .expect("the Mistral launch starts");
    assert_eq!(txt(&out, "result"), "started");
    // the pilot keeps the choice
    let out = f
        .launch(&[
            ("chantier", "c3"),
            ("repo", "/r"),
            ("role", "story-writer"),
            ("model", "claude-sonnet-4"),
        ])
        .expect("the pilot's launch starts");
    assert_eq!(txt(&out, "result"), "started");
}

#[test]
fn at_95_percent_a_role_declared_on_mistral_passes_without_a_model_input() {
    let f = fixture("quota-declared");
    f.call(
        ROLE_SET,
        &[("role", "story-writer"), ("model", "mistral-medium-3")],
    )
    .expect("declared");
    for (k, v) in [
        ("five_hour_pct", "95"),
        ("five_hour_resets", "9000000000000"),
        ("five_hour_at", "1000000"),
    ] {
        f.put("usage", "claude-code", vec![(k, v.into())]);
    }
    let out = f
        .call_as(
            Some("s-agent"),
            LAUNCH,
            val(
                &[("chantier", "c"), ("repo", "/r"), ("role", "story-writer")],
                &[],
            ),
        )
        .expect("the declared Mistral model is known before the gate");
    assert_eq!(txt(&out, "result"), "started");
    let spec = f.sim.launched().pop().expect("a launch");
    assert_eq!(spec.model.as_deref(), Some("mistral-medium-3"));
}

#[test]
fn read_only_rights_follow_the_role_card() {
    // (role, phases of the built-in cycle validated before the launch, read_only)
    for (role, n, want) in [
        ("devil-advocate", 1, true),
        ("reviewer", 4, true),
        ("codeur", 3, false),
        ("skeleton", 2, false),
    ] {
        let f = fixture(&format!("ro-{role}"));
        f.up_to("c", n);
        f.launch(&[("chantier", "c"), ("repo", "/r"), ("role", role)])
            .expect("started");
        let spec = f.sim.launched().pop().expect("a launch");
        assert_eq!(spec.read_only, want, "{role}");
    }
}

#[test]
fn the_result_gives_every_field_of_rg_11_with_literal_values() {
    let f = fixture_with("result-full", |repo, dir| {
        repo.add(dir.join("copy").to_str().unwrap(), "an/c/s-a", "h2");
    });
    let copy = f.dir.join("copy").display().to_string();
    f.plant("s-a", "c", "vibe", &copy);
    f.sim.set_report(
        "an-s-a",
        RunReport {
            end: RunEnd::Finished,
            detail: "done".into(),
            answer: "the answer".into(),
            model: "mistral-large-2".into(),
            runs: 3,
            tokens: Some(Tokens {
                input: 10,
                output: 20,
                cached: 5,
            }),
            cost_usd: Some(1.5),
            ran_ms: Some(7000),
            denied: vec!["Tool call denied: bash".into()],
        },
    );
    let out = f.result("s-a").expect("a result");
    let o = keys(&out);
    assert_eq!(txt(&out, "id"), "s-a");
    assert_eq!(txt(&out, "tool"), "vibe");
    assert_eq!(txt(&out, "end"), "finished");
    assert_eq!(txt(&out, "detail"), "done");
    assert_eq!(txt(&out, "answer"), "the answer");
    assert_eq!(txt(&out, "model"), "mistral-large-2");
    assert_eq!(num(&out, "runs"), 3);
    assert_eq!(num(&out, "tokens_in"), 10);
    assert_eq!(num(&out, "tokens_out"), 20);
    assert_eq!(num(&out, "tokens_cached"), 5);
    assert_eq!(txt(&out, "cost_usd"), "1.5");
    assert_eq!(num(&out, "ran_ms"), 7000);
    assert_eq!(
        o.get("denied"),
        Some(&Value::List(vec![Value::Str(
            "Tool call denied: bash".into()
        )]))
    );
    assert_eq!(o.get("handed_over"), Some(&Value::Bool(false)));
    assert_eq!(txt(&out, "copy"), copy);
    assert_eq!(txt(&out, "branch"), "an/c/s-a");
    assert_eq!(txt(&out, "base"), "h1");
    assert_eq!(txt(&out, "head"), "h2");
    assert_eq!(o.get("clean"), Some(&Value::Bool(true)));
}

#[test]
fn the_result_omits_absent_facts_and_says_unread_without_a_report() {
    let f = fixture("result-absent");
    let copy_a = f.dir.join("work/c/s-a").display().to_string();
    f.plant("s-a", "c", "vibe", &copy_a);
    f.sim.set_report(
        "an-s-a",
        RunReport {
            model: "mistral-x".into(),
            ..bare(RunEnd::Working)
        },
    );
    let copy_b = f.dir.join("work/c/s-b").display().to_string();
    f.plant("s-b", "c", "vibe", &copy_b);
    // a seen report without the optional facts: they are absent, never 0
    let out = f.result("s-a").expect("a result");
    let o = keys(&out);
    assert_eq!(txt(&out, "end"), "working");
    assert_eq!(txt(&out, "model"), "mistral-x");
    assert_eq!(num(&out, "runs"), 1);
    for k in [
        "tokens_in",
        "tokens_out",
        "tokens_cached",
        "cost_usd",
        "ran_ms",
        "denied",
        "head",
        "clean",
    ] {
        assert!(!o.contains_key(k), "{k} must be absent, got {out:?}");
    }
    // no report scripted: the tool gives none
    let out = f.result("s-b").expect("a result");
    let o = keys(&out);
    assert_eq!(txt(&out, "id"), "s-b");
    assert_eq!(txt(&out, "tool"), "vibe");
    assert_eq!(txt(&out, "end"), "unread");
    assert_eq!(o.get("handed_over"), Some(&Value::Bool(false)));
    for k in [
        "detail",
        "answer",
        "runs",
        "tokens_in",
        "tokens_out",
        "tokens_cached",
        "cost_usd",
        "ran_ms",
        "denied",
    ] {
        assert!(!o.contains_key(k), "{k} must be absent, got {out:?}");
    }
}

#[test]
fn the_result_says_handed_over_once_the_session_returned_something() {
    let f = fixture("result-handed");
    let copy = f.dir.join("work/c/s-a").display().to_string();
    f.plant("s-a", "c", "vibe", &copy);
    f.sim.set_report("an-s-a", bare(RunEnd::Finished));
    let out = f.result("s-a").expect("a result");
    assert_eq!(keys(&out).get("handed_over"), Some(&Value::Bool(false)));
    // a gesture the session deposited
    f.put(
        "gesture",
        "g-1",
        vec![
            ("form", "authorize".into()),
            ("session", "s-a".into()),
            ("chantier", "c".into()),
            ("verified", "1".into()),
            ("tool", "claude".into()),
            ("copy", "/c".into()),
            ("key", "k-g-1".into()),
        ],
    );
    let out = f.result("s-a").expect("a result");
    assert_eq!(keys(&out).get("handed_over"), Some(&Value::Bool(true)));
}

#[test]
fn the_result_refuses_an_unknown_id() {
    let f = fixture("result-unknown");
    let e = f.result("s-nope").expect_err("a refusal");
    assert_eq!(e.id(), "session_unknown");
}

#[test]
fn the_list_row_shows_the_run_end_and_its_alert() {
    let f = fixture("list-run");
    let cases = [
        ("s1", RunEnd::Quota, "quota", "run quota"),
        ("s2", RunEnd::Budget, "budget", "run budget"),
        ("s3", RunEnd::Failed, "failed", "run failed"),
        (
            "s4",
            RunEnd::Undetermined,
            "undetermined",
            "run undetermined",
        ),
        ("s5", RunEnd::Finished, "finished", ""),
        ("s6", RunEnd::Working, "working", ""),
    ];
    for (id, end, _, _) in &cases {
        let copy = f.dir.join(format!("work/c/{id}")).display().to_string();
        f.plant(id, "c", "vibe", &copy);
        f.sim.set_report(&format!("an-{id}"), bare(*end));
    }
    for (id, _, word, alert) in &cases {
        let row = f.row(id);
        assert_eq!(txt(&row, "run_end"), *word, "{id}");
        assert_eq!(txt(&row, "alert"), *alert, "{id}");
    }
}

#[test]
fn an_undetermined_session_is_unknown_stays_live_and_a_stop_settles_it() {
    let f = fixture("undetermined");
    let copy = f.dir.join("work/c/s-a").display().to_string();
    f.plant("s-a", "c", "vibe", &copy);
    f.refresh();
    assert_eq!(txt(&f.row("s-a"), "state"), "active");
    // the run is undetermined: the tool shows the word, the report says the end
    f.sim.script("an-s-a", 0, "undetermined", "", "");
    f.sim.set_report("an-s-a", bare(RunEnd::Undetermined));
    f.refresh();
    let row = f.row("s-a");
    assert_eq!(txt(&row, "state"), "unknown");
    assert_eq!(txt(&row, "lifecycle"), "running");
    assert_eq!(txt(&row, "run_end"), "undetermined");
    assert_eq!(txt(&row, "alert"), "run undetermined");
    // a stop settles it
    let out = f.call(STOP, &[("id", "s-a")]).expect("stopped");
    assert_eq!(txt(&out, "state"), "stopped");
    let row = f.row("s-a");
    assert_eq!(txt(&row, "state"), "stopped");
    assert_eq!(txt(&row, "lifecycle"), "ended");
}

#[test]
fn release_session_refuses_while_the_run_log_is_held_and_keeps_the_files() {
    let f = fixture("release");
    let id = "s-a";
    let dir = f.dir.join("sessions").join(id).join("vibe");
    std::fs::create_dir_all(&dir).unwrap();
    let log = dir.join("run.log");
    std::fs::write(&log, "log line").unwrap();
    f.put(
        "session",
        id,
        vec![
            ("chantier", "c".into()),
            ("model_source", "role".into()),
            ("tool", "vibe".into()),
        ],
    );
    let held = anvil_agents::lease::take(&log).expect("the lease is free");
    let ctx = f.ctx(None);
    let r = block_on(release_session(&f.dir, &ctx.store, id, None)).expect("ready");
    assert!(r.is_err(), "held: the release is refused");
    assert_eq!(std::fs::read_to_string(&log).unwrap(), "log line");
    assert!(dir.exists(), "the files stay");
    drop(held);
    let ctx = f.ctx(None);
    let r = block_on(release_session(&f.dir, &ctx.store, id, None)).expect("ready");
    assert!(r.is_ok(), "free: the release succeeds");
    assert!(!dir.exists(), "the files go");
    assert_eq!(f.field("session", id, "released"), "1");
}

#[test]
fn a_quota_end_shows_its_own_alert_and_a_finished_one_the_ended_word() {
    let f = fixture("run-alert");
    // ended, nothing handed back: the tool shows no status, state `failed`
    let copy = f.dir.join("work/c/s-a").display().to_string();
    f.plant("s-a", "c", "vibe", &copy);
    f.sim.script("an-s-a", 0, "", "failed", "");
    f.sim.set_report("an-s-a", bare(RunEnd::Quota));
    f.refresh();
    // RG-7: the run ended on quota, so the alert is `run quota`, not the ended word
    assert_eq!(txt(&f.row("s-a"), "alert"), "run quota");
    // ended on `finished` (status `idle`): the ended-without-return word stays
    let copy = f.dir.join("work/c/s-b").display().to_string();
    f.plant("s-b", "c", "vibe", &copy);
    f.sim.script("an-s-b", 0, "idle", "", "");
    f.sim.set_report("an-s-b", bare(RunEnd::Finished));
    f.refresh();
    assert_eq!(txt(&f.row("s-b"), "alert"), "ended without returning");
}

// ---- ST-253 RG-253-9: the why line of every launch ----

// CTDD: RG-253-9
#[test]
fn a_launch_keeps_its_why_line_and_the_reads_serve_it() {
    let f = fixture("rg253-why");
    let out = f
        .launch(&[("chantier", "c"), ("repo", "/r"), ("role", "planner")])
        .expect("started");
    let id = txt(&out, "session");
    // red against the stub: no why line is written at the reserve
    let why = "role planner, zone none, tests not sealed, callers unknown, failed passes 0, quota normal, tier 2 router";
    assert_eq!(f.field("session", &id, "why"), why);
    // agents.session.result serves it
    let out = f.result(&id).expect("a result");
    assert_eq!(txt(&out, "why"), why);
    // agents.chantier.show serves the why of the session holding the current attempt
    let out = f.call(SHOW, &[("chantier", "c")]).expect("show");
    assert_eq!(txt(&out, "why"), why);
}
