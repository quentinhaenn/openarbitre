# ST-85: Presence cookie for pilot routes

Full cycle, compact sheet (zone `Full`: presence, gate). The devil's advocate pass is folded into the Opus review. Why and limits: `docs/decisions/ST-36-presence.md` (D-9).

## Need

Pilot routes trust `Origin` and `Sec-Fetch-Site`; any local non-browser process can forge both. During an open Touch ID window, an agent session reaching loopback could run pilot actions (and, with ST-51, open an unsandboxed shell). Pilot approved the fix on 2026-12-07.

## Rules

- RG-ST85-1 A successful `presence/open` sets `arbitre_presence=<32 random bytes, base64url>; HttpOnly; SameSite=Strict; Path=/`. No `Secure` (http://localhost). The secret comes from `getrandom`.
- RG-ST85-2 The secret is bound to the window: replaced at each opening, dropped at close; with the window not open (expiry, lock, close) it never matches.
- RG-ST85-3 Every `/api/pilot/<action>` request must carry it; compared in constant time. Missing or wrong: refusal `presence_cookie` (add-only id), rule `5.5` in the refusal log, nothing runs.
- RG-ST85-4 Window closed: `cookie_refusal` answers the gate's own `presence_required` (rule `4.1`) itself, before the body is read; same id as before for the page. Amended at review: passing a closed window through let a window opened while the body was read skip the cookie.
- RG-ST85-5 The secret is never logged (the log value is the id) nor in any body.
- RG-ST85-6 `Presence::cookie_ok(&[Cookie headers])` and `routes::cookie_refusal(ctx, req)` are what other routes call (ST-51 terminal routes).
- RG-ST85-7 Reads that are not pilot-only are unchanged. `presence/enrol|remove|close` unchanged (WebAuthn proof gates them).

## Design

`Presence` state holds `secret: Option<String>`; `open` sets it, `close` clears it. `set_cookie()` builds the header value; `routes::presence_route` adds `Set-Cookie` to a successful `open` reply. `Req` gains `cookies`. UI: `fetch` defaults to `credentials: 'same-origin'`, so the cookie is sent back with no change; one sentence added for `presence_cookie` (`card.ts`).

## Plan

- T-1 `presence.rs`: secret, `set_cookie`, `cookie_ok`, `ct_eq`.
- T-2 `routes.rs`, `mod.rs`: `Req.cookies`, `Set-Cookie` on open, `cookie_refusal` in `pilot_route`.
- T-3 Tests (`tests_go.rs`, `presence.rs`): attributes exact, forged origin and no cookie refused, wrong cookie refused (several shapes), right cookie accepted, dead after close, reopen and expiry, `ct_eq` per byte and length.
- T-4 UI sentence + test, dist rebuild; decision doc D-9.

## Zones

`presence.rs`: Full (frozen list). `routes.rs`, `mod.rs`, `tests_go.rs`: Std. UI and docs: no zone.

## Review hooks

Wrong case to try: make `cookie_ok` return true, or drop the `is_open` check, and watch the tests fail.
