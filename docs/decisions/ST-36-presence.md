# Decision ST-36: the stack on screen, the presence window and the go

- Date: 2026-12-06 · Story: ST-36 · Sources: `.ctdd/stories/ST-36/` (specs v2, archi, plan v2), spike S6.
- Status: adopted. Code comments point here; this file holds the *why*.

## Shape

Pure rules: `arbitre_core::presence` (window, authenticator record), `serve/webauthn.rs` (base64url, assertion and registration checks, challenge store), `crates/web` (stack, card, refusal and presence views). Shell: `serve/presence.rs` (window in memory, watcher, presence routes), `serve/gate.rs` (the pilot route), `serve/lock.rs` (macOS lock read), `serve/refresh.rs` (loop). The page (`crates/web/src/browser.rs`) holds no rule.

## Why it is built this way

- **Pilot actions on their own route** (D-1): `POST /api/pilot/<action>` wraps the action input with `seen`, `confirm`, `proof`, so no frozen action schema changes. The generic route keeps answering `presence_required` for a `pilot_only` action.
- **Strict origin on that route** (RG-ST36-5.1): `Origin` present and own, `Sec-Fetch-Site: same-origin` (`none`, what a typed URL sends, is refused). A mistake guard, not a defence against a local process of the same account (RISK-1); closed by D-9 below.
- **Lock polled, not observed** (D-2): a notification observer needs the main thread's run loop and private names; a 2 s `Condvar` wait in a thread that exists only while a window is open costs nothing at rest. The lock is also read on every request that needs the window. A lock shorter than 2 s between two reads is missed (accepted: unlocking needs the pilot's own credential).
- **A challenge is spent when verified, valid or not** (D-3, PL-1): no oracle, one rule. A go refused after a good proof (forge unreachable) needs a new touch. Revisit after the real run.
- **Refresh every 30 s, asking `source status` first** (D-4): the loop calls `source refresh` only when `status` says `due`, so a quiet minute makes no forge call. The 10 s bound is the `Gh` timeout (ST-34 setting), not a deadline passed down; a run of 20 s or more is logged after it ends (`refresh slow`). Amendment of RG-ST36-1.2: no second thread watches a run in flight.
- **`W` 1 to 480, read as 15 when stored out of limits** (D-5): validated by the pilot route because the generic `settings.set` cannot know the key.
- **The last authenticator cannot be removed** (D-6): with none enrolled, enrolment is open without a proof; keeping one closes that door.
- **Origin for proofs is `http://localhost:<port>`** (D-7): WebAuthn needs a host name; a page at `127.0.0.1` says so.
- **Production confirmation** (D-8): the target, else the main object's locator, else `nothing_to_name`; then 30 s since `modified_at` on the machine's clock.
- **Hand-written base64url, no `base64` crate** (S6): ten lines, RFC 4648 vectors in the tests.
- **The card speaks first** (Quentin's feedback): one plain line saying what is asked, on what and with which command; one line for what yes does and one for no; facts below in words. No field dump.
- **Presence secret in a header** (D-9, ST-85): `Origin` and `Sec-Fetch-Site` can be forged by any local non-browser process, so a successful `presence/open` returns `secret` (32 random bytes, base64url) in its response body, the only place it leaves the server. The page keeps it in JS memory (never `localStorage`, `sessionStorage` or a cookie) and sends it as `X-Arbitre-Presence` on every `/api/pilot/` call. First version was a cookie; review R-2 found cookies ignore the port (RFC 6265 §8.5), so a dev server an agent runs on another `localhost` port would receive it. A header is sent only by the page's own script, so it cannot leak to another port; the server never answers a preflight nor sends `Access-Control-*`, so another origin's page cannot send the custom header. The secret lives in the window's state, is replaced at each opening and dropped at close; expiry and screen lock close the window, so `is_open` is also required. Every `/api/pilot/` route, `presence/remove`, and `presence/enrol` with its `enrol` challenge once a key exists (`verify_registration` accepts caller-forged client data, so a local process could otherwise enrol its own key; the first enrolment stays open; the terminal routes of ST-51 will follow, via `routes::presence_refusal`) compares the header with it in constant time; missing or wrong gives `presence_secret`. A closed window is refused there too, with the gate's `presence_required` (rule `4.1`): letting it through would let a window opened while the body is read run a go without the secret (found at review R-1). The secret is neither logged nor in any body but the open response; the refusal log value is the id only. Cost: a page reload loses the secret, so the pilot opens the window again (Touch ID); the refusal message says so. Limit: a script running in the arbitre page can read the secret (the CSP is strict); a process able to read the browser's memory or the server's is out of scope (same account, RISK-1 remains for it). `presence/open` (own WebAuthn proof) and `presence/close` (denial of service only) are not covered.
- **Same rule on `/api/`** (ST-140, pilot 2026-12-11): the principal is `Pilot` only with a valid presence secret, never on `Sec-Fetch-Site`; page headers alone give `LocalCli`, anything else `UntrustedClient`, whose writes are refused `principal_forbidden` (`principal_of_request` in `serve/expose.rs`).

## Refusal log rule ids (added to ST-35's list)

`4.1` the gate (value: the refusal id), `5.1` the pilot route's origin rule, `5.4` presence routes (value: the refusal id), `5.5` missing or wrong presence secret (value: `presence_secret`). A proof, challenge, signature or key is never a logged value.

## Known limits

- The critical-target list cannot be read (no `agents.settings` read action): the settings screen replaces it whole.
- Reordering is "move to place" (a select per row); drag and drop is not built.
- `agents.gesture.show` has no branch information, so the "protected branch" line of RG-ST36-2.1 is not shown.
