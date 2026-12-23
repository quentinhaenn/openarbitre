//! Presence routes and the gate through `routes::handle` with a manual clock, a simulated lock,
//! a simulated forge and a simulated authenticator (ST-36 T-4, T-5; matrices US-3 to US-6).
//! The action dispatcher is a spy: it answers `agents.gesture.show` with the card under test and
//! records every other call, so a refused go is proven by the absence of its call.

use std::cell::RefCell;
use std::sync::atomic::{AtomicU8, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use anvil_core::{
    ActionDescriptor, ActionError, Author, Forge, ForgeKind, ForgeObject, ForgeState,
    LocalBoxFuture, Lock, PortError, Principal, Store, Value, decode, state_change, state_record,
};
use anvil_sqlite::{Options, SqliteStore};
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use p256::pkcs8::EncodePublicKey;
use sha2::{Digest, Sha256};

use super::presence::Presence;
use super::routes::{Ctx, Handled, Req, handle};
use super::webauthn::{b64url_decode, b64url_encode};
use crate::cli::Outcome;
use crate::modules::{self, Modules};
use crate::store::block_on;

const NOW: u64 = 1_768_485_900_000;
const PORT: u16 = 8406;
const ORIGIN: &str = "http://localhost:8406";

// ---- spy dispatcher --------------------------------------------------------------------------

thread_local! {
    static SHOW: RefCell<Option<Outcome>> = const { RefCell::new(None) };
    static CALLS: RefCell<Vec<(String, Principal)>> = const { RefCell::new(Vec::new()) };
    static LAST_INPUT: RefCell<Option<Value>> = const { RefCell::new(None) };
}

fn spy(
    a: &ActionDescriptor,
    input: Value,
    principal: Principal,
    _: &Modules,
    _: &SqliteStore,
) -> Outcome {
    if a.name == "agents.gesture.show" {
        return SHOW.with(|s| s.borrow().clone().expect("a card was set"));
    }
    CALLS.with(|c| c.borrow_mut().push((a.name.clone(), principal)));
    LAST_INPUT.with(|l| *l.borrow_mut() = Some(input.clone()));
    let id = match &input {
        Value::Object(o) => o.get("id").cloned().unwrap_or(Value::Str(String::new())),
        _ => Value::Str(String::new()),
    };
    Ok(Value::Object(
        [
            ("id".to_string(), id),
            ("changed".into(), Value::Bool(true)),
        ]
        .into(),
    ))
}

fn calls() -> Vec<String> {
    CALLS.with(|c| c.borrow().iter().map(|(n, _)| n.clone()).collect())
}

/// Repositories of the declared projects `e` (employer) and `p` (personal).
const EMPLOYER: &str = "/repos/e";
const PERSONAL: &str = "/repos/p";

fn card(
    fp: &str,
    critical: bool,
    scope: &str,
    target: &str,
    modified_at: u64,
    v: Option<&str>,
) -> Outcome {
    card_in(EMPLOYER, fp, critical, scope, target, modified_at, v)
}

fn card_in(
    repo: &str,
    fp: &str,
    critical: bool,
    scope: &str,
    target: &str,
    modified_at: u64,
    v: Option<&str>,
) -> Outcome {
    let object = v.map_or(String::new(), |v| {
        format!(r#"{{"kind":"code_review","locator":"o/r#7","seen_version":"{v}"}}"#)
    });
    let json = format!(
        r#"{{"critical":{critical},"fingerprint":"{fp}","id":"g1","modified_at":{modified_at},"objects":[{object}],"repo":"{repo}","scope":"{scope}","target":"{target}"}}"#
    );
    Ok(decode(&json).expect("card json"))
}

fn plain() -> Outcome {
    card("fp1", false, "merge", "", NOW - 3_600_000, Some("7"))
}

// ---- simulated forge -------------------------------------------------------------------------

type Hook = Arc<Mutex<Option<Box<dyn FnOnce() + Send>>>>;

#[derive(Clone, Default)]
struct Sim {
    version: Arc<AtomicU64>,
    /// 0 open, 1 closed, 2 merged (ST-142).
    state: Arc<AtomicU8>,
    fail: Arc<AtomicU8>,
    reads: Arc<AtomicUsize>,
    during: Hook,
}

impl Forge for Sim {
    fn read<'a>(
        &'a self,
        _: ForgeKind,
        _: &'a str,
    ) -> LocalBoxFuture<'a, Result<ForgeObject, PortError>> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        if let Some(f) = self.during.lock().unwrap().take() {
            f();
        }
        let r = if self.fail.load(Ordering::SeqCst) == 1 {
            Err(PortError::Unreachable)
        } else {
            Ok(ForgeObject {
                state: match self.state.load(Ordering::SeqCst) {
                    0 => ForgeState::Open,
                    1 => ForgeState::Closed,
                    _ => ForgeState::Merged,
                },
                version: self.version.load(Ordering::SeqCst),
                head: None,
                base: None,
                passed: false,
            })
        };
        Box::pin(core::future::ready(r))
    }
}

// ---- fixture ---------------------------------------------------------------------------------

const UNLOCKED: u8 = 0;
const LOCKED: u8 = 1;
const UNREADABLE: u8 = 2;

struct Fx {
    ctx: Ctx,
    modules: Modules,
    clock: Arc<AtomicU64>,
    lock: Arc<AtomicU8>,
    lock_reads: Arc<AtomicUsize>,
    /// Forge of the `employer` account.
    forge: Sim,
    personal: Sim,
    /// Environments with an account bound.
    bound: Arc<Mutex<Vec<&'static str>>>,
    key: SigningKey,
    /// The secret last returned by `presence/open` (what the page keeps in memory).
    secret: std::sync::Mutex<Option<String>>,
    /// What runs the actions: the spy, or the real dispatch (`pilot_page`).
    call: super::routes::CallFn,
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("anvil-go-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn fx(tag: &str) -> Fx {
    let d = dir(tag);
    let path = d.join("a.db");
    let store = SqliteStore::open(&path, &Options::default()).unwrap();
    let device = crate::store::wait(store.device()).unwrap();
    let on = |m: &str| anvil_core::LocalChange {
        record: state_record(device),
        change: state_change(m, true),
        author: Author::System,
    };
    block_on(store.apply_local(NOW, &[on("agents"), on("prs")]))
        .unwrap()
        .unwrap();
    let sim_clock = anvil_core::SimClock::new(NOW);
    let mem = anvil_memory::ops::Ctx::new(&sim_clock, Author::UiUser, "declare");
    for (name, env, repo) in [("e", "employer", EMPLOYER), ("p", "personal", PERSONAL)] {
        let repos = [repo.to_string()];
        anvil_core::ready(anvil_memory::ops::set_project(
            &store, &mem, name, env, &repos,
        ))
        .unwrap();
    }
    drop(store);
    serving(path, d)
}

/// The presence server on the store at `path`, its web directory under `d`.
fn serving(path: std::path::PathBuf, d: std::path::PathBuf) -> Fx {
    let clock = Arc::new(AtomicU64::new(NOW));
    let lock = Arc::new(AtomicU8::new(UNLOCKED));
    let lock_reads = Arc::new(AtomicUsize::new(0));
    let (c, l, n) = (clock.clone(), lock.clone(), lock_reads.clone());
    let reader = move || {
        n.fetch_add(1, Ordering::SeqCst);
        match l.load(Ordering::SeqCst) {
            UNLOCKED => Lock::Unlocked,
            LOCKED => Lock::Locked,
            _ => Lock::Unreadable,
        }
    };
    let mut ctx = Ctx::new(PORT, path, d.join("web"));
    ctx.presence = Presence::new(Box::new(move || c.load(Ordering::SeqCst)), Box::new(reader));
    let forge = Sim::default();
    forge.version.store(7, Ordering::SeqCst);
    let personal = Sim::default();
    personal.version.store(7, Ordering::SeqCst);
    let bound: Arc<Mutex<Vec<&'static str>>> = Arc::new(Mutex::new(vec!["employer", "personal"]));
    let (e, p, b) = (forge.clone(), personal.clone(), bound.clone());
    ctx.forge_for = Box::new(move |env| {
        let (tag, sim) = match env {
            "employer" => ("employer", &e),
            "personal" => ("personal", &p),
            _ => return None,
        };
        b.lock()
            .unwrap()
            .contains(&tag)
            .then(|| Box::new(sim.clone()) as Box<dyn Forge>)
    });
    CALLS.with(|c| c.borrow_mut().clear());
    SHOW.with(|s| *s.borrow_mut() = Some(plain()));
    Fx {
        ctx,
        modules: modules::all(),
        clock,
        lock,
        lock_reads,
        forge,
        personal,
        bound,
        key: SigningKey::from_slice(&[7u8; 32]).unwrap(),
        secret: Default::default(),
        call: spy,
    }
}

/// ST-223: one `POST /api/pilot/<action>` from the pilot's page, presence open, on the store at
/// `path`, the action really run.
pub(crate) fn pilot_page(path: &std::path::Path, action: &str, input: &str) -> serde_json::Value {
    let d = path.parent().expect("a store in a directory").to_path_buf();
    let mut f = serving(path.to_path_buf(), d);
    f.call = crate::call::call_as;
    // a store that already holds the key of an earlier call only opens the window
    let known = get_presence(&f);
    if known.data()["authenticators"]
        .as_array()
        .is_none_or(Vec::is_empty)
    {
        assert_eq!(f.enrol().json["ok"], true);
    }
    assert_eq!(f.open().json["ok"], true);
    post(
        &f,
        &format!("pilot/{action}"),
        &format!(r#"{{"input":{input}}}"#),
    )
    .json
}

struct Resp {
    status: u16,
    body: Vec<u8>,
    json: serde_json::Value,
    refused: Option<(&'static str, String)>,
    headers: Vec<(String, String)>,
}

impl Resp {
    fn id(&self) -> String {
        self.json["error"]["id"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    }
    fn data(&self) -> &serde_json::Value {
        assert_eq!(self.json["ok"], true, "{}", self.json);
        &self.json["data"]
    }
}

fn request(fx: &Fx, method: &str, url: &str, body: &str, extra: impl Fn(&mut Req)) -> Resp {
    let mut req = Req {
        method: method.into(),
        url: url.into(),
        hosts: vec![format!("localhost:{PORT}")],
        origins: vec![ORIGIN.into()],
        fetch_sites: vec!["same-origin".into()],
        presence: fx.secret.lock().unwrap().iter().cloned().collect(),
        content_length: None,
    };
    extra(&mut req);
    let Handled::Reply(r) = handle(&fx.ctx, &req, &mut body.as_bytes(), &fx.modules, fx.call)
    else {
        panic!("parked")
    };
    let json: serde_json::Value =
        serde_json::from_slice(&r.body).unwrap_or(serde_json::Value::Null);
    if let Some(v) = json["data"]["secret"].as_str() {
        *fx.secret.lock().unwrap() = Some(v.into());
    }
    Resp {
        status: r.status,
        body: r.body,
        json,
        refused: r.refused.map(|x| (x.rule, x.value)),
        headers: r.headers.clone(),
    }
}

fn post(fx: &Fx, path: &str, body: &str) -> Resp {
    request(fx, "POST", &format!("/api/{path}"), body, |_| {})
}

fn get_presence(fx: &Fx) -> Resp {
    request(fx, "GET", "/api/presence", "", |_| {})
}

// ---- simulated authenticator -----------------------------------------------------------------

const CRED: &[u8] = b"credential-1";

fn client_data(kind: &str, challenge: &[u8], origin: &str) -> Vec<u8> {
    format!(
        r#"{{"type":"{kind}","challenge":"{}","origin":"{origin}"}}"#,
        b64url_encode(challenge)
    )
    .into_bytes()
}

fn auth_data(flags: u8, attested: Option<&[u8]>) -> Vec<u8> {
    let mut d = Sha256::digest(b"localhost").to_vec();
    d.push(flags);
    d.extend_from_slice(&[0; 4]);
    if let Some(cred) = attested {
        d.extend_from_slice(&[0; 16]);
        d.extend_from_slice(&(cred.len() as u16).to_be_bytes());
        d.extend_from_slice(cred);
    }
    d
}

impl Fx {
    fn spki(&self) -> Vec<u8> {
        self.key
            .verifying_key()
            .to_public_key_der()
            .unwrap()
            .as_bytes()
            .to_vec()
    }

    fn challenge(&self, body: &str) -> Vec<u8> {
        let r = post(self, "presence/challenge", body);
        b64url_decode(r.data()["challenge"].as_str().unwrap()).unwrap()
    }

    /// The `proof` object for `challenge`.
    fn proof(&self, challenge: &[u8]) -> String {
        self.proof_counted(challenge, 0)
    }

    /// The `proof` object for `challenge`, the authenticator counter at `n` (ST-143).
    fn proof_counted(&self, challenge: &[u8], n: u32) -> String {
        let cd = client_data("webauthn.get", challenge, ORIGIN);
        let mut ad = auth_data(0x05, None);
        ad[33..37].copy_from_slice(&n.to_be_bytes());
        let mut msg = ad.clone();
        msg.extend_from_slice(&Sha256::digest(&cd));
        let sig: Signature = self.key.sign(&msg);
        format!(
            r#"{{"credential_id":"{}","client_data_json":"{}","authenticator_data":"{}","signature":"{}"}}"#,
            b64url_encode(CRED),
            b64url_encode(&cd),
            b64url_encode(&ad),
            b64url_encode(sig.to_der().as_bytes())
        )
    }

    fn enrol_body(&self, challenge: &[u8], alg: i64, cred: &[u8]) -> String {
        format!(
            r#"{{"credential_id":"{}","client_data_json":"{}","authenticator_data":"{}","spki":"{}","alg":{alg}}}"#,
            b64url_encode(cred),
            b64url_encode(&client_data("webauthn.create", challenge, ORIGIN)),
            b64url_encode(&auth_data(0x45, Some(cred))),
            b64url_encode(&self.spki())
        )
    }

    fn enrol_as(&self, cred: &[u8]) -> Resp {
        let c = self.challenge(r#"{"purpose":"enrol"}"#);
        post(self, "presence/enrol", &self.enrol_body(&c, -7, cred))
    }

    fn enrol(&self) -> Resp {
        self.enrol_as(CRED)
    }

    fn open(&self) -> Resp {
        let c = self.challenge(r#"{"purpose":"open"}"#);
        let p = self.proof(&c);
        post(self, "presence/open", &format!(r#"{{"proof":{p}}}"#))
    }

    /// The refusal of a challenge to open.
    fn open_id(&self) -> String {
        post(self, "presence/challenge", r#"{"purpose":"open"}"#).id()
    }

    fn enrolled_open(tag: &str) -> Fx {
        let f = fx(tag);
        assert_eq!(f.enrol().json["ok"], true);
        assert_eq!(f.open().json["ok"], true);
        f
    }

    fn advance(&self, ms: u64) {
        self.clock.fetch_add(ms, Ordering::SeqCst);
    }

    fn go(&self, extra: &str) -> Resp {
        let body = format!(
            r#"{{"input":{{"id":"g1","fingerprint":"fp1"}},"seen":{{"fingerprint":"fp1","version":7}}{extra}}}"#
        );
        post(self, "pilot/agents.gesture.grant", &body)
    }
}

// ---- US-3: the window ------------------------------------------------------------------------

#[test]
fn enrolment_stores_a_key_and_leaves_the_window_closed() {
    // rows 15 and 7 of US-6
    let f = fx("enrol");
    let r = f.enrol();
    assert_eq!(r.data()["changed"], true);
    let s = get_presence(&f);
    let d = s.data();
    assert_eq!(d["open"], false);
    assert_eq!(d["authenticators"].as_array().unwrap().len(), 1);
    assert_eq!(d["authenticators"][0]["label"], "Authenticator 1");
    assert_eq!(d["minutes"], 15);
    let text = s.json.to_string();
    assert!(
        !text.contains(&b64url_encode(&f.spki())),
        "no key material: {text}"
    );
    let again = post(&f, "presence/challenge", r#"{"purpose":"enrol"}"#);
    assert_eq!(
        again.id(),
        "presence_required",
        "closed window, second enrolment"
    );
}

#[test]
fn a_valid_proof_opens_for_fifteen_minutes_and_closes_at_exactly_900_s() {
    let f = fx("open");
    f.enrol();
    let r = f.open();
    assert_eq!(
        (r.data()["open"].clone(), r.data()["remaining_s"].clone()),
        (true.into(), 900.into())
    );
    f.advance(899_000);
    assert_eq!(get_presence(&f).data()["remaining_s"], 1);
    f.advance(1_000);
    let s = get_presence(&f);
    assert_eq!(
        (s.data()["open"].clone(), s.data()["reason_closed"].clone()),
        (false.into(), "expired".into())
    );
}

#[test]
fn a_proof_works_once_and_a_challenge_expires_after_120_s() {
    let f = fx("replay");
    f.enrol();
    let c = f.challenge(r#"{"purpose":"open"}"#);
    let p = f.proof(&c);
    let body = format!(r#"{{"proof":{p}}}"#);
    assert_eq!(post(&f, "presence/open", &body).json["ok"], true);
    assert_eq!(post(&f, "presence/open", &body).id(), "proof_invalid");
    let c = f.challenge(r#"{"purpose":"open"}"#);
    let p = f.proof(&c);
    f.advance(121_000);
    let r = post(&f, "presence/open", &format!(r#"{{"proof":{p}}}"#));
    assert_eq!(r.id(), "proof_expired");
}

#[test]
fn a_challenge_made_for_one_purpose_does_not_serve_another() {
    let f = fx("purpose");
    let c = f.challenge(r#"{"purpose":"open"}"#);
    let r = post(&f, "presence/enrol", &f.enrol_body(&c, -7, CRED));
    assert_eq!(r.id(), "proof_invalid");
    assert_eq!(
        get_presence(&f).data()["authenticators"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
}

#[test]
fn a_lock_closes_the_window_for_good() {
    let f = Fx::enrolled_open("lock");
    f.lock.store(LOCKED, Ordering::SeqCst);
    let s = get_presence(&f);
    assert_eq!(
        (s.data()["open"].clone(), s.data()["reason_closed"].clone()),
        (false.into(), "screen_locked".into())
    );
    f.lock.store(UNLOCKED, Ordering::SeqCst);
    assert_eq!(
        get_presence(&f).data()["open"],
        false,
        "unlocking does not reopen"
    );
}

#[test]
fn an_unreadable_lock_closes_the_window_and_refuses_an_opening() {
    let f = Fx::enrolled_open("unreadable");
    f.lock.store(UNREADABLE, Ordering::SeqCst);
    let s = get_presence(&f);
    assert_eq!(s.data()["reason_closed"], "lock_unreadable");
    assert_eq!(f.open().id(), "lock_unreadable");
}

#[test]
fn nothing_reads_the_lock_and_no_thread_runs_while_closed() {
    let f = fx("rest");
    f.enrol();
    get_presence(&f);
    get_presence(&f);
    assert_eq!(f.lock_reads.load(Ordering::SeqCst), 0);
    assert!(!f.ctx.presence.watcher_running());
    f.open();
    assert!(f.ctx.presence.watcher_running());
    post(&f, "presence/close", "{}");
    let before = f.lock_reads.load(Ordering::SeqCst);
    get_presence(&f);
    assert_eq!(
        f.lock_reads.load(Ordering::SeqCst),
        before,
        "closed again: no read"
    );
}

#[test]
fn the_watcher_closes_a_locked_window_within_two_seconds() {
    let f = Fx::enrolled_open("watch");
    f.lock.store(LOCKED, Ordering::SeqCst);
    let t = std::time::Instant::now();
    while f.ctx.presence.watcher_running() && t.elapsed().as_millis() < 3_500 {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(
        !f.ctx.presence.watcher_running(),
        "the watcher did not see the lock"
    );
    assert!(t.elapsed().as_millis() <= 2_500, "{:?}", t.elapsed());
}

#[test]
fn a_clock_that_goes_back_does_not_extend_the_window() {
    let f = Fx::enrolled_open("back");
    f.clock.store(NOW - 600_000, Ordering::SeqCst);
    assert_eq!(get_presence(&f).data()["remaining_s"], 900);
}

#[test]
fn a_second_enrolment_needs_the_window_and_the_ninth_is_refused() {
    let f = fx("second");
    f.enrol();
    let denied = post(&f, "presence/challenge", r#"{"purpose":"enrol"}"#);
    assert_eq!(denied.id(), "presence_required");
    f.open();
    for n in 2..=8 {
        let r = f.enrol_as(format!("cred-{n}").as_bytes());
        assert_eq!(r.data()["changed"], true, "{n}");
    }
    assert_eq!(
        f.enrol_as(b"cred-3").data()["changed"],
        false,
        "same credential twice"
    );
    assert_eq!(f.enrol_as(b"cred-9").id(), "authenticator_limit");
    assert_eq!(
        get_presence(&f).data()["authenticators"]
            .as_array()
            .unwrap()
            .len(),
        8
    );
}

#[test]
fn enrolment_refuses_a_wrong_algorithm_and_stores_nothing() {
    let f = fx("alg");
    let c = f.challenge(r#"{"purpose":"enrol"}"#);
    let r = post(&f, "presence/enrol", &f.enrol_body(&c, -257, CRED));
    assert_eq!(r.id(), "proof_invalid");
    assert_eq!(
        get_presence(&f).data()["authenticators"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
}

#[test]
fn removing_the_last_authenticator_is_refused_and_an_unknown_one_changes_nothing() {
    let f = Fx::enrolled_open("remove");
    let id = get_presence(&f).data()["authenticators"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        post(&f, "presence/remove", &format!(r#"{{"id":"{id}"}}"#)).id(),
        "last_authenticator"
    );
    assert_eq!(
        post(&f, "presence/remove", r#"{"id":"nope"}"#).data()["changed"],
        false
    );
}

#[test]
fn a_challenge_for_a_go_needs_the_window_but_one_for_open_does_not() {
    let f = fx("chall");
    f.enrol();
    let open = post(&f, "presence/challenge", r#"{"purpose":"open"}"#);
    assert_eq!(open.data()["credentials"][0], b64url_encode(CRED));
    let go = r#"{"purpose":"go","id":"g1","fingerprint":"fp1"}"#;
    assert_eq!(post(&f, "presence/challenge", go).id(), "presence_required");
    f.open();
    assert_eq!(post(&f, "presence/challenge", go).json["ok"], true);
    let old = r#"{"purpose":"go","id":"g1","fingerprint":"old"}"#;
    assert_eq!(post(&f, "presence/challenge", old).id(), "gesture_changed");
}

#[test]
fn closing_ends_the_window_with_its_reason() {
    let f = Fx::enrolled_open("close");
    let r = post(&f, "presence/close", "{}");
    assert_eq!(r.data()["reason_closed"], "closed");
}

// ---- US-4: the gate --------------------------------------------------------------------------

#[test]
fn a_plain_go_runs_the_action_as_the_interface_user() {
    let f = Fx::enrolled_open("go");
    let r = f.go("");
    assert_eq!(r.data()["changed"], true);
    assert_eq!(calls(), ["agents.gesture.grant"]);
    CALLS.with(|c| assert_eq!(c.borrow()[0].1, Principal::Pilot));
}

#[test]
fn a_go_without_a_window_is_refused_and_writes_nothing() {
    let f = fx("nowindow");
    f.enrol();
    let r = f.go("");
    assert_eq!(r.id(), "presence_required");
    assert!(calls().is_empty());
    assert_eq!(r.refused, Some(("4.1", "presence_required".to_string())));
}

#[test]
fn a_go_with_a_bad_input_grants_nothing() {
    // ST-109: validation (`dispatch::prepare`) comes before the grant and the action.
    let f = Fx::enrolled_open("badgo");
    let body = r#"{"input":{"id":"g1","fingerprint":"fp1","bogus":1},"seen":{"fingerprint":"fp1","version":7}}"#;
    let r = post(&f, "pilot/agents.gesture.grant", body);
    assert_eq!((r.status, r.id().as_str()), (400, "input_invalid"));
    assert!(calls().is_empty());
}

#[test]
fn the_cycle_confirmation_needs_the_window_and_is_a_pilot_action_only() {
    let body = r#"{"input":{"chantier":"st-9","option":"validate","sheet_digest":"d","cycle":"light","size":"S"}}"#;
    let f = fx("cycle");
    f.enrol();
    assert_eq!(
        post(&f, "pilot/agents.chantier.decide", body).id(),
        "presence_required"
    );
    assert!(calls().is_empty());
    f.open();
    let ok = post(&f, "pilot/agents.chantier.decide", body);
    assert_eq!(ok.json["ok"], true, "{}", ok.json);
    assert_eq!(calls(), ["agents.chantier.decide"]);
    CALLS.with(|c| assert_eq!(c.borrow()[0].1, Principal::Pilot));
    let input = LAST_INPUT.with(|l| l.borrow().clone()).unwrap();
    let Value::Object(o) = input else { panic!() };
    assert_eq!(o.get("cycle"), Some(&Value::Str("light".into())));
    // a read action is not on the pilot route
    let shown = r#"{"input":{"chantier":"st-9"}}"#;
    assert_eq!(
        post(&f, "pilot/agents.chantier.show", shown).id(),
        "not_pilot_action"
    );
}

#[test]
fn a_changed_gesture_is_refused_for_every_pilot_answer() {
    let f = Fx::enrolled_open("changed");
    SHOW.with(|s| *s.borrow_mut() = Some(card("fp2", false, "merge", "", NOW, Some("7"))));
    assert_eq!(f.go("").id(), "gesture_changed");
    let done = r#"{"input":{"id":"g1"},"seen":{"fingerprint":"fp1"}}"#;
    assert_eq!(
        post(&f, "pilot/agents.gesture.done", done).id(),
        "gesture_changed"
    );
    assert!(calls().is_empty());
}

#[test]
fn the_object_is_read_again_and_a_moved_one_refuses() {
    let f = Fx::enrolled_open("object");
    f.forge.version.store(8, Ordering::SeqCst);
    let r = f.go("");
    assert_eq!(r.id(), "object_changed");
    assert!(r.json["error"]["message"].as_str().unwrap().contains('8'));
    assert!(calls().is_empty());
}

#[test]
fn an_unreachable_forge_refuses_as_not_verifiable() {
    let f = Fx::enrolled_open("forge");
    f.forge.fail.store(1, Ordering::SeqCst);
    assert_eq!(f.go("").id(), "not_verifiable");
    assert!(calls().is_empty());
}

#[test]
fn an_old_display_passes_when_nothing_changed() {
    let f = Fx::enrolled_open("old");
    f.advance(60_000);
    assert_eq!(f.go("").json["ok"], true);
}

#[test]
fn a_gesture_without_an_object_skips_the_read() {
    let f = Fx::enrolled_open("noobject");
    SHOW.with(|s| *s.borrow_mut() = Some(card("fp1", false, "merge", "", NOW, None)));
    assert_eq!(f.go("").json["ok"], true);
    assert_eq!(f.forge.reads.load(Ordering::SeqCst), 0);
}

#[test]
fn a_production_go_needs_the_typed_target_and_30_seconds() {
    let f = Fx::enrolled_open("prod");
    let prod = |mod_ago: u64| {
        SHOW.with(|s| {
            *s.borrow_mut() = Some(card(
                "fp1",
                false,
                "production",
                "prod-eu",
                NOW - mod_ago,
                Some("7"),
            ));
        });
    };
    prod(60_000);
    assert_eq!(f.go("").id(), "confirmation_required");
    assert_eq!(f.go(r#","confirm":"prod""#).id(), "confirmation_required");
    prod(10_000);
    let r = f.go(r#","confirm":"prod-eu""#);
    assert_eq!(r.id(), "production_too_recent");
    assert!(
        r.json["error"]["message"]
            .as_str()
            .unwrap()
            .contains("20 s")
    );
    prod(29_900);
    assert!(
        f.go(r#","confirm":"prod-eu""#).json["error"]["message"]
            .as_str()
            .unwrap()
            .contains("1 s")
    );
    prod(30_000);
    assert_eq!(f.go(r#","confirm":" prod-eu ""#).json["ok"], true);
    assert_eq!(calls(), ["agents.gesture.grant"]);
}

#[test]
fn a_production_go_with_nothing_to_name_is_refused() {
    let f = Fx::enrolled_open("noname");
    SHOW.with(|s| *s.borrow_mut() = Some(card("fp1", false, "production", "", NOW - 60_000, None)));
    assert_eq!(f.go(r#","confirm":"x""#).id(), "nothing_to_name");
}

#[test]
fn the_confirmation_is_ignored_outside_production() {
    let f = Fx::enrolled_open("noprod");
    assert_eq!(f.go(r#","confirm":"whatever""#).json["ok"], true);
}

fn critical() {
    SHOW.with(|s| {
        *s.borrow_mut() = Some(card("fp1", true, "merge", "prod", NOW - 60_000, Some("7")))
    });
}

#[test]
fn a_card_without_the_critical_flag_asks_the_proof() {
    let f = Fx::enrolled_open("noflag");
    let json = r#"{"fingerprint":"fp1","id":"g1","modified_at":1,"objects":[],"scope":"merge","target":""}"#;
    SHOW.with(|s| *s.borrow_mut() = Some(Ok(decode(json).expect("card json"))));
    assert_eq!(f.go("").id(), "proof_required");
}

#[test]
fn a_critical_go_needs_a_fresh_proof_bound_to_this_gesture_and_content() {
    let f = Fx::enrolled_open("critical");
    critical();
    assert_eq!(f.go("").id(), "proof_required");
    let go = |id: &str, fp: &str| {
        let c = f.challenge(&format!(
            r#"{{"purpose":"go","id":"{id}","fingerprint":"{fp}"}}"#
        ));
        f.proof(&c)
    };
    // a proof made for another gesture
    SHOW.with(|s| {
        *s.borrow_mut() = Some(card("fp1", true, "merge", "prod", NOW - 60_000, Some("7")))
    });
    let other = go("g2", "fp1");
    assert_eq!(f.go(&format!(r#","proof":{other}"#)).id(), "proof_invalid");
    // a proof made for the content as it was before
    let old = {
        // the challenge store checks the binding, so ask for a challenge for the old content first
        let c = f.challenge(r#"{"purpose":"go","id":"g1","fingerprint":"fp1"}"#);
        f.proof(&c)
    };
    SHOW.with(|s| {
        *s.borrow_mut() = Some(card("fp2", true, "merge", "prod", NOW - 60_000, Some("7")))
    });
    let body = format!(
        r#"{{"input":{{"id":"g1","fingerprint":"fp2"}},"seen":{{"fingerprint":"fp2","version":7}},"proof":{old}}}"#
    );
    assert_eq!(
        post(&f, "pilot/agents.gesture.grant", &body).id(),
        "proof_invalid"
    );
    assert!(calls().is_empty());
    // the right one passes, and spends itself
    critical();
    let good = go("g1", "fp1");
    assert_eq!(f.go(&format!(r#","proof":{good}"#)).json["ok"], true);
    assert_eq!(f.go(&format!(r#","proof":{good}"#)).id(), "proof_invalid");
}

#[test]
fn a_proof_is_spent_even_when_the_forge_then_refuses() {
    let f = Fx::enrolled_open("spent");
    critical();
    let c = f.challenge(r#"{"purpose":"go","id":"g1","fingerprint":"fp1"}"#);
    let p = f.proof(&c);
    f.forge.fail.store(1, Ordering::SeqCst);
    assert_eq!(f.go(&format!(r#","proof":{p}"#)).id(), "not_verifiable");
    f.forge.fail.store(0, Ordering::SeqCst);
    assert_eq!(f.go(&format!(r#","proof":{p}"#)).id(), "proof_invalid");
}

#[test]
fn a_proof_sent_for_a_plain_gesture_is_ignored_and_left_unspent() {
    let f = Fx::enrolled_open("ignored");
    let c = f.challenge(r#"{"purpose":"go","id":"g1","fingerprint":"fp1"}"#);
    let p = f.proof(&c);
    assert_eq!(f.go(&format!(r#","proof":{p}"#)).json["ok"], true);
    critical();
    assert_eq!(
        f.go(&format!(r#","proof":{p}"#)).json["ok"],
        true,
        "still spendable"
    );
}

#[test]
fn the_first_failing_check_wins() {
    let f = fx("order");
    f.enrol();
    // no window and a stale fingerprint: the window comes first
    SHOW.with(|s| *s.borrow_mut() = Some(card("fp9", true, "production", "p", NOW, Some("9"))));
    assert_eq!(f.go("").id(), "presence_required");
    f.open();
    // stale fingerprint, critical without proof, production unconfirmed, object moved: fingerprint first
    assert_eq!(f.go("").id(), "gesture_changed");
}

#[test]
fn a_show_that_fails_refuses_the_go() {
    let f = Fx::enrolled_open("showfails");
    SHOW.with(|s| {
        *s.borrow_mut() = Some(Err(ActionError::tool_error("storage_unavailable", "down")))
    });
    assert_eq!(f.go("").id(), "storage_unavailable");
    assert!(calls().is_empty());
}

#[test]
fn a_lock_during_the_forge_read_refuses_and_writes_nothing() {
    let f = Fx::enrolled_open("race");
    let lock = f.lock.clone();
    *f.forge.during.lock().unwrap() = Some(Box::new(move || lock.store(LOCKED, Ordering::SeqCst)));
    assert_eq!(f.go("").id(), "presence_required");
    assert!(calls().is_empty());
}

#[test]
fn other_pilot_answers_stop_after_the_fingerprint() {
    let f = Fx::enrolled_open("others");
    let seen = r#""seen":{"fingerprint":"fp1"}"#;
    for (action, input) in [
        ("agents.gesture.revoke", r#"{"id":"g1"}"#),
        ("agents.gesture.send-back", r#"{"id":"g1","note":"later"}"#),
        ("agents.gesture.done", r#"{"id":"g1"}"#),
    ] {
        let r = post(
            &f,
            &format!("pilot/{action}"),
            &format!(r#"{{"input":{input},{seen}}}"#),
        );
        assert_eq!(r.json["ok"], true, "{action}");
    }
    assert_eq!(f.forge.reads.load(Ordering::SeqCst), 0);
    assert_eq!(calls().len(), 3);
}

// ---- US-5: the route -------------------------------------------------------------------------

#[test]
fn the_pilot_route_refuses_every_foreign_request() {
    let f = Fx::enrolled_open("route");
    let body = r#"{"input":{"id":"g1"},"seen":{"fingerprint":"fp1"}}"#;
    let url = "/api/pilot/agents.gesture.done";
    let run = |m: &str, edit: fn(&mut Req)| request(&f, m, url, body, edit);
    assert_eq!(
        run("POST", |r| r.origins = vec!["https://evil.test".into()]).status,
        403
    );
    assert_eq!(run("POST", |r| r.origins = vec![]).status, 403);
    assert_eq!(
        run("POST", |r| r.fetch_sites = vec!["none".into()]).status,
        403
    );
    assert_eq!(run("POST", |r| r.fetch_sites = vec![]).status, 403);
    assert_eq!(
        run("POST", |r| r.hosts = vec!["evil.test:8406".into()]).status,
        421
    );
    assert_eq!(run("GET", |_| {}).status, 405);
    assert!(calls().is_empty());
    assert_eq!(run("POST", |_| {}).status, 200);
    assert_eq!(calls(), ["agents.gesture.done"]);
}

// ---- ST-85: the presence secret ---------------------------------------------------------------

const GO_BODY: &str = r#"{"input":{"id":"g1"},"seen":{"fingerprint":"fp1"}}"#;
const GO_URL: &str = "/api/pilot/agents.gesture.done";

#[test]
fn opening_returns_the_secret_once_and_sets_no_cookie() {
    let f = fx("secret-open");
    f.enrol();
    let r = f.open();
    let value = r.data()["secret"].as_str().unwrap().to_string();
    assert_eq!(value.len(), 43, "32 random bytes, base64url");
    assert!(
        r.headers
            .iter()
            .all(|(k, _)| !k.eq_ignore_ascii_case("set-cookie"))
    );
    assert!(!get_presence(&f).json.to_string().contains(&value));
    let closed = post(&f, "presence/close", "{}");
    assert!(!closed.json.to_string().contains(&value));
    assert!(closed.json["data"].get("secret").is_none());
}

#[test]
fn pilot_calls_need_the_header_wrong_or_right() {
    let f = Fx::enrolled_open("secret-route");
    let right = f.secret.lock().unwrap().clone().unwrap();
    let go = |c: Vec<String>| request(&f, "POST", GO_URL, GO_BODY, move |r| r.presence = c.clone());
    let none = go(vec![]);
    assert_eq!(none.id(), "presence_secret");
    assert_eq!(none.refused, Some(("5.5", "presence_secret".into())));
    assert_eq!(go(vec!["A".repeat(43)]).id(), "presence_secret");
    assert_eq!(go(vec![format!("{right}x")]).id(), "presence_secret");
    assert_eq!(
        go(vec![right[..right.len() - 1].into()]).id(),
        "presence_secret"
    );
    assert_eq!(go(vec![String::new()]).id(), "presence_secret");
    assert!(calls().is_empty());
    assert_eq!(go(vec![right]).json["ok"], true);
    assert_eq!(calls(), ["agents.gesture.done"]);
}

#[test]
fn a_reloaded_page_has_no_secret_and_must_reopen() {
    let f = Fx::enrolled_open("secret-reload");
    *f.secret.lock().unwrap() = None;
    assert_eq!(
        request(&f, "POST", GO_URL, GO_BODY, |_| {}).id(),
        "presence_secret"
    );
    assert!(calls().is_empty());
}

#[test]
fn the_secret_dies_with_the_window() {
    let f = Fx::enrolled_open("secret-life");
    let old = f.secret.lock().unwrap().clone().unwrap();
    post(&f, "presence/close", "{}");
    let closed = request(&f, "POST", GO_URL, GO_BODY, |_| {});
    assert_eq!(closed.id(), "presence_required");
    assert_eq!(f.open().json["ok"], true);
    let new = f.secret.lock().unwrap().clone().unwrap();
    assert_ne!(old, new);
    let with_old = |r: &mut Req| r.presence = vec![old.clone()];
    assert_eq!(
        request(&f, "POST", GO_URL, GO_BODY, with_old).id(),
        "presence_secret"
    );
    f.advance(900_000);
    let expired = request(&f, "POST", GO_URL, GO_BODY, |_| {});
    assert_eq!(expired.id(), "presence_required");
}

#[test]
fn no_answer_allows_another_origin_to_send_the_header() {
    let f = Fx::enrolled_open("secret-cors");
    let other = |r: &mut Req| {
        r.origins = vec!["http://localhost:5173".into()];
        r.fetch_sites = vec!["same-site".into()];
    };
    let all = [
        request(&f, "OPTIONS", GO_URL, "", other),
        request(&f, "POST", GO_URL, GO_BODY, other),
        request(&f, "GET", "/api/presence", "", other),
    ];
    assert_eq!(all[0].status, 403, "another origin's preflight");
    let same = request(&f, "OPTIONS", GO_URL, "", |_| {});
    assert_eq!(same.status, 405, "no preflight answer");
    assert!(
        all[1].refused.is_some(),
        "another origin is refused before any action"
    );
    assert!(calls().is_empty());
    for r in all {
        assert!(
            r.headers
                .iter()
                .all(|(k, _)| !k.to_ascii_lowercase().starts_with("access-control-"))
        );
    }
}

/// A body that opens the window when read: the request passed the secret check while closed.
struct OpensOnRead<'a>(&'a Presence, &'a [u8]);

impl std::io::Read for OpensOnRead<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.open(15);
        self.1.read(buf)
    }
}

#[test]
fn a_window_opened_while_the_body_is_read_does_not_skip_the_secret() {
    let f = fx("secret-race");
    f.enrol();
    let req = Req {
        method: "POST".into(),
        url: GO_URL.into(),
        hosts: vec![format!("localhost:{PORT}")],
        origins: vec![ORIGIN.into()],
        fetch_sites: vec!["same-origin".into()],
        presence: vec![],
        content_length: None,
    };
    let mut body = OpensOnRead(&f.ctx.presence, GO_BODY.as_bytes());
    let Handled::Reply(r) = handle(&f.ctx, &req, &mut body, &f.modules, spy) else {
        panic!("parked")
    };
    let refused = r.refused.map(|x| (x.rule, x.value));
    assert_eq!(refused, Some(("4.1", "presence_required".into())));
    assert!(calls().is_empty());
}

/// A body that closes and reopens the window when read: the secret changes under the request.
struct ReopensOnRead<'a>(&'a Presence, &'a [u8]);

impl std::io::Read for ReopensOnRead<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.close();
        self.0.open(15);
        self.1.read(buf)
    }
}

#[test]
fn a_window_reopened_while_the_body_is_read_does_not_keep_the_old_secret() {
    let f = Fx::enrolled_open("secret-reopen");
    let req = Req {
        method: "POST".into(),
        url: GO_URL.into(),
        hosts: vec![format!("localhost:{PORT}")],
        origins: vec![ORIGIN.into()],
        fetch_sites: vec!["same-origin".into()],
        presence: f.secret.lock().unwrap().iter().cloned().collect(),
        content_length: None,
    };
    let mut body = ReopensOnRead(&f.ctx.presence, GO_BODY.as_bytes());
    let Handled::Reply(r) = handle(&f.ctx, &req, &mut body, &f.modules, spy) else {
        panic!("parked")
    };
    let refused = r.refused.map(|x| (x.rule, x.value));
    assert_eq!(refused, Some(("5.5", "presence_secret".into())));
    assert!(calls().is_empty());
}

#[test]
fn a_second_enrolment_needs_the_secret_the_first_does_not() {
    let f = fx("enrol-secret");
    assert_eq!(f.enrol().json["ok"], true, "first key, no window");
    f.open();
    let keys = |f: &Fx| {
        get_presence(f).data()["authenticators"]
            .as_array()
            .unwrap()
            .len()
    };
    let no_header = |r: &mut Req| r.presence = vec![];
    let ask = |f: &Fx| {
        request(
            f,
            "POST",
            "/api/presence/challenge",
            r#"{"purpose":"enrol"}"#,
            no_header,
        )
    };
    assert_eq!(ask(&f).id(), "presence_secret");
    let c = f.challenge(r#"{"purpose":"enrol"}"#);
    let body = f.enrol_body(&c, -7, b"cred-2");
    let r = request(&f, "POST", "/api/presence/enrol", &body, no_header);
    assert_eq!(r.id(), "presence_secret");
    assert_eq!(keys(&f), 1, "nothing written");
    assert_eq!(post(&f, "presence/enrol", &body).data()["changed"], true);
    assert_eq!(keys(&f), 2);
}

#[test]
fn removing_an_authenticator_needs_the_secret() {
    let f = Fx::enrolled_open("remove-secret");
    f.enrol_as(b"cred-2");
    let id = get_presence(&f).data()["authenticators"][1]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let body = format!(r#"{{"id":"{id}"}}"#);
    let r = request(&f, "POST", "/api/presence/remove", &body, |r| {
        r.presence = vec![]
    });
    assert_eq!(r.id(), "presence_secret");
    let n = |f: &Fx| {
        get_presence(f).data()["authenticators"]
            .as_array()
            .unwrap()
            .len()
    };
    assert_eq!(n(&f), 2, "nothing removed");
    assert_eq!(post(&f, "presence/remove", &body).data()["changed"], true);
    assert_eq!(n(&f), 1);
}

#[test]
fn a_non_pilot_action_on_the_pilot_route_is_refused() {
    let f = Fx::enrolled_open("nonpilot");
    let r = post(&f, "pilot/anvil.item.list", r#"{"input":{}}"#);
    assert_eq!(r.id(), "not_pilot_action");
    assert!(calls().is_empty());
}

#[test]
fn the_generic_route_still_refuses_a_pilot_action() {
    let f = Fx::enrolled_open("generic");
    let r = post(
        &f,
        "agents.gesture.grant",
        r#"{"id":"g1","fingerprint":"fp1"}"#,
    );
    assert_eq!(r.id(), "presence_required");
    assert!(
        r.json["error"]["message"]
            .as_str()
            .unwrap()
            .contains("own route")
    );
    assert!(calls().is_empty());
}

#[test]
fn the_refusal_log_never_carries_a_proof() {
    let f = Fx::enrolled_open("log");
    critical();
    let c = f.challenge(r#"{"purpose":"go","id":"g2","fingerprint":"fp1"}"#);
    let p = f.proof(&c);
    let r = f.go(&format!(r#","proof":{p}"#));
    let (rule, value) = r.refused.expect("logged");
    assert_eq!((rule, value.as_str()), ("4.1", "proof_invalid"));
    let seen = r.json.to_string();
    assert!(!seen.contains(&p[..40]));
}

#[test]
fn every_non_interface_author_is_refused_by_the_foundation() {
    // RG-ST36-5.2: the gate is not the only lock
    let f = fx("authors");
    let catalog = modules::catalog(&f.modules, |m| m == "agents").unwrap();
    let pilot: Vec<_> = catalog.actions().iter().filter(|a| a.pilot_only).collect();
    assert!(pilot.len() >= 8, "{}", pilot.len());
    for a in pilot {
        for author in [Author::CliUser, Author::Assistant, Author::System] {
            let e = anvil_core::check_pilot(a, author).unwrap_err();
            assert_eq!(e.id(), "pilot_only", "{} {author:?}", a.name);
        }
        assert!(anvil_core::check_pilot(a, Author::UiUser).is_ok());
    }
}

// ---- US-6: settings --------------------------------------------------------------------------

#[test]
fn the_window_duration_takes_whole_minutes_in_limits() {
    let f = Fx::enrolled_open("minutes");
    let set = |v: &str| {
        post(
            &f,
            "pilot/anvil.settings.set",
            &format!(r#"{{"input":{{"key":"anvil.presence_minutes","value":"{v}"}}}}"#),
        )
    };
    for bad in ["0", "481", "x", "030", "1.5", "-1"] {
        assert_eq!(set(bad).id(), "settings_invalid", "{bad}");
    }
    assert!(calls().is_empty());
    assert_eq!(set("30").json["ok"], true);
    assert_eq!(set("480").json["ok"], true);
    assert_eq!(set("1").json["ok"], true);
}

#[test]
fn the_stored_duration_applies_to_the_next_opening() {
    let f = Fx::enrolled_open("stored");
    let store = SqliteStore::open(&f.ctx.store, &Options::default()).unwrap();
    let rec = anvil_core::RecordId {
        module: "anvil".into(),
        category: "settings".into(),
        id: "pilot".into(),
    };
    let write = |v: &str| {
        let c = anvil_core::LocalChange {
            record: rec.clone(),
            change: anvil_core::Change::field("anvil.presence_minutes", v.as_bytes()),
            author: Author::UiUser,
        };
        block_on(store.apply_local(NOW, &[c])).unwrap().unwrap();
    };
    write("30");
    assert_eq!(f.open().data()["remaining_s"], 1800);
    write("99999");
    assert_eq!(
        f.open().data()["remaining_s"],
        900,
        "out of limits reads as 15"
    );
}

#[test]
fn a_malformed_body_is_input_invalid() {
    let f = Fx::enrolled_open("badbody");
    let r = post(&f, "presence/open", r#"{"proof":{"credential_id":1}}"#);
    assert_eq!((r.status, r.id().as_str()), (400, "input_invalid"));
    assert_eq!(post(&f, "presence/open", "[]").status, 400);
    assert_eq!(request(&f, "GET", "/api/presence", "", |_| {}).status, 200);
    assert_eq!(
        request(&f, "POST", "/api/presence", "{}", |_| {}).status,
        405
    );
    assert_eq!(
        request(&f, "GET", "/api/presence/open", "", |_| {}).status,
        405
    );
    assert_eq!(post(&f, "presence/nope", "{}").status, 404);
}

// ---- ST-53: the merge is a pilot action --------------------------------------------------------

fn merge(f: &Fx) -> Resp {
    let input = r#"{"environment":"employer","locator":"a/b#1","head":"0123456789abcdef0123456789abcdef01234567","base":"main","title":"t","message":""}"#;
    post(f, "pilot/prs.merge", &format!(r#"{{"input":{input}}}"#))
}

#[test]
fn a_merge_with_the_window_closed_never_reaches_the_action() {
    let f = fx("prs-closed");
    assert_eq!(merge(&f).id(), "presence_required");
    assert!(calls().is_empty(), "{:?}", calls());
}

#[test]
fn a_merge_with_the_window_open_reaches_the_action_once() {
    let f = Fx::enrolled_open("prs-open");
    assert_eq!(merge(&f).json["ok"], true);
    assert_eq!(calls(), ["prs.merge"]);
}

#[test]
fn a_verdict_sent_by_the_client_is_refused_before_the_action() {
    let f = Fx::enrolled_open("prs-verdict");
    for name in [
        "decision_state",
        "decision_rules",
        "decision_impact",
        "decision_warning",
    ] {
        let input = format!(
            r#"{{"environment":"employer","locator":"a/b#1","head":"0123456789abcdef0123456789abcdef01234567","base":"main","title":"t","message":"","{name}":"pass"}}"#
        );
        let r = post(&f, "pilot/prs.merge", &format!(r#"{{"input":{input}}}"#));
        assert_eq!(r.id(), "input_invalid", "{name}");
    }
    assert!(calls().is_empty(), "{:?}", calls());
}

#[test]
fn the_generic_route_refuses_a_merge() {
    let f = Fx::enrolled_open("prs-generic");
    let r = post(&f, "prs.merge", "{}");
    assert_ne!(r.json["ok"], true);
    assert!(calls().is_empty(), "{:?}", calls());
}

// ---- ST-143: the signature counter ------------------------------------------------------------

fn stored_counter(f: &Fx) -> u32 {
    let store = SqliteStore::open(&f.ctx.store, &Options::default()).unwrap();
    let keys = super::presence::enrolled(&store).unwrap();
    assert_eq!(keys.len(), 1);
    keys[0].1.sign_count
}

fn open_counted(f: &Fx, n: u32) -> Resp {
    let c = f.challenge(r#"{"purpose":"open"}"#);
    let p = f.proof_counted(&c, n);
    post(f, "presence/open", &format!(r#"{{"proof":{p}}}"#))
}

#[test]
fn a_proof_stores_the_counter() {
    let f = fx("count-store");
    f.enrol();
    assert_eq!(stored_counter(&f), 0, "enrolment stores 0");
    assert_eq!(open_counted(&f, 7).json["ok"], true);
    assert_eq!(stored_counter(&f), 7);
}

#[test]
fn a_replayed_counter_is_refused() {
    let f = fx("count-replay");
    f.enrol();
    assert_eq!(open_counted(&f, 7).json["ok"], true);
    assert_eq!(open_counted(&f, 7).id(), "proof_invalid");
    assert_eq!(open_counted(&f, 8).json["ok"], true);
    assert_eq!(stored_counter(&f), 8);
}

#[test]
fn a_refused_counter_leaves_the_store_unchanged() {
    let f = fx("count-back");
    f.enrol();
    assert_eq!(open_counted(&f, 7).json["ok"], true);
    assert_eq!(open_counted(&f, 6).id(), "proof_invalid");
    assert_eq!(stored_counter(&f), 7);
}

#[test]
fn a_counter_that_stays_zero_keeps_working() {
    let f = fx("count-zero");
    f.enrol();
    assert_eq!(open_counted(&f, 0).json["ok"], true);
    assert_eq!(open_counted(&f, 0).json["ok"], true);
    assert_eq!(stored_counter(&f), 0);
}

// ---- ST-142: gate hardening -------------------------------------------------------------------

fn card_of(kind: &str, fp: &str, v: &str) -> Outcome {
    let json = format!(
        r#"{{"critical":false,"fingerprint":"{fp}","id":"g1","modified_at":{},"objects":[{{"kind":"{kind}","locator":"o/r#7","seen_version":"{v}"}}],"repo":"/repos/e","scope":"merge","target":""}}"#,
        NOW - 3_600_000
    );
    Ok(decode(&json).expect("card json"))
}

fn grant_seen(f: &Fx, version: &str) -> Resp {
    let body = format!(
        r#"{{"input":{{"id":"g1","fingerprint":"fp1"}},"seen":{{"fingerprint":"fp1","version":{version}}}}}"#
    );
    post(f, "pilot/agents.gesture.grant", &body)
}

#[test]
fn seen_version_string_roundtrips_u64_max() {
    let f = Fx::enrolled_open("v-max");
    f.forge.version.store(u64::MAX, Ordering::SeqCst);
    SHOW.with(|s| *s.borrow_mut() = Some(card_of("code_review", "fp1", "18446744073709551615")));
    let r = grant_seen(&f, r#""18446744073709551615""#);
    assert_eq!(r.json["ok"], true, "{}", r.json);
    assert_eq!(calls(), ["agents.gesture.grant"]);
}

#[test]
fn seen_version_string_mismatch_is_object_changed() {
    let f = Fx::enrolled_open("v-moved");
    f.forge.version.store(u64::MAX, Ordering::SeqCst);
    SHOW.with(|s| *s.borrow_mut() = Some(card_of("code_review", "fp1", "18446744073709551615")));
    let r = grant_seen(&f, r#""18446744073709551614""#);
    assert_eq!(r.id(), "object_changed");
    let msg = r.json["error"]["message"].as_str().unwrap();
    assert!(msg.ends_with("18446744073709551615"), "{msg}");
    assert!(calls().is_empty());
}

#[test]
fn seen_version_small_string_and_int_still_accepted() {
    let f = Fx::enrolled_open("v-small");
    assert_eq!(grant_seen(&f, r#""7""#).json["ok"], true);
    assert_eq!(grant_seen(&f, "7").json["ok"], true);
}

#[test]
fn seen_version_not_canonical_is_input_invalid() {
    let f = Fx::enrolled_open("v-bad");
    for v in [
        "-1", r#""x""#, r#""007""#, r#""+7""#, r#""""#, "1.5", "true",
    ] {
        assert_eq!(grant_seen(&f, v).id(), "input_invalid", "{v}");
    }
    assert!(calls().is_empty());
}

#[test]
fn a_merged_or_closed_review_is_refused() {
    for (state, tag) in [(1, "closed"), (2, "merged")] {
        let f = Fx::enrolled_open(&format!("state-{tag}"));
        f.forge.state.store(state, Ordering::SeqCst);
        assert_eq!(f.go("").id(), "object_not_open", "{tag}");
        assert!(calls().is_empty(), "{tag}");
    }
}

#[test]
fn an_open_review_passes() {
    let f = Fx::enrolled_open("state-open");
    assert_eq!(f.go("").json["ok"], true);
}

#[test]
fn a_completed_ci_run_passes() {
    let f = Fx::enrolled_open("state-ci");
    f.forge.state.store(1, Ordering::SeqCst);
    SHOW.with(|s| *s.borrow_mut() = Some(card_of("ci_run", "fp1", "7")));
    assert_eq!(f.go("").json["ok"], true);
}

const CHOOSE: &str = "pilot/anvil.item.choose";

fn choose_body(version: u64) -> String {
    format!(
        r#"{{"input":{{"id":"g1","option":"a"}},"seen":{{"fingerprint":"fp1","version":{version}}}}}"#
    )
}

#[test]
fn choose_on_a_decision_rereads_the_object() {
    let f = Fx::enrolled_open("choose-moved");
    f.forge.version.store(8, Ordering::SeqCst);
    assert_eq!(post(&f, CHOOSE, &choose_body(7)).id(), "object_changed");
    assert!(calls().is_empty());
    assert_eq!(f.forge.reads.load(Ordering::SeqCst), 1);
}

#[test]
fn choose_on_an_unmoved_object_passes() {
    let f = Fx::enrolled_open("choose-same");
    assert_eq!(post(&f, CHOOSE, &choose_body(7)).json["ok"], true);
    assert_eq!(calls(), ["anvil.item.choose"]);
}

#[test]
fn choose_on_a_non_gesture_item_passes() {
    let f = Fx::enrolled_open("choose-item");
    SHOW.with(|s| *s.borrow_mut() = Some(Err(ActionError::refusal("gesture_unknown", "no"))));
    let body = r#"{"input":{"id":"g1","option":"a"},"seen":{"fingerprint":""}}"#;
    assert_eq!(post(&f, CHOOSE, body).json["ok"], true);
    assert_eq!(f.forge.reads.load(Ordering::SeqCst), 0);
}

#[test]
fn done_after_a_by_hand_merge_passes() {
    let f = Fx::enrolled_open("done-merged");
    f.forge.version.store(8, Ordering::SeqCst);
    f.forge.state.store(2, Ordering::SeqCst);
    let done = r#"{"input":{"id":"g1"},"seen":{"fingerprint":"fp1","version":7}}"#;
    assert_eq!(post(&f, "pilot/agents.gesture.done", done).json["ok"], true);
    assert_eq!(f.forge.reads.load(Ordering::SeqCst), 0);
}

#[test]
fn a_gesture_action_on_an_unreadable_card_is_refused() {
    for (action, input) in [
        ("agents.gesture.grant", r#"{"id":"g1","fingerprint":"fp1"}"#),
        ("agents.gesture.revoke", r#"{"id":"g1"}"#),
        ("agents.gesture.send-back", r#"{"id":"g1"}"#),
        ("agents.gesture.done", r#"{"id":"g1"}"#),
        ("agents.gesture.defer", r#"{"id":"g1","minutes":60}"#),
        ("agents.gesture.tick", r#"{"id":"g1","index":0}"#),
        ("agents.gesture.sub-add", r#"{"id":"g1","text":"x"}"#),
    ] {
        let f = Fx::enrolled_open(&format!("unreadable-{}", action.replace('.', "-")));
        SHOW.with(|s| *s.borrow_mut() = Some(Err(ActionError::refusal("gesture_unknown", "no"))));
        let body = format!(r#"{{"input":{input},"seen":{{"fingerprint":""}}}}"#);
        assert_eq!(
            post(&f, &format!("pilot/{action}"), &body).id(),
            "gesture_unreadable",
            "{action}"
        );
        assert!(calls().is_empty(), "{action}");
    }
}

#[test]
fn a_grant_on_an_empty_fingerprint_is_refused() {
    let f = Fx::enrolled_open("empty-fp");
    SHOW.with(|s| *s.borrow_mut() = Some(card_of("code_review", "", "7")));
    let body = r#"{"input":{"id":"g1","fingerprint":"fp1"},"seen":{"fingerprint":"","version":7}}"#;
    assert_eq!(
        post(&f, "pilot/agents.gesture.grant", body).id(),
        "gesture_unreadable"
    );
    assert!(calls().is_empty());
}

#[test]
fn a_done_on_an_empty_fingerprint_passes() {
    let f = Fx::enrolled_open("empty-fp-done");
    SHOW.with(|s| *s.borrow_mut() = Some(card_of("code_review", "", "7")));
    let body = r#"{"input":{"id":"g1"},"seen":{"fingerprint":""}}"#;
    assert_eq!(post(&f, "pilot/agents.gesture.done", body).json["ok"], true);
}

#[test]
fn go_rereads_with_the_gesture_environments_forge() {
    // ST-148 AC-3: a personal gesture asks the personal forge only.
    let f = Fx::enrolled_open("personal-forge");
    SHOW.with(|s| {
        *s.borrow_mut() = Some(card_in(
            PERSONAL,
            "fp1",
            false,
            "merge",
            "",
            NOW - 3_600_000,
            Some("7"),
        ));
    });
    f.personal.version.store(9, Ordering::SeqCst);
    // The employer forge still says 7: a read of it would let the go pass.
    let r = f.go("");
    assert_eq!(r.id(), "object_changed");
    assert!(r.json["error"]["message"].as_str().unwrap().contains('9'));
    assert_eq!(
        (
            f.forge.reads.load(Ordering::SeqCst),
            f.personal.reads.load(Ordering::SeqCst)
        ),
        (0, 1)
    );
    assert!(calls().is_empty());
}

#[test]
fn go_without_an_account_is_not_verifiable() {
    let f = Fx::enrolled_open("no-account");
    // Only the other environment has an account: a fallback to it would read it.
    *f.bound.lock().unwrap() = vec!["personal"];
    let r = f.go("");
    assert_eq!(r.id(), "not_verifiable");
    assert_eq!(
        (
            f.forge.reads.load(Ordering::SeqCst),
            f.personal.reads.load(Ordering::SeqCst)
        ),
        (0, 0)
    );
    assert!(calls().is_empty());
}

#[test]
fn go_for_an_unassigned_repo_is_not_verifiable() {
    let f = Fx::enrolled_open("unassigned-repo");
    SHOW.with(|s| {
        *s.borrow_mut() = Some(card_in(
            "/repos/x",
            "fp1",
            false,
            "merge",
            "",
            NOW - 3_600_000,
            Some("7"),
        ));
    });
    assert_eq!(f.go("").id(), "not_verifiable");
    assert_eq!(f.forge.reads.load(Ordering::SeqCst), 0);
    assert!(calls().is_empty());
}

// ---- ST-140: the HTTP principal --------------------------------------------------------------

/// The principal the spy saw for one `/api/` request, after `extra` edits its headers.
fn api_as(f: &Fx, method: &str, url: &str, body: &str, extra: impl Fn(&mut Req)) -> Principal {
    CALLS.with(|c| c.borrow_mut().clear());
    let r = request(f, method, url, body, extra);
    assert_eq!(r.json["ok"], true, "{}", r.json);
    CALLS.with(|c| c.borrow().last().expect("a call").1.clone())
}

const READ: &str = "/api/anvil.test.read";
const WRITE: &str = "/api/anvil.test.write";

#[test]
fn a_page_call_with_the_window_secret_is_pilot() {
    let f = Fx::enrolled_open("p140-pilot");
    assert_eq!(api_as(&f, "GET", READ, "", |_| {}), Principal::Pilot);
    let w = api_as(&f, "POST", WRITE, r#"{"key":"k"}"#, |_| {});
    assert_eq!(w, Principal::Pilot);
}

#[test]
fn a_page_call_without_the_secret_is_local_cli() {
    let f = Fx::enrolled_open("p140-nosecret");
    let none = |r: &mut Req| r.presence.clear();
    assert_eq!(api_as(&f, "GET", READ, "", none), Principal::LocalCli);
    let w = api_as(&f, "POST", WRITE, r#"{"key":"k"}"#, none);
    assert_eq!(w, Principal::LocalCli);
}

#[test]
fn a_wrong_secret_with_forged_page_headers_is_not_pilot() {
    let f = Fx::enrolled_open("p140-forged");
    let secret = f.secret.lock().unwrap().clone().unwrap();
    for bad in [format!("{secret}x"), "A".repeat(43), String::new()] {
        let forged = |r: &mut Req| r.presence = vec![bad.clone()];
        assert_eq!(api_as(&f, "GET", READ, "", forged), Principal::LocalCli);
        let w = api_as(&f, "POST", WRITE, r#"{"key":"k"}"#, forged);
        assert_eq!(w, Principal::LocalCli);
    }
}

#[test]
fn a_script_without_page_evidence_is_untrusted() {
    let f = Fx::enrolled_open("p140-script");
    let script = |r: &mut Req| {
        r.presence.clear();
        r.fetch_sites.clear();
    };
    assert_eq!(
        api_as(&f, "GET", READ, "", script),
        Principal::UntrustedClient
    );
    // an own Origin alone is free for a local script
    let w = api_as(&f, "POST", WRITE, r#"{"key":"k"}"#, script);
    assert_eq!(w, Principal::UntrustedClient);
}

#[test]
fn the_pilot_route_and_its_reads_run_as_pilot_without_the_page_reading_rule() {
    // /api/pilot/ passes the gate (window and secret): every call it makes is Pilot
    let f = Fx::enrolled_open("p140-gate");
    assert_eq!(f.go("").json["ok"], true);
    CALLS.with(|c| {
        let c = c.borrow();
        assert!(!c.is_empty());
        assert!(c.iter().all(|(_, p)| *p == Principal::Pilot), "{c:?}");
    });
}

/// The real dispatcher, as `anvil serve` wires it.
fn real(f: &Fx, method: &str, url: &str, body: &str, extra: impl Fn(&mut Req)) -> Resp {
    let mut req = Req {
        method: method.into(),
        url: url.into(),
        hosts: vec![format!("localhost:{PORT}")],
        origins: vec![ORIGIN.into()],
        fetch_sites: vec!["same-origin".into()],
        presence: vec![],
        content_length: None,
    };
    extra(&mut req);
    let call = crate::call::call_as;
    let Handled::Reply(r) = handle(&f.ctx, &req, &mut body.as_bytes(), &f.modules, call) else {
        panic!("parked")
    };
    Resp {
        status: r.status,
        body: r.body.clone(),
        json: serde_json::from_slice(&r.body).unwrap_or(serde_json::Value::Null),
        refused: r.refused.map(|x| (x.rule, x.value)),
        headers: r.headers,
    }
}

#[test]
fn a_script_write_is_refused_and_changes_nothing() {
    let f = fx("p140-refused");
    let script = |r: &mut Req| r.fetch_sites.clear();
    let w = real(&f, "POST", WRITE, r#"{"key":"k"}"#, script);
    assert_eq!((w.status, w.id().as_str()), (200, "principal_forbidden"));
    assert_eq!(
        real(&f, "GET", READ, "", |_| {}).data()["keys"],
        serde_json::json!([])
    );
    // a script read works
    let r = real(&f, "GET", READ, "", script);
    assert_eq!(r.data()["keys"], serde_json::json!([]));
}

#[test]
fn a_page_write_without_the_secret_is_stored_by_the_command_line_author() {
    let f = fx("p140-cli");
    let w = real(&f, "POST", WRITE, r#"{"key":"k"}"#, |_| {});
    assert_eq!(w.data()["key"], "k");
    assert_eq!(
        real(&f, "GET", READ, "", |_| {}).data()["keys"],
        serde_json::json!(["k"])
    );
    let s = SqliteStore::open(&f.ctx.store, &Options::default()).unwrap();
    let log = block_on(s.writes_since(anvil_core::Position::START)).unwrap();
    assert_eq!(
        log.unwrap().last().expect("a write").1.author,
        Author::CliUser
    );
}

// ---- ST-209: `law.verify` and `law.compile` over HTTP ------------------------------------------

/// A repository with a law and no `.spec`: a verify that runs ends `law_check_failed`, before any cargo.
fn law_repo(f: &Fx, tag: &str) -> std::path::PathBuf {
    let d = dir(&format!("law-repo-{tag}")).canonicalize().unwrap();
    std::fs::create_dir_all(d.join("laws")).unwrap();
    let law = "\\domain pricing\n\\rigor Std\n\n\\refusal REF-01 \"No discount above half\"\n\\when discount > 50%\n\\reject \\with discount\n";
    std::fs::write(d.join("laws/pricing.law"), law).unwrap();
    let git = std::process::Command::new("git")
        .current_dir(&d)
        .args(["init", "-q"])
        .status();
    assert!(git.unwrap().success());
    let s = SqliteStore::open(&f.ctx.store, &Options::default()).unwrap();
    let device = crate::store::wait(s.device()).unwrap();
    let on = anvil_core::LocalChange {
        record: state_record(device),
        change: state_change("law", true),
        author: Author::System,
    };
    block_on(s.apply_local(NOW, &[on])).unwrap().unwrap();
    d
}

fn declare_repo(f: &Fx, repo: &std::path::Path) {
    let s = SqliteStore::open(&f.ctx.store, &Options::default()).unwrap();
    let clock = anvil_core::SimClock::new(NOW);
    let mem = anvil_memory::ops::Ctx::new(&clock, Author::UiUser, "declare");
    let repos = [repo.display().to_string()];
    anvil_core::ready(anvil_memory::ops::set_project(
        &s, &mem, "law", "employer", &repos,
    ))
    .unwrap();
}

#[test]
fn a_page_write_without_the_secret_verifies_declared_repositories_only() {
    let f = fx("law-undeclared");
    let d = law_repo(&f, "undeclared");
    let body = serde_json::json!({"repo": d}).to_string();
    let r = real(&f, "POST", "/api/law.verify", &body, |_| {});
    assert_eq!(r.id(), "repo_not_declared", "{}", r.json);
    let write = serde_json::json!({"check": false, "repo": d}).to_string();
    let r = real(&f, "POST", "/api/law.compile", &write, |_| {});
    assert_eq!(r.id(), "repo_not_declared", "{}", r.json);
    assert!(!d.join("laws/pricing.spec").exists());
    // declared, the same request reaches the action
    declare_repo(&f, &d);
    let r = real(&f, "POST", "/api/law.verify", &body, |_| {});
    assert_eq!(r.id(), "law_check_failed", "{}", r.json);
}

fn boom(_: &ActionDescriptor, _: Value, _: Principal, _: &Modules, _: &SqliteStore) -> Outcome {
    panic!("boom")
}

/// `POST /api/law.verify` from the page without the secret, answered by `call`.
fn verify_by(f: &Fx, body: &str, call: super::routes::CallFn) -> serde_json::Value {
    let req = Req {
        method: "POST".into(),
        url: "/api/law.verify".into(),
        hosts: vec![format!("localhost:{PORT}")],
        origins: vec![ORIGIN.into()],
        fetch_sites: vec!["same-origin".into()],
        presence: vec![],
        content_length: None,
    };
    let Handled::Reply(r) = handle(&f.ctx, &req, &mut body.as_bytes(), &f.modules, call) else {
        panic!("parked")
    };
    serde_json::from_slice(&r.body).unwrap()
}

#[test]
fn a_panic_in_a_verify_leaves_the_next_one_free() {
    let f = fx("law-panic");
    let d = law_repo(&f, "panic");
    declare_repo(&f, &d);
    let body = serde_json::json!({"repo": d}).to_string();
    assert_eq!(verify_by(&f, &body, boom)["error"]["id"], "internal_error");
    assert_eq!(verify_by(&f, &body, spy)["ok"], true);
    assert_eq!(calls(), ["law.verify"]);
}

/// ST-238: what runs is told only to a caller that may verify.
#[test]
fn during_a_verify_a_caller_that_may_not_keeps_its_own_refusal() {
    let f = fx("law-running");
    let (d, other) = (law_repo(&f, "running"), law_repo(&f, "stranger"));
    declare_repo(&f, &d);
    let running = d.display().to_string();
    *f.ctx.verifying.lock().unwrap() = Some(super::routes::Verifying {
        repo: running.clone(),
        since: NOW,
    });
    f.ctx.presence.open(15);
    let secret = f.ctx.presence.secret().unwrap();
    let ask = |repo: &std::path::Path, extra: &dyn Fn(&mut Req)| {
        let body = serde_json::json!({ "repo": repo }).to_string();
        real(&f, "POST", "/api/law.verify", &body, extra)
    };
    let pilot = |r: &mut Req| r.presence = vec![secret.clone()];

    for (r, id) in [
        (ask(&d, &|r| r.fetch_sites.clear()), "principal_forbidden"),
        (ask(&other, &|_| {}), "repo_not_declared"),
        (ask(&other, &pilot), "repo_not_declared"),
    ] {
        assert_eq!(r.id(), id, "{}", r.json);
        assert!(!r.json.to_string().contains(&running), "{}", r.json);
    }

    for r in [ask(&d, &|_| {}), ask(&d, &pilot)] {
        assert_eq!(r.id(), "law_verify_running", "{}", r.json);
        let said = r.json["error"]["message"].as_str().unwrap();
        assert!(said.contains(&running), "{said}");
        assert!(said.contains("2026-01-15 14:05 UTC"), "{said}");
    }
}

/// The spy stands for the dispatcher: without `repo` a run would be on this very repository.
#[test]
fn a_page_write_without_the_secret_or_repo_is_held_to_the_current_directory() {
    let f = fx("law-cwd");
    law_repo(&f, "cwd"); // turns the `law` module on
    let json = verify_by(&f, "{}", spy);
    assert_eq!(json["error"]["id"], "repo_not_declared", "{json}");
    assert_eq!(calls(), Vec::<String>::new());
}

#[test]
fn the_compile_check_and_the_verify_of_the_page_reach_their_action() {
    let f = fx("law-routes");
    let d = law_repo(&f, "routes");
    declare_repo(&f, &d);
    let input = serde_json::json!({"check": true, "repo": d}).to_string();
    let url = format!("/api/law.compile?input={}", encoded(&input));
    assert_eq!(real(&f, "GET", &url, "", |_| {}).status, 405);
    let r = real(&f, "POST", "/api/law.compile", &input, |_| {});
    assert_eq!(
        (r.status, r.id().as_str()),
        (200, "law_check_failed"),
        "{}",
        r.json
    );
    let body = serde_json::json!({"repo": d}).to_string();
    let r = real(&f, "POST", "/api/law.verify", &body, |_| {});
    assert_eq!(
        (r.status, r.id().as_str()),
        (200, "law_check_failed"),
        "{}",
        r.json
    );
}

/// Percent-encodes every byte of `s`.
fn encoded(s: &str) -> String {
    s.bytes().map(|b| format!("%{b:02X}")).collect()
}

// ---- ST-243 step 0: a store and its keys ---------------------------------------------------------

/// Writes `value` in `field` of the only enrolled key.
fn damage_the_key(f: &Fx, field: &str, value: &str) {
    let store = SqliteStore::open(&f.ctx.store, &Options::default()).unwrap();
    let keys = crate::store::wait(store.records("anvil", "authenticator")).unwrap();
    assert_eq!(keys.len(), 1);
    let c = anvil_core::LocalChange {
        record: keys[0].0.clone(),
        change: anvil_core::Change::field(field, value.as_bytes()),
        author: Author::System,
    };
    block_on(store.apply_local(NOW, &[c])).unwrap().unwrap();
}

/// A key that cannot be read is not "no key yet": nobody may become the pilot of this store.
#[test]
fn a_store_whose_only_key_is_unreadable_enrols_no_new_one() {
    let f = fx("key-unreadable");
    assert_eq!(f.enrol().json["ok"], true);
    damage_the_key(&f, "alg", "not a number");
    let r = post(&f, "presence/challenge", r#"{"purpose":"enrol"}"#);
    assert_eq!(r.id(), "presence_unreadable");
    assert_eq!(f.open_id(), "presence_unreadable");
}

/// A backup taken before the first key holds none: only the record beside the store tells it from
/// a new one.
#[test]
fn a_backup_from_before_the_first_key_enrols_no_new_one() {
    let f = fx("key-before");
    let bak = f.ctx.store.with_file_name("before.bak");
    let store = SqliteStore::open(&f.ctx.store, &Options::default()).unwrap();
    store.backup_to(&bak).unwrap();
    drop(store);
    assert_eq!(f.enrol().json["ok"], true);
    for side in ["a.db-wal", "a.db-shm"] {
        let _ = std::fs::remove_file(f.ctx.store.with_file_name(side));
    }
    std::fs::copy(&bak, &f.ctx.store).unwrap();
    let r = post(&f, "presence/challenge", r#"{"purpose":"enrol"}"#);
    assert_eq!(r.id(), "presence_unreadable");
}

/// The pilot's touch must open the window on a copy, or he could never take it over: the key's
/// counter moved, and a copy accepts no write.
#[test]
fn the_window_opens_on_a_copy_even_when_the_keys_counter_moved() {
    let mut f = fx("copy-counter");
    assert_eq!(f.enrol().json["ok"], true);
    let copy = f.ctx.store.with_file_name("copy.db");
    let store = SqliteStore::open(&f.ctx.store, &Options::default()).unwrap();
    store.backup_to(&copy).unwrap();
    drop(store);
    f.ctx.store = copy;
    let c = f.challenge(r#"{"purpose":"open"}"#);
    let p = f.proof_counted(&c, 5);
    let r = post(&f, "presence/open", &format!(r#"{{"proof":{p}}}"#));
    assert_eq!(r.json["ok"], true, "{}", r.json);
    assert_eq!(get_presence(&f).data()["copy"], true);
}

// ---- ST-243 step 0: taking a store over ----------------------------------------------------------

const GONE_GO: &str = r#"{"at":1,"fingerprint":"fp"}"#;

fn plant(path: &std::path::Path, module: &str, category: &str, id: &str, fields: &[(&str, &str)]) {
    let store = SqliteStore::open(path, &Options::default()).unwrap();
    let changes: Vec<_> = fields
        .iter()
        .map(|(k, v)| anvil_core::LocalChange {
            record: anvil_core::RecordId {
                module: module.into(),
                category: category.into(),
                id: id.into(),
            },
            change: anvil_core::Change::field(k, v.as_bytes()),
            author: Author::System,
        })
        .collect();
    block_on(store.apply_local(NOW, &changes)).unwrap().unwrap();
}

fn agent_field(path: &std::path::Path, category: &str, id: &str, field: &str) -> String {
    let store = SqliteStore::open(path, &Options::default()).unwrap();
    let record = anvil_core::RecordId {
        module: "agents".into(),
        category: category.into(),
        id: id.into(),
    };
    let state = crate::store::wait(store.state(&record)).unwrap().unwrap();
    state.text(field).unwrap_or_default()
}

/// A copy of the store by SQLite, as the daily backup makes it.
fn copy_store(from: &std::path::Path, to: &std::path::Path) {
    let store = SqliteStore::open(from, &Options::default()).unwrap();
    store.backup_to(to).unwrap();
}

/// Puts `bak` back at `store`, as the restore runbook does; `.home` stays beside it.
fn put_back(bak: &std::path::Path, store: &std::path::Path) {
    for side in ["-wal", "-shm"] {
        let mut file = store.as_os_str().to_owned();
        file.push(side);
        let _ = std::fs::remove_file(file);
    }
    std::fs::copy(bak, store).unwrap();
}

/// An original with a key, approvals not used (`g1`, `g2`) and one without a go (`g3`), then a copy
/// of it named `copy` (relative to the original's folder), served with the real dispatch and the
/// window open. `s-here` works under the copy's `worktrees`; with `elsewhere`, `s-gone` does not,
/// and `s-done`, elsewhere too, is already released.
fn taken(tag: &str, copy: &str, elsewhere: bool) -> (Fx, std::path::PathBuf) {
    let mut f = fx(tag);
    assert_eq!(f.enrol().json["ok"], true);
    let original = f.ctx.store.clone();
    let home = original.parent().unwrap().canonicalize().unwrap();
    let copy = home.join(copy);
    let under = copy.parent().unwrap().join("worktrees");
    let mut sessions = vec![("s-here", under.join("here"), "")];
    if elsewhere {
        sessions.push(("s-gone", home.join("old/worktrees/gone"), ""));
        sessions.push(("s-done", home.join("old/worktrees/done"), "1"));
    }
    for (id, dir, released) in sessions {
        std::fs::create_dir_all(&dir).unwrap();
        let dir = dir.display().to_string();
        let fields = [("copy", dir.as_str()), ("released", released)];
        plant(&original, "agents", "session", id, &fields);
    }
    for (id, go) in [("g1", GONE_GO), ("g2", GONE_GO), ("g3", "")] {
        plant(&original, "agents", "gesture", id, &[("authorized", go)]);
    }
    std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
    copy_store(&original, &copy);
    f.ctx.store = copy;
    f.call = crate::call::call_as;
    assert_eq!(f.open().json["ok"], true);
    (f, original)
}

fn adopt(f: &Fx) -> Resp {
    post(f, "pilot/anvil.store.adopt", r#"{"input":{}}"#)
}

fn switch_prs_off(f: &Fx) -> Resp {
    let body = r#"{"input":{"module":"prs","enabled":false}}"#;
    post(f, "pilot/anvil.module.switch", body)
}

fn home_of(store: &std::path::Path) -> std::path::PathBuf {
    let mut name = store.as_os_str().to_owned();
    name.push(".home");
    name.into()
}

#[test]
fn a_take_over_releases_sessions_from_elsewhere_and_cancels_the_approvals() {
    let (f, original) = taken("adopt", "new/a.db", true);
    let copy = f.ctx.store.clone();
    let r = adopt(&f);
    let d = r.data();
    assert_eq!(
        (d["released"].clone(), d["cancelled"].clone()),
        (1.into(), 2.into())
    );
    let path = std::path::PathBuf::from(d["path"].as_str().unwrap());
    assert_eq!(path.canonicalize().unwrap(), copy);
    assert_eq!(agent_field(&copy, "session", "s-gone", "released"), "1");
    assert_eq!(agent_field(&copy, "session", "s-here", "released"), "");
    assert_eq!(agent_field(&copy, "gesture", "g1", "authorized"), "");
    assert_eq!(agent_field(&copy, "gesture", "g2", "authorized"), "");
    // released without touching the working copy, and nothing changed in the original
    let gone = original.with_file_name("old").join("worktrees/gone");
    assert!(gone.is_dir());
    assert_eq!(agent_field(&original, "session", "s-gone", "released"), "");
    assert_eq!(
        agent_field(&original, "gesture", "g1", "authorized"),
        GONE_GO
    );
    // at its place now: it says so and it writes, with no restart
    assert_eq!(get_presence(&f).data()["copy"], false);
    assert!(home_of(&copy).is_file());
    assert_eq!(switch_prs_off(&f).data()["changed"], true);
}

/// Released sessions and approvals without a go are not counted.
#[test]
fn the_page_is_told_what_a_take_over_would_do() {
    let (f, _) = taken("adopt-preview", "new/a.db", true);
    let want = serde_json::json!({
        "path": f.ctx.store.display().to_string(),
        "sessions": 1,
        "approvals": 2,
    });
    assert_eq!(get_presence(&f).data()["adopt"], want);
}

#[test]
fn a_take_over_of_a_store_at_its_place_does_nothing() {
    let mut f = fx("adopt-placed");
    assert_eq!(f.enrol().json["ok"], true);
    let store = f.ctx.store.clone();
    let fields = [("copy", "/elsewhere/worktrees/gone"), ("released", "")];
    plant(&store, "agents", "session", "s-gone", &fields);
    plant(
        &store,
        "agents",
        "gesture",
        "g1",
        &[("authorized", GONE_GO)],
    );
    f.call = crate::call::call_as;
    assert_eq!(f.open().json["ok"], true);
    assert_eq!(get_presence(&f).data().get("adopt"), None);
    let want = serde_json::json!({
        "path": store.display().to_string(),
        "released": 0,
        "cancelled": 0,
    });
    assert_eq!(*adopt(&f).data(), want);
    assert_eq!(agent_field(&store, "session", "s-gone", "released"), "");
    assert_eq!(agent_field(&store, "gesture", "g1", "authorized"), GONE_GO);
}

/// A take-over that changes the place cancels every unused approval, sessions from elsewhere or not.
#[test]
fn a_take_over_cancels_the_approvals_with_no_session_from_elsewhere() {
    let (f, _) = taken("adopt-same", "new/a.db", false);
    let want = serde_json::json!({
        "path": f.ctx.store.display().to_string(),
        "sessions": 0,
        "approvals": 2,
    });
    assert_eq!(get_presence(&f).data()["adopt"], want);
    let r = adopt(&f);
    let d = r.data();
    assert_eq!(
        (d["released"].clone(), d["cancelled"].clone()),
        (0.into(), 2.into())
    );
    let copy = &f.ctx.store;
    assert_eq!(agent_field(copy, "session", "s-here", "released"), "");
    assert_eq!(agent_field(copy, "gesture", "g1", "authorized"), "");
    assert_eq!(agent_field(copy, "gesture", "g2", "authorized"), "");
}

/// Refused, and nothing is released, cancelled or recorded.
#[track_caller]
fn refuses_the_take_over(f: &Fx) {
    assert_eq!(adopt(f).id(), "store_is_copy");
    let copy = &f.ctx.store;
    assert_eq!(agent_field(copy, "session", "s-gone", "released"), "");
    assert_eq!(agent_field(copy, "gesture", "g1", "authorized"), GONE_GO);
    assert!(!home_of(copy).exists());
}

#[test]
fn a_dated_backup_is_never_taken_over() {
    let (f, _) = taken("adopt-bak", "new/a.db.2026-12-13.bak", true);
    refuses_the_take_over(&f);
}

/// Both would share `worktrees`, `sessions` and `exec`.
#[test]
fn a_copy_beside_a_store_at_its_place_is_not_taken_over() {
    let (f, _) = taken("adopt-beside", "renamed.db", true);
    refuses_the_take_over(&f);
}

/// `.home` is written last: a take-over that cannot write it leaves a copy, and can be run again.
#[test]
fn a_take_over_cut_short_leaves_a_copy() {
    let (f, _) = taken("adopt-cut", "new/a.db", true);
    let home = home_of(&f.ctx.store);
    std::fs::create_dir_all(home.join("in-the-way")).unwrap();
    let r = adopt(&f);
    assert_eq!(r.json["ok"], false, "{}", r.json);
    assert_eq!(get_presence(&f).data()["copy"], true);
    assert_eq!(switch_prs_off(&f).id(), "store_is_copy");
    std::fs::remove_dir_all(&home).unwrap();
    assert_eq!(adopt(&f).json["ok"], true);
    assert_eq!(switch_prs_off(&f).data()["changed"], true);
}

/// A take-over records the store as owned: a keyless backup put back over it enrols nothing.
#[test]
fn a_taken_over_store_is_owned() {
    let mut f = fx("adopt-owned");
    let keyless = f.ctx.store.with_file_name("keyless.bak");
    copy_store(&f.ctx.store, &keyless);
    assert_eq!(f.enrol().json["ok"], true);
    let copy = f.ctx.store.with_file_name("new").join("a.db");
    std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
    copy_store(&f.ctx.store, &copy);
    f.ctx.store = copy;
    f.call = crate::call::call_as;
    assert_eq!(f.open().json["ok"], true);
    assert_eq!(adopt(&f).json["ok"], true);
    post(&f, "presence/close", "{}");
    put_back(&keyless, &f.ctx.store);
    let r = post(&f, "presence/challenge", r#"{"purpose":"enrol"}"#);
    assert_eq!(r.id(), "presence_unreadable");
}

/// The first enrolment cut short between the key and `owned`: repaired at the next opening.
#[test]
fn owned_is_repaired_at_the_next_opening_at_its_place() {
    let f = fx("owned-repair");
    let keyless = f.ctx.store.with_file_name("keyless.bak");
    copy_store(&f.ctx.store, &keyless);
    plant(
        &f.ctx.store,
        "anvil",
        "authenticator",
        "k1",
        &[("alg", "x")],
    );
    get_presence(&f);
    put_back(&keyless, &f.ctx.store);
    let r = post(&f, "presence/challenge", r#"{"purpose":"enrol"}"#);
    assert_eq!(r.id(), "presence_unreadable");
}

/// ST-243 step 0 R-2: the whole way out of a copy that is alone in its folder.
#[test]
fn a_copy_alone_in_a_folder_gets_the_page_and_is_taken_over() {
    use std::os::unix::fs::PermissionsExt;
    let f = fx("way-out");
    assert_eq!(f.enrol().json["ok"], true);
    let folder = dir("way-out-new").canonicalize().unwrap();
    let copy = folder.join("anvil.db");
    copy_store(&f.ctx.store, &copy);

    let host_dir = dir("way-out-host");
    let dist = host_dir.join("dist");
    std::fs::create_dir_all(&dist).unwrap();
    std::fs::write(dist.join("index.html"), "<p>ui").unwrap();
    let calls = host_dir.join("calls.log");
    let launchctl = host_dir.join("launchctl");
    let script = format!("#!/bin/sh\necho \"$1\" >> '{}'\n", calls.display());
    std::fs::write(&launchctl, script).unwrap();
    std::fs::set_permissions(&launchctl, std::fs::Permissions::from_mode(0o755)).unwrap();
    let host = super::agent::Host {
        os: "macos",
        home: &host_dir,
        uid: 501,
        launchctl: launchctl.to_str().unwrap(),
    };
    let args = ["serve", "install", "--web", dist.to_str().unwrap()];
    let m = super::command().try_get_matches_from(args).unwrap();
    let install = || super::install(&host, m.subcommand_matches("install").unwrap(), &copy);
    let called = || std::fs::read_to_string(&calls).unwrap_or_default();

    assert_eq!(install().unwrap_err().id(), "store_is_copy");
    assert_eq!(called(), "");
    assert!(!host.plist_path().exists());

    let mut served = serving(copy.clone(), folder.clone());
    served.call = crate::call::call_as;
    let page = request(&served, "GET", "/", "", |_| {});
    assert_eq!(String::from_utf8_lossy(&page.body), "<p>ui");

    assert_eq!(served.open().json["ok"], true);
    assert_eq!(adopt(&served).json["ok"], true);
    install().expect("accepted once the store is at its place");
    assert_eq!(called(), "bootout\nbootstrap\n");
    assert!(host.plist_path().is_file());
}
