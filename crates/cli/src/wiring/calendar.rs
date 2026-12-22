//! The `Agenda` port over Google Calendar (ST-10): conversions and the first stored account.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::OsString;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use anvil_calendar::client::{ClientConfig, lookup};
use anvil_calendar::google::{Change, Kind, NewBlock};
use anvil_calendar::{CalError, CalEvent, CalResponse, Curl, Google, Store, system_now};
use anvil_core::{Clock, LocalBoxFuture};
use anvil_plan::agenda::{Agenda, AgendaError, Block, Event, OwnBlock, Patch, Response};

use crate::clock::SystemClock;

/// What reads the events: one account, or the union over the environments (`union`).
/// Events with the environment of the row that listed them.
type Read = Box<dyn Fn(i64, i64) -> Result<Vec<(CalEvent, &'static str)>, CalError>>;

/// A write target: the `primary` of an account bound explicitly to an environment (ST-15b RG-9).
struct Target {
    environment: &'static str,
    account: String,
    google: Arc<Google>,
}

/// Reads the union; writes only to explicitly bound accounts' `primary`, never from the union read.
pub struct GoogleAgenda {
    read: Read,
    connected: Box<dyn Fn() -> bool>,
    /// Identity of the connected accounts and calendars (the snapshot's `account`).
    account: Box<dyn Fn() -> String>,
    targets: Box<dyn Fn() -> Vec<Target>>,
    /// Event id to the client that listed or wrote it: an id not seen in this run is `Refused`.
    owner: RefCell<HashMap<String, Arc<Google>>>,
}

impl GoogleAgenda {
    fn client(&self, id: &str) -> Result<Arc<Google>, AgendaError> {
        self.owner
            .borrow()
            .get(id)
            .cloned()
            .ok_or(AgendaError::Refused)
    }
}

impl Agenda for GoogleAgenda {
    fn connected(&self) -> bool {
        (self.connected)()
    }

    fn snapshotted(&self) -> bool {
        true
    }

    fn account(&self) -> String {
        (self.account)()
    }

    fn writable(&self, environment: &str) -> bool {
        (self.targets)()
            .iter()
            .any(|t| t.environment == environment)
    }

    fn kind(&self, environment: &str) -> &'static str {
        let targets = (self.targets)();
        let known = targets.iter().find(|t| t.environment == environment);
        match known.and_then(|t| t.google.kind()) {
            Some(Kind::Busy) => "plain",
            _ => "focusTime",
        }
    }

    fn events(&self, from: i64, to: i64) -> LocalBoxFuture<'_, Result<Vec<Event>, AgendaError>> {
        Box::pin(async move {
            let found = (self.read)(from, to).map_err(error)?;
            // An event read through both environments (one account bound to both) belongs to neither.
            let mut out: Vec<Event> = Vec::new();
            for (e, env) in found {
                match out.iter_mut().find(|o| o.id == e.id) {
                    Some(o) if o.environment.as_deref() != Some(env) => o.environment = None,
                    Some(_) => {}
                    None => out.push(Event {
                        environment: Some(env.into()),
                        ..event(e)
                    }),
                }
            }
            Ok(out)
        })
    }

    fn own_blocks(
        &self,
        from: i64,
        to: i64,
    ) -> LocalBoxFuture<'_, Result<Vec<OwnBlock>, AgendaError>> {
        Box::pin(async move {
            let targets = (self.targets)();
            let first = targets.first().ok_or(AgendaError::Refused)?;
            let deadline = first.google.deadline();
            let (mut out, mut seen) = (Vec::new(), HashSet::new());
            // One failing account fails the read: a partial list would make the rule create twice.
            let mut accounts = HashSet::new();
            for t in targets.iter().filter(|t| accounts.insert(&t.account)) {
                for e in t.google.events_until(from, to, deadline).map_err(error)? {
                    let Some(key) = e.own_key else { continue };
                    if !seen.insert(e.id.clone()) {
                        continue;
                    }
                    self.owner
                        .borrow_mut()
                        .insert(e.id.clone(), t.google.clone());
                    let environment = key_environment(&key).unwrap_or(t.environment);
                    out.push(OwnBlock {
                        id: e.id,
                        key,
                        title: e.title,
                        start: e.start,
                        end: e.end,
                        written: e.written,
                        environment: Some(environment.into()),
                    });
                }
            }
            Ok(out)
        })
    }

    fn update<'a>(
        &'a self,
        id: &'a str,
        patch: &'a Patch,
    ) -> LocalBoxFuture<'a, Result<(), AgendaError>> {
        Box::pin(async move {
            let change = Change {
                title: patch.title.as_deref(),
                span: patch.span,
            };
            self.client(id)?.patch(id, &change).map_err(error)
        })
    }

    fn create<'a>(&'a self, block: &'a Block) -> LocalBoxFuture<'a, Result<String, AgendaError>> {
        Box::pin(async move {
            let targets = (self.targets)();
            let env = block.environment.as_deref();
            // No explicit binding for the block's environment: nothing is sent.
            let t = (targets.iter().find(|t| Some(t.environment) == env))
                .ok_or(AgendaError::Refused)?;
            let new = NewBlock {
                key: &block.key,
                title: &block.title,
                start: block.start,
                end: block.end,
            };
            let (id, _kind) = t.google.insert(&new).map_err(error)?;
            self.owner.borrow_mut().insert(id.clone(), t.google.clone());
            Ok(id)
        })
    }

    fn delete<'a>(&'a self, id: &'a str) -> LocalBoxFuture<'a, Result<(), AgendaError>> {
        Box::pin(async move {
            self.client(id)?.delete(id).map_err(error)?;
            self.owner.borrow_mut().remove(id);
            Ok(())
        })
    }
}

fn event(e: CalEvent) -> Event {
    Event {
        id: e.id,
        start: e.start,
        end: e.end,
        all_day: e.all_day,
        response: match e.response {
            CalResponse::Accepted => Response::Accepted,
            CalResponse::Tentative => Response::Tentative,
            CalResponse::NoResponse => Response::NoResponse,
            CalResponse::Declined => Response::Declined,
        },
        free: e.free,
        own: e.own,
        title: e.title,
        environment: None,
    }
}

fn error(e: CalError) -> AgendaError {
    match e {
        CalError::Unreachable(_) => AgendaError::Unreachable,
        CalError::CredentialsUnavailable => AgendaError::CredentialsUnavailable,
        CalError::Refused => AgendaError::Refused,
    }
}

/// `$XDG_CONFIG_HOME/anvil`, else `$HOME/.config/anvil`.
pub fn config_dir() -> Option<PathBuf> {
    let var = |k| {
        std::env::var_os(k)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let base = var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|h| h.join(".config")))?;
    Some(base.join("anvil"))
}

/// `ANVIL_CALENDAR_STORE=file` picks the 0600 files, in a `test-actions` build only.
fn file_selected(over: Option<OsString>, allowed: bool) -> bool {
    allowed && over.is_some_and(|v| v == "file")
}

/// The login keychain on macOS, the 0600 files elsewhere (and when a test selects them).
pub fn store() -> Option<Store> {
    // A test build never opens the keychain: each new test binary would prompt (ST-222).
    #[cfg(test)]
    return Some(Store::memory());
    #[cfg(not(test))]
    {
        let file = file_selected(
            std::env::var_os("ANVIL_CALENDAR_STORE"),
            cfg!(feature = "test-actions"),
        );
        Some(Store::system(config_dir()?, file))
    }
}

/// The OAuth client configured on this device (env or `google-client.json`, ST-84 A-3).
pub fn client() -> Option<ClientConfig> {
    // SAFETY: `getuid` has no preconditions.
    let uid = unsafe { libc::getuid() };
    lookup(&config_dir()?, |k| std::env::var(k).ok(), uid)
}

/// The two environments, in the order of the union.
pub const ENVIRONMENTS: [&str; 2] = ["employer", "personal"];

/// What an environment reads: its account and calendar ids.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Binding {
    pub account: Option<String>,
    pub calendars: Vec<String>,
}

pub type Bindings = BTreeMap<String, Binding>;

const MIRROR: &str = "calendar-environments.json";

/// ponytail: the agenda is built before the store is open, so the bindings (record
/// `anvil/environment/<env>`) are mirrored here by every action that writes them; a binding
/// synced from another device is mirrored by the next `anvil.environment.show`.
pub fn mirror_read() -> Bindings {
    let text = config_dir().and_then(|d| std::fs::read_to_string(d.join(MIRROR)).ok());
    let v: serde_json::Value = text
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let mut out = Bindings::new();
    for env in ENVIRONMENTS {
        let b = &v[env];
        let calendars = b["calendars"].as_array().map(|l| {
            l.iter()
                .filter_map(|c| c.as_str().map(String::from))
                .collect()
        });
        out.insert(
            env.into(),
            Binding {
                account: b["account"].as_str().map(String::from),
                calendars: calendars.unwrap_or_default(),
            },
        );
    }
    out
}

/// The environment a block key ends with; `None` for a legacy key.
fn key_environment(key: &str) -> Option<&'static str> {
    ENVIRONMENTS
        .into_iter()
        .find(|e| key.ends_with(&format!("/{e}")))
}

pub fn mirror_write(b: &Bindings) {
    let Some(dir) = config_dir() else { return };
    let v: serde_json::Map<String, serde_json::Value> = b
        .iter()
        .map(|(k, b)| {
            (
                k.clone(),
                serde_json::json!({"account": b.account, "calendars": b.calendars}),
            )
        })
        .collect();
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(dir.join(MIRROR), serde_json::Value::Object(v).to_string());
}

/// One environment as the page and the read see it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub environment: &'static str,
    pub account: Option<String>,
    /// `account` is `employer`'s only because nothing is bound (ST-84 A-5).
    pub implicit: bool,
    pub calendars: Vec<String>,
    /// A credential for `account` exists on this device.
    pub connected: bool,
}

/// The environments from the bindings and the account index. A-5 holds only while no
/// environment is bound and the index holds exactly one account: that one is `employer`'s.
pub fn resolve(index: &[String], b: &Bindings) -> Vec<Row> {
    let none_bound = ENVIRONMENTS
        .iter()
        .all(|e| b.get(*e).is_none_or(|x| x.account.is_none()));
    ENVIRONMENTS
        .iter()
        .map(|&environment| {
            let own = b.get(environment).cloned().unwrap_or_default();
            let implicit = own.account.is_none()
                && environment == "employer"
                && none_bound
                && index.len() == 1;
            let account = own.account.or_else(|| implicit.then(|| index[0].clone()));
            let calendars = match (&account, own.calendars.is_empty()) {
                (None, _) => Vec::new(),
                (Some(_), true) => vec!["primary".to_string()],
                (Some(_), false) => own.calendars,
            };
            let connected = account.as_ref().is_some_and(|a| index.contains(a));
            Row {
                environment,
                account,
                implicit,
                calendars,
                connected,
            }
        })
        .collect()
}

type Make = Box<dyn Fn(&str, Vec<String>) -> Google>;
type Cache = Mutex<HashMap<(String, Vec<String>), Arc<Google>>>;

/// The bound accounts and their clients; a client is kept between calls (its access token with it).
struct Pool {
    store: Store,
    bindings: Box<dyn Fn() -> Bindings>,
    make: Make,
    cache: Cache,
}

impl Pool {
    fn client(&self, account: &str, calendars: Vec<String>) -> Arc<Google> {
        let key = (account.to_string(), calendars);
        let mut c = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        c.entry(key.clone())
            .or_insert_with(|| Arc::new((self.make)(&key.0, key.1.clone())))
            .clone()
    }

    fn rows(&self) -> Vec<Row> {
        resolve(&self.store.list().unwrap_or_default(), &(self.bindings)())
    }

    /// `primary` of each environment's account, bound explicitly and connected: an implicit
    /// binding is no target.
    fn targets(&self) -> Vec<Target> {
        let explicit = |r: &Row| r.connected && !r.implicit;
        let rows = self.rows().into_iter().filter(explicit);
        rows.filter_map(|r| {
            let account = r.account?;
            let google = self.client(&account, vec!["primary".into()]);
            Some(Target {
                environment: r.environment,
                account,
                google,
            })
        })
        .collect()
    }

    /// `<environment>:<account>:<calendars>` of each connected row, `;`-joined.
    fn account(&self) -> String {
        let row = |r: Row| {
            format!(
                "{}:{}:{}",
                r.environment,
                r.account.unwrap_or_default(),
                r.calendars.join(",")
            )
        };
        let rows: Vec<String> = self
            .rows()
            .into_iter()
            .filter(|r| r.connected)
            .map(row)
            .collect();
        rows.join(";")
    }

    fn read(&self, from: i64, to: i64) -> Result<Vec<(CalEvent, &'static str)>, CalError> {
        let mut events = Vec::new();
        let (mut first_error, mut answered, mut deadline) = (None, false, None);
        for row in self.rows().into_iter().filter(|r| r.connected) {
            let (account, environment) = (
                row.account.expect("connected has an account"),
                row.environment,
            );
            let google = self.client(&account, row.calendars);
            let end = *deadline.get_or_insert_with(|| google.deadline());
            match google.events_until(from, to, end) {
                Ok(e) => {
                    answered = true;
                    events.extend(e.into_iter().map(|e| (e, environment)));
                }
                Err(e) => first_error = first_error.or(Some(e)),
            }
        }
        match first_error {
            Some(e) if !answered => Err(e),
            _ => Ok(events),
        }
    }
}

/// Events of every connected environment, one shared deadline; one that fails leaves the
/// others answering, the first error is returned only when none answers.
pub fn union(
    store: Store,
    bindings: impl Fn() -> Bindings + 'static,
    make: impl Fn(&str, Vec<String>) -> Google + 'static,
) -> Box<dyn Agenda> {
    let listed = store.clone();
    let pool = Rc::new(Pool {
        store,
        bindings: Box::new(bindings),
        make: Box::new(make),
        cache: Cache::default(),
    });
    let reader = pool.clone();
    let identity = pool.clone();
    Box::new(GoogleAgenda {
        read: Box::new(move |from, to| reader.read(from, to)),
        connected: Box::new(move || listed.list().is_ok_and(|a| !a.is_empty())),
        account: Box::new(move || identity.account()),
        targets: Box::new(move || pool.targets()),
        owner: RefCell::default(),
    })
}

/// The union agenda, built even with no account: `connected` and the reads follow the index
/// per call, so a first connection is seen without a restart (ST-97).
pub fn agenda() -> Option<Box<dyn Agenda>> {
    let store = store()?;
    let for_google = store.clone();
    Some(union(store, mirror_read, move |account, cals| {
        Google::new(
            Box::new(Curl::system()),
            for_google.clone(),
            account,
            SystemClock.timezone(),
            Box::new(system_now),
        )
        .with_calendars(cals)
    }))
}

#[cfg(test)]
mod tests {
    #[test]
    fn st222_store_is_never_the_login_keychain() {
        assert!(!super::store().expect("store").is_keychain());
    }

    use std::sync::atomic::{AtomicUsize, Ordering};

    use anvil_calendar::Credential;
    use anvil_calendar::http::{Request, Response as Http, Transport, TransportError};
    use anvil_core::ready;

    use super::*;

    /// Answers the token call, then `events` with `page` for the account's reads.
    struct Fake {
        page: Result<String, u16>,
        reads: Arc<AtomicUsize>,
    }

    impl Transport for Fake {
        fn send(&self, r: &Request<'_>) -> Result<Http, TransportError> {
            if r.url.contains("/token") {
                let body = r#"{"access_token":"t","expires_in":3600}"#;
                return Ok(Http {
                    status: 200,
                    body: body.into(),
                });
            }
            self.reads.fetch_add(1, Ordering::SeqCst);
            Ok(match &self.page {
                Ok(b) => Http {
                    status: 200,
                    body: b.clone(),
                },
                Err(s) => Http {
                    status: *s,
                    body: "{}".into(),
                },
            })
        }
    }

    fn page(id: &str) -> String {
        format!(
            r#"{{"items":[{{"id":"{id}","summary":"S","start":{{"dateTime":"2026-12-07T09:00:00Z"}},"end":{{"dateTime":"2026-12-07T10:00:00Z"}}}}]}}"#
        )
    }

    fn cred() -> Credential {
        Credential {
            client_id: "cid".into(),
            client_secret: None,
            refresh_token: "rt".into(),
        }
    }

    const FROM: i64 = 1_796_601_600_000;
    const TO: i64 = 1_796_688_000_000;

    /// `a@x` answers `a`, `b@x` answers `b`; both credentials held. Returns the read counter.
    fn world(
        a: Result<String, u16>,
        b: Result<String, u16>,
        bound: Bindings,
    ) -> (Box<dyn Agenda>, Arc<AtomicUsize>) {
        let store = Store::memory();
        for acct in ["a@x.com", "b@x.com"] {
            store.save(acct, &cred()).unwrap();
        }
        let reads = Arc::new(AtomicUsize::new(0));
        let (r2, for_google) = (reads.clone(), store.clone());
        let agenda = union(
            store,
            move || bound.clone(),
            move |acct, cals| {
                let page = if acct == "a@x.com" {
                    a.clone()
                } else {
                    b.clone()
                };
                let fake = Fake {
                    page,
                    reads: r2.clone(),
                };
                Google::new(
                    Box::new(fake),
                    for_google.clone(),
                    acct,
                    jiff::tz::TimeZone::UTC,
                    Box::new(|| 0),
                )
                .with_calendars(cals)
            },
        );
        (agenda, reads)
    }

    fn both() -> Bindings {
        let bind = |a: &str| Binding {
            account: Some(a.into()),
            calendars: vec![],
        };
        Bindings::from([
            ("employer".into(), bind("a@x.com")),
            ("personal".into(), bind("b@x.com")),
        ])
    }

    fn ids(a: &dyn Agenda) -> Result<Vec<String>, AgendaError> {
        ready(a.events(FROM, TO)).map(|v| v.into_iter().map(|e| e.id).collect())
    }

    #[test]
    fn the_union_is_connected_once_an_account_exists() {
        let store = Store::memory();
        let a = union(store.clone(), Bindings::new, |_, _| unreachable!());
        assert!(!a.connected());
        store.save("a@x.com", &cred()).unwrap();
        assert!(a.connected());
    }

    #[test]
    fn the_union_holds_both_environments() {
        let (a, _) = world(Ok(page("ea")), Ok(page("eb")), both());
        assert_eq!(ids(&*a), Ok(vec!["ea".into(), "eb".into()]));
    }

    #[test]
    fn one_environment_failing_leaves_the_other_answering() {
        let (a, _) = world(Err(500), Ok(page("eb")), both());
        assert_eq!(ids(&*a), Ok(vec!["eb".into()]));
    }

    #[test]
    fn every_environment_failing_is_an_error_not_an_empty_day() {
        let (a, _) = world(Err(500), Err(503), both());
        assert_eq!(ids(&*a), Err(AgendaError::Unreachable));
    }

    #[test]
    fn a_binding_without_credential_here_is_skipped() {
        let mut b = both();
        b.get_mut("personal").unwrap().account = Some("gone@x.com".into());
        let (a, reads) = world(Ok(page("ea")), Ok(page("eb")), b);
        assert_eq!(ids(&*a), Ok(vec!["ea".into()]));
        assert_eq!(reads.load(Ordering::SeqCst), 1);
    }

    fn row(env: &'static str, account: Option<&str>, implicit: bool, cals: &[&str]) -> Row {
        Row {
            environment: env,
            account: account.map(String::from),
            implicit,
            calendars: cals.iter().map(|c| c.to_string()).collect(),
            connected: account.is_some(),
        }
    }

    #[test]
    fn a_single_account_with_no_binding_is_employers() {
        let index = vec!["a@x.com".to_string()];
        assert_eq!(
            resolve(&index, &Bindings::new()),
            [
                row("employer", Some("a@x.com"), true, &["primary"]),
                row("personal", None, false, &[]),
            ]
        );
    }

    #[test]
    fn the_default_does_not_apply_with_two_accounts_or_any_binding() {
        let two = vec!["a@x.com".to_string(), "b@x.com".to_string()];
        assert_eq!(resolve(&two, &Bindings::new())[0].account, None);
        let one = vec!["a@x.com".to_string()];
        let personal = Bindings::from([(
            "personal".into(),
            Binding {
                account: Some("a@x.com".into()),
                calendars: vec!["team@x.com".into()],
            },
        )]);
        assert_eq!(
            resolve(&one, &personal),
            [
                row("employer", None, false, &[]),
                row("personal", Some("a@x.com"), false, &["team@x.com"]),
            ]
        );
    }

    #[test]
    fn a_bound_account_missing_from_the_index_is_not_connected() {
        let b = Bindings::from([(
            "employer".into(),
            Binding {
                account: Some("a@x.com".into()),
                calendars: vec![],
            },
        )]);
        let r = &resolve(&[], &b)[0];
        assert_eq!(
            (r.account.as_deref(), r.connected),
            (Some("a@x.com"), false)
        );
    }

    #[test]
    fn the_store_selector_counts_only_in_a_test_build() {
        let file = Some(OsString::from("file"));
        assert!(file_selected(file.clone(), true));
        assert!(!file_selected(file, false));
        assert!(!file_selected(None, true));
        assert!(!file_selected(Some("keychain".into()), true));
    }

    #[test]
    fn errors_map_one_to_one() {
        assert_eq!(
            error(CalError::Unreachable("x".into())),
            AgendaError::Unreachable
        );
        assert_eq!(
            error(CalError::CredentialsUnavailable),
            AgendaError::CredentialsUnavailable
        );
        assert_eq!(error(CalError::Refused), AgendaError::Refused);
    }

    fn sample() -> CalEvent {
        CalEvent {
            id: "s".into(),
            title: "T".into(),
            start: 1,
            end: 2,
            all_day: false,
            response: CalResponse::Accepted,
            free: false,
            own: false,
            etag: String::new(),
            own_key: None,
            written: None,
        }
    }

    #[test]
    fn an_event_keeps_its_fields_and_no_environment() {
        let e = event(CalEvent {
            id: "e1".into(),
            start: 10,
            end: 20,
            all_day: true,
            response: CalResponse::Tentative,
            free: true,
            own: true,
            ..sample()
        });
        assert_eq!(
            e,
            Event {
                id: "e1".into(),
                start: 10,
                end: 20,
                all_day: true,
                response: Response::Tentative,
                free: true,
                own: true,
                title: "T".into(),
                environment: None,
            }
        );
        assert_eq!(
            event(CalEvent {
                response: CalResponse::NoResponse,
                ..sample()
            })
            .response,
            Response::NoResponse
        );
        assert_eq!(
            event(CalEvent {
                response: CalResponse::Declined,
                ..sample()
            })
            .response,
            Response::Declined
        );
    }

    // The port table: the same cases on `SimAgenda` and on Google over a recording backend.

    use anvil_calendar::eventid::event_id;
    use anvil_calendar::http::Method;
    use anvil_plan::agenda::SimAgenda;
    use serde_json::{Value, json};

    const D0: i64 = 1_768_435_200_000;
    const H: i64 = 3_600_000;
    const K1: &str = "2026-01-15/aa";

    fn iso(ms: i64) -> String {
        jiff::Timestamp::from_millisecond(ms).unwrap().to_string()
    }

    fn ev(id: &str) -> Event {
        Event {
            id: id.into(),
            start: D0 + 9 * H,
            end: D0 + 10 * H,
            all_day: false,
            response: Response::Accepted,
            free: false,
            own: false,
            title: String::new(),
            environment: None,
        }
    }

    /// Google's calendar in memory: `events` as stored, `log` every call that reached it.
    #[derive(Default)]
    struct Backend {
        events: Vec<Value>,
        log: Vec<(Method, String)>,
        n: u32,
        /// Every write answers this status with a rate-limit reason.
        fail: Option<u16>,
    }

    type Shared = Arc<Mutex<Backend>>;

    struct Wire(Shared);

    fn answer(status: u16, body: Value) -> Result<Http, TransportError> {
        let body = if body.is_null() {
            String::new()
        } else {
            body.to_string()
        };
        Ok(Http { status, body })
    }

    fn ms(v: &Value) -> i64 {
        v["dateTime"]
            .as_str()
            .unwrap()
            .parse::<jiff::Timestamp>()
            .unwrap()
            .as_millisecond()
    }

    impl Transport for Wire {
        fn send(&self, r: &Request<'_>) -> Result<Http, TransportError> {
            if r.url.contains("/token") {
                return answer(200, json!({"access_token": "t", "expires_in": 3600}));
            }
            let mut b = self.0.lock().unwrap();
            let rest = r
                .url
                .split("/calendars/primary/events")
                .nth(1)
                .expect("primary only");
            let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
            let id = path.trim_start_matches('/');
            b.log.push((r.method, id.into()));
            if r.method != Method::Get
                && let Some(s) = b.fail
            {
                let body = json!({"error": {"errors": [{"reason": "rateLimitExceeded"}]}});
                return answer(s, body);
            }
            let body: Value = r
                .json
                .as_deref()
                .map_or(Value::Null, |j| serde_json::from_str(j).unwrap());
            let id_of = if id.is_empty() {
                body["id"].clone()
            } else {
                json!(id)
            };
            let pos = b.events.iter().position(|e| e["id"] == id_of);
            match (r.method, id.is_empty()) {
                (Method::Get, true) => {
                    let q = |k: &str| {
                        let v = query
                            .split('&')
                            .find_map(|p| p.strip_prefix(&format!("{k}=")))
                            .unwrap();
                        v.replace("%3A", ":")
                            .parse::<jiff::Timestamp>()
                            .unwrap()
                            .as_millisecond()
                    };
                    let (min, max) = (q("timeMin"), q("timeMax"));
                    let items: Vec<_> = b
                        .events
                        .iter()
                        .filter(|e| {
                            e["status"] != "cancelled"
                                && ms(&e["start"]) < max
                                && ms(&e["end"]) > min
                        })
                        .cloned()
                        .collect();
                    answer(200, json!({"items": items}))
                }
                (Method::Post, true) => {
                    if pos.is_some() {
                        let body = json!({"error": {"errors": [{"reason": "duplicate"}]}});
                        return answer(409, body);
                    }
                    b.n += 1;
                    let mut e = body;
                    e["etag"] = json!(format!("\"{}\"", b.n));
                    e["status"] = json!("confirmed");
                    e["organizer"] = json!({"self": true});
                    b.events.push(e.clone());
                    answer(200, e)
                }
                (Method::Get, false) => match pos {
                    Some(i) => answer(200, b.events[i].clone()),
                    None => answer(404, Value::Null),
                },
                (Method::Patch | Method::Delete, false) => {
                    let Some(i) = pos else {
                        return answer(404, Value::Null);
                    };
                    let sent = r
                        .headers
                        .iter()
                        .find(|h| h.0 == "If-Match")
                        .expect("If-Match sent")
                        .1;
                    if b.events[i]["etag"] != sent {
                        return answer(412, Value::Null);
                    }
                    b.n += 1;
                    let etag = json!(format!("\"{}\"", b.n));
                    let e = &mut b.events[i];
                    e["etag"] = etag;
                    if r.method == Method::Delete {
                        e["status"] = json!("cancelled");
                        return answer(204, Value::Null);
                    }
                    for (k, v) in body.as_object().unwrap() {
                        if k == "extendedProperties" {
                            let private = v["private"].as_object().unwrap().clone();
                            e[k]["private"].as_object_mut().unwrap().extend(private);
                        } else {
                            e[k] = v.clone();
                        }
                    }
                    answer(200, e.clone())
                }
                _ => panic!("unexpected call"),
            }
        }
    }

    trait Fixture {
        fn agenda(&self) -> &dyn Agenda;
        /// A meeting of someone else.
        fn foreign(&self, id: &str);
    }

    struct SimFx(SimAgenda);

    impl Fixture for SimFx {
        fn agenda(&self) -> &dyn Agenda {
            &self.0
        }
        fn foreign(&self, id: &str) {
            self.0.add(ev(id));
        }
    }

    struct GoogleFx(Box<dyn Agenda>, Shared);

    impl Fixture for GoogleFx {
        fn agenda(&self) -> &dyn Agenda {
            &*self.0
        }
        fn foreign(&self, id: &str) {
            self.1.lock().unwrap().events.push(foreign_event(id));
        }
    }

    fn foreign_event(id: &str) -> Value {
        json!({"id": id, "etag": "\"f\"", "status": "confirmed", "summary": "Meeting",
            "start": {"dateTime": iso(D0 + 9 * H)}, "end": {"dateTime": iso(D0 + 10 * H)},
            "organizer": {"email": "boss@x.com"}})
    }

    /// An own block seeded as the tool would have written it.
    fn own_event(key: &str, from_h: i64, to_h: i64) -> Value {
        let (s, e) = (D0 + from_h * H, D0 + to_h * H);
        json!({"id": event_id(key).unwrap(), "etag": "\"o\"", "status": "confirmed", "summary": "Seeded",
            "start": {"dateTime": iso(s)}, "end": {"dateTime": iso(e)}, "organizer": {"self": true},
            "extendedProperties": {"private": {"anvil.block": key, "anvil.written": format!("{s}/{e}")}}})
    }

    /// One `Google` per account, each over its own backend; `bound` lists the explicit bindings.
    fn google(
        accounts: &[&str],
        bound: &[(&str, &str, &[&str])],
    ) -> (Box<dyn Agenda>, HashMap<String, Shared>) {
        let store = Store::memory();
        let backends: HashMap<String, Shared> = accounts
            .iter()
            .map(|a| (a.to_string(), Shared::default()))
            .collect();
        for a in accounts {
            store.save(a, &cred()).unwrap();
        }
        let bindings: Bindings = bound
            .iter()
            .map(|(env, account, cals)| {
                let calendars = cals.iter().map(|c| c.to_string()).collect();
                let account = Some(account.to_string());
                (env.to_string(), Binding { account, calendars })
            })
            .collect();
        let (b2, s2) = (backends.clone(), store.clone());
        let make = move |account: &str, cals| {
            let wire = Wire(b2[account].clone());
            let tz = jiff::tz::TimeZone::UTC;
            Google::new(Box::new(wire), s2.clone(), account, tz, Box::new(|| 0))
                .with_calendars(cals)
        };
        (union(store, move || bindings.clone(), make), backends)
    }

    fn google_fx() -> Box<dyn Fixture> {
        let (agenda, mut backends) = google(&["a@x.com"], &[("personal", "a@x.com", &[])]);
        Box::new(GoogleFx(agenda, backends.remove("a@x.com").unwrap()))
    }

    fn sim_fx() -> Box<dyn Fixture> {
        Box::new(SimFx(SimAgenda::default()))
    }

    fn blk(key: &str, from_h: i64, to_h: i64) -> Block {
        Block {
            key: key.into(),
            title: "work".into(),
            start: D0 + from_h * H,
            end: D0 + to_h * H,
            environment: Some("personal".into()),
        }
    }

    fn own(a: &dyn Agenda) -> Vec<OwnBlock> {
        ready(a.own_blocks(D0, D0 + 24 * H)).unwrap()
    }

    fn create_is_listed_with_its_stamp(f: &dyn Fixture) {
        f.foreign("meeting");
        let id = ready(f.agenda().create(&blk(K1, 10, 12))).unwrap();
        let got = own(f.agenda());
        assert_eq!(got.len(), 1, "a meeting is not an own block");
        let b = &got[0];
        assert_eq!((&b.id, b.key.as_str(), b.title.as_str()), (&id, K1, "work"));
        assert_eq!((b.start, b.end), (D0 + 10 * H, D0 + 12 * H));
        assert_eq!(b.written, Some((D0 + 10 * H, D0 + 12 * H)));
    }

    fn an_existing_key_is_refused(f: &dyn Fixture) {
        ready(f.agenda().create(&blk(K1, 9, 10))).unwrap();
        let again = ready(f.agenda().create(&blk(K1, 14, 15)));
        assert_eq!(again, Err(AgendaError::Refused));
        assert_eq!(own(f.agenda()).len(), 1);
        ready(f.agenda().create(&blk("2026-01-15/bb", 14, 15))).unwrap();
        assert_eq!(own(f.agenda()).len(), 2);
    }

    fn an_empty_span_or_a_bad_key_is_refused(f: &dyn Fixture) {
        let empty = ready(f.agenda().create(&blk(K1, 10, 10)));
        assert_eq!(empty, Err(AgendaError::Refused));
        let bad = ready(f.agenda().create(&blk("daily", 10, 11)));
        assert_eq!(bad, Err(AgendaError::Refused));
        assert!(own(f.agenda()).is_empty());
    }

    fn a_foreign_or_unknown_id_is_refused(f: &dyn Fixture) {
        f.foreign("meeting");
        let patch = Patch {
            title: Some("x".into()),
            span: Some((D0, D0 + H)),
        };
        for id in ["meeting", "ghost"] {
            let up = ready(f.agenda().update(id, &patch));
            assert_eq!(up, Err(AgendaError::Refused), "{id}");
            assert_eq!(
                ready(f.agenda().delete(id)),
                Err(AgendaError::Refused),
                "{id}"
            );
        }
        let all = ready(f.agenda().events(D0, D0 + 24 * H)).unwrap();
        let ids: Vec<_> = all.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, ["meeting"]);
    }

    fn update_patches_the_title_and_the_span_rearms_the_stamp(f: &dyn Fixture) {
        let id = ready(f.agenda().create(&blk(K1, 10, 12))).unwrap();
        let moved = (D0 + 14 * H, D0 + 15 * H);
        let span = Patch {
            title: None,
            span: Some(moved),
        };
        ready(f.agenda().update(&id, &span)).unwrap();
        let b = own(f.agenda()).remove(0);
        let got = (b.start, b.end, b.written, b.title.as_str());
        assert_eq!(got, (moved.0, moved.1, Some(moved), "work"));
        let title = Patch {
            title: Some("Focus".into()),
            span: None,
        };
        ready(f.agenda().update(&id, &title)).unwrap();
        let b = own(f.agenda()).remove(0);
        assert_eq!((b.title.as_str(), b.written), ("Focus", Some(moved)));
        let bad = Patch {
            title: Some("lost".into()),
            span: Some((moved.1, moved.0)),
        };
        assert_eq!(
            ready(f.agenda().update(&id, &bad)),
            Err(AgendaError::Refused)
        );
        assert_eq!(own(f.agenda())[0].title, "Focus");
    }

    fn delete_removes_the_block(f: &dyn Fixture) {
        let id = ready(f.agenda().create(&blk(K1, 10, 12))).unwrap();
        ready(f.agenda().delete(&id)).unwrap();
        assert!(own(f.agenda()).is_empty());
        assert_eq!(ready(f.agenda().delete(&id)), Err(AgendaError::Refused));
    }

    type Case = fn(&dyn Fixture);
    const CASES: [(&str, Case); 6] = [
        ("create is listed", create_is_listed_with_its_stamp),
        ("existing key", an_existing_key_is_refused),
        ("empty span, bad key", an_empty_span_or_a_bad_key_is_refused),
        ("foreign or unknown id", a_foreign_or_unknown_id_is_refused),
        (
            "update",
            update_patches_the_title_and_the_span_rearms_the_stamp,
        ),
        ("delete", delete_removes_the_block),
    ];

    #[test]
    fn the_port_table_holds_on_the_sim() {
        for (name, case) in CASES {
            eprintln!("sim: {name}");
            case(&*sim_fx());
        }
    }

    #[test]
    fn the_port_table_holds_on_google() {
        for (name, case) in CASES {
            eprintln!("google: {name}");
            case(&*google_fx());
        }
    }

    fn calls(b: &Shared) -> usize {
        b.lock().unwrap().log.len()
    }

    #[test]
    fn an_implicit_binding_writes_nothing_and_reads_no_own_block() {
        let (a, backends) = google(&["a@x.com"], &[]);
        assert_eq!(ready(a.create(&blk(K1, 10, 12))), Err(AgendaError::Refused));
        assert_eq!(
            ready(a.own_blocks(D0, D0 + 24 * H)),
            Err(AgendaError::Refused)
        );
        assert_eq!(
            ready(a.update("x", &Patch::default())),
            Err(AgendaError::Refused)
        );
        assert_eq!(ready(a.delete("x")), Err(AgendaError::Refused));
        assert_eq!(calls(&backends["a@x.com"]), 0);
    }

    #[test]
    fn no_account_is_not_connected_and_writes_nothing() {
        let a = union(Store::memory(), Bindings::new, |_, _| {
            unreachable!("no client")
        });
        assert!(!a.connected());
        assert_eq!(ready(a.create(&blk(K1, 10, 12))), Err(AgendaError::Refused));
    }

    #[test]
    fn a_block_goes_to_the_primary_of_the_bound_account_only() {
        let (a, backends) = google(
            &["a@x.com", "b@x.com"],
            &[("personal", "b@x.com", &["team@x.com"])],
        );
        ready(a.create(&blk(K1, 10, 12))).unwrap();
        assert_eq!(calls(&backends["a@x.com"]), 0);
        let b = backends["b@x.com"].lock().unwrap();
        assert!(b.log.iter().any(|(m, _)| *m == Method::Post));
    }

    fn blk_in(env: &str, key: &str) -> Block {
        Block {
            environment: Some(env.into()),
            ..blk(key, 10, 12)
        }
    }

    #[test]
    fn each_environment_writes_to_its_own_account_and_an_update_follows_it() {
        let (a, backends) = google(
            &["a@x.com", "b@x.com"],
            &[("employer", "a@x.com", &[]), ("personal", "b@x.com", &[])],
        );
        assert!(a.writable("employer") && a.writable("personal"));
        ready(a.create(&blk_in("employer", K1))).unwrap();
        ready(a.create(&blk_in("personal", "2026-01-15/bb"))).unwrap();
        let writes = |acct: &str| {
            let b = backends[acct].lock().unwrap();
            b.log.iter().filter(|(m, _)| *m == Method::Post).count()
        };
        assert_eq!((writes("a@x.com"), writes("b@x.com")), (1, 1));
        let mut found = own(&*a);
        found.sort_by(|x, y| x.key.cmp(&y.key));
        let envs: Vec<_> = found.iter().map(|o| o.environment.clone()).collect();
        assert_eq!(envs, [Some("employer".into()), Some("personal".into())]);
        let patch = Patch {
            title: Some("New".into()),
            span: None,
        };
        ready(a.update(&found[1].id, &patch)).unwrap();
        let patched = |acct: &str| {
            let b = backends[acct].lock().unwrap();
            b.log.iter().filter(|(m, _)| *m == Method::Patch).count()
        };
        assert_eq!((patched("a@x.com"), patched("b@x.com")), (0, 1));
    }

    #[test]
    fn an_own_block_is_listed_with_the_environment_of_its_account() {
        let (a, backends) = google(
            &["a@x.com", "b@x.com"],
            &[("employer", "a@x.com", &[]), ("personal", "b@x.com", &[])],
        );
        backends["b@x.com"]
            .lock()
            .unwrap()
            .events
            .push(own_event(K1, 10, 12));
        let found = own(&*a);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].environment.as_deref(), Some("personal"));
    }

    #[test]
    fn one_account_for_both_environments_takes_the_environment_from_the_key() {
        // ST-146 pilot decision 5: a block's environment is in its key, never the account's.
        let (a, backends) = google(
            &["a@x.com"],
            &[("employer", "a@x.com", &[]), ("personal", "a@x.com", &[])],
        );
        {
            let mut b = backends["a@x.com"].lock().unwrap();
            b.events.push(own_event("2026-01-15/aa/personal", 10, 12));
            b.events
                .push(own_event("2026-01-15/daily/employer", 12, 13));
        }
        let mut found: Vec<(String, Option<String>)> = own(&*a)
            .into_iter()
            .map(|o| (o.key, o.environment))
            .collect();
        found.sort();
        assert_eq!(
            found,
            [
                ("2026-01-15/aa/personal".into(), Some("personal".into())),
                ("2026-01-15/daily/employer".into(), Some("employer".into())),
            ]
        );
    }

    /// `(id, environment)` of the events read on the fixture's day, by id.
    fn read_envs(a: &dyn Agenda) -> Vec<(String, Option<String>)> {
        let mut got: Vec<_> = ready(a.events(D0, D0 + 24 * H))
            .unwrap()
            .into_iter()
            .map(|e| (e.id, e.environment))
            .collect();
        got.sort();
        got
    }

    #[test]
    fn events_carry_the_account_environment() {
        // ST-147 RG-147-1.
        let (a, backends) = google(
            &["a@x.com", "b@x.com"],
            &[("employer", "a@x.com", &[]), ("personal", "b@x.com", &[])],
        );
        for (account, id) in [("a@x.com", "m1"), ("b@x.com", "m2")] {
            backends[account]
                .lock()
                .unwrap()
                .events
                .push(foreign_event(id));
        }
        assert_eq!(
            read_envs(&*a),
            [
                ("m1".into(), Some("employer".into())),
                ("m2".into(), Some("personal".into())),
            ]
        );
    }

    #[test]
    fn an_implicit_employer_account_gives_employer() {
        let (a, backends) = google(&["a@x.com"], &[]);
        backends["a@x.com"]
            .lock()
            .unwrap()
            .events
            .push(foreign_event("m1"));
        assert_eq!(read_envs(&*a), [("m1".into(), Some("employer".into()))]);
    }

    #[test]
    fn an_account_bound_to_both_environments_gives_none_once() {
        // ST-147 DA F-1: one account serves both, so its event is read once and belongs to neither.
        let (a, backends) = google(
            &["a@x.com"],
            &[("employer", "a@x.com", &[]), ("personal", "a@x.com", &[])],
        );
        backends["a@x.com"]
            .lock()
            .unwrap()
            .events
            .push(foreign_event("m1"));
        assert_eq!(read_envs(&*a), [("m1".into(), None)]);
    }

    #[test]
    fn an_environment_with_no_explicit_binding_is_not_writable_and_sends_nothing() {
        let (a, backends) = google(&["a@x.com", "b@x.com"], &[("personal", "b@x.com", &[])]);
        assert!(!a.writable("employer") && a.writable("personal"));
        let e = ready(a.create(&blk_in("employer", K1)));
        assert_eq!(e, Err(AgendaError::Refused));
        let none = Block {
            environment: None,
            ..blk(K1, 10, 12)
        };
        assert_eq!(ready(a.create(&none)), Err(AgendaError::Refused));
        assert_eq!(calls(&backends["a@x.com"]) + calls(&backends["b@x.com"]), 0);
    }

    #[test]
    fn an_implicit_employer_binding_is_not_writable() {
        let (a, backends) = google(&["a@x.com"], &[]);
        assert!(!a.writable("employer") && !a.writable("personal"));
        let e = ready(a.create(&blk_in("employer", K1)));
        assert_eq!(e, Err(AgendaError::Refused));
        assert_eq!(calls(&backends["a@x.com"]), 0);
    }

    #[test]
    fn the_kind_is_focus_time_until_an_account_refuses_it() {
        let (a, _) = google(&["a@x.com"], &[("personal", "a@x.com", &[])]);
        assert_eq!(a.kind("personal"), "focusTime");
        ready(a.create(&blk_in("personal", K1))).unwrap();
        assert_eq!(a.kind("personal"), "focusTime");
    }

    #[test]
    fn a_copied_marker_on_a_foreign_event_is_not_an_own_block() {
        let (a, backends) = google(&["a@x.com"], &[("personal", "a@x.com", &[])]);
        let mut copied = foreign_event(&event_id(K1).unwrap());
        copied["extendedProperties"] = json!({"private": {"anvil.block": K1}});
        backends["a@x.com"].lock().unwrap().events.push(copied);
        assert!(own(&*a).is_empty());
    }

    #[test]
    fn a_rate_limit_stops_the_write() {
        let (a, backends) = google(&["a@x.com"], &[("personal", "a@x.com", &[])]);
        backends["a@x.com"].lock().unwrap().fail = Some(403);
        assert_eq!(
            ready(a.create(&blk(K1, 10, 12))),
            Err(AgendaError::Unreachable)
        );
    }
}
