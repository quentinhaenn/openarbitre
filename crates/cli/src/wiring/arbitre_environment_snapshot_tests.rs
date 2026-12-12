//! ST-180: a change of the calendar bindings drops the calendar snapshot (R-SNAP-8).

use arbitre_core::{Author, Change, ModuleStore, Principal, SimClock, Value, ready};
use arbitre_plan::calsnap;

use super::*;
use crate::modules::snapshot;

const ACCOUNT: &str = "employer:a@x.com:primary";

struct Fx {
    store: SqliteStore,
    modules: crate::modules::Modules,
}

fn fx(tag: &str) -> Fx {
    let dir = std::env::temp_dir().join(format!("arbitre-envsnap-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    Fx {
        store: crate::store::open(&dir.join("s.db")).expect("store"),
        modules: Vec::new(),
    }
}

impl Fx {
    fn env(&self) -> Env<'_> {
        Env {
            store: &self.store,
            clock: &crate::clock::SystemClock,
            author: Author::UiUser,
            modules: &self.modules,
            principal: Principal::Pilot,
        }
    }

    fn seed(&self) {
        let clock = SimClock::new(1);
        let view = ModuleStore::new(&self.store, "plan", Author::System, &clock);
        let changes: Vec<_> = [
            ("body", "[]"),
            ("account", ACCOUNT),
            ("status", "ok"),
            ("version", "1"),
            ("fetched_at", "1"),
        ]
        .iter()
        .map(|(k, v)| {
            let c = Change::field(k, v.as_bytes());
            (calsnap::CATEGORY.to_string(), calsnap::KEY.to_string(), c)
        })
        .collect();
        ready(view.apply(&changes)).expect("seeded");
    }

    fn has_snapshot(&self) -> bool {
        let clock = SimClock::new(1);
        let view = ModuleStore::new(&self.store, "plan", Author::System, &clock);
        snapshot::read(&view, calsnap::KEY, ACCOUNT)
            .expect("read")
            .is_some()
    }
}

#[test]
fn a_disconnect_drops_the_snapshot() {
    let f = fx("disc");
    let b = Binding {
        account: Some("a@x.com".into()),
        calendars: vec![],
    };
    write_binding(&f.env(), "employer", &b).expect("bound");
    f.seed();
    assert!(f.has_snapshot());
    let rows = resolve(
        &["a@x.com".to_string()],
        &read_bindings(&f.env()).expect("read"),
    );
    let done = disconnect_with("employer", &rows, &f.env(), |_| Some(true));
    assert!(done.is_ok());
    assert!(!f.has_snapshot());
}

#[test]
fn a_new_binding_or_other_calendars_drop_the_snapshot() {
    let f = fx("bind");
    f.seed();
    let b = Binding {
        account: Some("a@x.com".into()),
        calendars: vec!["team@x.com".into()],
    };
    write_binding(&f.env(), "employer", &b).expect("bound");
    assert!(
        !f.has_snapshot(),
        "connect and calendars.set both write a binding"
    );
    let _ = Value::Bool(true);
}
