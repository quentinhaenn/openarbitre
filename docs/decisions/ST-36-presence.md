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
- **Presence cookie** (D-9, ST-85): `Origin` and `Sec-Fetch-Site` can be forged by any local non-browser process, so a successful `presence/open` also sets `arbitre_presence=<32 random bytes, base64url>; HttpOnly; SameSite=Strict; Path=/`. No `Secure`: the page is `http://localhost`, a `Secure` cookie would never be sent back. The secret lives in the window's state, is replaced at each opening and dropped at close; expiry and screen lock close the window, so `is_open` is also required. Every `/api/pilot/` route (and the terminal routes of ST-51, via `Presence::cookie_ok`) compares the `Cookie` header with it in constant time; missing or wrong gives `presence_cookie`. A closed window is refused there too, with the gate's `presence_required` (rule `4.1`): letting it through would let a window opened while the body is read run a go without the cookie (found at review). The secret is neither logged nor in any body; the refusal log value is the id only. Limit: a process able to read the browser's cookie jar or the server's memory is out of scope (same account, RISK-1 remains for it). Limit: cookies are not isolated by port (RFC 6265 §8.5), so a local HTTP server the pilot's browser visits during the window receives the secret; open, pilot decision (ST-85 review R-2). `presence/enrol` and `presence/remove` are not covered (they need a WebAuthn proof).

## Refusal log rule ids (added to ST-35's list)

`4.1` the gate (value: the refusal id), `5.1` the pilot route's origin rule, `5.4` presence routes (value: the refusal id), `5.5` missing or wrong presence cookie (value: `presence_cookie`). A proof, challenge, signature or key is never a logged value.

## Known limits

- The critical-target list cannot be read (no `agents.settings` read action): the settings screen replaces it whole.
- Reordering is "move to place" (a select per row); drag and drop is not built.
- `agents.gesture.show` has no branch information, so the "protected branch" line of RG-ST36-2.1 is not shown.
