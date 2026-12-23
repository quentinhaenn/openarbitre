# Decision ST-01: shared dependencies

- Date: 2026-11-03 · Story: ST-01 · Sources: `.ctdd/stories/ST-01/03_archi.md` (Shared dependencies, arbitration P-1; French), amendment A-5 of `.ctdd/stories/ST-01/04_plan.md`, PL-6 of the framework.
- Status: adopted.

## Rule

A shared dependency is declared once, in `[workspace.dependencies]` of the root `Cargo.toml`, by the story whose component first uses it (amendment of 2026-11-05, below). Each component inherits it with `x = { workspace = true }` and adds its own features (they are additive). The workspace fixes the version and turns default features off, unless stated otherwise.

**Adding, removing or changing a shared dependency is a foundation amendment**, outside any story. The same goes for a tool version bump (`scripts/tools.env`, `rust-toolchain.toml`).

## Choices by topic

| Topic | Choice | Version | Workspace declaration | Reason | Rejected option |
|---|---|---|---|---|---|
| Async runtime | `tokio` | 1.54.1 | `default-features = false` | De facto standard; required by rmcp (AI agent) | async-std (discontinued), smol (rmcp requires tokio) |
| Outgoing network calls | `reqwest` + rustls | 0.13.5 | `default-features = false, features = ["rustls"]` | Full HTTP client, TLS without OpenSSL (PL-6). In the browser, `fetch` behind the `Transport` port | ureq (blocking), bare hyper (too low-level), native-tls / OpenSSL (excluded by PL-6, checked by `graph.py`) |
| System keychain | `keyring`, `0600` file fallback | 4.2.0 | `default-features = false` | One access path to the macOS, Windows and Linux keychains | direct secret-service (Linux only) |
| Serialization | `serde` (`derive`) + `serde_json` | 1.0.229 / 1.0.154 | `serde`: `default-features = false, features = ["derive"]`; `serde_json`: default features (`std`) | De facto standard | — |
| Property testing | `proptest` | 1.12.0 | default features (`std`: failure persistence, `RngSeed`); in `[dev-dependencies]` only | Fine-grained shrinking of counter-examples, replayable failures | quickcheck (coarser shrinking, no persistence) |
| Mutation testing | `cargo-mutants` | 27.1.0 | **outside `Cargo.toml`**: tool, pinned in `scripts/tools.env` | Only maintained tool, `--in-diff` mode | mutagen (abandoned) |
| Dates and time zones (addition) | `jiff` | 0.2.39 | `default-features = false` | See "Additions" | chrono + chrono-tz |
| Local HTTP server (A-7, S6) | `tiny_http` | 0.12.0 | `default-features = false` | `arbitre serve` (ST-35): small blocking server, no async runtime needed; idle 0 % CPU, 8.5 MiB (spike S6) | hyper/axum (async runtime), tokio |
| WebAuthn signature check (A-7, S6) | `p256` | 0.14.0 | `default-features = false`; the crate adds `ecdsa`, `pkcs8` | ES256 verification of the assertion and SPKI key parsing | `webauthn-rs` (heavy, OpenSSL) |
| Hash (A-7, S6) | `sha2` | 0.11.3 | `default-features = false` | `rpIdHash`, `clientDataJSON` digest | — |
| Screen-lock FFI (A-7, S6) | `libc` | 0.2.191 | default | `kqueue`/FFI of `serve`; already in the lock through other crates | — |
| Randomness (addition) | `getrandom` | 0.4.3 | `default-features = false` | See "Additions" | rand |
| Browser UI (ST-35 T-8) | *removed by ST-46* | — | — | The Leptos PWA was replaced by a React interface built outside Cargo (`crates/web/ui`, decision ST-45); its `leptos` and wasm-bindgen declarations are gone | — |

**Declared only when used (amendment of 2026-11-05).** `tokio`, `reqwest`, `keyring` and `serde` were declared ahead of use and no crate used them; they were removed from the root `Cargo.toml`. The table above stays the reference: the story that first consumes one declares it with the version and declaration given here (bumping the version is then part of that story's amendment). `serde_json` stays (core and CLI tests); it also becomes a normal dependency of `arbitre` with ST-07 (`arbitre mcp`, hand-written JSON-RPC loop: no `rmcp`, no `tokio`).

**ST-112 amendment (`cache` feature of `arbitre-codegraph`, optional).** `sha1` 0.10.6 (blob sha, `git hash-object` compatible) and a second user of `rusqlite` 0.41.1 (bundled) are declared in `crates/codegraph/Cargo.toml`, optional, behind `cache` only, so `arbitre-diff` does not pull them in. `serde_json` (workspace) becomes optional there too, for the cache row encoding. Checked by `cargo tree -p arbitre-diff | grep -c rusqlite` = 0.

Removed in ST-01: `chrono` (no longer used) and `rusqlite`, which returns in ST-02 in `arbitre-sqlite` alone, as a local dependency. Still local: `clap` (CLI only) and the wasm-bindgen crates (`arbitre-web` only).

**A-7 (ST-A1 PR 2).** Spike S6 (5) confirmed `tiny_http`, `p256`, `sha2`, `serde_json`, `getrandom`, `libc` as the whole dependency set of `serve` (57 unique crates, 6 direct, no async runtime); `serde_json` becomes a normal dependency of `arbitre` with ST-35, `getrandom` is already declared. `base64url` is ten lines written by hand. `leptos`, `rmcp`, `tokio`, `base64ct` and the `web-sys` family are not declared here: they wait for the story that first uses them (rule of 2026-11-05). `leptos` and the wasm-bindgen family were declared by ST-35 T-8 (row above; foundation amendment, `wasm-bindgen-futures` added to the four listed in the plan because `fetch` needs it).

**Amendment ST-10 PR 2 (granted by Quentin, 2026-12-07): `keyring` 4.2.0.** Declared in the root `Cargo.toml` as `keyring = { version = "4.2.0", default-features = false }`; `arbitre-calendar` enables `features = ["v1"]` under `[target.'cfg(target_os = "macos")'.dependencies]` only (the facade refuses to compile without `v1` or `cli`, see "Points of attention"). It holds the calendar refresh token in the macOS login keychain (`crates/calendar/src/credential.rs`, ST-10 `03_archi.md` choice 4); other systems keep the 0600 file store. Checked on crates.io on 2026-12-07 before adding it: crate `keyring`, 4.2.0 published 2026-08-29, not yanked, `MIT OR Apache-2.0`, owners `hwchen` and `brotskydotcom`, repository `open-source-cooperative/keyring-rs`, default feature `v1` (= `apple-native-keyring-store/keychain`, `windows-native-keyring-store`, `zbus-secret-service-keyring-store`, each target-gated). What a macOS build compiles for it (`cargo tree -p arbitre-calendar -e normal`): `keyring`, `keyring-core` 1.1.0, `apple-native-keyring-store` 1.0.3, `security-framework` 3.7.0, `security-framework-sys`, `core-foundation`, `core-foundation-sys` (7 crates). `Cargo.lock` is platform-independent: it grows from 146 to 225 packages, because it also lists the Windows and Secret Service crates that `v1` names (among them `zbus` and `windows-sys`), never built on macOS. `getrandom`, `sha2` and `tiny_http` were already shared; `arbitre-calendar` now inherits them.

**Amendment 2026-12-07 (ST-51, granted by the pilot)**: the interface gains `@xterm/xterm` 6.0.0 (npm, MIT, exact pin, core package only: no add-on), imported by `crates/web/ui/src/screens/TerminalDock.tsx` only. It draws the output of a real shell (cursor moves, colours, full-screen programs), which plain text cannot show. No Rust dependency is added (`libc` and `getrandom` are already there). Why and the alternatives: `docs/decisions/ST-51-terminals.md`.

## Additions to PL-6 (arbitration P-1)

- **`jiff`** will serve `Clock::timezone` (core, ST-04), planning and the calendar. A single crate for dates and time zones, working on wasm32 without `now()` (spike S1-A). chrono + chrono-tz would need two crates, and a time-zone database twice as heavy raw.
- **`getrandom`** will serve the device identifier (ST-02) and the envelope nonces (ST-18). `rand` is unnecessary for drawing raw bytes. The wasm backend is enabled by the web crate.
- Each will serve at least two components: declaring them now avoids two foundation amendments.

## Points of attention

- **`keyring` 4.2.0 does not compile without a feature**: `default-features = false` alone triggers `compile_error!` ("At least one of the features 'v1' or 'cli' must be enabled"). The crate using it adds `features = ["v1"]` (found by the one-off check of T-1).
- **TLS**: `reqwest` 0.13 with `rustls` pulls in `aws-lc-rs`, which compiles C. No effect on wasm (`reqwest` is forbidden in the browser list), acceptable natively.
- **`aws-lc-rs` → `ring` reversibility**: no data or format depends on the TLS provider. Switching is one workspace feature, plus a `rustls::crypto::CryptoProvider::install_default()` at native binary startup. **Pitfall**: if two rustls providers are compiled in, an explicit `install_default()` becomes mandatory, otherwise rustls panics on the first call.
- **Saturated counter received from a peer (Q-4)**: a corrupted or hostile peer sending `(future l, c = u32::MAX)` stops the device from writing (`ClockExhausted`) until its time passes that `l`. Accepted: beyond `σ`, the stamp is reported by `leads`.
- `Cargo.lock` is authoritative only for dependencies inherited by a component (A-5).
