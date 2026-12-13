//! ST-197 T-14, RG-197-14: the action `anvil.store.backup` through the foundation dispatcher.

use anvil_core::{Author, Principal, SimClock, Value};

use super::super::{Env, execute as run, object};
use super::*;

/// 2026-12-13T12:00:00Z.
const D13: u64 = 1_797_163_200_000;

fn go(
    tag: &str,
    clock: &SimClock,
    store: &anvil_sqlite::SqliteStore,
) -> Result<Value, ActionError> {
    let _ = tag;
    let env = Env {
        store,
        clock,
        author: Author::UiUser,
        modules: &Vec::new(),
        principal: Principal::Pilot,
    };
    run(NAME, Value::Object([].into()), &env)
}

fn store(tag: &str) -> (std::path::PathBuf, anvil_sqlite::SqliteStore) {
    let d = std::env::temp_dir().join(format!("anvil-store-backup-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let s = crate::store::open(&d.join("anvil.db")).expect("store");
    (d, s)
}

#[test]
fn the_action_is_pilot_only_and_names_the_copy_it_wrote() {
    let d = descriptors();
    assert_eq!(d.len(), 1);
    assert_eq!(
        (d[0].name.as_str(), d[0].pilot_only, d[0].mutating),
        (NAME, true, true)
    );
    let (dir, s) = store("named");
    let out = go("named", &SimClock::new(D13), &s).expect("copy");
    let want = dir.join("anvil.db.2026-12-13.bak");
    assert_eq!(
        out,
        object([("path", Value::Str(want.display().to_string()))])
    );
    assert!(want.exists());
}

#[test]
fn a_second_copy_the_same_day_is_refused_backup_exists() {
    let (_dir, s) = store("twice");
    let clock = SimClock::new(D13);
    go("twice", &clock, &s).expect("first");
    let e = go("twice", &clock, &s).expect_err("second");
    assert_eq!(e.id(), "backup_exists");
}
