# Arbitrations for Quentin: ST-10

Defaults below are taken and the work continues; a different answer is cheap to apply before the code starts. The only item that **needs an answer** is A-7 (foundation amendment) and the gesture (A-1).

## A-1: Must the S3-L spike run first?
- **Question**: S3-L needs a real Google account and project.
- **Options**: (a) fold it into the cycle: the code is written against synthetic fixtures, the real checks come in PR 3 after the gesture in `docs/google-calendar-setup.md`. (b) run it first as its own spike, blocking ST-10.
- **Default**: (a). Nothing in the mapping, the transport or the flow needs a real account to be written and tested; the real account validates the fixtures (T-8) and the job (T-9). (b) would idle the story for a gesture of about 15 minutes.
- **Recommendation**: (a). Do the gesture whenever convenient before PR 3.

## A-2: Scopes
- **Question**: read-only now, or ask for write now to avoid a second consent when ST-15b lands?
- **Facts**: Google does not support incremental authorization for installed apps ([native-app page](https://developers.google.com/identity/protocols/oauth2/native-app)); so widening later means a second consent (one click, `connect` again, a new refresh token).
- **Options**: (a) `openid email calendar.events.readonly`. (b) `openid email calendar.events` now. (c) `calendar.readonly` (wider than needed: all calendars, ACLs).
- **Default**: (a). Least privilege: a token with write power would sit in the keychain for several stories before anything uses it, and S8 says a session running as the pilot can reach whatever `arbitre` can. (b) saves one click in a few weeks. (c) is not needed: `events.list` on `primary` accepts `calendar.events.readonly` ([events.list](https://developers.google.com/workspace/calendar/api/v3/reference/events/list)). `openid email` is not a calendar scope; it gives the account id without a `calendars.get` (which would need a calendar-wide scope).
- **Risk to watch**: Internal Workspace apps are only *implied* exempt from the 7-day refresh-token rule (the page words it for External apps). If tokens still die weekly on an Internal app, a bug report to Google or an admin setting is needed; the guide says so.
- **Recommendation**: (a). Reversible: one constant.

## A-3: HTTP client
- **Options**: (a) the `curl` executable behind one `Transport` function (fixed argv, secrets on stdin, deadline). (b) `reqwest` + rustls, the choice written in the ST-01 table (never declared). (c) `ureq` + rustls.
- **Facts**: `Cargo.lock` (144 crates) has no HTTP client, TLS stack or async runtime. (b) adds tokio + hyper + TLS (ring or aws-lc) and a big review surface; (c) adds the TLS stack. The repo already wraps `gh` and `launchctl` as subprocesses; curl honors the proxy variables the network observer needs (so PROP-2 stays observable); curl ships with macOS.
- **Default**: (a). Climbs the ladder: no new dependency, no foundation amendment for HTTP. Cost: a runtime dependency on `curl` (clear `Unreachable` message when missing) and a subprocess per call.
- **Recommendation**: (a), hardened as in RG-ST10-6. Reversible: `http.rs` is the only file that changes if (b) or (c) is chosen later (that would be an amendment then).
- **Trade-off, honest (independent read)**. curl: secrets cross a pipe to a child and rest on four things being right (argv, `-q`, binary path, stderr), each now a test; no TLS code to own, system trust store (works behind a corporate CA), zero new crates; but a process per call (about 300 ms), a runtime dependency (absent on minimal containers and Windows) and a config grammar to escape. `ureq` + rustls (unverified here: confirm features and crate count with `cargo tree` first): secrets never leave the process, no argv/stdin/env/curlrc/stderr surface; costs a foundation amendment, a TLS stack (ring or aws-lc, C compile) in a tree that has none, bundled roots by default (a corporate CA needs `rustls-platform-verifier`), and proxy-variable support to verify against the observer (CONTRIBUTING: a client ignoring the proxy variables escapes it). For a tool holding a Google refresh token (c) is the stronger design and (a) the cheaper one; (a) is acceptable only with the hardening, which the plan now tests.
- **Decision (Quentin, 2026-12-07):** hardened system `curl` kept.

## A-4: How are recorded responses captured without secrets?
- **Options**: (a) synthetic fixtures written from the API reference (example.com addresses), checked against one real run by counts per event kind (`calendar status`, no titles). (b) real responses redacted by hand. (c) a record mode in the tool.
- **Default**: (a). No real titles, attendees or ids ever enter the repo; coverage of kinds is verified by `status` counts on the pilot's real calendar, and any kind seen there and not in the fixtures becomes a new synthetic fixture (T-8). (b) risks leaking a colleague's name in a public repository; (c) is a feature that exists to serve a test.
- **Recommendation**: (a).

## A-5: "Unreachable calendar ⇒ last known capacity, not up to date, with its date" (v3 criterion)
- **Options**: (a) not built: the port error already makes the day fall back to the setting and say why (ST-09 AC-2.2), and the overnight job deposits a signal (ST-11, which decided against a capacity cache in its A-1 and A-3). (b) a cache of the last successful read, per account, outside the store (a file under the user's cache directory), served on `Unreachable` with its date; needs a new `Agenda` method and a display change in `plan.*` outputs (Full zone, conformance output properties).
- **Default**: (a). It departs from the v3 sheet: say so if you want (b). ST-09 and ST-11 already settled the behaviour without a cache, and (b) touches the Full-zone `plan` crate and the declared outputs of three actions.
- **Recommendation**: (a) now; (b) as a follow-up story if a real unreachable morning shows it matters. Reversible.
- **Independent read**: the fallback is not silent (ST-09 AC-2.2 names the cause; ST-11 deposits "calendar not read: capacity not up to date, no new question" and asks nothing). What remains: an interactive `plan.day` on a day full of meetings shows the full setting with one line of cause. Options: (a) as is; (a+) keep (a) and make every `plan.*` output that fell back carry the cause on its first line, a check owned by ST-09/ST-13's tests, not here; (b) cache. Recommend (a+) as a note to those stories; (b) only after a real incident.
- **Decision (Quentin, 2026-12-07):** fallback to the simulated calendar kept, with the cause on the first line of every `plan.*` output that fell back (A-5 (a+)).

## A-6: Does `arbitre-calendar` import the `Agenda` port from `arbitre-plan`?
- **Options**: (a) yes (fewer lines, one type). (b) no: the crate has its own `CalEvent` and error enum, the CLI wiring converts.
- **Default**: (b). "Modules depend on the foundation only, never on each other" (`AGENTS.md`); the port lives in the module crate `arbitre-plan`. Cost: seven duplicated fields and a 20-line conversion. If you hold the rule to be about modules, not adapters, (a) is a two-file change.
- **Recommendation**: (b).

## A-7: Keychain crate: foundation amendment, needs your answer
- **Options**: (a) `keyring` 4.2.0, default features off, macOS native backend only for now (named in the ST-01 dependency table and S8; never declared). (b) `security-framework` (macOS only; explicit access control with `SecAccess`). (c) the `security` command-line tool (rejected by S8: it becomes the caller and would have to be in the ACL, readable by any session).
- **Default**: (a), conditional on one measurement in T-6: an item created by `arbitre` through `keyring` must be readable by a byte-identical copy and refused to `security find-generic-password -w` (S8 Q1 method). If not, (b) with a second, noted amendment. Until you answer, code that does not need the crate (PR 1, T-4, T-5) goes ahead; T-6 waits.
- **Recommendation**: (a). **Amendment requested: `keyring` 4.2.0, `default-features = false`, plus the feature(s) T-6 finds necessary, in `[workspace.dependencies]`.**
- **Independent read**: the wording "macOS native feature" does not match keyring 4.x (a facade over `keyring-core` and separate store crates; ST-01 found `default-features = false` alone fails to compile and needs `v1`). It exposes no ACL control either, so "bound to the binary" rests on `SecItemAdd`'s default, to be measured. The amendment to grant is therefore "keyring 4.2.0 and the crates its macOS feature pulls (exact list at T-6), with the `security-framework` fallback pre-approved if the measurement fails". Recommend granting that conditional wording now.
- **Decision (Quentin, 2026-12-07):** `keyring` 4.2.0 granted as a foundation amendment, with the `security-framework` fallback pre-approved if the T-6 measurement fails. To verify on crates.io (version, features, crates pulled) and to declare in the PR that adds the dependency.

## A-8: Which calendar(s)?
- **Default**: `primary` of the first stored account, in id order. Credentials and the account id are per account from the start (BL-2: `google:<account id>`), and no code assumes one account; BL-2 adds the loop and `calendarList` (which needs `calendar.calendarlist.readonly`, a scope change, so one more consent then).
- **Recommendation**: as default.

## A-9: Linux
- **Default**: a 0600 file store (S8 fallback), documented limit; `systemd-creds` and Secret Service are a later story. The pilot is on macOS.

## Review points (decided)
- **Decision (Quentin, 2026-12-07):** case 24b wording fixed in `02_specs.md` ("third call is clamped to the budget left").
- **Decision (Quentin, 2026-12-07):** `crates/calendar/src/http.rs` is proposed in zone Std.
- **Decision (Quentin, 2026-12-07):** the test-only store selector is made testable in PR 2.
