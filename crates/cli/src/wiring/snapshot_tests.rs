//! ST-178: the snapshot helper against a real store (`.ctdd/stories/ST-178/01_story.md`).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use arbitre_core::{Author, ModuleStore, Position, SimClock, Store, Value, ready};
use arbitre_sqlite::SqliteStore;

use super::*;
use crate::serve::refresh::Flights;

const MAX: u64 = 100_000;

fn dir(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "arbitre-snap-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("temp dir");
    d
}

fn open(path: &Path) -> SqliteStore {
    crate::store::open(path).expect("store")
}

fn writes(s: &SqliteStore) -> usize {
    ready(s.writes_since(Position::START))
        .expect("writes")
        .len()
}

fn go(
    s: &SqliteStore,
    flights: &Flights,
    env: &str,
    account: &str,
    now: u64,
    force: bool,
    fetch: impl FnOnce() -> Result<String, String>,
) -> Value {
    let clock = SimClock::new(now);
    let view = ModuleStore::new(s, "prs", Author::System, &clock);
    let req = Req {
        action: "prs.refresh",
        environment: env,
        account,
        now,
        max_age: MAX,
        force,
    };
    refresh(&view, flights, &req, fetch).expect("refresh answers")
}

fn get(s: &SqliteStore, env: &str, account: &str) -> Option<Snapshot> {
    let clock = SimClock::new(0);
    read(
        &ModuleStore::new(s, "prs", Author::System, &clock),
        env,
        account,
    )
    .expect("read")
}

fn field(v: &Value, k: &str) -> Value {
    let Value::Object(o) = v else {
        panic!("not an object: {v:?}")
    };
    o.get(k)
        .unwrap_or_else(|| panic!("no {k} in {v:?}"))
        .clone()
}

#[test]
fn a_refresh_skips_under_the_max_age_runs_after_it_and_force_overrides() {
    let s = open(&dir("age").join("s.db"));
    let (f, calls) = (Flights::new(), AtomicUsize::new(0));
    let at = |now, force| {
        go(&s, &f, "employer", "alice", now, force, || {
            calls.fetch_add(1, Ordering::SeqCst);
            Ok("[]".into())
        })
    };
    assert_eq!(field(&at(1_000, false), "ran"), Value::Bool(true));
    let skipped = at(1_000 + MAX - 1, false);
    assert_eq!(field(&skipped, "ran"), Value::Bool(false));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(field(&at(1_000 + MAX, false), "ran"), Value::Bool(true));
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert_eq!(field(&at(1_000 + MAX + 1, true), "ran"), Value::Bool(true));
    assert_eq!(calls.load(Ordering::SeqCst), 3);
}

#[test]
fn an_unchanged_body_keeps_its_version_and_writes_nothing_under_half_the_max_age() {
    let s = open(&dir("same").join("s.db"));
    let f = Flights::new();
    let a = |now| go(&s, &f, "employer", "alice", now, true, || Ok("A".into()));
    let first = a(0);
    assert_eq!(field(&first, "version"), Value::Int(1));
    let before = writes(&s);
    let again = a(MAX / 2 - 1);
    assert_eq!(field(&again, "wrote"), Value::Bool(false));
    assert_eq!(writes(&s), before, "no write for an unchanged body");
    assert_eq!(get(&s, "employer", "alice").unwrap().fetched_at, 0);
    // Older than half: the date is renewed, the version is not.
    let later = a(MAX / 2);
    assert_eq!(field(&later, "wrote"), Value::Bool(true));
    let snap = get(&s, "employer", "alice").unwrap();
    assert_eq!((snap.version, snap.fetched_at), (1, MAX / 2));
    // A changed body bumps the version by one.
    go(&s, &f, "employer", "alice", MAX, true, || Ok("B".into()));
    let snap = get(&s, "employer", "alice").unwrap();
    assert_eq!((snap.body.as_str(), snap.version), ("B", 2));
}

#[test]
fn a_failed_fetch_keeps_the_old_body_and_stores_a_scrubbed_capped_status() {
    let s = open(&dir("fail").join("s.db"));
    let f = Flights::new();
    go(&s, &f, "employer", "alice", 10, true, || Ok("GOOD".into()));
    let msg = format!("boom\u{7} ghp_abc123 Bearer sekret {}", "x".repeat(500));
    let r = go(&s, &f, "employer", "alice", 20, true, || Err(msg));
    assert_eq!(field(&r, "ran"), Value::Bool(true));
    let snap = get(&s, "employer", "alice").unwrap();
    assert_eq!(
        (
            snap.body.as_str(),
            snap.version,
            snap.fetched_at,
            snap.attempted_at
        ),
        ("GOOD", 1, 10, 20)
    );
    let words = snap.status.strip_prefix("failed:").expect("failed:<words>");
    assert!(words.starts_with("boom"), "{}", snap.status);
    assert!(words.chars().count() <= STATUS_CAP, "{}", snap.status.len());
    for banned in ["ghp_", "sekret", "\u{7}"] {
        assert!(!snap.status.contains(banned), "{banned}: {}", snap.status);
    }
}

#[test]
fn a_failure_on_a_never_fetched_environment_reads_as_an_empty_failed_snapshot() {
    let s = open(&dir("never").join("s.db"));
    assert_eq!(get(&s, "employer", "alice"), None);
    go(&s, &Flights::new(), "employer", "alice", 5, false, || {
        Err("down".into())
    });
    let snap = get(&s, "employer", "alice").unwrap();
    assert_eq!(
        (
            snap.body.as_str(),
            snap.version,
            snap.fetched_at,
            snap.status.as_str()
        ),
        ("", 0, 0, "failed:down")
    );
}

#[test]
fn a_body_holding_a_credential_is_refused_as_a_failed_fetch() {
    for body in [
        r#"{"t":"ghp_abc"}"#,
        "Authorization: Bearer abc",
        "github_pat_x",
    ] {
        let s = open(&dir("tok").join("s.db"));
        go(&s, &Flights::new(), "employer", "alice", 1, true, || {
            Ok("GOOD".into())
        });
        go(&s, &Flights::new(), "employer", "alice", 2, true, || {
            Ok(body.into())
        });
        let snap = get(&s, "employer", "alice").unwrap();
        assert_eq!((snap.body.as_str(), snap.version), ("GOOD", 1), "{body}");
        assert!(
            snap.status.starts_with("failed:"),
            "{body}: {}",
            snap.status
        );
        assert!(!snap.status.contains("abc"), "{}", snap.status);
    }
}

/// `fetch` that sleeps; `live` counts the fetches in progress, `peak` the most at once.
fn sleeper<'a>(
    live: &'a AtomicUsize,
    peak: &'a AtomicUsize,
    total: &'a AtomicUsize,
) -> impl FnOnce() -> Result<String, String> + 'a {
    move || {
        total.fetch_add(1, Ordering::SeqCst);
        let now = live.fetch_add(1, Ordering::SeqCst) + 1;
        peak.fetch_max(now, Ordering::SeqCst);
        thread::sleep(Duration::from_millis(300));
        live.fetch_sub(1, Ordering::SeqCst);
        Ok("[]".into())
    }
}

#[test]
fn two_environments_fetch_in_parallel_and_two_calls_on_one_make_one_fetch() {
    let path = dir("flight").join("s.db");
    open(&path);
    let f = Flights::new();
    let (live, peak, total) = (
        AtomicUsize::new(0),
        AtomicUsize::new(0),
        AtomicUsize::new(0),
    );
    let start = Instant::now();
    thread::scope(|sc| {
        for env in ["employer", "personal"] {
            sc.spawn(|| {
                let s = open(&path);
                go(&s, &f, env, "alice", 1, true, sleeper(&live, &peak, &total));
            });
        }
    });
    assert_eq!(total.load(Ordering::SeqCst), 2);
    assert_eq!(peak.load(Ordering::SeqCst), 2, "the environments overlap");
    assert!(start.elapsed() < Duration::from_millis(550), "serialized");

    let (live, peak, total) = (
        AtomicUsize::new(0),
        AtomicUsize::new(0),
        AtomicUsize::new(0),
    );
    thread::scope(|sc| {
        for i in 0..3 {
            sc.spawn({
                let (f, live, peak, total, path) = (&f, &live, &peak, &total, &path);
                move || {
                    thread::sleep(Duration::from_millis(60 * i));
                    let s = open(path);
                    go(
                        &s,
                        f,
                        "employer",
                        "alice",
                        2,
                        true,
                        sleeper(live, peak, total),
                    );
                }
            });
        }
    });
    assert_eq!(
        total.load(Ordering::SeqCst),
        1,
        "one fetch for the same environment"
    );
}

#[test]
fn a_snapshot_of_another_login_reads_as_never_fetched_and_a_removal_removes_it() {
    let s = open(&dir("acct").join("s.db"));
    let f = Flights::new();
    go(&s, &f, "employer", "alice", 1, true, || Ok("A".into()));
    assert_eq!(get(&s, "employer", "alice").unwrap().account, "alice");
    assert_eq!(get(&s, "employer", "bob"), None);
    assert_eq!(get(&s, "personal", "alice"), None, "per environment");
    // Refreshing under the new login starts over: bob never sees alice's version.
    go(&s, &f, "employer", "bob", 2, false, || Ok("A".into()));
    let snap = get(&s, "employer", "bob").unwrap();
    assert_eq!((snap.version, snap.account.as_str()), (1, "bob"));

    let clock = SimClock::new(3);
    remove(
        &ModuleStore::new(&s, "prs", Author::System, &clock),
        "employer",
    )
    .expect("remove");
    assert_eq!(get(&s, "employer", "bob"), None);
    go(&s, &f, "employer", "bob", 4, false, || Ok("A".into()));
    assert_eq!(
        get(&s, "employer", "bob").unwrap().version,
        1,
        "restarts after a removal"
    );
}

#[test]
fn two_connections_on_one_store_never_make_a_version_go_back() {
    let path = dir("two").join("s.db");
    let (s1, s2) = (open(&path), open(&path));
    let f = Flights::new();
    let mut seen = 0;
    for i in 0..10u64 {
        let (w, r) = if i % 2 == 0 { (&s1, &s2) } else { (&s2, &s1) };
        go(w, &f, "employer", "alice", i, true, || {
            Ok(format!("body{i}"))
        });
        let v = get(r, "employer", "alice").unwrap().version;
        assert_eq!(v, seen + 1, "round {i}");
        seen = v;
    }
}

#[test]
fn the_max_age_is_a_pilot_setting_in_seconds_with_a_120_second_default() {
    let key = |k: &str| (k == "snapshot.max_age").then(|| "45".to_string());
    assert_eq!(max_age_ms(key), 45_000);
    assert_eq!(max_age_ms(|_| None), 120_000);
    for bad in ["0", "-3", "\"x\"", "nope"] {
        assert_eq!(max_age_ms(|_| Some(bad.into())), 120_000, "{bad}");
    }
}

#[test]
fn a_rewrite_changes_the_body_keeps_the_fetch_time_and_needs_a_snapshot_of_the_account() {
    let s = open(&dir("rewrite").join("s.db"));
    let f = Flights::new();
    let clock = SimClock::new(9_000);
    let view = ModuleStore::new(&s, "prs", Author::System, &clock);
    let none = rewrite(&view, "employer", "alice", |_| Some("x".into())).unwrap();
    assert!(!none, "no snapshot, nothing written");
    go(&s, &f, "employer", "alice", 1_000, false, || {
        Ok("old".into())
    });
    assert!(!rewrite(&view, "employer", "bob", |_| Some("x".into())).unwrap());
    assert!(!rewrite(&view, "employer", "alice", |_| None).unwrap());
    assert!(rewrite(&view, "employer", "alice", |b| Some(format!("{b}+"))).unwrap());
    let got = get(&s, "employer", "alice").expect("snapshot");
    assert_eq!(
        (
            got.body.as_str(),
            got.version,
            got.fetched_at,
            got.status.as_str()
        ),
        ("old+", 2, 1_000, "ok")
    );
}
