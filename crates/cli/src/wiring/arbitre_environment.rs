//! Foundation `arbitre.calendar.*` and `arbitre.environment.*` (ST-84 RG-84-1, RG-84-2): the
//! Google account and the calendars of each environment. Record `arbitre/environment/<env>`
//! (`account`, `calendars`); the credential stays in the keychain. Nothing returned or logged
//! holds a token, a code or the client secret.

use std::cell::Cell;
use std::sync::Mutex;

use arbitre_calendar::client::{ClientConfig, FILE};
use arbitre_calendar::oauth::{self, Client, ConnectError, WAIT};
use arbitre_calendar::{Curl, system_now};
use arbitre_core::{ActionDescriptor, ActionError, Change, ModuleStore, Schema, Status, Value};
use arbitre_sqlite::SqliteStore;

use super::memory::pilot;
use super::{Env, action, list, object, prop, string, text};
use crate::calendar_cmd::{launch, opener};
use crate::modules::calendar::{
    Binding, Bindings, ENVIRONMENTS, Row, client, config_dir, mirror_write, resolve, store,
};
use crate::store::{block_on, map_apply, wait};

pub const NAMES: [&str; 5] = [
    "arbitre.calendar.connect",
    "arbitre.calendar.connection",
    "arbitre.calendar.disconnect",
    "arbitre.environment.calendars.set",
    "arbitre.environment.show",
];

/// Calendar ids kept per environment.
const MAX_CALENDARS: usize = 10;

fn environment() -> arbitre_core::Property {
    let words = ENVIRONMENTS.iter().map(ToString::to_string).collect();
    prop(
        "environment",
        "employer or personal.",
        true,
        Schema::Enum(words),
    )
}

fn out(name: &str, description: &str, required: bool) -> arbitre_core::Property {
    prop(name, description, required, string(None))
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let env_out = || out("environment", "Environment.", true);
    vec![
        pilot(action(
            "arbitre.calendar.connect",
            "Starts the Google consent for an environment; read the outcome with arbitre.calendar.connection.",
            vec![
                environment(),
                out(
                    "return_to",
                    "Interface origin (http://localhost:<port>) the browser returns to after consent.",
                    false,
                ),
            ],
            vec![env_out()],
        )),
        // Interface only: the consent URL would let an agent finish the connection.
        pilot(action(
            "arbitre.calendar.connection",
            "State of the Google connection: none, running (with the consent URL), done or failed.",
            vec![],
            vec![
                out("state", "none, running, done or failed.", true),
                out("environment", "Environment asked.", true),
                out("url", "Consent URL (running).", false),
                out("account", "Account connected (done).", false),
                out("refusal", "Refusal id (failed).", false),
                out("reason", "Why (failed).", false),
            ],
        )),
        pilot(action(
            "arbitre.calendar.disconnect",
            "Revokes and deletes the Google credential of an environment, then unbinds it.",
            vec![environment()],
            vec![
                env_out(),
                prop("revoked", "Revoked at Google.", true, Schema::Boolean),
            ],
        )),
        pilot(action(
            "arbitre.environment.calendars.set",
            "Sets the calendars read for an environment (1 to 10 ids, `primary` by default).",
            vec![
                environment(),
                prop("calendars", "Calendar ids.", true, list(string(None))),
            ],
            vec![
                env_out(),
                prop("calendars", "Calendar ids.", true, list(string(None))),
            ],
        )),
        action(
            "arbitre.environment.show",
            "Per environment: the Google account, the calendars read, and whether it is connected here.",
            vec![],
            vec![prop(
                "environments",
                "One row per environment.",
                true,
                list(Schema::Object(vec![
                    env_out(),
                    out("account", "Google account; absent when unbound.", false),
                    prop("calendars", "Calendar ids.", true, list(string(None))),
                    prop(
                        "connected",
                        "A credential exists on this device.",
                        true,
                        Schema::Boolean,
                    ),
                    prop(
                        "implicit",
                        "Bound to employer by default (nothing is bound).",
                        true,
                        Schema::Boolean,
                    ),
                ])),
            )],
        ),
    ]
}

fn view<'a>(env: &'a Env<'a>) -> ModuleStore<'a, SqliteStore> {
    ModuleStore::new(env.store, "arbitre", env.author, env.clock)
}

/// The binding records; an empty `account` is no binding.
fn read_bindings(env: &Env<'_>) -> Result<Bindings, ActionError> {
    let v = view(env);
    let mut all = Bindings::new();
    for e in ENVIRONMENTS {
        let st = wait(v.state("environment", e))?.filter(|s| s.status == Status::Present);
        let account = st
            .as_ref()
            .and_then(|s| s.text("account"))
            .filter(|a| !a.is_empty());
        let calendars: Vec<String> = st
            .and_then(|s| s.text("calendars"))
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        all.insert(e.into(), Binding { account, calendars });
    }
    Ok(all)
}

fn write_binding(env: &Env<'_>, name: &str, b: &Binding) -> Result<(), ActionError> {
    let field = |k: &str, v: &str| {
        (
            "environment".to_string(),
            name.to_string(),
            Change::field(k, v.as_bytes()),
        )
    };
    let calendars = serde_json::to_string(&b.calendars).expect("strings serialize");
    let changes = [
        field("account", b.account.as_deref().unwrap_or("")),
        field("calendars", &calendars),
    ];
    block_on(view(env).apply(&changes))?.map_err(map_apply)?;
    crate::modules::calendar_snapshot::forget(env)
}

/// Accounts connected on this device.
fn accounts() -> Vec<String> {
    store().and_then(|s| s.list().ok()).unwrap_or_default()
}

fn row<'a>(rows: &'a [Row], name: &str) -> &'a Row {
    rows.iter()
        .find(|r| r.environment == name)
        .expect("an environment")
}

/// Why `account` may not be connected as `name`'s: it serves the other environment, or `name`
/// is already bound to another account (disconnect first).
fn why_not(rows: &[Row], name: &str, account: &str) -> Option<&'static str> {
    let other = rows
        .iter()
        .any(|r| r.environment != name && r.account.as_deref() == Some(account));
    let own = row(rows, name).account.as_deref();
    if other {
        Some("calendar_other_environment")
    } else if own.is_some_and(|a| a != account) {
        Some("calendar_environment_bound")
    } else {
        None
    }
}

fn valid_calendar(id: &str) -> bool {
    id == "primary"
        || (!id.is_empty()
            && id.len() <= 254
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._%+@#-".contains(&b)))
}

// The one connection at a time, killed with the server.

enum Phase {
    None,
    Running,
    Done(String),
    Failed(String, String),
}

struct Conn {
    env: String,
    url: Option<String>,
    phase: Phase,
    /// `Done` is written into the binding record.
    bound: bool,
}

static CONN: Mutex<Conn> = Mutex::new(Conn {
    env: String::new(),
    url: None,
    phase: Phase::None,
    bound: false,
});

fn conn() -> std::sync::MutexGuard<'static, Conn> {
    CONN.lock().unwrap_or_else(|e| e.into_inner())
}

/// Takes the one connection slot for `name`.
fn begin(c: &mut Conn, name: &str, configured: bool) -> Result<(), ActionError> {
    if matches!(c.phase, Phase::Running) {
        return Err(ActionError::refusal(
            "calendar_connect_running",
            "a Google connection is already running",
        ));
    }
    if !configured {
        let path = config_dir().map(|d| d.join(FILE));
        return Err(ActionError::refusal(
            "calendar_client_missing",
            format!(
                "no Google client: set ARBITRE_GOOGLE_CLIENT_ID, or write {} (mode 0600) containing {{\"client_id\": \"...\", \"client_secret\": \"...\"}} (client_secret optional)",
                path.map_or(FILE.into(), |p| p.display().to_string())
            ),
        ));
    }
    *c = Conn {
        env: name.into(),
        url: None,
        phase: Phase::Running,
        bound: false,
    };
    Ok(())
}

fn connect(name: &str, back: Option<String>, env: &Env<'_>) -> Result<Value, ActionError> {
    let cfg = client();
    begin(&mut conn(), name, cfg.is_some())?;
    let fail = |id: &str, why: &str| {
        conn().phase = Phase::Failed(id.into(), why.into());
    };
    let (Some(cfg), Some(calendar_store)) = (cfg, store()) else {
        fail(
            "calendar_store_unavailable",
            "no home directory for the credentials",
        );
        return Ok(object([("environment", Value::Str(name.into()))]));
    };
    let rows = resolve(
        &calendar_store.list().unwrap_or_default(),
        &read_bindings(env)?,
    );
    let name = name.to_string();
    let started = name.clone();
    std::thread::spawn(move || {
        let why = Cell::new(None);
        let accept = |account: &str| {
            why.set(why_not(&rows, &name, account));
            why.get().is_none()
        };
        let open = |url: &str| {
            conn().url = Some(url.into());
            launch(
                &opener(
                    std::env::var_os("ARBITRE_OPEN"),
                    cfg!(feature = "test-actions"),
                ),
                url,
            );
        };
        let ClientConfig { id, secret } = cfg;
        let client = Client {
            id: &id,
            secret: secret.as_deref(),
        };
        let r = oauth::connect_with(
            &Curl::system(),
            &calendar_store,
            &client,
            &open,
            WAIT,
            system_now() / 1000,
            &accept,
            back.as_deref(),
        );
        conn().phase = match r {
            Ok(account) => Phase::Done(account),
            Err(ConnectError::Rejected) => {
                let id = why.get().unwrap_or("calendar_account_rejected");
                Phase::Failed(id.into(), ConnectError::Rejected.hint().into())
            }
            Err(e) => Phase::Failed(format!("calendar_{}", e.id()), e.hint().into()),
        };
    });
    Ok(object([("environment", Value::Str(started))]))
}

/// Writes the binding of a finished connection, once; `Done` only after the credential is stored.
fn bind_done(c: &mut Conn, env: &Env<'_>) -> Result<(), ActionError> {
    let Phase::Done(account) = &c.phase else {
        return Ok(());
    };
    if c.bound {
        return Ok(());
    }
    let mut b = read_bindings(env)?.remove(&c.env).unwrap_or_default();
    if b.account.as_deref() != Some(account) {
        b = Binding {
            account: Some(account.clone()),
            calendars: vec![],
        };
    }
    write_binding(env, &c.env, &b)?;
    c.bound = true;
    Ok(())
}

fn connection_value(c: &Conn) -> Value {
    let mut v = vec![("environment", Value::Str(c.env.clone()))];
    let mut put = |k: &'static str, x: &str| v.push((k, Value::Str(x.into())));
    match &c.phase {
        Phase::None => put("state", "none"),
        Phase::Running => put("state", "running"),
        Phase::Done(a) => {
            put("state", "done");
            put("account", a);
        }
        Phase::Failed(id, why) => {
            put("state", "failed");
            put("refusal", id);
            put("reason", why);
        }
    }
    if let (Phase::Running, Some(url)) = (&c.phase, &c.url) {
        put("url", url);
    }
    object(v)
}

fn connection(env: &Env<'_>) -> Result<Value, ActionError> {
    let mut c = conn();
    bind_done(&mut c, env)?;
    mirror_write(&read_bindings(env)?);
    Ok(connection_value(&c))
}

/// Deletes the credential first; the binding is cleared only once it is gone (a failed delete
/// keeps both). `delete` gives `Some(revoked)`, or `None` when the credential stays.
fn disconnect_with(
    name: &str,
    rows: &[Row],
    env: &Env<'_>,
    delete: impl Fn(&str) -> Option<bool>,
) -> Result<Value, ActionError> {
    let mut revoked = false;
    if let Some(account) = &row(rows, name).account {
        revoked = delete(account).ok_or_else(|| {
            ActionError::tool_error(
                "calendar_credential_not_deleted",
                "the keychain or the credential file refused the delete: nothing was changed",
            )
        })?;
        write_binding(env, name, &Binding::default())?;
    }
    Ok(object([
        ("environment", Value::Str(name.into())),
        ("revoked", Value::Bool(revoked)),
    ]))
}

fn disconnect(name: &str, env: &Env<'_>) -> Result<Value, ActionError> {
    let index = accounts();
    let rows = resolve(&index, &read_bindings(env)?);
    let delete = |account: &str| {
        let s = store()?;
        oauth::disconnect(&Curl::system(), &s, account)
            .ok()
            .map(|d| d.revoked)
    };
    disconnect_with(name, &rows, env, delete)
}

fn calendars_set(
    name: &str,
    given: &[String],
    rows: &[Row],
    env: &Env<'_>,
) -> Result<Value, ActionError> {
    let mut ids: Vec<String> = Vec::new();
    for i in given {
        if !ids.contains(i) {
            ids.push(i.clone());
        }
    }
    if ids.is_empty() || ids.len() > MAX_CALENDARS || !ids.iter().all(|i| valid_calendar(i)) {
        return Err(ActionError::refusal(
            "calendar_invalid",
            "1 to 10 calendar ids of up to 254 letters, digits or . _ % + @ # -",
        ));
    }
    let account = row(rows, name).account.clone().ok_or_else(|| {
        ActionError::refusal(
            "environment_unbound",
            format!("no Google account for {name}"),
        )
    })?;
    let b = Binding {
        account: Some(account),
        calendars: ids.clone(),
    };
    write_binding(env, name, &b)?;
    Ok(object([
        ("environment", Value::Str(name.into())),
        (
            "calendars",
            Value::List(ids.into_iter().map(Value::Str).collect()),
        ),
    ]))
}

fn show_value(rows: &[Row]) -> Value {
    let rows = rows.iter().map(|r| {
        let mut v = vec![
            ("environment", Value::Str(r.environment.into())),
            (
                "calendars",
                Value::List(r.calendars.iter().cloned().map(Value::Str).collect()),
            ),
            ("connected", Value::Bool(r.connected)),
            ("implicit", Value::Bool(r.implicit)),
        ];
        if let Some(a) = &r.account {
            v.push(("account", Value::Str(a.clone())));
        }
        object(v)
    });
    object([("environments", Value::List(rows.collect()))])
}

pub fn execute(name: &str, input: Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let which = text(&input, "environment").unwrap_or_default().to_string();
    let result = match name {
        "arbitre.calendar.connect" => {
            let back = text(&input, "return_to").and_then(oauth::back_url);
            return connect(&which, back, env);
        }
        "arbitre.calendar.connection" => return connection(env),
        "arbitre.calendar.disconnect" => disconnect(&which, env),
        "arbitre.environment.calendars.set" => {
            let Value::Object(o) = &input else {
                unreachable!("input conforms to an object schema")
            };
            let ids: Vec<String> = match o.get("calendars") {
                Some(Value::List(l)) => l
                    .iter()
                    .filter_map(|v| {
                        if let Value::Str(s) = v {
                            Some(s.clone())
                        } else {
                            None
                        }
                    })
                    .collect(),
                _ => Vec::new(),
            };
            let rows = resolve(&accounts(), &read_bindings(env)?);
            calendars_set(&which, &ids, &rows, env)
        }
        _ => {
            let mut c = conn();
            bind_done(&mut c, env)?;
            let rows = resolve(&accounts(), &read_bindings(env)?);
            Ok(show_value(&rows))
        }
    }?;
    mirror_write(&read_bindings(env)?);
    Ok(result)
}

#[cfg(test)]
#[path = "arbitre_environment_snapshot_tests.rs"]
mod snapshot_tests;

#[cfg(test)]
mod tests {
    use arbitre_core::Author;

    use super::*;
    use crate::clock::SystemClock;

    struct Fx {
        store: SqliteStore,
        modules: super::super::Modules,
    }

    fn fx(tag: &str) -> Fx {
        let dir = std::env::temp_dir().join(format!("arbitre-envs-{tag}-{}", std::process::id()));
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
                clock: &SystemClock,
                author: Author::UiUser,
                modules: &self.modules,
                principal: arbitre_core::Principal::Pilot,
            }
        }

        fn bind(&self, name: &str, account: &str) {
            let b = Binding {
                account: Some(account.into()),
                calendars: vec![],
            };
            write_binding(&self.env(), name, &b).expect("bound");
        }

        fn rows(&self, index: &[&str]) -> Vec<Row> {
            let index: Vec<String> = index.iter().map(|s| s.to_string()).collect();
            resolve(&index, &read_bindings(&self.env()).expect("read"))
        }
    }

    fn ids(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn the_four_writing_actions_are_pilot_only_and_show_is_open() {
        let d = descriptors();
        for a in &d {
            let pilot_only = a.name != "arbitre.environment.show";
            assert_eq!(a.pilot_only, pilot_only, "{}", a.name);
            for author in [Author::CliUser, Author::Assistant] {
                let refused = arbitre_core::check_pilot(a, author).is_err();
                assert_eq!(refused, pilot_only, "{} {author:?}", a.name);
            }
        }
        assert_eq!(d.len(), NAMES.len());
    }

    #[test]
    fn calendars_set_then_show_returns_both_calendars() {
        let f = fx("set");
        f.bind("employer", "a@example.com");
        let rows = f.rows(&["a@example.com"]);
        let r = calendars_set(
            "employer",
            &ids(&["primary", "team@x.com"]),
            &rows,
            &f.env(),
        );
        assert_eq!(
            r,
            Ok(object([
                ("environment", Value::Str("employer".into())),
                (
                    "calendars",
                    Value::List(vec![
                        Value::Str("primary".into()),
                        Value::Str("team@x.com".into())
                    ])
                ),
            ]))
        );
        let after = f.rows(&["a@example.com"]);
        assert_eq!(after[0].calendars, ["primary", "team@x.com"]);
        assert_eq!(after[1].account, None);
        let shown = show_value(&after);
        let Value::Object(o) = shown else {
            panic!("object")
        };
        let Some(Value::List(l)) = o.get("environments") else {
            panic!("list")
        };
        assert_eq!(l.len(), 2);
    }

    #[test]
    fn a_bad_calendar_list_is_refused_and_stores_nothing() {
        let f = fx("bad");
        f.bind("employer", "a@example.com");
        let rows = f.rows(&["a@example.com"]);
        let eleven: Vec<String> = (0..11).map(|i| format!("c{i}@x.com")).collect();
        let tens: Vec<String> = (0..10).map(|i| format!("c{i}@x.com")).collect();
        for bad in [
            eleven,
            ids(&["a b"]),
            ids(&[]),
            ids(&[&"x".repeat(255)]),
            ids(&["a/b"]),
        ] {
            let e = calendars_set("employer", &bad, &rows, &f.env()).unwrap_err();
            assert_eq!(e.id(), "calendar_invalid", "{bad:?}");
        }
        assert!(calendars_set("employer", &tens, &rows, &f.env()).is_ok());
        assert_eq!(f.rows(&["a@example.com"])[0].calendars.len(), 10);
    }

    #[test]
    fn an_unbound_environment_has_no_calendars_to_set() {
        let f = fx("unbound");
        let rows = f.rows(&[]);
        let e = calendars_set("personal", &ids(&["primary"]), &rows, &f.env()).unwrap_err();
        assert_eq!(e.id(), "environment_unbound");
    }

    #[test]
    fn an_account_of_the_other_environment_or_a_bound_environment_is_refused() {
        let f = fx("why");
        f.bind("employer", "a@example.com");
        let rows = f.rows(&["a@example.com"]);
        assert_eq!(
            why_not(&rows, "personal", "a@example.com"),
            Some("calendar_other_environment")
        );
        assert_eq!(
            why_not(&rows, "employer", "b@example.com"),
            Some("calendar_environment_bound")
        );
        assert_eq!(why_not(&rows, "employer", "a@example.com"), None);
        assert_eq!(why_not(&rows, "personal", "b@example.com"), None);
        // nothing bound, one account: it is employer's by default, so personal cannot take it
        let implicit = fx("why-implicit").rows(&["a@example.com"]);
        assert_eq!(
            why_not(&implicit, "personal", "a@example.com"),
            Some("calendar_other_environment")
        );
    }

    #[test]
    fn a_disconnect_that_cannot_delete_keeps_the_binding() {
        let f = fx("disc");
        f.bind("employer", "a@example.com");
        let rows = f.rows(&["a@example.com"]);
        let e = disconnect_with("employer", &rows, &f.env(), |_| None).unwrap_err();
        assert_eq!(e.id(), "calendar_credential_not_deleted");
        assert_eq!(
            f.rows(&["a@example.com"])[0].account.as_deref(),
            Some("a@example.com")
        );
        let done = disconnect_with("employer", &rows, &f.env(), |a| {
            assert_eq!(a, "a@example.com");
            Some(true)
        });
        assert_eq!(
            done,
            Ok(object([
                ("environment", Value::Str("employer".into())),
                ("revoked", Value::Bool(true))
            ]))
        );
        assert_eq!(f.rows(&["a@example.com"])[1].account, None);
        // twice: nothing left, no delete is attempted
        let again = disconnect_with("employer", &f.rows(&[]), &f.env(), |_| panic!("no delete"));
        assert_eq!(
            again,
            Ok(object([
                ("environment", Value::Str("employer".into())),
                ("revoked", Value::Bool(false))
            ]))
        );
    }

    fn running(name: &str) -> Conn {
        let mut c = Conn {
            env: String::new(),
            url: None,
            phase: Phase::None,
            bound: false,
        };
        begin(&mut c, name, true).expect("started");
        c
    }

    #[test]
    fn a_second_connect_while_one_runs_and_a_missing_client_are_refused() {
        let mut c = running("employer");
        let e = begin(&mut c, "personal", true).unwrap_err();
        assert_eq!(e.id(), "calendar_connect_running");
        assert_eq!(c.env, "employer");
        let mut idle = Conn {
            env: String::new(),
            url: None,
            phase: Phase::None,
            bound: false,
        };
        let e = begin(&mut idle, "employer", false).unwrap_err();
        assert_eq!(e.id(), "calendar_client_missing");
        let said = format!("{e:?}");
        assert!(
            said.contains("client_id") && said.contains("0600"),
            "{said}"
        );
        assert!(matches!(idle.phase, Phase::None));
    }

    #[test]
    fn the_connection_shows_the_url_while_running_then_only_the_account() {
        let mut c = running("employer");
        c.url = Some("https://accounts.google.com/o/oauth2/v2/auth?x=1".into());
        let keys = |v: Value| match v {
            Value::Object(o) => o.into_iter().collect::<Vec<_>>(),
            _ => panic!("object"),
        };
        let s = |v: &str| Value::Str(v.into());
        let mut running = keys(connection_value(&c));
        running.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(
            running,
            [
                ("environment".to_string(), s("employer")),
                ("state".to_string(), s("running")),
                (
                    "url".to_string(),
                    s("https://accounts.google.com/o/oauth2/v2/auth?x=1")
                ),
            ]
        );
        c.phase = Phase::Done("a@example.com".into());
        let mut done = keys(connection_value(&c));
        done.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(
            done,
            [
                ("account".to_string(), s("a@example.com")),
                ("environment".to_string(), s("employer")),
                ("state".to_string(), s("done")),
            ]
        );
    }

    #[test]
    fn a_finished_connection_is_bound_once_with_its_account() {
        let f = fx("bind");
        let mut c = running("personal");
        bind_done(&mut c, &f.env()).expect("still running: nothing");
        assert_eq!(f.rows(&["b@example.com"])[1].account, None);
        c.phase = Phase::Done("b@example.com".into());
        bind_done(&mut c, &f.env()).expect("bound");
        assert!(c.bound);
        let rows = f.rows(&["b@example.com"]);
        assert_eq!(rows[1].account.as_deref(), Some("b@example.com"));
        assert_eq!(rows[1].calendars, ["primary"]);
        assert_eq!(rows[0].account, None);
    }
}
