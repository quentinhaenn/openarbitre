# ST-85: Presence secret for pilot routes

Full cycle, compact sheet (zone `Full`: presence, gate). The devil's advocate pass is folded in the Opus review. Why and limits: `docs/decisions/ST-36-presence.md` (D-9). Amended after review R-2 (pilot decision 2026-12-07): the cookie of the first version became a header.

## Need

Pilot routes trust `Origin` and `Sec-Fetch-Site`; any local non-browser process can forge both. During an open Touch ID window, an agent session reaching loopback could run pilot actions (and, with ST-51, open an unsandboxed shell). Pilot approved the fix on 2026-12-07.

## Rules

- RG-ST85-1 A successful `presence/open` returns `secret` (32 random bytes, base64url, from `getrandom`) in its response body. No `Set-Cookie`. The page keeps it in JS memory only (never `localStorage`, `sessionStorage`, a cookie) and sends it as `X-Arbitre-Presence` on every `/api/pilot/` call. A reload loses it: the window is opened again.
- RG-ST85-2 The secret is bound to the window: replaced at each opening, dropped at close; with the window not open (expiry, lock, close) it never matches.
- RG-ST85-3 Every `/api/pilot/<action>` request must carry it; compared in constant time. Missing or wrong: refusal `presence_secret` (add-only id), rule `5.5` in the refusal log, nothing runs; the page's message says to open the window again with Touch ID.
- RG-ST85-4 Window closed: `presence_refusal` answers the gate's own `presence_required` (rule `4.1`) itself, before the body is read; same id as before for the page. Amended at review: passing a closed window through let a window opened while the body was read skip the check.
- RG-ST85-5 The secret is never logged (the log value is the id) nor in any body other than the `presence/open` response.
- RG-ST85-6 `Presence::secret_ok(&[header values])` and `routes::presence_refusal(ctx, req)` are what other routes call (ST-51 terminal routes: one `presence_refusal` call per route, and the page sends the header).
- RG-ST85-7 Reads that are not pilot-only are unchanged. `presence/enrol|remove|close` unchanged (WebAuthn proof gates them).
- RG-ST85-8 The server never answers a preflight nor sends `Access-Control-*`: another origin's page cannot send the header.

## Design

`Presence` state holds `secret: Option<String>`; `open` sets it, `close` clears it. `presence::open` adds `secret` to its reply. `Req.presence` holds the header values. UI: `api.ts` keeps the secret in a module variable (`setSecret`), `pilot()` adds the header; `openWindow` stores it, `closeWindow` clears it; one sentence for `presence_secret` (`card.ts`).

## Plan

- T-1 `presence.rs`: secret, `secret`, `secret_ok`, `ct_eq`.
- T-2 `routes.rs`, `mod.rs`: `Req.presence`, `presence_refusal` in `pilot_route`.
- T-3 Tests (`tests_go.rs`, `presence.rs`): secret in the open body only, no `Set-Cookie`, no header refused, wrong header refused (several shapes), right header accepted, reload (no header) refused, old secret refused after reopen, dead after close and expiry, no preflight answer nor `Access-Control-*`, `ct_eq` per byte and length.
- T-4 UI header + sentence, `api.test.ts` (header on pilot calls, nothing persisted), dist rebuild; decision doc D-9.

## Zones

`presence.rs`: Full (frozen list). `routes.rs`, `mod.rs`, `tests_go.rs`: Std. UI and docs: no zone.

## Review hooks

Wrong case to try: make `secret_ok` return true, or drop the `is_open` check, and watch the tests fail.
