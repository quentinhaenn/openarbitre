//! ST-107 T-2: the Dispatcher on a real store (CASE-107-5 to 107-11, plus the forecast's
//! `plan.capacity.show` call). Test actions only: `arbitre.test.*`, `fake-a.*`.

use arbitre_core::{ActionError, Category, Position, Principal, Store, Value};

use super::{DispatchError, Dispatcher};
use crate::clock::SystemClock;
use crate::modules::{self, Modules};
use crate::store;

struct Fx {
    store: arbitre_sqlite::SqliteStore,
    modules: Modules,
}

fn fx(tag: &str) -> Fx {
    let dir = std::env::temp_dir().join(format!("arbitre-dispatch-{tag}-{}", std::process::id()));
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
        ("arbitre.test.echo", echo),
        ("arbitre.test.noop", obj(&[])),
        ("arbitre.test.read", obj(&[])),
        ("arbitre.test.group", obj(&[])),
        (
            "arbitre.test.relay",
            obj(&[("name", s("arbitre.test.noop"))]),
        ),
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
        "arbitre.test.echo",
        obj(&[("text", s("a"))]),
    );
    assert_eq!(got, Ok(want));
}

#[test]
fn input_is_checked_after_filling() {
    let f = fx("input");
    let r = f.call(&Principal::Pilot, "arbitre.test.echo", obj(&[]));
    assert_eq!(r, Err(DispatchError::Input("missing key \"text\"".into())));
    let r = f.call(
        &Principal::Pilot,
        "arbitre.test.noop",
        obj(&[("zzz", Value::Int(1))]),
    );
    assert_eq!(
        r,
        Err(DispatchError::Input("undeclared key \"zzz\"".into()))
    );
    let r = f.call(&Principal::Pilot, "arbitre.test.noop", Value::Int(1));
    assert!(matches!(r, Err(DispatchError::Fill(_))), "{r:?}");
    let r = f.call(&Principal::Pilot, "no.such", obj(&[]));
    assert_eq!(r, Err(DispatchError::Unknown("no.such".into())));
}

#[test]
fn output_mismatch_is_typed() {
    // CASE-107-6
    let f = fx("mismatch");
    let e = action_err(f.call(&Principal::Pilot, "arbitre.test.bad-output", obj(&[])));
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
    let raw = obj(&[("name", s("arbitre.test.noop")), ("bad", Value::Bool(true))]);
    let e = action_err(f.call(&Principal::Pilot, "arbitre.test.relay", raw));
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
    assert!(seen.iter().any(|n| n == "arbitre.test.write"), "{seen:?}");
    assert!(seen.iter().any(|n| n == "fake-a.put"), "{seen:?}");
    assert!(seen.iter().any(|n| n == "plan.add"), "{seen:?}");
    assert_eq!(f.log(), before);
}

#[test]
fn inner_call_inherits_agent_principal() {
    // CASE-107-9: the inner `test.caller` sees the session of the outer call.
    let f = fx("inherit");
    let raw = obj(&[("name", s("arbitre.test.caller"))]);
    let got = f.call(&agent("s1"), "arbitre.test.relay", raw.clone());
    assert_eq!(got, Ok(obj(&[("caller", s("s1"))])));
    let got = f.call(&Principal::LocalCli, "arbitre.test.relay", raw);
    assert_eq!(got, Ok(obj(&[])));
}

#[test]
fn inner_call_input_checked() {
    // CASE-107-10: the inner call breaks the callee's schema: refused, not executed.
    let f = fx("inner-input");
    let before = f.log();
    let raw = obj(&[
        ("name", s("arbitre.test.write")),
        ("key", s("k")),
        ("bad", Value::Bool(true)),
    ]);
    let e = action_err(f.call(&Principal::Pilot, "arbitre.test.relay", raw));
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
    let raw = obj(&[("name", s("arbitre.test.write")), ("key", s("k"))]);
    let r = f.call(&Principal::UntrustedClient, "arbitre.test.relay", raw);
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
