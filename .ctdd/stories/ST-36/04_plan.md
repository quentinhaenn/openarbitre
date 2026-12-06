# Implementation plan: ST-36, The stack on screen, the presence window and the go

Version 2 (folds DA iteration 1, F-1 to F-7; v1 in `history/04_plan_v1.md`). Sources: `02_specs.md` (RG-ST36-*, D-1 to D-10), `03_archi.md`, `01b_ux.md`; plan v4.1 § ST-36 (346 min, arbitration strong, lane U).

## Technical context
- **Codebase**: ST-35 `crates/cli/src/serve/` (pure rules + shell, one `call::call` dispatch), `crates/web` (pure view model + wasm page), `crates/core` (frozen contract, new files only), `arbitre-sources`, `arbitre-agents` (read-only here).
- **Stack**: Rust 2024, `tiny_http`, `p256`/`sha2`/`getrandom`/`serde_json`/`libc` (declared at the root by ST-A1), Leptos CSR, `trunk`.
- **Patterns kept**: pure/shell split; ports injected as fn pointers or trait objects at `Ctx`; refusal ids stable and add-only; store opened per call; one owner per directory (lane U owns `serve/` and `arbitre-web`).

## Pre-plan analysis

### Over-engineering avoided
- No notification observer or run loop for the screen lock: a 2 s poll while a window is open (D-2). Trade-off: a lock under 2 s is missed.
- No `base64` crate, no `serde` derive, no typed request structs: `serde_json::Value` and 10 lines of base64url.
- No router and no component library in the page: one page, a status bar, cards, one `<dialog>` (UX option A).
- The pilot route wraps the action input (D-1) instead of changing any action schema.
- Settings screen is minimal: critical targets, `W`, authenticators; nothing else.

### Under-engineering to correct
- The card cannot be built from the current reads: `agents.gesture.list` carries no command, scope, target or fingerprint. **Blocking, Q1** (`agents.gesture.show`, lane A).
- `crates/core/src/ports.rs.bak` is a stray file (boy-scout, T-1).
- The ST-35 idle test lists the permitted threads; the refresh thread and the watcher must be added there, in this lane's own test file.

### Risks
| # | Risk | Prob. | Impact | Mitigation |
|---|---|---|---|---|
| R-1 | `agents.gesture.show` not delivered by lane A in time | Moyenne | go screen impossible | build against a fake module with the specs' D-9 fields; PR 3 merges after it; Q1 asked now |
| R-2 | ST-34 (`refresh`, `Forge` adapter) or ST-44 merge later than ST-36 is ready | Moyenne | PR 2 cannot merge | all use is through injected ports and catalogue names; PR 1 and PR 3 do not depend; merge order rule of the plan (J1 path) |
| R-3 | Safari or Chrome differ on `getPublicKey()` or UV on a given macOS | Basse (S6 passed) | enrolment fails | S6 vectors reused as test fixtures; real run by Quentin at the end (reserved gesture) |
| R-4 | macOS lock key changes or is unreadable | Basse | window never opens | `Unreadable` closes the window (safe side); stated at open (`lock_unreadable`) |
| R-5 | The 30 s refresh timer breaks the CI idle bench | Basse | CI red | bench counts voluntary switches at 2 per second; 30 s timer is far under; first CI run confirms; `serve-footprint.sh` run locally before PR 2 merges |
| R-6 | A proof spent by a later refusal annoys the pilot (D-3) | Moyenne | extra touch | accepted, noted in the decision record; revisit after the real run |
| R-7 | `routes.rs` grows past maintainable | Basse | review cost | new files, dispatch only (archi) |
| R-9 | `modified_at` and `refresh(deadline)` are contracts of lanes A and U (D-9, RISK-2) not yet written | Moyenne | production delay or loop wrong | both written into the Q1 request to lane A and into ST-34's specs review; fake module and simulator carry the exact fields until then |
| R-8 | Port 8406 page opened as `127.0.0.1` | Moyenne | confusing failure | D-7 sentence on the page and in the install output |

## Pull requests (merge commits only; draft until done)

| PR | Tasks | Content | Behaviour visible | Min |
|---|---|---|---|---|
| **PR 1** `st-36/t1` | T-1, T-2, T-3 | `core/presence.rs`, `serve/webauthn.rs`, `crates/web` view modules, boy-scout | none | 120 |
| **PR 2** `st-36/t2` | T-4, T-5, T-6 | lock, presence shell and routes, gate and pilot route, refresh loop | the server accepts pilot actions with a window | 140 |
| **PR 3** `st-36/t3` | T-7, T-8 | the page, docs, state | the cockpit | 86 |

PR 1 starts now (no unmerged dependency). PR 2 and PR 3 rebase on `main` after ST-34 and ST-44 land; PR 3 also needs `agents.gesture.show`. No CI-change PR: nothing under `scripts/` or `.github/` is touched.

## Tasks

### T-1 : Presence window, authenticator record, limits (pure, core)
- **Zone**: Core (security): Full. **Réf specs**: RG-ST36-3.1, 6.2; INV-ST36-12; PROP-ST36-2 (machine part).
- **Dépendances**: none.
- **Description**: new `crates/core/src/presence.rs` (`no_std`, `alloc`) with `Lock`, `PresenceWindow` (`open`, `observe`, `is_open` with the close reason, `remaining`, `close`), `Authenticator` and its field codec, `W_*` constants, `minutes_from_setting`. One `mod` line at the end of `lib.rs`. Delete `ports.rs.bak`.
- **Livrable**: `crates/core/src/presence.rs` with tests; `lib.rs` line.
- **Critère de complétion**: tests with literal values: open for 15 min closes at exactly 900 s (899 open, 900 closed); lock observed latches closed, later unlock does not reopen; `Unreadable` closes; clock going back never extends; `minutes_from_setting` of `"0"`, `"481"`, `"x"`, absent gives 15, of `"480"` gives 480; codec round trip. Wrong case tried: `<` changed to `<=` in `is_open`; the boundary test fails. wasm32 build green.
- **Effort**: S.

### T-2 : WebAuthn verification, base64url, challenge store (pure, native)
- **Zone**: Supporting (security), Full. **Réf specs**: RG-ST36-3.3, 3.4; INV-ST36-5, 6; PROP-ST36-3.
- **Dépendances**: none (adds `p256`, `sha2`, `getrandom`, `serde_json` lines to `crates/cli/Cargo.toml`).
- **Description**: `serve/webauthn.rs`: `b64url_*` (RFC 4648 vectors), `verify_assertion`, `verify_registration` (SPKI parsed with `p256`, alg −7 only, attestation none), `ChallengeStore` (cap 8, ttl 120 s, purpose and binding, consumed on take, injected clock). Fixtures: a test generator signs with `p256` in the test (independent of the code under test) plus the S6 recorded Safari and Chrome vectors if they can be taken from `.ctdd/spikes/S6.md` or `spikes/s6` (else the generator only; note in the PR).
- **Livrable**: `serve/webauthn.rs` and tests.
- **Critère de complétion**: one failing test per alteration (type, challenge, origin, crossOrigin true, rpIdHash, UP missing, UV missing, trailing authData byte, flipped signature bit, unknown credential id, `alg` −257, non P-256 SPKI, attestation not none); challenge replay, other purpose, other fingerprint, 121 s old, ninth challenge; counter 0 and counter 7 both accepted. Wrong case tried: skip the UV check; test fails.
- **Effort**: M.

### T-3 : View model of the page (pure, `crates/web`)
- **Zone**: Supporting: Std. **Réf specs**: RG-ST36-1.1, 1.4, 2.1 to 2.4, 3.6 (view), 6.3; INV-ST36-1 to 4; UX-1 to UX-14 (those that are view rules).
- **Dépendances**: none (works on documents; tests use literal JSON of `plan.now`, the stack list and the show contract D-9).
- **Description**: `stack.rs` (`screen` for the pile with age and "not up to date"), `card.rs` (kind, state, closed action table, blockers, markers, branch line), `refusal.rs` (id to sentence), `presence.rs` (status bar text: open with minutes left, closed with reason, enrol banner), address rule. `lib.rs` re-exports; the existing `screen()` is replaced by `stack` and its test updated (boy-scout: ST-35's placeholder test moves, not deleted).
- **Livrable**: four files, tests.
- **Critère de complétion**: every row of the RG-ST36-2.2 table has a test; unknown blocker named; empty plus stale source never says "Nothing to do"; unknown document shape gives the banner; `http://` address is text; every refusal id of RG-ST36-2.3 starts with "Refused:". Wrong case tried: offer Go on a blocked card; test fails.
- **Effort**: M.

### T-4 : Lock reader, presence shell and presence routes
- **Zone**: Supporting: Std (shell, routes); Generic (`lock.rs`). **Réf specs**: RG-ST36-3.1 (shell), 3.2, 3.4 to 3.7, 5.4; INV-ST36-7, 8; PROP-ST36-2, 3.
- **Dépendances**: T-1, T-2.
- **Description**: `serve/lock.rs` (macOS `CGSessionCopyCurrentDictionary` FFI with `SAFETY` comments, other systems `Unreadable`); `serve/presence.rs` (`Presence`: window and challenge store under mutexes, never held across I/O; watcher thread started at open, stopped at close, 2 s `Condvar` wait); `serve/presence_api.rs` (the six routes; enrolment stores `arbitre/authenticator/<id>`, removal deletes it; `W` read from `arbitre/settings/pilot`); `Ctx` gets the ports; `mod.rs` builds them (clock, `lock::read`).
- **Livrable**: three files, `Ctx` change, and in-crate tests (`#[cfg(test)]` module `serve/tests_presence.rs`) that call `routes::handle` with a `Ctx` holding a manual clock and a simulated lock reader, as ST-35 does with `CallFn` (DA F-2). One spawned-binary smoke test (`crates/cli/tests/serve_presence.rs`, feature `test-actions`): closed window refuses a pilot action, `GET /api/presence` answers `open: false`.
- **Critère de complétion**: scenarios 1 to 22 of the US-3 matrix plus challenge for `open` with a closed window (US-4 row 28); no lock read and no extra thread while closed (counted by an injected reader); the window dies at lock within one watcher period; `GET /api/presence` has no key bytes; restart leaves it closed (new process). Wrong case tried: watcher reads while closed; the read-count test fails.
- **Effort**: L.

### T-5 : The gate and the pilot route
- **Zone**: Core (security): Full. **Réf specs**: RG-ST36-4.1 to 4.7, 5.1 to 5.3, 6.1, 6.2; INV-ST36-9 to 11; PROP-ST36-4 to 6.
- **Dépendances**: T-2, T-4; the fake module of D-9 (test-only, in `crates/cli/tests/support/`) until `agents.gesture.show` and ST-44 are merged.
- **Description**: `serve/gate.rs`: parse the body as `Value`, read the card once, run the ordered checks (window, fingerprint, proof for critical, confirmation and 30 s for production, `Forge::read`), then `call::call` with `UiUser`; validation of `arbitre.presence_minutes`; `expose::pilot_origin_ok` (own origin, `Sec-Fetch-Site = same-origin`); `routes.rs`: dispatch of `pilot/` and `presence/`, new message of the generic seam; `log.rs` rule ids; `Ctx` gets `forge`.
- **Livrable**: `serve/gate.rs`, `expose.rs`, `log.rs`, `routes.rs` edits; in-crate tests `serve/tests_go.rs` with the US-4 and US-5 matrices (manual clock, simulated lock, simulated `Forge` whose `read` can flip the lock while blocked, fake module of D-9 registered in the catalogue); the gate re-reads the window after the forge read (step 6b); the forge future is blocked on with the cli's existing `block_on`, no thread added (DA F-3, F-7). One spawned smoke test for the foreign-`Origin` refusal.
- **Critère de complétion**: scenarios 1 to 29 of US-4, 1 to 11 of US-5, 1 to 7 of US-6; order proven by a request failing two checks at once and returning the first; refusal writes nothing (store position unchanged); 60 s old display accepted; exactly 30.0 s accepted, 29.9 s refused with 1 s left; double go gives one authorization; log line has no proof bytes; runner called with each non-UI author refuses. Wrong cases tried: swap steps 4 and 6; remove the `seen` comparison; each fails a named test.
- **Effort**: L.

### T-6 : Refresh loop
- **Zone**: Generic (loop) with Std test. **Réf specs**: RG-ST36-1.2, 1.3; PROP-ST36-1, 7.
- **Dépendances**: T-4 (`Ctx`); ST-34 `refresh` at merge (injected `fn` until then).
- **Description**: `serve/refresh.rs`: thread started by `serve`, `Condvar` wait of 30 s, one run at a time, never detached: the run gets a 10 s deadline that ST-34's `refresh` honours (RISK-2); a run alive 20 s after its start is logged once and counted as a failed reading, the next run waits for it (DA F-4); panic contained, no run when no source module is enabled; thread name added to the idle test's permitted set. The store write signal of ST-35 already wakes pages.
- **Livrable**: `refresh.rs`, idle test update, loop tests with a manual clock and a simulated `refresh`.
- **Critère de complétion**: scenarios 5 to 7 of the US-1 matrix; at most one in flight; the deadline passed to `refresh` is 10 s; a stuck run logged at 20 s; local run of `scripts/local/serve-footprint.sh` pasted in the PR 2 body (CPU and memory under S6 thresholds); the CI idle bench stays green.
- **Effort**: M.

### T-7 : The page
- **Zone**: Generic: Gen. **Réf specs**: UX-1 to UX-14, RG-ST36-1.4, 2.x, 3.x, 4.x, 6.x (drawing).
- **Dépendances**: T-3, T-5.
- **Description**: `browser.rs`/`main.rs`: status bar, stack, current and pinned cards, card actions, `<dialog>` for production (typed target) and send-back, WebAuthn calls (`create` for enrolment, `get` for open and per-go proof) with base64url, fetches to the new routes, settings screen, first-launch banner, `localhost` sentence, 1 s tick and 5 s state read only while a window is open. `web-sys` features added to `crates/web/Cargo.toml`.
- **Livrable**: wasm page; `trunk build` green in the existing `71-st35-pwa-build.sh`.
- **Critère de complétion**: build green; the view modules do all decisions (the browser file has no rule); a manual check list in the PR body for Quentin: enrol, open, go, production dialog, critical prompt, lock closes the window, both browsers.
- **Effort**: L.

### T-8 : Decision record, README, error ids, zones, state
- **Zone**: Generic. **Réf specs**: all (documentation).
- **Dépendances**: T-7.
- **Description**: `docs/decisions/ST-36-presence.md` (the why: poll, consume on verify, 30 s pace, hand-written base64url, strict same-origin, pilot route), README section "Presence window", new error ids and glossary rows in `CONTRIBUTING.md`, `zones.toml`, `pr_body.md`, state.
- **Livrable**: those files.
- **Critère de complétion**: code comments point to the record in one line; ids listed; `scripts/ci.sh` green.
- **Effort**: S.

### T-9 : Reorder on screen (Q3 (b))
- **Zone**: Std (pure) and Gen (page). **Réf specs**: RG-ST36-7.1.
- **Dépendances**: T-3 (rows). **Description**: `stack::move_request` (pure) and, in the page (T-7), a "Move to place" control and drag and drop that call `plan.move`. **Critère**: the four rows of the matrix; wrong case tried: accept `to = len + 1`.
- **Effort**: S. Lands in PR 1 (pure) and PR 3 (page).

## Execution order

```
T-1 ─┬─ T-4 ─ T-5 ─┬─ T-7 ─ T-8        PR 1 = T-1, T-2, T-3
T-2 ─┘            T-6                  PR 2 = T-4, T-5, T-6
T-3 ──────────────────┘               PR 3 = T-7, T-8
```
T-1, T-2, T-3 are independent of each other and of unmerged work. T-6 can be written in parallel with T-5.

## Reserved gestures (Quentin, outside the plan)
- Real Touch ID run in Safari and Chrome on the finished page (plan § gestures, evening 10).
- No `ci-change` label needed.

## C-TDD invariants to verify after implementation

| Invariant / Property | Tasks | Verification |
|---|---|---|
| INV-ST36-1, 2, 3, 4 | T-3 | literal documents; closed action table |
| INV-ST36-5, 6 | T-2 | one test per altered field; independent signer |
| INV-ST36-7, 8 | T-4 | removal of last; `GET` carries no key bytes |
| INV-ST36-9 | T-5 | confirmation text and 30 s boundary on a manual clock |
| INV-ST36-10, 11 | T-5 | each author through the runner; log scan for proof bytes |
| INV-ST36-12 | T-1, T-5 | limits and fallback |
| PROP-ST36-1, 7 | T-6 | manual clock and simulated `refresh`; idle thread-set test |
| PROP-ST36-2 | T-1, T-4 | manual clock, injected lock reader |
| PROP-ST36-3 | T-2, T-4 | simulated authenticator, challenge reuse |
| PROP-ST36-4, 5, 6 | T-5 | simulated forge, two concurrent requests, foreign origin |
| Contract tests | T-5 | real ST-44 module and `agents.gesture.show` once merged |
| Mutation | all | suspended this sprint; zones recorded for the catch-up |

## Questions (plan level)

- PL-1 : proof spent by a later refusal (D-3). Recommendation kept: consume on verify; revisit after the real run.
- PL-2 : the refresh pace is 30 s. Recommendation kept; one constant.

## Arbitrations (Quentin, 2026-12-05)

- **Q1: (a)** lane A adds a read action `agents.gesture.show` (command, target, fingerprint, scope) — added to ST-44 before it merges.
- **Q2: (a)** every pilot answer needs the open presence window; one uniform rule.
- **Q3: (b)** the stack on screen is reorderable: "move to place" (pick up an item and drop it, or drag and drop), calling the existing `plan.move` (cadre arbitration: the manual order is final).

## Amendment 2026-12-06

Merged ST-44 and ST-34 into the branch. T-4 and T-5 landed together (`presence.rs`, `gate.rs`, `lock.rs`, routes; `presence_api.rs` folded into `presence.rs`); gate tests use a spy dispatcher in `serve/tests_go.rs` instead of the planned fake module (the real `agents.gesture.show` is only read through the dispatcher boundary). T-6: `serve/refresh.rs` gains `tick` and `spawn`; no `serve-footprint.sh` exists in the tree, so no footprint figure is pasted. T-3 reworked for Quentin's gesture-card feedback (see specs amendment). T-7 uses a few lines of inline JS for WebAuthn and POST. The planned spawned smoke tests (`serve_presence.rs`) were replaced by in-crate route tests plus the existing `serve.rs` idle test (refresh thread added).
