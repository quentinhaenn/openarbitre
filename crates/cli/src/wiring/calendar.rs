//! The `Agenda` port over Google Calendar (ST-10): conversions and the first stored account.

use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use arbitre_calendar::client::{ClientConfig, lookup};
use arbitre_calendar::{CalError, CalEvent, CalResponse, Curl, Google, Store, system_now};
use arbitre_core::{Clock, LocalBoxFuture};
use arbitre_plan::agenda::{Agenda, AgendaError, Block, Event, OwnBlock, Patch, Response};

use crate::clock::SystemClock;

/// What reads the events: one account, or the union over the environments (`union`).
type Read = Box<dyn Fn(i64, i64) -> Result<Vec<CalEvent>, CalError>>;

/// Read-only until ST-15b: `create`, `update`, `delete` and `own_blocks` are `Refused`.
pub struct GoogleAgenda(Read, Box<dyn Fn() -> bool>);

impl Agenda for GoogleAgenda {
    fn connected(&self) -> bool {
        (self.1)()
    }

    fn events(&self, from: i64, to: i64) -> LocalBoxFuture<'_, Result<Vec<Event>, AgendaError>> {
        Box::pin(async move {
            let found = (self.0)(from, to).map_err(error)?;
            Ok(found.into_iter().map(event).collect())
        })
    }

    fn own_blocks(
        &self,
        _from: i64,
        _to: i64,
    ) -> LocalBoxFuture<'_, Result<Vec<OwnBlock>, AgendaError>> {
        Box::pin(async { Err(AgendaError::Refused) })
    }

    fn update<'a>(
        &'a self,
        _id: &'a str,
        _patch: &'a Patch,
    ) -> LocalBoxFuture<'a, Result<(), AgendaError>> {
        Box::pin(async { Err(AgendaError::Refused) })
    }

    fn create<'a>(&'a self, _block: &'a Block) -> LocalBoxFuture<'a, Result<String, AgendaError>> {
        Box::pin(async { Err(AgendaError::Refused) })
    }

    fn delete<'a>(&'a self, _id: &'a str) -> LocalBoxFuture<'a, Result<(), AgendaError>> {
        Box::pin(async { Err(AgendaError::Refused) })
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
    }
}

fn error(e: CalError) -> AgendaError {
    match e {
        CalError::Unreachable(_) => AgendaError::Unreachable,
        CalError::CredentialsUnavailable => AgendaError::CredentialsUnavailable,
        CalError::Refused => AgendaError::Refused,
    }
}

/// `$XDG_CONFIG_HOME/openarbitre`, else `$HOME/.config/openarbitre`.
pub fn config_dir() -> Option<PathBuf> {
    let var = |k| {
        std::env::var_os(k)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let base = var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|h| h.join(".config")))?;
    Some(base.join("openarbitre"))
}

/// `ARBITRE_CALENDAR_STORE=file` picks the 0600 files, in a `test-actions` build only.
fn file_selected(over: Option<OsString>, allowed: bool) -> bool {
    allowed && over.is_some_and(|v| v == "file")
}

/// The login keychain on macOS, the 0600 files elsewhere (and when a test selects them).
pub fn store() -> Option<Store> {
    let file = file_selected(
        std::env::var_os("ARBITRE_CALENDAR_STORE"),
        cfg!(feature = "test-actions"),
    );
    Some(Store::system(config_dir()?, file))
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
/// `arbitre/environment/<env>`) are mirrored here by every action that writes them; a binding
/// synced from another device is mirrored by the next `arbitre.environment.show`.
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

type Cache = Mutex<HashMap<(String, Vec<String>), Arc<Google>>>;

/// Events of every connected environment, one shared deadline; one that fails leaves the
/// others answering, the first error is returned only when none answers. The `Google` of an
/// account is kept between calls (its access token with it).
pub fn union(
    store: Store,
    bindings: impl Fn() -> Bindings + 'static,
    make: impl Fn(&str, Vec<String>) -> Google + 'static,
) -> Box<dyn Agenda> {
    let cache = Cache::default();
    let listed = store.clone();
    let read = move |from, to| {
        let index = store.list().unwrap_or_default();
        let mut events = Vec::new();
        let (mut first_error, mut answered, mut deadline) = (None, false, None);
        for row in resolve(&index, &bindings())
            .into_iter()
            .filter(|r| r.connected)
        {
            let account = row.account.expect("connected has an account");
            let key = (account, row.calendars);
            let google = {
                let mut c = cache.lock().unwrap_or_else(|e| e.into_inner());
                c.entry(key.clone())
                    .or_insert_with(|| Arc::new(make(&key.0, key.1.clone())))
                    .clone()
            };
            let end = *deadline.get_or_insert_with(|| google.deadline());
            match google.events_until(from, to, end) {
                Ok(e) => {
                    answered = true;
                    events.extend(e);
                }
                Err(e) => first_error = first_error.or(Some(e)),
            }
        }
        match first_error {
            Some(e) if !answered => Err(e),
            _ => Ok(events),
        }
    };
    Box::new(GoogleAgenda(
        Box::new(read),
        Box::new(move || listed.list().is_ok_and(|a| !a.is_empty())),
    ))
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
    use std::sync::atomic::{AtomicUsize, Ordering};

    use arbitre_calendar::Credential;
    use arbitre_calendar::http::{Request, Response as Http, Transport, TransportError};
    use arbitre_core::ready;

    use super::*;

    fn agenda_of(read: Read) -> GoogleAgenda {
        GoogleAgenda(read, Box::new(|| true))
    }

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
    fn case_28_writes_and_own_blocks_are_refused_without_a_call() {
        let a = agenda_of(Box::new(|_, _| {
            panic!("the read-only agenda must not read")
        }));
        let block = Block {
            key: "2026-01-15/daily".into(),
            title: "x".into(),
            start: 1,
            end: 2,
        };
        assert_eq!(ready(a.create(&block)), Err(AgendaError::Refused));
        assert_eq!(ready(a.delete("id")), Err(AgendaError::Refused));
        assert_eq!(
            ready(a.update("id", &Patch::default())),
            Err(AgendaError::Refused)
        );
        assert_eq!(ready(a.own_blocks(0, 1)), Err(AgendaError::Refused));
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
    fn an_event_keeps_its_eight_fields() {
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
}
