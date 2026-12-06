//! The page: Leptos client-side rendering over the pure view model of `lib.rs` (ST-35, ST-36 T-7).
//! No rule here: the view modules decide, this file fetches, calls WebAuthn and draws.
//! Why the shape: `docs/decisions/ST-36-presence.md`.

use arbitre_core::{Value, encode};
use arbitre_web::card::{self, Action, Address, Card, Go, State};
use arbitre_web::doc;
use arbitre_web::presence::{self, PresenceView};
use arbitre_web::refusal;
use arbitre_web::stack::{self, Row, SourceAge, Stack, StackScreen};
use arbitre_web::{Conn, Event, generation};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

/// Pause after a failed request before trying again.
const RETRY_MS: i32 = 2000;

// WebAuthn and POST have no safe `web-sys` shortcut worth its feature list: a few lines of glue.
// base64url on both sides is the server's (`serve/webauthn.rs`).
#[wasm_bindgen(inline_js = r#"
const b64 = (buf) => btoa(String.fromCharCode(...new Uint8Array(buf)))
  .replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
const unb64 = (t) => {
  t = t.replace(/-/g, '+').replace(/_/g, '/');
  while (t.length % 4) t += '=';
  return Uint8Array.from(atob(t), (c) => c.charCodeAt(0));
};
export async function post(url, body) {
  const r = await fetch(url, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body });
  return await r.text();
}
export async function prove(challenge, credentials) {
  const allow = JSON.parse(credentials).map((id) => ({ type: 'public-key', id: unb64(id) }));
  const c = await navigator.credentials.get({ publicKey: {
    challenge: unb64(challenge), rpId: 'localhost', userVerification: 'required',
    allowCredentials: allow, timeout: 60000 } });
  const r = c.response;
  return JSON.stringify({ credential_id: b64(c.rawId), client_data_json: b64(r.clientDataJSON),
    authenticator_data: b64(r.authenticatorData), signature: b64(r.signature) });
}
export async function enrol(challenge, label) {
  const c = await navigator.credentials.create({ publicKey: {
    challenge: unb64(challenge), rp: { name: 'arbitre', id: 'localhost' },
    user: { id: crypto.getRandomValues(new Uint8Array(16)), name: 'pilot', displayName: 'pilot' },
    pubKeyCredParams: [{ type: 'public-key', alg: -7 }],
    authenticatorSelection: { authenticatorAttachment: 'platform', userVerification: 'required' },
    attestation: 'none', timeout: 60000 } });
  const r = c.response;
  return JSON.stringify({ credential_id: b64(c.rawId), client_data_json: b64(r.clientDataJSON),
    authenticator_data: b64(r.getAuthenticatorData()), spki: b64(r.getPublicKey()),
    alg: r.getPublicKeyAlgorithm(), label });
}
"#)]
extern "C" {
    #[wasm_bindgen(catch)]
    async fn post(url: &str, body: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn prove(challenge: &str, credentials: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn enrol(challenge: &str, label: &str) -> Result<JsValue, JsValue>;
}

pub fn mount() {
    leptos::mount::mount_to_body(App);
}

/// Everything the page shows; signals are `Copy`.
#[derive(Clone, Copy)]
struct St {
    screen: RwSignal<StackScreen>,
    ages: RwSignal<Vec<SourceAge>>,
    current: RwSignal<Option<Card>>,
    pinned: RwSignal<Option<Card>>,
    presence: RwSignal<Option<PresenceView>>,
    conn: RwSignal<Conn>,
    /// The last answer or refusal, one sentence.
    msg: RwSignal<String>,
    /// The note typed for "send back".
    note: RwSignal<String>,
    /// A production go waiting for its typed confirmation.
    confirm: RwSignal<Option<Card>>,
    typed: RwSignal<String>,
    settings: RwSignal<bool>,
    ticking: RwSignal<bool>,
}

fn err_text(e: JsValue) -> String {
    e.as_string()
        .or_else(|| {
            js_sys::Reflect::get(&e, &"message".into())
                .ok()?
                .as_string()
        })
        .unwrap_or_else(|| "the browser refused".into())
}

async fn send(url: &str, body: &str) -> Result<String, String> {
    post(url, body)
        .await
        .map(|v| v.as_string().unwrap_or_default())
        .map_err(|_| "The server cannot be reached.".to_string())
}

/// Status and body of `GET url`; `Err` when the server cannot be reached.
async fn fetch(url: &str) -> Result<(u16, String), ()> {
    let window = web_sys::window().ok_or(())?;
    let resp = JsFuture::from(window.fetch_with_str(url))
        .await
        .map_err(|_| ())?;
    let resp: web_sys::Response = resp.dyn_into().map_err(|_| ())?;
    let text = JsFuture::from(resp.text().map_err(|_| ())?)
        .await
        .map_err(|_| ())?;
    Ok((resp.status(), text.as_string().unwrap_or_default()))
}

async fn read(action: &str, input: &str) -> Result<String, ()> {
    let q = String::from(js_sys::encode_uri_component(input));
    fetch(&format!("/api/{action}?input={q}"))
        .await
        .map(|(_, t)| t)
}

async fn pause(ms: i32) {
    let p = js_sys::Promise::new(&mut |done, _| {
        if let Some(w) = web_sys::window() {
            let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&done, ms);
        }
    });
    let _ = JsFuture::from(p).await;
}

fn id_input(id: &str) -> String {
    encode(&Value::Object(
        [("id".to_string(), Value::Str(id.into()))].into(),
    ))
}

/// The card of a gesture; `None` for an item that is not one.
async fn show(id: &str) -> Option<Card> {
    let text = read("agents.gesture.show", &id_input(id)).await.ok()?;
    card::card(&text).ok()
}

async fn load(st: St) {
    // plan.now records the announcement (ST-06), so it is a write: POST.
    let (list, now) = (
        read("plan.list", "{}").await,
        send("/api/plan.now", "{}").await.map_err(|_| ()),
    );
    let (Ok(list), Ok(now)) = (list, now) else {
        st.conn.update(|c| *c = c.on(Event::Failed));
        return;
    };
    if let Ok(t) = read("arbitre.source.status", "{}").await {
        st.ages.set(stack::ages(&t));
    }
    let screen = stack::stack_screen(&list, &now, &st.ages.get_untracked());
    let (cur, pin) = match &screen {
        StackScreen::Stack(s) => (
            s.current.as_ref().map(|c| c.id.clone()),
            s.pinned.as_ref().map(|p| p.id.clone()),
        ),
        _ => (None, None),
    };
    st.current.set(match cur {
        Some(id) => show(&id).await,
        None => None,
    });
    st.pinned.set(match pin {
        Some(id) => show(&id).await,
        None => None,
    });
    st.screen.set(screen);
}

async fn refresh_presence(st: St) {
    if let Ok((_, t)) = fetch("/api/presence").await {
        match presence::presence_view(&t) {
            Ok(v) => {
                let open = v.open;
                st.presence.set(Some(v));
                if open {
                    tick(st);
                }
            }
            Err(m) => st.msg.set(m),
        }
    }
}

/// While a window is open: count down each second, read the state every 5 s. Nothing at rest.
fn tick(st: St) {
    if st.ticking.get_untracked() {
        return;
    }
    st.ticking.set(true);
    leptos::task::spawn_local(async move {
        let mut n = 0;
        loop {
            pause(1000).await;
            n += 1;
            let open = st.presence.get_untracked().is_some_and(|v| v.open);
            if !open {
                break;
            }
            st.presence.update(|v| {
                if let Some(v) = v {
                    v.remaining_s = v.remaining_s.saturating_sub(1);
                }
            });
            if n % 5 == 0 {
                if let Ok((_, t)) = fetch("/api/presence").await {
                    if let Ok(v) = presence::presence_view(&t) {
                        st.presence.set(Some(v));
                    }
                }
            }
        }
        st.ticking.set(false);
    });
}

/// The read-then-wait loop; `conn` follows the change channel.
async fn follow(st: St) {
    let mut seen = 0;
    loop {
        load(st).await;
        refresh_presence(st).await;
        // 204: evicted to make room, ask again without re-reading.
        loop {
            match fetch(&format!("/api/changes?since={seen}")).await {
                Ok((200, text)) => {
                    seen = generation(&text).unwrap_or(seen);
                    st.conn.update(|c| *c = c.on(Event::Answered));
                    break;
                }
                Ok((204, _)) => continue,
                _ => {
                    st.conn.update(|c| *c = c.on(Event::Failed));
                    pause(RETRY_MS).await;
                    break;
                }
            }
        }
    }
}

/// A challenge and the credentials to ask for, or the refusal sentence.
async fn challenge(body: &str) -> Result<(String, String), String> {
    let t = send("/api/presence/challenge", body).await?;
    if let Some((id, m)) = doc::refusal(&t) {
        return Err(refusal::sentence(&id, &m));
    }
    let d = doc::data(&t)?;
    let c = doc::str_of(&d, "challenge")
        .ok_or(doc::UNEXPECTED)?
        .to_string();
    let creds = Value::List(
        doc::strings_of(&d, "credentials")
            .into_iter()
            .map(Value::Str)
            .collect(),
    );
    Ok((c, encode(&creds)))
}

async fn touch_id(body: &str) -> Result<String, String> {
    let (c, creds) = challenge(body).await?;
    prove(&c, &creds)
        .await
        .map(|v| v.as_string().unwrap_or_default())
        .map_err(|e| format!("Touch ID did not complete: {}", err_text(e)))
}

fn said(st: St, t: &str) {
    st.msg.set(match refusal::outcome(t) {
        Ok(m) | Err(m) => m,
    });
}

async fn open_window(st: St) {
    let r = async {
        let proof = touch_id(r#"{"purpose":"open"}"#).await?;
        send("/api/presence/open", &format!(r#"{{"proof":{proof}}}"#)).await
    }
    .await;
    match r {
        Ok(t) => match refusal::outcome(&t) {
            Ok(_) => st.msg.set("Window open.".into()),
            Err(m) => st.msg.set(m),
        },
        Err(m) => st.msg.set(m),
    }
    refresh_presence(st).await;
}

async fn close_window(st: St) {
    if let Ok(t) = send("/api/presence/close", "{}").await {
        said(st, &t);
    }
    refresh_presence(st).await;
}

async fn enrol_here(st: St) {
    let r = async {
        let (c, _) = challenge(r#"{"purpose":"enrol"}"#).await?;
        let body = enrol(&c, "")
            .await
            .map(|v| v.as_string().unwrap_or_default())
            .map_err(|e| format!("Enrolment did not complete: {}", err_text(e)))?;
        send("/api/presence/enrol", &body).await
    }
    .await;
    match r {
        Ok(t) => match refusal::outcome(&t) {
            Ok(_) => st.msg.set("Authenticator enrolled.".into()),
            Err(m) => st.msg.set(m),
        },
        Err(m) => st.msg.set(m),
    }
    refresh_presence(st).await;
}

async fn remove_auth(st: St, id: String) {
    if let Ok(t) = send("/api/presence/remove", &id_input(&id)).await {
        said(st, &t);
    }
    refresh_presence(st).await;
}

/// A pilot answer; a go on a critical target first gets a fresh proof for this content.
async fn act(st: St, c: Card, a: Action, confirm: Option<String>) {
    let note = st.note.get_untracked();
    let (name, body) = card::pilot_call(&c, &a, Some(&note));
    let mut proof = None;
    if a == Action::Go && c.critical {
        let ask = format!(
            r#"{{"purpose":"go","id":"{}","fingerprint":"{}"}}"#,
            c.id, c.fingerprint
        );
        match touch_id(&ask).await {
            Ok(p) => proof = Some(p),
            Err(m) => {
                st.msg.set(m);
                return;
            }
        }
    }
    let body = card::with_extras(&body, confirm.as_deref(), proof.as_deref());
    match send(&format!("/api/pilot/{name}"), &body).await {
        Ok(t) => said(st, &t),
        Err(m) => st.msg.set(m),
    }
    st.note.set(String::new());
    load(st).await;
    refresh_presence(st).await;
}

fn go(st: St, c: Card) {
    if !st.presence.get_untracked().is_some_and(|v| v.open) {
        st.msg.set(refusal::sentence("presence_required", ""));
        return;
    }
    match card::go_plan(&c) {
        Go::Direct => leptos::task::spawn_local(act(st, c, Action::Go, None)),
        Go::Confirm(_) => {
            st.typed.set(String::new());
            st.confirm.set(Some(c));
        }
        Go::Unnameable => st.msg.set(refusal::sentence("nothing_to_name", "")),
    }
}

async fn item_done(st: St, id: String) {
    let (name, body) = card::item_done_call(&id);
    if let Ok(t) = send(&format!("/api/pilot/{name}"), &body).await {
        said(st, &t);
    }
    load(st).await;
}

async fn move_row(st: St, rows: Vec<Row>, id: String, to: usize) {
    let Some(body) = stack::move_request(&rows, &id, to) else {
        return;
    };
    match send("/api/plan.move", &body).await {
        Ok(t) => {
            if let Err(m) = refusal::outcome(&t) {
                st.msg.set(m);
            }
        }
        Err(m) => st.msg.set(m),
    }
    load(st).await;
}

fn card_view(st: St, c: Card) -> impl IntoView {
    let state_note = c.status.clone();
    let markers = c.markers.join(" · ");
    let facts = c.facts.clone();
    let steps = c.steps.clone();
    let address = c.address.clone();
    let waiting = c.state == State::Waiting;
    let buttons = c
        .actions
        .iter()
        .cloned()
        .map(|a| {
            let label = match &a {
                Action::Go => "Go".to_string(),
                Action::Withdraw => "Withdraw the go".into(),
                Action::SendBack => "Send back".into(),
                Action::Done => "I did it".into(),
                Action::Choose(_, l) => l.clone(),
            };
            let c = c.clone();
            view! {
                <button on:click=move |_| {
                    let c = c.clone();
                    match a.clone() {
                        Action::Go => go(st, c),
                        a => leptos::task::spawn_local(act(st, c, a, None)),
                    }
                }>{label}</button>
            }
        })
        .collect_view();
    view! {
        <article class="card">
            <p class="ask">{c.ask.clone()}</p>
            {waiting.then(|| view! {
                <p class="yes">{c.on_yes.clone()}</p>
                <p class="no">{c.on_no.clone()}</p>
            })}
            {(!markers.is_empty()).then(|| view! { <p class="marker">{markers}</p> })}
            {state_note.map(|s| view! { <p class="state">{s}</p> })}
            {address.map(|a| match a {
                Address::Link(u) => {
                    let href = u.clone();
                    view! {
                        <p><a href=href target="_blank" rel="noopener noreferrer">{u}</a></p>
                    }.into_any()
                }
                Address::Text(t) => view! { <p>{t}</p> }.into_any(),
            })}
            {(!steps.is_empty()).then(|| view! {
                <ol>{steps.into_iter().map(|s| view! { <li>{s}</li> }).collect_view()}</ol>
            })}
            <div class="actions">
                {buttons}
                {c.actions.contains(&Action::SendBack).then(|| view! {
                    <input type="text" maxlength="200" placeholder="note for the agent (optional)"
                        prop:value=move || st.note.get()
                        on:input=move |ev| st.note.set(event_target_value(&ev)) />
                })}
            </div>
            <dl class="facts">
                {facts.into_iter().map(|(l, v)| view! { <dt>{l}</dt><dd>{v}</dd> }).collect_view()}
            </dl>
        </article>
    }
}

fn plain_done(st: St, id: String) -> impl IntoView {
    view! { <button on:click=move |_| leptos::task::spawn_local(item_done(st, id.clone()))>"Done"</button> }
}

fn stack_view(st: St, s: Stack) -> impl IntoView {
    let rows = s.rows.clone();
    let n = rows.len();
    view! {
        {s.unknown.iter().map(|u| view! { <p class="banner">{u.clone()}</p> }).collect_view()}
        {s.empty_text.map(|t| view! { <p>{t}</p> })}
        {s.current.map(|c| {
            let id = c.id.clone();
            view! {
                <section>
                    <h2>{c.title.clone()}</h2>
                    <p class="why">{c.why.clone()}</p>
                    {move || match st.current.get() {
                        Some(card) => card_view(st, card).into_any(),
                        None => plain_done(st, id.clone()).into_any(),
                    }}
                </section>
            }
        })}
        {s.pinned.map(|p| view! {
            <section>
                <h2>{p.title.clone()}</h2>
                {p.waiting.map(|w| view! { <p class="why">{w}</p> })}
                {move || st.pinned.get().map(|card| card_view(st, card))}
            </section>
        })}
        <ol class="rows">
            {rows.iter().cloned().map(|r| {
                let all = rows.clone();
                let id = r.id.clone();
                view! {
                    <li>
                        <span>{r.title.clone()}</span>
                        " "
                        <select aria-label="Move to place"
                            on:change=move |ev| {
                                if let Ok(to) = event_target_value(&ev).parse::<usize>() {
                                    leptos::task::spawn_local(move_row(st, all.clone(), id.clone(), to));
                                }
                            }>
                            {(1..=n).map(|p| view! {
                                <option value=p.to_string() selected={p as i64 == r.position}>
                                    {format!("place {p}")}
                                </option>
                            }).collect_view()}
                        </select>
                    </li>
                }
            }).collect_view()}
        </ol>
    }
}

fn settings_view(st: St) -> impl IntoView {
    let minutes = RwSignal::new(String::new());
    let secs = RwSignal::new(String::new());
    let targets = RwSignal::new(String::new());
    let set = move |action: &'static str, input: Value| {
        let body = encode(&Value::Object([("input".to_string(), input)].into()));
        leptos::task::spawn_local(async move {
            if let Ok(t) = send(&format!("/api/pilot/{action}"), &body).await {
                said(st, &t);
            }
            refresh_presence(st).await;
        });
    };
    let auths = move || {
        st.presence
            .get()
            .map(|v| v.authenticators)
            .unwrap_or_default()
            .into_iter()
            .map(|a| {
                let id = a.id.clone();
                view! {
                    <li>{a.label} " "
                        <button on:click=move |_| leptos::task::spawn_local(remove_auth(st, id.clone()))>
                            "Remove"
                        </button>
                    </li>
                }
            })
            .collect_view()
    };
    view! {
        <section class="settings">
            <h2>"Settings"</h2>
            <h3>"Authenticators"</h3>
            <ul>{auths}</ul>
            <button on:click=move |_| leptos::task::spawn_local(enrol_here(st))>"Enrol this device"</button>
            <h3>"Presence window"</h3>
            <label>"Minutes (1 to 480) "
                <input type="number" min="1" max="480"
                    prop:value=move || minutes.get()
                    on:input=move |ev| minutes.set(event_target_value(&ev)) />
            </label>
            <button on:click=move |_| set(
                "arbitre.settings.set",
                Value::Object([
                    ("key".to_string(), Value::Str("arbitre.presence_minutes".into())),
                    ("value".to_string(), Value::Str(minutes.get_untracked())),
                ].into()),
            )>"Save"</button>
            <h3>"Execution time limit"</h3>
            <label>"Seconds (1 to 86400) "
                <input type="number" min="1" max="86400"
                    prop:value=move || secs.get()
                    on:input=move |ev| secs.set(event_target_value(&ev)) />
            </label>
            <button on:click=move |_| set(
                "agents.settings.exec-limit",
                Value::Object([(
                    "d_exec_secs".to_string(),
                    Value::Int(secs.get_untracked().trim().parse().unwrap_or(0)),
                )].into()),
            )>"Save"</button>
            <h3>"Critical targets"</h3>
            <p class="why">"One per line. Saving replaces the whole list; the current list cannot be read yet."</p>
            <textarea rows="4"
                prop:value=move || targets.get()
                on:input=move |ev| targets.set(event_target_value(&ev))></textarea>
            <button on:click=move |_| set(
                "agents.settings.set",
                Value::Object([(
                    "critical_targets".to_string(),
                    Value::List(
                        targets
                            .get_untracked()
                            .lines()
                            .map(str::trim)
                            .filter(|l| !l.is_empty())
                            .map(|l| Value::Str(l.into()))
                            .collect(),
                    ),
                )].into()),
            )>"Save"</button>
        </section>
    }
}

#[component]
fn App() -> impl IntoView {
    let st = St {
        screen: RwSignal::new(StackScreen::Loading),
        ages: RwSignal::new(Vec::new()),
        current: RwSignal::new(None),
        pinned: RwSignal::new(None),
        presence: RwSignal::new(None),
        conn: RwSignal::new(Conn::Reconnecting),
        msg: RwSignal::new(String::new()),
        note: RwSignal::new(String::new()),
        confirm: RwSignal::new(None),
        typed: RwSignal::new(String::new()),
        settings: RwSignal::new(false),
        ticking: RwSignal::new(false),
    };
    leptos::task::spawn_local(follow(st));
    let origin = web_sys::window()
        .and_then(|w| w.location().origin().ok())
        .unwrap_or_default();
    let origin_note = presence::origin_note(&origin);
    let footer = origin.clone();
    let bar = move || st.presence.get().map(|v| presence::bar(&v));
    view! {
        <header>
            <h1>"arbitre"</h1>
            <span class=move || format!("conn {}", st.conn.get().label())>
                {move || st.conn.get().label()}
            </span>
            {move || bar().map(|b| {
                let open = b.open;
                view! {
                    <span class="bar">{b.text}</span>
                    <button on:click=move |_| {
                        if open {
                            leptos::task::spawn_local(close_window(st));
                        } else {
                            leptos::task::spawn_local(open_window(st));
                        }
                    }>{if open { "Close window" } else { "Open window (Touch ID)" }}</button>
                }
            })}
            <button on:click=move |_| st.settings.update(|s| *s = !*s)>"Settings"</button>
        </header>
        {origin_note.map(|n| view! { <p class="banner" role="alert">{n}</p> })}
        {move || bar().and_then(|b| b.banner).map(|t| view! { <p class="banner" role="alert">{t}</p> })}
        <p class="msg" role="status" aria-live="polite">{move || st.msg.get()}</p>
        {move || st.confirm.get().map(|c| {
            let want = match card::go_plan(&c) {
                Go::Confirm(t) => t,
                _ => String::new(),
            };
            let shown = want.clone();
            let typed_ok = {
                let want = want.clone();
                move || st.typed.get() == want
            };
            view! {
                <dialog open>
                    <p>{format!("This is production. Type {shown} to confirm.")}</p>
                    <input type="text"
                        prop:value=move || st.typed.get()
                        on:input=move |ev| st.typed.set(event_target_value(&ev)) />
                    <button prop:disabled=move || !typed_ok()
                        on:click={
                            let c = c.clone();
                            move |_| {
                                let typed = st.typed.get_untracked();
                                st.confirm.set(None);
                                leptos::task::spawn_local(act(st, c.clone(), Action::Go, Some(typed)));
                            }
                        }>"Go"</button>
                    <button on:click=move |_| st.confirm.set(None)>"Cancel"</button>
                </dialog>
            }
        })}
        {move || st.settings.get().then(|| settings_view(st))}
        <main class:stale=move || st.conn.get() == Conn::Reconnecting>
            {move || match st.screen.get() {
                StackScreen::Loading => view! { <p>"loading"</p> }.into_any(),
                StackScreen::Banner(m) => view! { <p class="banner" role="alert">{m}</p> }.into_any(),
                StackScreen::Stack(s) => stack_view(st, s).into_any(),
            }}
        </main>
        <footer>{footer}</footer>
    }
}
