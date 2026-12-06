# Architectural framing: ST-36, The stack on screen, the presence window and the go

Input: `02_specs.md` (D-1 to D-10, RG-ST36-1.1 to 6.3), `01b_ux.md`; code at `9c2a051` (ST-35 `serve/`, `crates/web`, `arbitre_pilot.rs`, `arbitre-core`); cadre `03_archi.md` "Fenêtre de présence et WebAuthn", A-7; spike S6. Descriptive: the Planner chooses the order of work.

## Codebase scope

### Modules affected

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/core/src/presence.rs` | does not exist | `PresenceWindow` (pure), `Authenticator` record codec, constants | **New file**, one `mod` line at the end of `lib.rs` (frozen-contract rule) |
| `crates/cli/src/serve/webauthn.rs` | does not exist | base64url, assertion and registration verification, challenge store | New (native only) |
| `crates/cli/src/serve/presence.rs` | does not exist | the shell: window in a `Mutex`, lock watcher thread, enrolment storage | New |
| `crates/cli/src/serve/lock.rs` | does not exist | `fn() -> Lock` (`Locked`/`Unlocked`/`Unreadable`); macOS FFI to CoreGraphics, elsewhere `Unreadable` | New |
| `crates/cli/src/serve/gate.rs` | does not exist | `POST /api/pilot/<action>` and the ordered gate (RG-ST36-4.1) | New |
| `crates/cli/src/serve/presence_api.rs` | does not exist | routes `GET /api/presence`, `POST /api/presence/{challenge,open,close,enrol,remove}` | New |
| `crates/cli/src/serve/refresh.rs` | empty seam | the loop: 30 s, one in flight, 10 s bound, calls `arbitre_sources::refresh` | Fill |
| `crates/cli/src/serve/routes.rs` | route table, `presence_required` seam | two branches: `pilot/…` to `gate`, `presence/…` to `presence_api`; message of the seam | Modify (small) |
| `crates/cli/src/serve/mod.rs` | process lifetime, `Shared` | build `Presence`, start the refresh thread, hand ports to `Ctx` | Modify (small) |
| `crates/cli/src/serve/log.rs`, `expose.rs` | refusal log, exposure rules | new rule ids; `pilot_origin_ok` (strict `same-origin`) | Extend |
| `crates/web/src/` | pure view model (`lib.rs`) + browser (`browser.rs`, `main.rs`) | new pure modules `stack.rs`, `card.rs`, `presence.rs` (view), `refusal.rs`; the page draws them; `browser.rs` gets WebAuthn calls and the pilot-route fetch | Extend |
| `crates/web/Cargo.toml` | wasm deps | `web-sys` features of A-7 (`Navigator`, `CredentialsContainer`, `PublicKeyCredential`, creation and request options, attestation and assertion responses) | Modify |
| `crates/cli/Cargo.toml` | deps | `p256` (`ecdsa`, `pkcs8`), `sha2`, `getrandom`, `serde_json` as normal dependency (already in `[workspace.dependencies]`) | Modify (one line each, alphabetical) |
| `crates/cli/tests/` | `serve.rs`, `serve_agent.rs`, `support/surfaces/gui.rs` | new test files `serve_presence.rs`, `serve_go.rs`; idle thread set gains the refresh thread | New and extend |
| `docs/decisions/ST-36-presence.md` | does not exist | the why (poll vs notification, consume-on-verify, 30 s, no base64 crate) | New |
| `crates/agents/**` | lane A | **not touched**; needs `agents.gesture.show` (Q1) from lane A | Dependency |

### Targeted tree

```
crates/core/src/presence.rs            PresenceWindow, Authenticator codec, W limits        (new)
crates/cli/src/serve/
  gate.rs   presence.rs   presence_api.rs   webauthn.rs   lock.rs                         (new)
  refresh.rs  routes.rs  mod.rs  expose.rs  log.rs                                          (edit)
crates/web/src/
  stack.rs  card.rs  presence.rs  refusal.rs                                                (new, pure)
  lib.rs  browser.rs  main.rs                                                               (edit)
```

## Existing patterns, to respect

| Pattern | Where | Respect | Notes |
|---|---|---|---|
| Pure rules + thin shell | ST-35 `expose.rs`/`routes.rs`; ST-33 `crates/agents` | Yes | window, verification, gate decisions and the view model are pure; sockets, threads, FFI are the shell |
| One dispatch for every surface (`call::call`) | `serve/routes.rs` | Yes | the pilot route ends in the same `call` with `Author::UiUser`; no second code path to the action |
| Store opened per call, never held | ST-35 | Yes | the window is **not** stored; only authenticators and `W` live in the store |
| Injection of ports as function pointers or trait objects at the boundary | `CallFn`, `Forge`, `Repo` | Yes | clock, lock reader and `Forge` are injected into `Ctx`; tests pass simulators |
| Refusal log with rule ids, rate cap | `serve/log.rs` | Yes | new ids, same caps |
| Parked requests, no timer | ST-35 | Yes | the only new timers: refresh loop (30 s) and the lock watcher (2 s, only while open) |
| Error ids stable, add-only | ST-33, ST-44 | Yes | new ids of RG-ST36-2.3 listed in `CONTRIBUTING.md` |
| New format = new file in core + one `mod` line | A-5, plan § Collisions | Yes | `core/presence.rs` |

## Interfaces

### New

```
core/presence.rs
  PresenceWindow { opened_at, minutes, closed }          // pure value
    open(proof_ok, now, minutes) -> PresenceWindow
    is_open(&self, now, lock: Lock) -> bool               // also returns the close reason
    observe(&mut self, lock: Lock)                        // latches `closed` on Locked/Unreadable
    remaining(&self, now) -> u64
  Lock { Locked, Unlocked, Unreadable }
  Authenticator { credential_id, spki, alg, label, created_at }   // codec to/from record fields
  const W_DEFAULT = 15, W_MIN = 1, W_MAX = 480
  fn minutes_from_setting(Option<&str>) -> u64            // invalid reads as default

serve/webauthn.rs  (pure functions, no I/O)
  b64url_encode / b64url_decode                           // hand written, RFC 4648 vectors (S6)
  verify_assertion(client_data_json, auth_data, signature, challenge, origin, key) -> Result<(), ProofError>
  verify_registration(client_data_json, auth_data, spki, challenge, origin) -> Result<Authenticator, ProofError>
  ChallengeStore { make(purpose, now), take(id, purpose, now) }   // cap 8, ttl 120 s, consumed on take

serve/presence.rs  (shell)
  Presence { window: Mutex<PresenceWindow>, challenges: Mutex<ChallengeStore>, lock: fn() -> Lock }
  open / close / state / ensure_open(now) ; spawns the watcher thread on open

serve/gate.rs
  fn pilot(ctx, req, action, body) -> Reply               // RG-ST36-4.1 in order, then call::call
  GateInput { id?, seen { fingerprint, kind, locator, version }, confirm?, proof?, input }
```

### Existing, extended or used

- `Ctx` (`routes.rs`) gains `presence: Arc<Presence>`, `forge: &dyn Forge` (ST-34 adapter), `clock`. Frozen core contract untouched.
- `routes::api` seam `presence_required`: kept for the generic route (parity), message changed.
- `arbitre_sources::refresh` (ST-34): called by `serve/refresh.rs` only.
- `arbitre.settings.set` and `agents.settings.set`: called through the pilot route, never reimplemented.
- `agents.gesture.show` (lane A, Q1): the one read the card and the gate use.

## Wire shapes (JSON, `serde_json::Value`, no derive)

| Route | Body in | Body out |
|---|---|---|
| `GET /api/presence` | none | `{open, remaining_s, expires_at, reason_closed, minutes, authenticators:[{id,label,created_at}]}` |
| `POST /api/presence/challenge` | `{purpose:"open"\|"enrol"\|"go", id?, fingerprint?}` | `{challenge_id, challenge (b64url), allow:[credential ids], rp_id:"localhost", timeout_ms}` |
| `POST /api/presence/open` | `{challenge_id, credential_id, client_data_json, authenticator_data, signature}` (b64url) | state as `GET` |
| `POST /api/presence/enrol` | `{challenge_id, label?, credential_id, client_data_json, authenticator_data, spki, alg}` | state |
| `POST /api/presence/remove`, `/close` | `{id}` / none | state |
| `POST /api/pilot/<action>` | `{input:{…}, seen:{fingerprint?, kind?, locator?, version?}, confirm:{target}?, proof:{challenge_id, credential_id, client_data_json, authenticator_data, signature}?}` | the standard result document of the action, or the standard refusal document |

The generic result document is reused so the page's refusal handling is the one it already has.

## Browser side

- Pure view model in `crates/web` (`stack`, `card`, `refusal`, `presence`) returns plain structs; unit-tested natively like ST-35's `screen()`.
- `browser.rs` (wasm only, Gen zone): fetches, draws with Leptos, one `<dialog>` for production and send-back, calls `navigator.credentials.create/get` through `web-sys`, base64url on the page uses the same 10 lines as the server (a copy: three copies would call for a shared helper, two do not; `ponytail:` move to `arbitre-core` if a third appears).
- Timers on the page: one 1 s tick **only while** a window is open, and a 5 s `GET /api/presence` while open; none otherwise.

## DDD classification and rigour

| Component | Zone | Rigour |
|---|---|---|
| `core/presence.rs` (window machine, codec) | Core (security) | **Full**: vectors, boundary times, clock backwards |
| `serve/webauthn.rs` (verification, challenges) | Supporting (security), Full despite the zone | **Full**: one failing test per altered field; vectors from S6 and an independent generator |
| `serve/gate.rs` (ordered checks) | Core (security) | **Full**: order, first failure wins, nothing written on refusal |
| `serve/presence.rs` (shell) | Supporting | Std: simulated clock and lock; threads checked by the idle test |
| `serve/lock.rs` | Generic | Gen: FFI, exercised by Quentin's real run; the `Unreadable` fallback tested |
| `serve/presence_api.rs`, `routes.rs`, `mod.rs`, `refresh.rs`, `expose.rs`, `log.rs` | Supporting | Std (`expose`, `log`, `presence_api`), Gen (the rest) |
| `crates/web` view modules | Supporting | Std |
| `crates/web/src/browser.rs`, `main.rs` | Generic | Gen |

Mutation is suspended this sprint; the zones are still declared for the catch-up session (`zones.toml`).

## Dependencies

### Internal

| Dependency | Type | Coupling |
|---|---|---|
| ST-35 `serve/` | in place | extended; one owner (lane U) until ST-36 ends |
| ST-34 `arbitre_sources::refresh`, `Forge` adapter, source ages | **unmerged** | called through injected ports; tests use `sim` forge and a simulated `refresh` fn, so ST-36 can be built before ST-34 merges, merged after it |
| ST-44 actions and list columns | **unmerged** | called by name through the catalogue; tests register a fake module with the same names until the merge, then the real ones |
| `agents.gesture.show` | **absent** | Q1; fake module in tests; contract written in specs D-9 |
| ST-06 `plan.now` and stack list | merged | read by the page |

### External

| Dependency | Risk |
|---|---|
| Browser WebAuthn on `localhost` | proven by S6; reading `getPublicKey()` is browser-dependent: Quentin's real run covers both |
| macOS CoreGraphics lock key | `CGSSessionScreenIsLocked` is undocumented but stable; any failure reads `Unreadable` and closes the window |
| `p256`, `sha2`, `getrandom`, `serde_json`, `libc` | already declared at the root; `base64ct` of A-7 is **not used**: hand-written base64url (S6) avoids a root amendment |

## Constraints and limits

- **Frozen contract**: no change to `ActionDescriptor`, `Context`, `ModuleStore`, `Item*`, `Catalog`; `presence.rs` is a new core file with a `mod` line.
- **Idle**: no wake-up at rest except the refresh loop (30 s). The lock watcher exists only while a window is open. The ST-35 thread-set test is updated by name; `70-st35-serve-idle.sh` (CI-35, frozen for this lane) is not edited: a 30 s timer is under its 2-switches-per-second threshold, to be confirmed by the first CI run.
- **Locks**: the window mutex is never held across a `Forge::read`, a store call or a `call::call`.
- **wasm32**: `core/presence.rs` is `no_std` and builds for wasm32 (CI); WebAuthn verification stays native.
- **Memory only**: the window and challenges never touch the store (RG-27.1).
- **Logs**: no proof or key bytes ever reach `log.rs`.
- **Size**: `routes.rs` stays below its present size plus about 30 lines; new code goes to the new files.

## Anti-patterns and debt met

| Item | Location | Impact | Recommendation |
|---|---|---|---|
| Stray backup file | `crates/core/src/ports.rs.bak` | none on ST-36 | boy-scout: delete in the first ST-36 PR (one file, lane F tolerates a deletion) |
| `routes.rs` mixes exposure, routing and static files at 474 lines | `serve/routes.rs` | adding routes there would pass ~600 | new routes live in `gate.rs` and `presence_api.rs`; `routes.rs` only dispatches |
| The card needs facts no read action exposes | `agents.gesture.list` | blocks ST-36 | Q1 |
| `Cargo.toml` of the CLI lists tests one by one | `crates/cli/Cargo.toml` | two new `[[test]]` entries | add them, same format |

## Bounded-context contacts (contract tests)

- ST-36 ⇄ ST-44: the five action names and their refusal ids; contract test by registering the real module and calling each through the pilot route.
- ST-36 ⇄ ST-34: `Forge::read` result type and the `refresh` signature; contract test with the simulator of `arbitre-core`.
- ST-36 ⇄ ST-37: `executing` and `last_outcome` appear on the card only when `show` returns them; no write.
