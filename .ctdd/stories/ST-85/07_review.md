# Code Review — ST-85 Presence cookie for pilot routes (PR #308)

Reviewer: Opus, phase 8 with the devil's advocate pass folded in (zone `Full`: presence). Skills invoked: `reviewer`, `ponytail:ponytail-review`.

## Verdict: APPROVED

One blocking hole found and fixed in this PR (R-1). One major limit (R-2) needs a pilot decision; it does not make this PR worse than `main` and is written in D-9's limits, so it does not hold the merge.

## Summary

The cookie is set only by a successful `presence/open`, bound to the window, compared in constant time, never logged nor returned. The design let a closed window through `cookie_refusal` to the gate, which reads the window again after the body: a window opened in between ran a go with no cookie (R-1, reproduced, fixed). Cookies are not isolated by port, so any HTTP server on `localhost` the pilot's browser visits during the window receives the secret (R-2).

## Conformance to the rules

| Rule | Status | Notes |
|------|--------|-------|
| RG-ST85-1 cookie attributes, 32 random bytes | ✅ | `opening_sets_a_strict_http_only_cookie_never_in_the_body` asserts the exact attribute string and length 43 |
| RG-ST85-2 bound to the window | ✅ | `the_cookie_dies_with_the_window`: close, reopen (old refused), expiry. Screen lock goes through `is_open` (same path as expiry). Server restart: secret in memory only, window gone → `presence_required` |
| RG-ST85-3 every `/api/pilot/` request, constant time | ✅ | `cookie_refusal` runs for every pilot-only action after the origin rule and the action lookup, before the body read; an unknown or non-pilot action runs nothing |
| RG-ST85-4 closed window | ✅ amended | Was "passes to the gate": that was R-1. Now refused in `cookie_refusal` with the gate's own `presence_required` (rule `4.1`), same id for the page |
| RG-ST85-5 never logged nor in a body | ✅ | `State` has no `Debug`; the refusal log value is the id; no access log of headers (`serve/mod.rs`); `GET /api/presence` and the open body checked by test |
| RG-ST85-6 reusable by ST-51 | ✅ | After R-1, `cookie_refusal` alone is safe for terminal routes: no separate `is_open` needed |
| RG-ST85-7 other routes unchanged | ✅ | Generic route still refuses every `pilot_only` action (`presence_required`, rule 3.5); all pilot-only actions (`arbitre.settings.set`, `arbitre.item.*`, `agents.*`, `prs.merge`, …) reach only `/api/pilot/` |

## Conformance to the plan

| Task | Status | Notes |
|------|--------|-------|
| T-1 | ✅ | |
| T-2 | ✅ | `cookie_refusal` reworked at review (R-1); `gate::window` made `pub` to reuse the gate's refusal (one source) |
| T-3 | ✅ | + `a_window_opened_while_the_body_is_read_does_not_skip_the_cookie` |
| T-4 | ✅ | UI 190/190, dist rebuilt identical |

## Issues

### [BLOCKING, fixed] R-1: a window opened while the body is read skips the cookie
- **Ref**: RG-ST85-3, RG-ST85-4; `routes.rs` `cookie_refusal`, `gate.rs` `go`.
- **Description**: `cookie_refusal` returned `None` when the window was closed; `pilot_route` then read the body (`input`) and `gate::go` checked `is_open` again. A local process sends headers with the window closed, trickles the body, and finishes it once the pilot opens the window: the gate sees it open and runs the action, no cookie ever checked. Reproduced with a body reader that opens the window on first read: the go ran (`refused: None`).
- **Fix**: `cookie_refusal` returns `None` only when `cookie_ok` (which requires an open window and its secret). Closed: the gate's `presence_required` via `gate::window`, rule `4.1`, same as before for the page. In `pilot_route` it now runs after the action lookup and only for a `pilot_only` action, still before the body read, so an unknown action keeps its 404 and a non-pilot one keeps `not_pilot_action` (ST-65 case 7, `tests/serve.rs`, which the first version of the fix broke). The test failed before the fix and passes after. Story RG-ST85-4 and D-9 amended.

### [MAJOR, fixed in this PR, pilot decision 2026-12-07: option (b)] R-2: cookies are not isolated by port
- **Ref**: Need ("an agent session reaching loopback"), RFC 6265 §8.5 ("cookies do not provide isolation by port"); SameSite compares scheme and registrable domain, port ignored, so `http://localhost:5173` is same-site with the arbitre page.
- **Description**: during an open window, any request from the pilot's browser to `http://localhost:<any port>` carries `arbitre_presence`. An agent session that runs a dev server and asks the pilot to look at a preview receives the secret, then forges `Origin`/`Sec-Fetch-Site` as before. `HttpOnly` does not help: the server reads the header.
- **Resolution**: option (b) implemented in this PR (secret in the `presence/open` body, in page memory, `X-Arbitre-Presence` header; no cookie). Names above (`cookie_refusal`, `cookie_ok`) are now `presence_refusal`, `secret_ok`.
- **Options**: (a) accept and keep it as a documented limit (done in D-9); (b) hand the secret to the page in the `presence/open` body, kept in JS memory and sent as a request header on pilot calls: no port leak, exposed only to a script running in the arbitre page (CSP is strict); amends RG-ST85-1 and RG-ST85-5; (c) both. Recommendation: (b), small (one header read server side, one `fetch` option in the UI), its own story.

### [MINOR, fixed] R-3: PR body advice for #305 is obsolete
- The PR body tells #305 that `cookie_refusal` lets a closed window through and to check `is_open` separately. After R-1 one call suffices. Update the PR body before merging #305.

### [INFO] R-4: pre-existing failure without `--all-features`
- `routes::tests::calls_carry_the_interface_user_for_a_read_and_a_write` calls `arbitre.test.read|write`, which exist only with feature `test-actions`. Same test body on `main` (this PR adds only `cookies: vec![]`): pre-existing, not introduced. Gating it needs `spy`/`SEEN` gated too; left out of this PR.

## Attack notes (no finding)

- **Parsing**: all `Cookie` headers, split on `;`, trimmed; name matched exactly (`arbitre_presence_x` does not match). Any matching occurrence wins (OR fold without short circuit): a duplicate with a junk value cannot block the right one, and a forger without the secret gains nothing from duplicates. A quoted value never matches (fail closed; the server never sets quotes).
- **Constant time**: `ct_eq` folds every byte; the length check exits early, which leaks only the length, public (43).
- **Lifecycle**: new secret at each `open` (restart included), cleared at `close`; expiry and lock make `is_open` false before the secret is read. Both read under the same mutex after `is_open`; a close in between clears the secret → refused.
- **Agent access**: no endpoint echoes request headers; `GET /api/presence` has no secret (tested). The browser's cookie store on disk and the server's memory are same-account reads, out of scope (RISK-1), plus R-2.
- **`presence/close`** has no proof and no cookie: a forger can close the window, a denial of service only, unchanged.

## Ponytail review

Lean already. Ship. (The fix makes `cookie_refusal` reuse the gate's refusal instead of a second copy.)

## Checks

`cargo fmt --check`, `cargo clippy --all-targets --all-features -D warnings`: clean. `cargo test -p arbitre --all-features`: unit 517/517 with the new test, every integration target green; `conformance` timed out (`no hang`, a CLI call over 10 s, load ~5 from other sessions) in the full run and `check_5_every_subset_works_alone` passes alone; no presence or serve code on that path. UI `npm test` 190/190, `npm run build`: dist unchanged.

Wrong case tried: R-1's test against the PR's `cookie_refusal`: fails (`left: None`); passes after the fix.

---

# Second review (Opus, head fa97efba): fixes

- **R-1 (blocking), resolved**: `presence/enrol` and the `enrol` challenge need the secret once a key exists (`routes::presence_route`); the first enrolment stays open. UI sends the header. Test `a_second_enrolment_needs_the_secret_the_first_does_not`.
- **R-2 (blocking), resolved**: `presence/remove` needs the secret; UI sends it; D-9 sentence on enrol/remove corrected. Test `removing_an_authenticator_needs_the_secret`.
- **R-3, resolved**: `secret_ok` docstring and D-9 say the terminal routes come with ST-51; `presence_refusal` is private (`gate::window` stays `pub`, `routes` calls it).
- **R-4, resolved**: `pilot_route` re-checks the secret after the body is read. Test `a_window_reopened_while_the_body_is_read_does_not_keep_the_old_secret`.
- **R-5, resolved**: OPTIONS asserts exact statuses (403 cross-origin, 405 same-origin); `api.test.ts` trap removed, `openWindow` stores the reply secret and `closeWindow` clears it (mocked fetch).

Wrong case tried: each new Rust test fails with its check disabled (remove, enrol, post-body re-check); UI tests fail with the `remove` header dropped and with `closeWindow` not clearing the secret.
