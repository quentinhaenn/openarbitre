# Devil's advocate review: ST-10, Google calendar read

Applied by the cycle itself, adversarially, with the `devil-advocate` skill's axes (completeness, coherence, edge cases, error cases, security, cost): the skill returns instructions only. Inputs: `01_story.md`, `02_specs.md`, `03_archi.md`, `04_plan.md`, `arbitrations.md`, ST-09 specs, ST-11 plan and DA, `.ctdd/spikes/S8.md`, Google pages cited in `03_archi.md`. An independent read is recommended before PR 1 (the author of the findings is the author of the design).

## Iteration 1

### Verdict
PASSES WITH RESERVATIONS. The shape holds: a pure mapping, a one-function transport, credentials behind a redacted type, the consent flow outside the catalogue. Two findings contradicted other stories or the design's own promise and are fixed in v2; one needs Quentin (A-7).

### Findings

#### [BLOCKING] F-1: a read could outlive ST-11's watchdog
- **Axis**: Coherence. **Source**: ST-11 RG-ST11-5 (60 s run deadline, watchdog), RG-ST10-2 (v1: ten pages, 15 s each), keychain deadline 10 s.
- **Description**: keychain (10) + refresh (15) + ten pages (150) is 175 s. The job's watchdog would kill the run at 60 s, depositing a "timed out" signal for what is really a slow Google.
- **Resolution (v2)**: a 40 s total budget per `events` call, each curl clamped to what is left; `Unreachable` past it (RG-ST10-2, case 24b).

#### [MAJOR] F-2: account listing relied on keychain enumeration
- **Axis**: Completeness. **Source**: `03_archi.md` choice 12 (v1), `keyring` API (get, set, delete of one entry; no attribute search).
- **Description**: "list accounts by attributes" is not available through the chosen crate; reading the keychain at every `arbitre` command would also expose every command to the S8 dialog.
- **Resolution (v2)**: a plain index file of account ids (no secret), written by `connect` and `disconnect` (RG-ST10-4, case 29). Costs one file; the index can lie, which is handled (`CredentialsUnavailable`).

#### [MAJOR] F-3: the secrets could ride on the process list
- **Axis**: Security. **Source**: curl invocation (RG-ST10-6).
- **Description**: `curl -H "Authorization: Bearer …"` or `-d refresh_token=…` is visible in `ps` to every local user.
- **Resolution**: config on stdin (`--config -`) from the start; the fake `curl` of the tests records argv and stdin separately and asserts the literals are only in stdin (case 47). Config-injection by a value containing a newline or quote is a case of its own (48).

#### [MAJOR] F-4: a parse error could echo a token
- **Axis**: Security. **Source**: RG-ST10-5, `serde_json` error messages.
- **Description**: reporting "bad token response: <body>" would put the access token in a log or a signal (ST-11 shows signals to the pilot and stores them).
- **Resolution (v2)**: field names only, never the body (RG-ST10-7); literal-marker tests cover the connect and read paths (property P-2).

#### [MAJOR] F-5: `arbitre` as a secret oracle for a session
- **Axis**: Security. **Source**: S8 Q7 point 1.
- **Description**: any `get`-like command or MCP tool defeats the keychain ACL: a session running as the pilot can run `arbitre`.
- **Resolution**: consent, status and disconnect are CLI-only, outside the catalogue (no MCP tool, no serve action); `status` prints counts, never titles or secrets; case 51 asserts the catalogue has no calendar action. **Residual**: a session with Bash can still run `arbitre calendar disconnect` (destructive of the credential, not of calendar data) or `connect` (needs a human at the browser). Accepted; same threat model as S7/S8 (semi-trusted agents).

#### [MAJOR] F-6: "own" cannot be tested end to end before ST-15b
- **Axis**: Completeness. **Source**: AC-1.4, cases 16 and 17.
- **Description**: the marker is only ever written by ST-15b; here it is read from a fixture. If ST-15b chooses another key, `own` is silently always false and the tool counts its own blocks as meetings (double counting of its own time).
- **Resolution**: the key `openarbitre.block` is a constant exported by `arbitre-calendar` and named in ST-15b's sheet by this story; ST-15b's tests must read back through this mapping (note added to the PR 3 body and to the decision record, T-7).

#### [MAJOR] F-7: real calendar kinds not in the fixtures
- **Axis**: Edge cases. **Source**: A-4, the unfetched Events resource page.
- **Description**: synthetic fixtures encode the author's reading of the reference. A real calendar has kinds nobody listed (`fromGmail` flights, `birthday`, events whose organizer is the pilot with an empty `attendees`, all-day events with `transparency` absent).
- **Resolution**: T-8 compares `calendar status` counts per kind and per transparency on the pilot's real calendar; each kind seen and not covered becomes a synthetic fixture before PR 3 merges. Verified in ST-09: an all-day busy event zeroes the day (absence), so an unexpectedly opaque all-day event in the real data matters: this is exactly what the comparison looks for.

#### [MINOR] F-8: `fields=` is not in the fetched parameter table
- **Resolution**: kept, with the drop-it fallback in T-8 (plan Risks).

#### [MINOR] F-9: blocking read on `arbitre serve`
- **Description**: `Agenda::events` is a blocking subprocess wrapped in a future; on the server it stalls the loop up to 40 s.
- **Resolution**: accepted, named as a `ponytail:` ceiling (archi choice 13). The interface already refreshes at 30 s; a worker thread is the upgrade if it is felt.

#### [MINOR] F-10: a rebuilt, unsigned `arbitre` loses its keychain access
- **Description**: S8 gesture 1: the item's ACL names the code identity; every `cargo build` changes it. The job then hits a dialog nobody sees.
- **Resolution**: the 10 s credential deadline turns it into `CredentialsUnavailable` and ST-11's signal; T-9 observes it on purpose after a rebuild and records the pilot's gesture. Signing is ST-35 packaging, not this story.

#### [MINOR] F-11: Internal user type and the 7-day token
- **Description**: Google's page words the rule for External apps only.
- **Resolution**: A-2 risk note and the setup guide; T-8 checks which user type the Workspace allowed and whether a token survives a week (the pilot reports; if it dies, the guide says why).

#### [MINOR] F-12: the first account silently wins
- **Resolution**: `status` prints "used: <id>" (RG-ST10-7). Case 55 fixes which one.

## Checks that found nothing
- Frozen contract: no record layout, no descriptor, no core type touched (archi). Network kind `calendar` exists; the two `ALLOWED` rows are the sanctioned change.
- Import boundary: `arbitre-calendar` has no edge to `arbitre-plan` (A-6) and `core-stays-alone` already names it.
- Window semantics: `timeMin` (end exclusive lower bound) and `timeMax` (start exclusive upper bound) match the port's `[from, to)` overlap; the request test (22) pins the exact strings.
- PKCE: S256 and 43-128 character verifier per the native-app page; the RFC 7636 vector is case 36.
- OOB flow: removed by Google; loopback is the supported desktop path. Nothing depends on OOB.
- Scope widening for ST-15b: a second consent is documented (no incremental authorization for desktop apps).

## Open for the independent read
Whether `keyring` binds items to the creating binary (A-7, measured in T-6); whether the Desktop client works without a `client_secret` (the page says optional; the guide and `--secret-stdin` cover both).

---

# Independent read (second pass)

Reader: independent agent, adversarial on security, 2026-12-07. Read: all of `.ctdd/stories/ST-10/`, `docs/google-calendar-setup.md`, S8, ST-01 dependencies, ST-11 specs, `crates/plan/src/agenda.rs`, `Cargo.lock` (no `tokio`, `reqwest`, `rustls`, `ureq`, `hyper`, `ring`; `tiny_http`, `jiff`, `sha2`, `getrandom` present). Pages fetched: Google native-app OAuth <https://developers.google.com/identity/protocols/oauth2/native-app> ("Always use PKCE", `state` recommended, secret optional, "Desktop apps are public clients", refresh tokens "always returned for installed applications"); Google OpenID Connect <https://developers.google.com/identity/openid-connect/openid-connect> (step 5, direct-channel exemption from signature validation); curl manpage <https://curl.se/docs/manpage.html> (`-q` only as first parameter; config escapes; `-K -` reads stdin); `keyring` <https://docs.rs/keyring/4.2.0/keyring/> and `apple-native-keyring-store` <https://docs.rs/apple-native-keyring-store/latest/apple_native_keyring_store/> (nothing about ACLs). Not verified by running: any keychain behaviour, curl's config-error echo, ureq's proxy handling.

Verdict: PASSES WITH RESERVATIONS. Findings I was confident about are applied to specs, plan and archi; choices are in `arbitrations.md` (A-3, A-5, A-7 annotated).

## Blocking
- **I-1 PR 1 could not pass its own cases.** Cases 45, 46, 55 run through the binary and need the agenda built from the stored account, but `modules.rs` was in T-6 (PR 2). Applied: moved to T-3; PR 1 reads index and 0600 file store (selected by a `test-actions` variable on every OS).
- **I-2 curl hardening missing**: no `-q` (a `~/.curlrc` with `proxy`, `insecure`, `location` or `output` silently changes a request carrying the refresh token), no `--proto =https` or redirect limit, and curl's stderr can echo a config line holding a secret. Applied in RG-ST10-6: first arg `-q`, `--proto =https --proto-redir =https --max-redirs 0 --tlsv1.2`, scrubbed `CURL_*`/`SSL_CERT_*`, stderr discarded and classified by exit code; cases 45b, 45c.
- **I-3 curl resolved from `PATH`**: a same-user `curl` earlier on `PATH` receives every secret on stdin. Applied: absolute `/usr/bin/curl` on macOS; override `ARBITRE_CURL` only under `test-actions` (case 45d). launchd: ST-11's plist sets no `PATH`; launchd's default is `/usr/bin:/bin:/usr/sbin:/sbin`, which holds curl, so the job works. It carries no `HTTPS_PROXY`: a user behind a proxy sees the job fail `Unreachable` (documented limit, minor).

## Major
- **I-4 A-7 names a feature that does not exist.** keyring 4.x is a facade over `keyring-core` and store crates and has no ACL API. Applied: archi and A-7 reworded; T-6 measurement made precise (identical copy passes, `security -w` dialog, other build dialog; `cargo tree` for the real crate list); the file store ruled out as a macOS fallback.
- **I-5 account id unvalidated** though it names the keychain account, an index line and a file (`calendar.google.<id>`): a newline forges an index line, `/` or `..` escapes the directory. Applied: charset and length check, case 37b.
- **I-6 id_token checks too thin.** Google's no-signature exemption assumes a client secret over a direct channel; a Desktop client may have none. Applied: check `aud`, `iss`, `exp`, `email_verified`.
- **I-7 a wrong `state` ended the flow**: a local process or web page probing the port aborts `connect` (denial only; PKCE protects the code). Applied: 400 and keep waiting.
- **I-8 rotated `refresh_token`** in a refresh answer ignored: the stored one would die silently. Applied (case 37c).
- **I-9 A-5 honesty**: not silent today (ST-09 AC-2.2, ST-11 signal), but interactive day views show the full setting with one line of cause. Options in A-5; recommend (a+).

## Minor
- I-10 `disconnect` with Google unreachable: delete locally anyway, say the token was not revoked (applied to T-6).
- I-11 The `test-actions` base-URL override (T-5) must be a `cfg`, not a runtime variable (applied to the plan; enforce at review).
- I-12 YAGNI: the 0600 file store is now a PR 1 test vehicle; ship it as `cfg(not(target_os = "macos"))` only. The index file stays (keyring cannot enumerate). Nothing else to cut.
- I-13 Observer: two hosts are right (`oauth2.googleapis.com` token and revoke, `www.googleapis.com` events; the browser contacts `accounts.google.com`). Tests never reach the network: fake curl plus the observer's proxy env (cut mode refuses real connections even if the fake were missed). `ALLOWED` rows are inert in PR 1: acceptable.
- I-14 Consent, status and disconnect outside the catalogue: confirmed (RG-ST10-7, case 51); residual of F-5 stands.

## Checks that found nothing
Loopback + PKCE S256 + `state` match Google's page; `access_type=offline` is harmless; the 7-day risk on Internal apps is unchanged (T-8 measures); secrets on stdin are absent from `ps` and the environment.
