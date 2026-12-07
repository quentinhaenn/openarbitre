//! Store-level tests of `agents.terminal.open` and `close` (ST-51 RG-ST51-1.1, 1.3; matrix rows
//! 1 to 6, 13, 17). `SimLauncher` plays the tool; sessions are the orchestrator's (the shortest
//! way to a started session).

use std::path::PathBuf;

use arbitre_agents::launcher::SimLauncher;
use arbitre_core::{Author, LocalBoxFuture, Module, ModuleStore, SimClock, SimForge, SimRepo};

use super::*;
use crate::store::block_on;

struct O {
    store: arbitre_sqlite::SqliteStore,
    clock: SimClock,
    sim: SimLauncher,
    agents: Agents<SimRepo>,
}

fn o(tag: &str) -> O {
    let sim = SimLauncher::new();
    let dir: PathBuf =
        std::env::temp_dir().join(format!("arbitre-term-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let repo = SimRepo::default();
    repo.add("/r", "main", "h1");
    O {
        store: crate::store::open(&dir.join("s.db")).expect("store"),
        agents: Agents::new(repo, SimForge::default())
            .with_data(dir)
            .with_launcher(sim.clone()),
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

impl O {
    fn call(&self, name: &str, kv: &[(&str, &str)]) -> Result<Value, ActionError> {
        self.clock.advance(1);
        let author = Author::UiUser;
        let ctx = Context {
            author,
            clock: &self.clock,
            store: ModuleStore::new(&self.store, "agents", author, &self.clock),
            ai: None,
            caller: None,
        };
        let run: LocalBoxFuture<'_, _> = self.agents.execute(name, val(kv), &ctx);
        block_on(run).expect("ready")
    }

    /// A started session with the tool's `status`/`state`/`waiting_for` words.
    fn session(&self, words: (&str, &str, &str)) -> (String, String) {
        let out = self
            .call(
                "agents.orchestrator.start",
                &[("project", "acme"), ("repo", "/r")],
            )
            .unwrap();
        let id = txt(&out, "session");
        self.sim
            .script(&format!("oa-{id}"), 0, words.0, words.1, words.2);
        self.call("agents.session.refresh", &[]).unwrap();
        (id, txt(&out, "copy"))
    }

    fn open(&self, session: &str) -> Result<Value, ActionError> {
        self.call(OPEN_NAME, &[("session", session)])
    }

    fn records(&self) -> Vec<(String, arbitre_core::RecordState)> {
        let ctx = ModuleStore::new(&self.store, "agents", Author::UiUser, &self.clock);
        let rows = block_on(ctx.records("terminal")).expect("ready");
        rows.expect("loads")
            .into_iter()
            .filter(|(_, st)| st.status == arbitre_core::Status::Present)
            .collect()
    }
}

const OPEN_NAME: &str = "agents.terminal.open";

fn id_of(e: Result<Value, ActionError>) -> String {
    e.expect_err("a refusal").id().to_string()
}

#[test]
fn a_live_session_opens_with_the_launchers_command_and_a_record() {
    let f = o("open");
    f.sim.set_attach("/bin/cat", &["-u"]);
    for (i, words) in [
        ("busy", "", ""),
        ("", "blocked", "permission prompt"),
        ("idle", "", ""),
    ]
    .into_iter()
    .enumerate()
    {
        let (id, copy) = f.session(words);
        let out = f.open(&id).unwrap();
        let terminal = txt(&out, "terminal");
        assert_eq!(terminal.len(), 32, "{terminal}");
        assert!(terminal_id_ok(&terminal));
        assert_eq!(txt(&out, "session"), id);
        assert_eq!(txt(&out, "program"), "/bin/cat");
        assert_eq!(txt(&out, "cwd"), copy);
        let Some(Value::List(args)) = (match &out {
            Value::Object(o) => o.get("args").cloned(),
            _ => None,
        }) else {
            panic!("args")
        };
        // The sim reference is `sim-<n>`: the nth launch.
        assert_eq!(
            args,
            [
                Value::Str("-u".into()),
                Value::Str(format!("sim-{}", i + 1))
            ]
        );
        let rec = f.records();
        assert_eq!(rec.len(), i + 1);
        let (_, st) = rec.iter().find(|(r, _)| *r == terminal).expect("record");
        assert_eq!(st.text("session").as_deref(), Some(id.as_str()));
        assert!(
            st.text("opened_at")
                .is_some_and(|t| t.parse::<u64>().is_ok())
        );
        assert_eq!(st.text("closed_at"), None);
        // One orchestrator per project: retire to free the name for the next loop.
        f.call("agents.orchestrator.retire", &[("project", "acme")])
            .unwrap();
    }
}

#[test]
fn a_session_that_cannot_be_entered_is_refused_and_nothing_is_written() {
    let f = o("refuse");
    f.sim.set_attach("/bin/cat", &[]);
    let (stopped, _) = f.session(("", "stopped", ""));
    assert_eq!(id_of(f.open(&stopped)), "terminal_session_invalid");
    let msg = format!("{:?}", f.open(&stopped).unwrap_err());
    assert!(msg.contains("stopped"), "{msg}");
    assert_eq!(id_of(f.open("s-nope")), "terminal_session_invalid");
    assert_eq!(id_of(f.open("")), "terminal_session_invalid");
    // Released: its record stays but it no longer counts.
    f.call("agents.orchestrator.retire", &[("project", "acme")])
        .unwrap();
    assert_eq!(id_of(f.open(&stopped)), "terminal_session_invalid");
    assert_eq!(f.records().len(), 0);
}

#[test]
fn a_launcher_without_attach_cannot_be_entered() {
    let f = o("noattach");
    let (id, _) = f.session(("busy", "", ""));
    assert_eq!(id_of(f.open(&id)), "terminal_session_invalid");
    assert_eq!(f.records().len(), 0);
}

#[test]
fn attach_ok_rows() {
    use State::*;
    for s in [Active, WaitingPermission, Inactive] {
        assert_eq!(attach_ok(s, true, Some("ab12")), Ok(()), "{s:?}");
    }
    for s in [Stopped, NotFound, Unknown] {
        let e = attach_ok(s, true, Some("ab12")).unwrap_err();
        assert!(e.contains(s.as_str()), "{e}");
    }
    assert!(attach_ok(Active, false, Some("ab12")).is_err());
    for bad in [None, Some(""), Some("-x"), Some("--help")] {
        assert!(attach_ok(Active, true, bad).is_err(), "{bad:?}");
    }
}

#[test]
fn the_ids_a_close_accepts() {
    assert!(terminal_id_ok(&"a0".repeat(16)));
    for bad in [
        "".to_string(),
        "a0".repeat(15),
        "a0".repeat(17),
        "A0".repeat(16),
        "g0".repeat(16),
        format!("{}/", "a".repeat(31)),
    ] {
        assert!(!terminal_id_ok(&bad), "{bad}");
    }
}

#[test]
fn close_writes_the_end_once_and_only_for_an_open_terminal() {
    let f = o("close");
    f.sim.set_attach("/bin/cat", &[]);
    let (id, _) = f.session(("busy", "", ""));
    let t = txt(&f.open(&id).unwrap(), "terminal");
    let close =
        |t: &str, r: &str| f.call("agents.terminal.close", &[("terminal", t), ("reason", r)]);
    // A reason outside the six words is a usage error and writes nothing.
    assert_eq!(close(&t, "because").unwrap_err().id(), "input_invalid");
    assert_eq!(f.records()[0].1.text("closed_at"), None);
    assert_eq!(txt(&close(&t, "window").unwrap(), "result"), "closed");
    let st = &f.records()[0].1;
    assert_eq!(st.text("reason").as_deref(), Some("window"));
    assert!(
        st.text("closed_at")
            .is_some_and(|t| t.parse::<u64>().is_ok())
    );
    // Once: the second end, an unknown id and a malformed one.
    assert_eq!(id_of(close(&t, "closed")), "terminal_unknown");
    assert_eq!(id_of(close(&"b1".repeat(16), "closed")), "terminal_unknown");
    assert_eq!(id_of(close("../x", "closed")), "terminal_unknown");
    assert_eq!(f.records()[0].1.text("reason").as_deref(), Some("window"));
}

#[test]
fn the_actions_are_for_the_pilot_only() {
    let d = descriptors();
    let names: Vec<&str> = d.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, [OPEN, CLOSE]);
    assert!(d.iter().all(|a| a.pilot_only && a.mutating));
    assert_eq!(
        REASONS,
        ["closed", "exited", "window", "idle", "shutdown", "failed"]
    );
}
