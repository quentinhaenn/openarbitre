# Architecture: ST-10, Google calendar read

Specs: `02_specs.md`. Climbed the ladder for each choice (needed? in the repo? stdlib? installed dependency? one line?); the rejected rungs are in `arbitrations.md`.

## Files

| File | Role | Zone |
|---|---|---|
| `crates/calendar/Cargo.toml`, `src/lib.rs` | crate `arbitre-calendar` (already named in `.arbitre/invariants.toml`; core never imports it). No dependency on `arbitre-plan` | Std |
| `src/events.rs` | pure: `events.list` JSON to `CalEvent` (RG-ST10-1) | Full |
| `src/oauth.rs` | pure: PKCE, authorization URL, token request and response parse, id_token email; loopback `listen` (tiny_http) | Full |
| `src/credential.rs` | `Credential`, `Store` over the keychain (macOS) or 0600 file; deadline wrapper; redacted `Debug` | Full |
| `src/http.rs` | `Transport`: `curl` run with a fixed argv, config on stdin, deadline; returns `(status, body)` | Gen |
| `src/google.rs` | `Google { transport, credentials, account, zone }`: `events`, token cache and refresh, error mapping (RG-ST10-2, 3) | Std |
| `crates/calendar/tests/fixtures/*.json` | recorded responses (synthetic) and token responses | n/a |
| `crates/cli/src/wiring/calendar.rs` | `impl arbitre_plan::Agenda for GoogleAgenda`: maps `CalEvent` and errors to the port types; builds the agenda from the first stored account | Gen |
| `crates/cli/src/calendar_cmd.rs`, `main.rs` | `arbitre calendar connect|status|disconnect` before the catalogue (as `background-task`) | Gen |
| `crates/cli/src/modules.rs` | `Plan::with_agenda(...)` when an account is stored, else `Plan::default()` | Gen |
| `crates/cli/tests/conformance.rs` | two `ALLOWED` rows | Gen |
| `crates/cli/tests/calendar.rs` | binary tests with a fake `curl` and the observer | Gen |
| `docs/google-calendar-setup.md`, `docs/decisions/ST-10-google-calendar.md` | the gesture; the decision record (why curl, why events.readonly, why the id_token) | doc |

## Flow of a read
`Plan` calls `Agenda::events(from,to)` → wiring → `Google::events`: (1) account's credential from `Store` (deadline 10 s) → (2) access token from cache or `POST /token` with the refresh token → (3) `GET …/events?singleEvents=true…` pages → (4) `events::map` → `Vec<CalEvent>` → wiring converts to `Event`. Every step failure maps by the RG-ST10-3 table.

## Choices

1. **The crate does not import `arbitre-plan`.** The port lives in `arbitre-plan` (ST-09); "modules depend on the foundation only" (`CONTRIBUTING.md`). `CalEvent` repeats the seven fields of `Event` and the wiring converts: one 20-line `From`. Alternative (A-6): import the port from `arbitre-plan` (fewer lines, a module-to-module edge).
2. **HTTP: the `curl` executable, not a Rust client.** `reqwest` + rustls (the ST-01 table's adopted choice) pulls tokio, hyper and a TLS stack (ring or aws-lc) into a tree of 144 crates that has no HTTP client, no TLS and no async runtime today (`Cargo.lock` has none of `tokio`, `reqwest`, `rustls`, `ureq`, `hyper`, `ring`). `ureq` + rustls still adds the TLS stack. The repo already shells out to `gh` (`arbitre_sources::forge::Gh`, fixed argv, deadline) and `launchctl`; curl ships with macOS and most Linux systems and honors the proxy variables the observer relies on. Hardening is part of the choice (RG-ST10-6): absolute `/usr/bin/curl` on macOS, `-q` first, `--proto =https`, no redirects, scrubbed environment, stderr never surfaced. Cost: a runtime dependency on `curl` (`Unreachable` with a clear message when absent); a Windows or minimal-container user must install it. Upgrade path: replace `http.rs` only (one function). No foundation amendment. (A-3)
3. **Secrets on curl's stdin, never argv** (`--config -`): the process list is world-readable. Escaping is one small function with a refusal on control characters; case 48 tries injection.
4. **Keychain: `keyring` 4.2.0** with default features off for macOS (**to settle at the amendment**: in 4.x the crate is a facade, features `v1`/`cli`, over `keyring-core` and separate store crates such as `apple-native-keyring-store`, features `keychain`/`protected`; there is no "macOS native feature" of `keyring` itself, and the amendment lists every crate the chosen features pull), and its Secret Service backend left off for now (Linux uses the 0600 file, S8's fallback). It is the crate the ST-01 table and S8 name for the portable path, and needs a foundation amendment (declared with its version by this story). Open point **measured in T-2, not assumed**: does a `keyring`-created item carry an ACL bound to the creating `arbitre` binary (Apple's default for an item created without an explicit access object) as S8's probe item did? Test: write with the built binary, read from a byte-identical copy (must pass) and from `security find-generic-password -w` (must raise the dialog; run with a 15 s timeout as in S8 Q1). If the item is not bound, fall back to `security-framework` with `SecAccess` (a second amendment, noted then). (A-7)
5. **Credential = one item holding `{client_id, client_secret?, refresh_token}`.** S8 said "refresh token only"; the client id and secret are needed to refresh, belong to the account (BL-2: two accounts may use two clients) and a desktop client's secret is not confidential per Google. One item avoids a second lookup and a second dialog.
6. **Account id from the `id_token`** (`openid email` added to the scope): no `calendars.get` call, which would need `calendar.readonly` and widen the scope. The scope set is `openid email calendar.events.readonly` (A-2).
7. **Loopback listener with `tiny_http`** (already in the tree, ST-35), bound to `127.0.0.1`, random port, one request ends it. Browser launch: `open` (macOS) or `xdg-open` through `std::process::Command`, fixed argv, the URL also printed.
8. **PKCE and base64url by hand** (sha2 and getrandom are in the tree; unpadded base64url encode and decode of a JWT payload is about 25 lines). No `base64` crate.
9. **JSON with `serde_json::Value`** (in the tree), not derive structs: the mapping reads a dozen keys and must reject unknowns precisely (RG-ST10-1 refusals).
10. **Time: `jiff`** (in the tree) for RFC 3339 parse and civil-date to zone conversion; `jiff` with `tz-system` is already enabled in the CLI. The calendar crate takes the zone as a parameter, not `now()`.
11. **Not a catalogue action**: consenting is a human gesture with a browser; exposing it to MCP or an agent session would let a session start a consent flow or read status. The read itself is already reachable only through `plan.*` actions.
12. **Lazy credentials, accounts in an index file**: building the agenda reads a plain index of account ids (`$XDG_CONFIG_HOME/openarbitre/calendar-accounts`, no secret) and reads the secret on the first `events` call, so `arbitre items list` never touches the keychain. The index replaces keychain enumeration, which `keyring` does not offer.
13. **Budget**: one `events` call is capped at 40 s in total (below ST-11's 60 s watchdog) and blocks its thread meanwhile; on `arbitre serve` that stalls the loop for at most that long (`ponytail:` a worker thread if it is ever felt).

## Dependencies

| Crate | Where | State |
|---|---|---|
| `serde_json`, `jiff`, `sha2`, `getrandom`, `tiny_http` | `arbitre-calendar` | already in the workspace |
| `keyring` 4.2.0 (default features off, macOS native) | `arbitre-calendar`, `cfg(target_os = "macos")` | **new: foundation amendment** (named in `docs/decisions/ST-01-dependencies.md`, never declared) |
| `curl` executable | runtime, not a crate | no amendment; documented |

## Frozen contract
Nothing frozen changes: no new record layout (no store write), no `ActionDescriptor`, no core type. `ALLOWED` rows are the sanctioned change (CONTRIBUTING). `Network::Calendar` exists.

## Known ceilings (named in `ponytail:` comments)
2 500 events per read; one access-token refresh per process (a CLI call refreshes each time: about 300 ms, Google quota 600 requests per user per minute is far away); id_token not signature-verified; first account only; Linux file store readable by the user's other processes.

## Sources (checked 2026-12-07)
- Desktop OAuth: <https://developers.google.com/identity/protocols/oauth2/native-app> (loopback `http://127.0.0.1:port`, PKCE S256 recommended, endpoints `https://accounts.google.com/o/oauth2/v2/auth` and `https://oauth2.googleapis.com/token`, "Desktop apps are public clients and cannot keep secrets confidential", client secret optional in the exchange, OOB removed, incremental authorization not supported for installed apps, `id_token` only with identity scopes).
- Refresh-token expiry: <https://developers.google.com/identity/protocols/oauth2> (7 days for External + Testing; 6 months unused; password change with Gmail scopes; 100 tokens per account and client).
- Scopes: <https://developers.google.com/workspace/calendar/api/auth> (`calendar.events.readonly` "view events on all your calendars"; `calendar.events` view and edit).
- `events.list`: <https://developers.google.com/workspace/calendar/api/v3/reference/events/list> (`singleEvents`, `timeMin` exclusive lower bound for end, `timeMax` exclusive upper bound for start, `maxResults` ≤ 2500, `eventTypes`, `nextPageToken`).
- Console: <https://developers.google.com/workspace/guides/create-project>, `/enable-apis`, `/configure-oauth-consent`, `/create-credentials`.
- Quota: <https://developers.google.com/workspace/calendar/api/guides/quota> (600 per minute per user per project).
- **Not fetched**: the Events *resource* page (field names `transparency`, `attendees[].self`, `responseStatus`, `eventType`, `extendedProperties.private`, `originalStartTime`) is used from the API's documented shape; T-1 checks the synthetic fixtures against the resource reference and, with the pilot's one real run (`calendar status` counts), against a real calendar. The per-scope sensitive/restricted classification is also unread.
