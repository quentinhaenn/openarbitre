//! ST-107 T-2: the Dispatcher on a real store (CASE-107-5 to 107-11, plus the forecast's
//! `plan.capacity.show` call). Test actions only: `anvil.test.*`, `fake-a.*`.

use anvil_core::{
    ActionError, Author, Category, Change, LocalChange, Position, Principal, RecordId, Store, Value,
};

use super::{DispatchError, Dispatcher};
use crate::clock::SystemClock;
use crate::modules::{self, Modules};
use crate::store;

struct Fx {
    store: anvil_sqlite::SqliteStore,
    modules: Modules,
}

fn fx(tag: &str) -> Fx {
    let dir = std::env::temp_dir().join(format!("anvil-dispatch-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    Fx {
        store: store::open(&dir.join("s.db")).expect("store"),
        modules: modules::all(),
    }
}

fn agent(s: &str) -> Principal {
    Principal::Agent {
        session: Some(s.into()),
    }
}

fn obj(pairs: &[(&str, Value)]) -> Value {
    Value::Object(
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect(),
    )
}

fn s(x: &str) -> Value {
    Value::Str(x.into())
}

impl Fx {
    fn call(&self, p: &Principal, name: &str, input: Value) -> Result<Value, DispatchError> {
        Dispatcher {
            modules: &self.modules,
            store: &self.store,
            clock: &SystemClock,
            author: p.author(),
        }
        .call(p, name, input)
    }

    /// Every write of the store, in log order.
    fn log(&self) -> Vec<String> {
        store::wait(self.store.writes_since(Position::START))
            .expect("log")
            .into_iter()
            .map(|(_, w)| format!("{w:?}"))
            .collect()
    }
}

fn action_err(r: Result<Value, DispatchError>) -> ActionError {
    match r {
        Err(DispatchError::Action(e)) => e,
        other => panic!("expected an action error, got {other:?}"),
    }
}

fn pilot_err(r: Result<Value, DispatchError>) -> ActionError {
    match r {
        Err(DispatchError::Pilot(e)) => e,
        other => panic!("expected a principal refusal, got {other:?}"),
    }
}

#[test]
fn same_raw_input_same_output_all_principals_paths() {
    // CASE-107-5: five actions, the same raw input, every principal that may run them.
    let f = fx("same");
    let echo = obj(&[("text", s("a"))]);
    let cases = [
        ("anvil.test.echo", echo),
        ("anvil.test.noop", obj(&[])),
        ("anvil.test.read", obj(&[])),
        ("anvil.test.group", obj(&[])),
        ("anvil.test.relay", obj(&[("name", s("anvil.test.noop"))])),
    ];
    for (name, raw) in cases {
        let pilot = f.call(&Principal::Pilot, name, raw.clone());
        assert!(pilot.is_ok(), "{name}: {pilot:?}");
        for p in [Principal::LocalCli, agent("s1"), Principal::UntrustedClient] {
            assert_eq!(f.call(&p, name, raw.clone()), pilot, "{name} as {p:?}");
        }
    }
    // the omitted flag and list are filled, once, by the Dispatcher
    let want = obj(&[
        ("text", s("a")),
        ("flag", Value::Bool(false)),
        ("tag", Value::List(vec![])),
        ("remark", s("echoed")),
    ]);
    let got = f.call(
        &Principal::Pilot,
        "anvil.test.echo",
        obj(&[("text", s("a"))]),
    );
    assert_eq!(got, Ok(want));
}

#[test]
fn input_is_checked_after_filling() {
    let f = fx("input");
    let r = f.call(&Principal::Pilot, "anvil.test.echo", obj(&[]));
    assert_eq!(r, Err(DispatchError::Input("missing key \"text\"".into())));
    let r = f.call(
        &Principal::Pilot,
        "anvil.test.noop",
        obj(&[("zzz", Value::Int(1))]),
    );
    assert_eq!(
        r,
        Err(DispatchError::Input("undeclared key \"zzz\"".into()))
    );
    let r = f.call(&Principal::Pilot, "anvil.test.noop", Value::Int(1));
    assert!(matches!(r, Err(DispatchError::Fill(_))), "{r:?}");
    let r = f.call(&Principal::Pilot, "no.such", obj(&[]));
    assert_eq!(r, Err(DispatchError::Unknown("no.such".into())));
}

#[test]
fn output_mismatch_is_typed() {
    // CASE-107-6
    let f = fx("mismatch");
    let e = action_err(f.call(&Principal::Pilot, "anvil.test.bad-output", obj(&[])));
    assert_eq!(
        (e.category(), e.id()),
        (Category::ToolError, "output_mismatch")
    );
}

#[test]
fn pilot_only_refused_before_write() {
    // CASE-107-7: `fake-a.approve` is mutating and pilot only; the refusal leaves the log alone.
    let f = fx("pilot-only");
    let before = f.log();
    for p in [Principal::LocalCli, agent("s1")] {
        let e = pilot_err(f.call(&p, "fake-a.approve", obj(&[("key", s("k"))])));
        assert_eq!(
            (e.category(), e.id()),
            (Category::Refusal, "pilot_only"),
            "{p:?}"
        );
        assert_eq!(f.log(), before, "{p:?}");
    }
    let ok = f.call(&Principal::Pilot, "fake-a.approve", obj(&[("key", s("k"))]));
    assert_eq!(ok, Ok(obj(&[])));
    assert_ne!(f.log(), before, "the pilot's call does write");
}

#[test]
fn usage_from_action_is_internal_error() {
    // CASE-107-8: `test.relay` with an undeclared key makes its inner call a usage error.
    let f = fx("usage");
    let raw = obj(&[("name", s("anvil.test.noop")), ("bad", Value::Bool(true))]);
    let e = action_err(f.call(&Principal::Pilot, "anvil.test.relay", raw));
    assert_eq!(
        (e.category(), e.id()),
        (Category::ToolError, "internal_error")
    );
    assert!(
        e.message().starts_with("action returned a usage error"),
        "{}",
        e.message()
    );
}

#[test]
fn untrusted_client_write_refused_no_store_change() {
    // Every mutating action of the build, with an empty input: refused first, nothing written.
    let f = fx("untrusted");
    let catalog = modules::catalog(&f.modules, |_| true).expect("catalog");
    let before = f.log();
    let mut seen = vec![];
    for a in catalog.actions().iter().filter(|a| a.mutating) {
        let want = if a.pilot_only {
            "pilot_only"
        } else {
            "principal_forbidden"
        };
        let e = pilot_err(f.call(&Principal::UntrustedClient, &a.name, obj(&[])));
        assert_eq!(
            (e.category(), e.id()),
            (Category::Refusal, want),
            "{}",
            a.name
        );
        seen.push(a.name.clone());
    }
    assert!(seen.iter().any(|n| n == "anvil.test.write"), "{seen:?}");
    assert!(seen.iter().any(|n| n == "fake-a.put"), "{seen:?}");
    assert!(seen.iter().any(|n| n == "plan.add"), "{seen:?}");
    assert_eq!(f.log(), before);
}

#[test]
fn inner_call_inherits_agent_principal() {
    // CASE-107-9: the inner `test.caller` sees the session of the outer call.
    let f = fx("inherit");
    let raw = obj(&[("name", s("anvil.test.caller"))]);
    let got = f.call(&agent("s1"), "anvil.test.relay", raw.clone());
    assert_eq!(got, Ok(obj(&[("caller", s("s1"))])));
    let got = f.call(&Principal::LocalCli, "anvil.test.relay", raw);
    assert_eq!(got, Ok(obj(&[])));
}

#[test]
fn inner_call_input_checked() {
    // CASE-107-10: the inner call breaks the callee's schema: refused, not executed.
    let f = fx("inner-input");
    let before = f.log();
    let raw = obj(&[
        ("name", s("anvil.test.write")),
        ("key", s("k")),
        ("bad", Value::Bool(true)),
    ]);
    let e = action_err(f.call(&Principal::Pilot, "anvil.test.relay", raw));
    assert_eq!(e.id(), "internal_error");
    assert!(
        e.message().contains("undeclared key \"bogus\""),
        "{}",
        e.message()
    );
    assert_eq!(f.log(), before, "the callee did not run");
}

#[test]
fn inner_call_untrusted_write_refused() {
    // CASE-107-11: an inner mutating call as `UntrustedClient`.
    let f = fx("inner-untrusted");
    let before = f.log();
    let raw = obj(&[("name", s("anvil.test.write")), ("key", s("k"))]);
    let r = f.call(&Principal::UntrustedClient, "anvil.test.relay", raw);
    let e = action_err(r);
    assert_eq!(
        (e.category(), e.id()),
        (Category::Refusal, "principal_forbidden")
    );
    assert_eq!(f.log(), before);
}

#[test]
fn forecast_capacity_call_passes_the_dispatcher() {
    // Scope note (05_devil.md): the forecast calls `plan.capacity.show` with `environment`,
    // which the schema must declare as an optional input.
    let f = fx("capacity");
    let got = f
        .call(
            &Principal::Pilot,
            "plan.capacity.show",
            obj(&[("environment", s("personal"))]),
        )
        .expect("environment is declared");
    let Value::Object(o) = got else {
        panic!("an object")
    };
    assert_eq!(o.get("mon"), Some(&Value::Int(0)), "{o:?}");
    let none = f.call(&Principal::Pilot, "plan.capacity.show", obj(&[]));
    assert!(none.is_ok(), "environment stays optional: {none:?}");
    let bad = f.call(
        &Principal::Pilot,
        "plan.capacity.show",
        obj(&[("environment", s("zzz"))]),
    );
    assert!(matches!(bad, Err(DispatchError::Input(_))), "{bad:?}");
}

// ---- ST-109: `refuse` and `prepare`, the one principal check and the one input path ----------

mod st109 {
    use anvil_core::{ActionDescriptor, Principal, Value};

    use super::{agent, obj, s};
    use crate::dispatch::{InputKind, PrepareError, prepare, refuse};
    use crate::modules::{self, Modules};

    fn action(pred: impl Fn(&ActionDescriptor) -> bool) -> ActionDescriptor {
        let c = modules::catalog(&modules::all(), |_| true).unwrap();
        c.actions().iter().find(|a| pred(a)).unwrap().clone()
    }

    fn prep(m: &Modules, input: Value) -> Result<Value, PrepareError> {
        prepare(m, &agent("s1"), "anvil.test.echo", input)
    }

    fn bad(m: &Modules, input: Value) -> (InputKind, String) {
        match prep(m, input) {
            Err(PrepareError::Input { kind, field, .. }) => (kind, field),
            r => panic!("not an input error: {r:?}"),
        }
    }

    #[test]
    fn refuse_needs_no_store_and_names_the_refusal() {
        let pilot = action(|a| a.pilot_only);
        assert_eq!(refuse(&pilot, &Principal::Pilot), Ok(()));
        for p in [Principal::LocalCli, agent("s1")] {
            assert_eq!(refuse(&pilot, &p).unwrap_err().id(), "pilot_only", "{p:?}");
        }
        let write = action(|a| a.mutating && !a.pilot_only);
        assert_eq!(
            refuse(&write, &Principal::UntrustedClient)
                .unwrap_err()
                .id(),
            "principal_forbidden"
        );
    }

    #[test]
    fn prepare_names_the_kind_and_the_field() {
        let m = modules::all();
        let with = |k: &str, v: Value| obj(&[("text", s("a")), (k, v)]);
        let cases = [
            (with("bogus", Value::Int(1)), InputKind::UnknownKey, "bogus"),
            (obj(&[]), InputKind::MissingKey, "text"),
            (
                obj(&[("text", Value::Int(1))]),
                InputKind::InvalidValue,
                "text",
            ),
            (
                with("count", Value::Int(101)),
                InputKind::InvalidValue,
                "count",
            ),
            (with("level", s("x")), InputKind::InvalidValue, "level"),
        ];
        for (input, kind, field) in cases {
            assert_eq!(bad(&m, input), (kind, field.to_string()));
        }
    }

    #[test]
    fn prepare_refuses_first_and_fills_defaults() {
        let m = modules::all();
        let pilot = action(|a| a.pilot_only);
        let r = prepare(&m, &agent("s1"), &pilot.name, Value::Int(1));
        assert!(
            matches!(&r, Err(PrepareError::Refused(e)) if e.id() == "pilot_only"),
            "{r:?}"
        );
        assert_eq!(
            prep(&m, Value::Int(1)),
            Err(PrepareError::NotObject("input must be an object".into()))
        );
        assert_eq!(
            prepare(&m, &agent("s1"), "no.such", obj(&[])),
            Err(PrepareError::UnknownAction("no.such".into()))
        );
        let ok = prep(&m, obj(&[("text", s("a"))])).unwrap();
        let want = obj(&[
            ("text", s("a")),
            ("flag", Value::Bool(false)),
            ("tag", Value::List(vec![])),
        ]);
        assert_eq!(ok, want);
    }
}

const TOKEN: &str = "kg-token";

/// Same token as `wiring/anvil/kg_tests.rs`: set once, before any session is proven.
fn use_token() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        // SAFETY: the value never changes; only token-proving tests read it.
        unsafe { std::env::set_var("ANVIL_SESSION_TOKEN", TOKEN) };
    });
}

fn seed_session(f: &Fx, id: &str, role: &str) {
    use sha2::{Digest, Sha256};
    use std::fmt::Write;
    let digest = Sha256::digest(TOKEN.as_bytes())
        .iter()
        .fold(String::new(), |mut a, b| {
            let _ = write!(a, "{b:02x}");
            a
        });
    let record = RecordId {
        module: "agents".into(),
        category: "session".into(),
        id: id.into(),
    };
    let stamp = anvil_agents::card::card_of(role, "")
        .map(anvil_agents::card::digest)
        .unwrap_or_default();
    let changes: Vec<LocalChange> = [
        ("digest", digest.as_str()),
        ("role", role),
        ("card", stamp.as_str()),
    ]
    .iter()
    .map(|(k, v)| LocalChange {
        record: record.clone(),
        change: Change::field(k, v.as_bytes()),
        author: Author::System,
    })
    .collect();
    store::block_on(f.store.apply_local(1_000, &changes))
        .expect("poll")
        .expect("session record");
}

#[test]
fn a_setup_session_is_refused_outside_its_list_by_the_dispatcher() {
    use_token();
    let f = fx("gate-setup");
    seed_session(&f, "s-1", "setup");
    let e = action_err(f.call(&agent("s-1"), "inbox.add", obj(&[("text", s("x"))])));
    assert_eq!(e.id(), "setup_forbidden");
}

#[test]
fn a_triager_is_refused_outside_its_four_by_the_dispatcher() {
    use_token();
    let f = fx("gate-triager");
    seed_session(&f, "s-2", "inbox-triager");
    let e = action_err(f.call(&agent("s-2"), "inbox.add", obj(&[("text", s("x"))])));
    assert_eq!(e.id(), "triage_forbidden");
    let listed = f.call(&agent("s-2"), "inbox.list", obj(&[]));
    assert!(listed.is_ok(), "{listed:?}");
}

/// ST-206 PR 1: no shipped card lists the three reads, so `confined` answers first (the
/// declared-repository check on a session is covered by `call_tests::st206_declared_in_execute`).
#[test]
fn st206_a_proven_session_of_a_shipped_role_is_refused_the_three_reads_by_its_card() {
    use_token();
    let f = fx("st206-reads");
    let reads = [
        (
            "repo.files",
            obj(&[("repo", s("/x")), ("rev", s("-x")), ("under", s(""))]),
        ),
        (
            "repo.file",
            obj(&[("repo", s("/x")), ("rev", s("-x")), ("path", s("a"))]),
        ),
        (
            "diff.excerpt",
            obj(&[
                ("repo", s("/x")),
                ("ref", s("-x")),
                ("path", s("a")),
                ("side", s("new")),
                ("start", Value::Int(1)),
                ("end", Value::Int(1)),
                ("context", Value::Int(0)),
            ]),
        ),
    ];
    for (i, (role, want)) in [
        ("inbox-triager", "triage_forbidden"),
        ("planner", "role_forbidden"),
    ]
    .into_iter()
    .enumerate()
    {
        let id = format!("s-206-{i}");
        seed_session(&f, &id, role);
        for (name, input) in &reads {
            let e = action_err(f.call(&agent(&id), name, input.clone()));
            assert_eq!(e.id(), want, "{role} {name}");
        }
    }
}
