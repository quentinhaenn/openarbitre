//! Presence window and challenges in memory, the watcher, and the presence routes
//! (ST-36 T-4; RG-ST36-3.1 to 3.7). Rules: `anvil_core::presence`, `webauthn`. Why:
//! `docs/decisions/ST-36-presence.md`.

use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

use anvil_core::{
    AUTHENTICATORS_MAX, ActionError, Authenticator, Author, Change, CloseReason, LocalChange, Lock,
    PresenceWindow, RecordId, Status, Store, Value, label_ok, minutes_from_setting,
};
use anvil_sqlite::SqliteStore;
use sha2::{Digest, Sha256};

use super::gate::{self, Run};
use super::routes::Ctx;
use super::webauthn::{
    Assertion, ChallengeStore, Purpose, Registration, b64url_decode, b64url_encode,
    verify_assertion, verify_registration,
};
use crate::cli::Outcome;
use crate::modules::foundation::adopt;
use crate::store::{PRESENCE_UNREADABLE, at_place, block_on, map_apply, map_store, wait};

/// The lock is polled this often while a window is open (D-2).
pub const WATCH_PERIOD: Duration = Duration::from_secs(2);

/// Request header carrying the window's secret on pilot routes (ST-85, D-9).
pub const HEADER: &str = "X-Anvil-Presence";

/// Equality without an early exit on the first differing byte.
fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
}

pub type Clock = Box<dyn Fn() -> u64 + Send + Sync>;
pub type LockReader = Box<dyn Fn() -> Lock + Send + Sync>;

struct State {
    window: Option<PresenceWindow>,
    challenges: ChallengeStore,
    watching: bool,
    /// Secret of the open window (ST-85); never logged nor returned in a body.
    secret: Option<String>,
}

struct Inner {
    now_ms: Clock,
    lock: LockReader,
    state: Mutex<State>,
    wake: Condvar,
}

/// The window, the challenges and their two ports: a clock (ms) and a lock reader.
#[derive(Clone)]
pub struct Presence(Arc<Inner>);

fn guard(m: &Mutex<State>) -> MutexGuard<'_, State> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

impl Presence {
    pub fn new(now_ms: Clock, lock: LockReader) -> Self {
        Self(Arc::new(Inner {
            now_ms,
            lock,
            state: Mutex::new(State {
                window: None,
                challenges: ChallengeStore::default(),
                watching: false,
                secret: None,
            }),
            wake: Condvar::new(),
        }))
    }

    pub fn now_ms(&self) -> u64 {
        (self.0.now_ms)()
    }

    pub fn now_s(&self) -> u64 {
        self.now_ms() / 1000
    }

    /// Reads the lock now; only when a window is still open (nothing reads it at rest).
    fn observe(&self) {
        let open = guard(&self.0.state)
            .window
            .as_ref()
            .is_some_and(|w| w.is_open(self.now_s()));
        if !open {
            return;
        }
        let seen = (self.0.lock)();
        if let Some(w) = guard(&self.0.state).window.as_mut() {
            w.observe(seen);
        }
    }

    /// Seconds left, or why the window is not open (`None`: never opened).
    pub fn left(&self) -> Result<u64, Option<CloseReason>> {
        self.observe();
        let now = self.now_s();
        match &guard(&self.0.state).window {
            None => Err(None),
            Some(w) => w.status(now).map_err(Some),
        }
    }

    pub fn is_open(&self) -> bool {
        self.left().is_ok()
    }

    /// The lock now, for an opening (the window does not exist yet).
    pub fn lock_now(&self) -> Lock {
        (self.0.lock)()
    }

    pub fn close(&self) {
        let mut s = guard(&self.0.state);
        s.secret = None;
        if let Some(w) = s.window.as_mut() {
            w.close();
        }
        drop(s);
        self.0.wake.notify_all();
    }

    #[cfg(test)]
    pub fn watcher_running(&self) -> bool {
        guard(&self.0.state).watching
    }

    /// Opens (or restarts) a window and starts the watcher if none runs.
    pub fn open(&self, minutes: u32) {
        let start = {
            let mut s = guard(&self.0.state);
            s.window = Some(PresenceWindow::open(self.now_s(), minutes));
            let mut raw = [0u8; 32];
            getrandom::fill(&mut raw).expect("system randomness");
            s.secret = Some(b64url_encode(&raw));
            !std::mem::replace(&mut s.watching, true)
        };
        if start {
            let me = self.clone();
            let spawned = std::thread::Builder::new()
                .name("presence".into())
                .spawn(move || me.watch());
            if spawned.is_err() {
                guard(&self.0.state).watching = false;
            }
        }
    }

    /// The open window's secret, for the `presence/open` reply only (ST-85); `None` when closed.
    pub fn secret(&self) -> Option<String> {
        if !self.is_open() {
            return None;
        }
        guard(&self.0.state).secret.clone()
    }

    /// True when one of the `X-Anvil-Presence` values is the open window's secret (constant time).
    /// Called via `routes::presence_refusal` (pilot, enrol, remove); the terminal routes will too (ST-51).
    pub fn secret_ok(&self, values: &[String]) -> bool {
        if !self.is_open() {
            return false;
        }
        let s = guard(&self.0.state);
        let Some(secret) = s.secret.as_deref() else {
            return false;
        };
        values.iter().fold(false, |ok, v| {
            ct_eq(v.trim().as_bytes(), secret.as_bytes()) | ok
        })
    }

    /// One thread while a window is open: a 2 s `Condvar` wait, then a lock read.
    fn watch(&self) {
        loop {
            {
                let s = guard(&self.0.state);
                let _ = self
                    .0
                    .wake
                    .wait_timeout(s, WATCH_PERIOD)
                    .unwrap_or_else(|p| p.into_inner());
            }
            if !self.is_open() {
                guard(&self.0.state).watching = false;
                return;
            }
        }
    }

    pub fn make_challenge(&self, purpose: Purpose, binding: Option<(String, String)>) -> [u8; 32] {
        let mut bytes = [0u8; 32];
        // A system without randomness cannot prove anything: an all-zero challenge would be replayable.
        getrandom::fill(&mut bytes).expect("system randomness");
        let now = self.now_s();
        guard(&self.0.state)
            .challenges
            .make(bytes, purpose, binding, now);
        bytes
    }

    fn take_challenge(
        &self,
        bytes: &[u8],
        purpose: Purpose,
        binding: Option<(&str, &str)>,
    ) -> Result<(), &'static str> {
        let now = self.now_s();
        guard(&self.0.state)
            .challenges
            .take(bytes, purpose, binding, now)
    }
}

// ---------------------------------------------------------------------------------------------
// Request bodies

pub fn get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(key),
        _ => None,
    }
}

pub fn text<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    match get(v, key) {
        Some(Value::Str(s)) => Some(s),
        _ => None,
    }
}

fn bad(msg: &str) -> ActionError {
    ActionError::usage("input_invalid", msg)
}

fn bytes(v: &Value, key: &str) -> Result<Vec<u8>, ActionError> {
    text(v, key)
        .and_then(b64url_decode)
        .ok_or_else(|| bad(&format!("{key} is missing or not base64url")))
}

fn origin(ctx: &Ctx) -> String {
    format!("http://localhost:{}", ctx.port)
}

/// The sentence of D-7 when the page was not loaded from `localhost`.
const LOCALHOST: &str = "the proof was made for another address: open http://localhost:<port>";

fn refuse(id: &'static str, msg: impl Into<String>) -> ActionError {
    ActionError::refusal(id, msg)
}

fn obj(pairs: impl IntoIterator<Item = (&'static str, Value)>) -> Value {
    Value::Object(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn int(n: u64) -> Value {
    Value::Int(i64::try_from(n).unwrap_or(i64::MAX))
}

// ---------------------------------------------------------------------------------------------
// Store

fn authenticator_record(id: &str) -> RecordId {
    RecordId {
        module: "anvil".into(),
        category: "authenticator".into(),
        id: id.into(),
    }
}

/// Enrolled authenticators, `(record id, key)`.
pub fn enrolled(store: &SqliteStore) -> Result<Vec<(String, Authenticator)>, ActionError> {
    Ok(wait(store.records("anvil", "authenticator"))?
        .into_iter()
        .filter(|(_, st)| st.status == Status::Present)
        .filter_map(|(r, st)| Some((r.id, Authenticator::from_fields(|k| st.text(k))?)))
        .collect())
}

/// The readable keys, refused for an owned store that has none: a key that cannot be read is
/// never "no key" (`.ctdd/stories/ST-243/step-0.md` R-5).
fn keys(store: &SqliteStore) -> Result<Vec<(String, Authenticator)>, ActionError> {
    let known = enrolled(store)?;
    if known.is_empty() && store.owned().map_err(map_store)? {
        return Err(refuse(
            PRESENCE_UNREADABLE,
            "a key was enrolled in this store and none can be read: restore a later backup",
        ));
    }
    Ok(known)
}

/// `W` in minutes from `anvil.presence_minutes`; a stored value out of limits reads as 15.
pub fn minutes(store: &SqliteStore) -> Result<u32, ActionError> {
    let rec = RecordId {
        module: "anvil".into(),
        category: "settings".into(),
        id: "pilot".into(),
    };
    let st = wait(store.state(&rec))?;
    let stored = st.and_then(|s| s.text("anvil.presence_minutes"));
    Ok(minutes_from_setting(stored.as_deref()))
}

fn write(ctx: &Ctx, store: &SqliteStore, changes: &[LocalChange]) -> Result<(), ActionError> {
    block_on(store.apply_local(ctx.presence.now_ms(), changes))?
        .map_err(map_apply)
        .map(drop)
}

fn change(record: &RecordId, c: Change) -> LocalChange {
    LocalChange {
        record: record.clone(),
        change: c,
        author: Author::UiUser,
    }
}

// ---------------------------------------------------------------------------------------------
// Proofs

/// The challenge a client data JSON carries.
fn challenge_of(client_data: &[u8]) -> Option<Vec<u8>> {
    let v: serde_json::Value = serde_json::from_slice(client_data).ok()?;
    b64url_decode(v.get("challenge")?.as_str()?)
}

fn proof_error(why: &str) -> ActionError {
    if why == "wrong origin" {
        refuse("proof_invalid", LOCALHOST)
    } else {
        refuse("proof_invalid", why)
    }
}

/// Consumes the challenge the proof answers, then verifies the assertion (D-3: spent either way).
pub fn verify_proof(
    ctx: &Ctx,
    store: &SqliteStore,
    proof: &Value,
    purpose: Purpose,
    binding: Option<(&str, &str)>,
) -> Result<(), ActionError> {
    let a = Assertion {
        credential_id: bytes(proof, "credential_id")?,
        client_data_json: bytes(proof, "client_data_json")?,
        authenticator_data: bytes(proof, "authenticator_data")?,
        signature: bytes(proof, "signature")?,
    };
    let challenge = challenge_of(&a.client_data_json)
        .ok_or_else(|| refuse("proof_invalid", "client data unreadable"))?;
    ctx.presence
        .take_challenge(&challenge, purpose, binding)
        .map_err(|id| refuse(id, "the challenge is unknown, used or too old"))?;
    let known = enrolled(store)?;
    let keys: Vec<_> = known.iter().map(|(_, a)| a.clone()).collect();
    let (auth, new) = verify_assertion(&a, &keys, &challenge, &origin(ctx)).map_err(proof_error)?;
    if new != auth.sign_count {
        let mut updated = auth.clone();
        updated.sign_count = new;
        // not on a copy, which accepts no write: the window must open there (ST-243 step 0)
        if store.at_place()
            && let Some((id, _)) = known
                .iter()
                .find(|(_, k)| k.credential_id == updated.credential_id)
        {
            let record = authenticator_record(id);
            let c = change(
                &record,
                Change::field("sign_count", new.to_string().as_bytes()),
            );
            write(ctx, store, &[c])?;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Routes

/// `GET /api/presence`: reads the lock only while a window is open; writes nothing.
pub fn state(ctx: &Ctx, store: &SqliteStore) -> Outcome {
    let left = ctx.presence.left();
    let list = enrolled(store)?
        .into_iter()
        .map(|(id, a)| {
            obj([
                ("id", Value::Str(id)),
                ("label", Value::Str(a.label)),
                ("created_at", Value::Int(a.created_at)),
            ])
        })
        .collect();
    let mut o = vec![
        ("open", Value::Bool(left.is_ok())),
        ("minutes", int(minutes(store)?.into())),
        ("authenticators", Value::List(list)),
        ("sandbox", Value::Bool(ctx.sandbox)),
        ("copy", Value::Bool(!store.at_place())),
    ];
    // what taking the store over would do, for the page to show first (ST-243 step 0 R-4)
    if !store.at_place() {
        o.push(("adopt", adopt::preview(store)?));
    }
    match left {
        Ok(s) => {
            o.push(("remaining_s", int(s)));
            o.push(("expires_at", int(ctx.presence.now_s() + s)));
            o.push(("reason_closed", Value::Str(String::new())));
        }
        Err(why) => {
            o.push(("remaining_s", int(0)));
            let id = why.map_or("", CloseReason::id);
            o.push(("reason_closed", Value::Str(id.into())));
        }
    }
    Ok(obj(o))
}

/// `POST /api/presence/challenge` `{purpose, id?, fingerprint?}`.
pub fn challenge(ctx: &Ctx, run: &Run, body: &Value) -> Outcome {
    let need_window = || {
        ctx.presence
            .is_open()
            .then_some(())
            .ok_or_else(|| refuse("presence_required", "open the presence window first"))
    };
    let (purpose, binding) = match text(body, "purpose") {
        Some("open") => {
            keys(run.store)?;
            (Purpose::Open, None)
        }
        Some("enrol") => {
            // the place first, so a copy answers `store_is_copy` (ST-243 step 0 R-5)
            at_place(run.store)?;
            if !keys(run.store)?.is_empty() {
                need_window()?;
            }
            (Purpose::Enrol, None)
        }
        Some("go") => {
            need_window()?;
            let (Some(id), Some(fp)) = (text(body, "id"), text(body, "fingerprint")) else {
                return Err(bad("go needs id and fingerprint"));
            };
            let same = gate::read_card(run, id)?.is_some_and(|g| g.fingerprint == fp);
            if !same {
                return Err(refuse(
                    "gesture_changed",
                    "the gesture changed since it was shown",
                ));
            }
            (Purpose::Go, Some((id.to_string(), fp.to_string())))
        }
        _ => return Err(bad("purpose is open, enrol or go")),
    };
    let c = ctx.presence.make_challenge(purpose, binding);
    // The browser asks the authenticator for these credentials only (public handles, not keys).
    let credentials = enrolled(run.store)?
        .into_iter()
        .map(|(_, a)| Value::Str(a.credential_id))
        .collect();
    Ok(obj([
        ("challenge", Value::Str(b64url_encode(&c))),
        ("credentials", Value::List(credentials)),
    ]))
}

/// `POST /api/presence/open` `{proof}`.
pub fn open(ctx: &Ctx, store: &SqliteStore, body: &Value) -> Outcome {
    let proof = get(body, "proof").ok_or_else(|| bad("proof is missing"))?;
    if keys(store)?.is_empty() {
        return Err(refuse("not_enrolled", "no authenticator is enrolled"));
    }
    if ctx.presence.lock_now() != Lock::Unlocked {
        return Err(refuse("lock_unreadable", "the screen lock cannot be read"));
    }
    verify_proof(ctx, store, proof, Purpose::Open, None)?;
    let m = minutes(store)?;
    ctx.presence.open(m);
    // The one place the secret leaves the server: the page keeps it in memory (D-9).
    let secret = ctx.presence.secret().unwrap_or_default();
    let mut o = state(ctx, store)?;
    if let Value::Object(m) = &mut o {
        m.insert("secret".into(), Value::Str(secret));
    }
    Ok(o)
}

/// `POST /api/presence/open-simulated`: sandbox stores only, no proof (ST-167).
pub fn open_simulated(ctx: &Ctx, store: &SqliteStore) -> Outcome {
    if !(ctx.sandbox && crate::sandbox::is_sandbox(&ctx.store)) {
        return Err(refuse(
            "sandbox_only",
            "simulated presence needs a sandbox store",
        ));
    }
    ctx.presence.open(minutes(store)?);
    let secret = ctx.presence.secret().unwrap_or_default();
    let mut o = state(ctx, store)?;
    if let Value::Object(m) = &mut o {
        m.insert("secret".into(), Value::Str(secret));
    }
    Ok(o)
}

/// `POST /api/presence/close`.
pub fn close(ctx: &Ctx, store: &SqliteStore) -> Outcome {
    ctx.presence.close();
    state(ctx, store)
}

/// `POST /api/presence/enrol` `{credential_id, client_data_json, authenticator_data, spki, alg, label?}`.
pub fn enrol(ctx: &Ctx, store: &SqliteStore, body: &Value) -> Outcome {
    at_place(store)?;
    let known = keys(store)?;
    if !known.is_empty() && !ctx.presence.is_open() {
        return Err(refuse(
            "presence_required",
            "open the presence window first",
        ));
    }
    let r = Registration {
        credential_id: bytes(body, "credential_id")?,
        client_data_json: bytes(body, "client_data_json")?,
        authenticator_data: bytes(body, "authenticator_data")?,
        spki: bytes(body, "spki")?,
        alg: match get(body, "alg") {
            Some(Value::Int(n)) => *n,
            _ => return Err(bad("alg is missing")),
        },
    };
    let label = match text(body, "label") {
        None | Some("") => format!("Authenticator {}", known.len() + 1),
        Some(l) if label_ok(l) => l.to_string(),
        Some(_) => return Err(bad("the label is 1 to 40 characters, one line")),
    };
    let challenge = challenge_of(&r.client_data_json)
        .ok_or_else(|| refuse("proof_invalid", "client data unreadable"))?;
    ctx.presence
        .take_challenge(&challenge, Purpose::Enrol, None)
        .map_err(|id| refuse(id, "the challenge is unknown, used or too old"))?;
    let (credential_id, spki) =
        verify_registration(&r, &challenge, &origin(ctx)).map_err(proof_error)?;
    let id = b64url_encode(&Sha256::digest(&r.credential_id)[..16]);
    if known.iter().any(|(_, a)| a.credential_id == credential_id) {
        return Ok(obj([
            ("id", Value::Str(id)),
            ("changed", Value::Bool(false)),
        ]));
    }
    if known.len() >= AUTHENTICATORS_MAX {
        return Err(refuse(
            "authenticator_limit",
            "eight authenticators are enrolled; remove one first",
        ));
    }
    let a = Authenticator {
        credential_id,
        spki,
        alg: r.alg,
        label,
        created_at: i64::try_from(ctx.presence.now_s()).unwrap_or(i64::MAX),
        sign_count: 0,
    };
    let record = authenticator_record(&id);
    let changes: Vec<_> = a
        .fields()
        .into_iter()
        .map(|(k, v)| change(&record, Change::field(k, v.as_bytes())))
        .collect();
    write(ctx, store, &changes)?;
    // a failure is repaired at the next opening: the key record counts as owned
    if let Err(e) = store.set_owned() {
        eprintln!("{}", map_store(e).message());
    }
    Ok(obj([
        ("id", Value::Str(id)),
        ("changed", Value::Bool(true)),
    ]))
}

/// `POST /api/presence/remove` `{id}`.
pub fn remove(ctx: &Ctx, store: &SqliteStore, body: &Value) -> Outcome {
    at_place(store)?;
    if !ctx.presence.is_open() {
        return Err(refuse(
            "presence_required",
            "open the presence window first",
        ));
    }
    let id = text(body, "id").ok_or_else(|| bad("id is missing"))?;
    let known = enrolled(store)?;
    if !known.iter().any(|(k, _)| k == id) {
        return Ok(obj([("changed", Value::Bool(false))]));
    }
    if known.len() == 1 {
        return Err(refuse(
            "last_authenticator",
            "the last authenticator cannot be removed",
        ));
    }
    write(
        ctx,
        store,
        &[change(&authenticator_record(id), Change::Delete)],
    )?;
    Ok(obj([("changed", Value::Bool(true))]))
}

#[cfg(test)]
mod tests {
    use super::ct_eq;

    #[test]
    fn ct_eq_compares_every_byte_and_the_length() {
        assert!(ct_eq(b"abcd", b"abcd"));
        assert!(!ct_eq(b"abcd", b"abce"));
        assert!(!ct_eq(b"abcd", b"xbcd"));
        assert!(!ct_eq(b"abcd", b"abc"));
        assert!(!ct_eq(b"", b"a"));
    }
}
