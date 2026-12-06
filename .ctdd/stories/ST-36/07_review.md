# Code review: ST-36 The stack on screen, the presence window and the go

## Verdict: APPROVED (with the reservations below)

Reviewed `origin/main...HEAD` (ST-44 and ST-34 merged in) against `02_specs.md` v2 with its 2026-12-06 amendment and `04_plan.md`. Mutation testing is suspended; catch-up list: `crates/core/src/presence.rs`, `serve/webauthn.rs`, `serve/gate.rs` (Full); `serve/presence.rs`, `crates/web/src/{stack,card,refusal,presence}.rs` (Std).

## Spec conformance

| Rule | Status | Notes |
|---|---|---|
| RG-ST36-1.1, 2.1 to 2.4 (stack, card, refusal wording, addresses) | Covered | literal-document tests in `crates/web`; blocked card offers nothing |
| RG-ST36-2.5 (plain card, amendment) | Covered | `ask`, `on_yes`, `on_no`, facts in words; 3 tests |
| RG-ST36-1.2 (refresh loop) | Partial | `tick` tested (no source, not due, slow at 20 s, panic contained); the "stuck run" is logged after it ends (amended), no footprint script exists in the tree |
| RG-ST36-3.1, 3.2 (window, lock) | Covered | boundary 899/900 s, lock latches, unreadable closes, zero reads and no thread while closed, watcher closes within 2 s (real time test) |
| RG-ST36-3.3, 3.4, 3.5, 3.6, 3.7 | Covered | replay, expiry 121 s, purpose mix, alg -257, ninth authenticator, last removal, no key bytes in `GET` |
| RG-ST36-4.1 to 4.6 (gate) | Covered | order proven by two simultaneous failures; production 29.9/30.0 s; critical proof bound to id and content, spent even when the forge refuses; lock flip during forge read |
| RG-ST36-4.6 (double go) | Partial | the gate passes both requests to the action; "second `changed = false`" is the ST-44 action's behaviour, not re-proven here |
| RG-ST36-5.1 to 5.4 | Covered | foreign Origin, none, `Sec-Fetch-Site` none/absent, GET 405, foreign Host 421, non-pilot action, generic route message, log value is the refusal id |
| RG-ST36-5.2 | Covered | `check_pilot` refuses every non-UI author on every pilot action of the catalogue |
| RG-ST36-6.1 | Partial | write only: no read action for critical targets (reported) |
| RG-ST36-6.2 | Covered | 0, 481, "x", "030", "1.5", "-1" refused; stored 99999 reads 15 |
| RG-ST36-7.1 (reorder) | Partial | `move_request` pure and tested; the page offers "move to place", not drag and drop (the spec says "or") |

## Findings

### [MINEUR] R-1: watcher exit race
`Presence::open` can run between the watcher's last `is_open` and its `watching = false`; the new window then has no watcher until the next request (every request still reads the lock). Fix if it matters: re-check under the mutex before clearing the flag.

### [MINEUR] R-2: no spawned smoke tests
The plan listed `serve_presence.rs`; route tests in `serve/tests_go.rs` call `routes::handle` in process. The Linux idle test now expects the `refresh` thread (not run on macOS here).

### [MINEUR] R-3: page untested by machine
`browser.rs` builds for wasm32 only; no `trunk` here, so the bundle and the inline WebAuthn glue are unexercised. Manual run reserved for Quentin.

### [MINEUR] R-4: proof spent by a later refusal (PL-1 / D-3)
Accepted and recorded in the decision record.

## Tests
Literal values, boundaries, one failure per rule; wrong cases tried are listed in `pr_body.md`. No hollow test found.

## Ponytail review
- `presence_api.rs` folded into `presence.rs` (one file less than planned).
- Inline JS for WebAuthn and POST instead of a dozen `web-sys` features.
- `routes.rs`: `Ctx::new` is the single place real ports are built; tests override fields.
- Nothing to delete found; the dead "branch line" was removed from `card.rs`.

### ponytail-review output
- `serve/presence.rs`: `lock_now` is a one-line pass-through of the reader field; inline it (-3 lines), kept for readability at the open route.
- `serve/gate.rs`: `unavailable` and `refuse` helpers wrap one constructor each; below the 3-copy bar, kept.
- net: -3 lines possible. Lean otherwise. Ship.
