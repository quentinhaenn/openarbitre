//! The page: Leptos client-side rendering over the pure view model of `lib.rs`.
//! Reads `item list`, then long-polls `/api/changes`; a failure shows "reconnecting"
//! and retries after a short pause, never at rest (RG-ST35-2.4, 7.1).

use arbitre_web::{Conn, EMPTY_TEXT, Event, Screen, generation, screen};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

const LIST: &str = "/api/arbitre.item.list?input=%7B%7D";
/// Pause after a failed request before trying again.
const RETRY_MS: i32 = 2000;

pub fn mount() {
    leptos::mount::mount_to_body(App);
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

async fn pause(ms: i32) {
    let p = js_sys::Promise::new(&mut |done, _| {
        if let Some(w) = web_sys::window() {
            let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&done, ms);
        }
    });
    let _ = JsFuture::from(p).await;
}

/// Local date as `YYYY-MM-DD`.
fn today() -> String {
    let d = js_sys::Date::new_0();
    format!(
        "{:04}-{:02}-{:02}",
        d.get_full_year(),
        d.get_month() + 1,
        d.get_date()
    )
}

/// The read-then-wait loop; `conn` follows the change channel.
async fn follow(screen_w: RwSignal<Screen>, conn: RwSignal<Conn>) {
    let mut seen = 0;
    loop {
        match fetch(LIST).await {
            Ok((_, text)) => screen_w.set(screen(&text, &today())),
            Err(()) => {
                conn.update(|c| *c = c.on(Event::Failed));
                pause(RETRY_MS).await;
                continue;
            }
        }
        // 204: evicted to make room, ask again without re-reading.
        loop {
            match fetch(&format!("/api/changes?since={seen}")).await {
                Ok((200, text)) => {
                    seen = generation(&text).unwrap_or(seen);
                    conn.update(|c| *c = c.on(Event::Answered));
                    break;
                }
                Ok((204, _)) => continue,
                _ => {
                    conn.update(|c| *c = c.on(Event::Failed));
                    pause(RETRY_MS).await;
                    break;
                }
            }
        }
    }
}

#[component]
fn App() -> impl IntoView {
    let screen_w = RwSignal::new(Screen::Loading);
    let conn = RwSignal::new(Conn::Reconnecting);
    leptos::task::spawn_local(follow(screen_w, conn));
    let origin = web_sys::window()
        .and_then(|w| w.location().origin().ok())
        .unwrap_or_default();
    view! {
        <header>
            <h1>"arbitre"</h1>
            <span class=move || format!("conn {}", conn.get().label())>
                {move || conn.get().label()}
            </span>
        </header>
        <main class:stale=move || conn.get() == Conn::Reconnecting>
            {move || match screen_w.get() {
                Screen::Loading => view! { <p>"loading"</p> }.into_any(),
                Screen::Empty => view! { <p>{EMPTY_TEXT}</p> }.into_any(),
                Screen::Banner(m) => view! { <p class="banner" role="alert">{m}</p> }.into_any(),
                Screen::Table(rows) => view! {
                    <table>
                        <thead>
                            <tr><th>"Title"</th><th>"Type"</th><th>"Status"</th><th>"Due"</th></tr>
                        </thead>
                        <tbody>
                            {rows
                                .into_iter()
                                .map(|r| {
                                    let due = r.due_text();
                                    view! {
                                        <tr class:overdue=r.overdue>
                                            <td>{r.title}</td>
                                            <td>{r.kind}</td>
                                            <td>{r.status}</td>
                                            <td>{due}</td>
                                        </tr>
                                    }
                                })
                                .collect_view()}
                        </tbody>
                    </table>
                }
                .into_any(),
            }}
        </main>
        <footer>{origin}</footer>
    }
}
