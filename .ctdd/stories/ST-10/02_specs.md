# Functional specifications: ST-10, Google calendar read

Sources: `01_story.md`; `.ctdd/cadre/history/04_plan_v3.md` ST-10; ST-09 (`Agenda`, `Event`, `AgendaError`, capacity rule); ST-11 (job, signals, DA F-6); `.ctdd/spikes/S8.md`; Google references (URLs in `03_archi.md`). Written in English. Recorded responses are **synthetic**, written from the Events resource reference with `example.com` addresses (arbitration A-4).

## Glossary
| Term | Definition |
|---|---|
| item | one entry of the `items` array of an `events.list` response. |
| window | the `[from, to)` epoch milliseconds of `Agenda::events`. |
| zone | the pilot's time zone (`Clock::timezone`), used only for all-day events. |
| scope set | `openid email https://www.googleapis.com/auth/calendar.events.readonly`. |

## RG-ST10-1: An item becomes an `Event` `@Invariant` (pure, `events.rs`)
```
map(item, zone) ->
  status "cancelled"                       -> skipped (no Event)
  id            = item.id                  (an expanded occurrence has its own id)
  timed         : start.dateTime / end.dateTime, RFC 3339 with offset -> epoch ms, all_day false
  all-day       : start.date / end.date (end exclusive) -> local midnight in zone, all_day true
  response      = attendees[self == true].responseStatus:
                    accepted -> Accepted, tentative -> Tentative, declined -> Declined,
                    needsAction -> NoResponse;
                  no attendee with self      -> Accepted   (the pilot's own event)
  free          = transparency == "transparent" OR eventType == "workingLocation"
  own           = extendedProperties.private["openarbitre.block"] is present
  eventType outOfOffice, focusTime, default, birthday, fromGmail: mapped alike (kind never changes the fields);
                    outOfOffice and focusTime are busy unless transparency says otherwise
```
- An item with no `start` or `end`, an unparseable instant, `end <= start` for a timed event, or an unknown `responseStatus`: the whole read is `Refused` (a Google format change must be loud, not a silently shorter calendar).
- A timed event keeps its instants whatever its own `timeZone` field says.

Cases (literal expected values, from the recorded responses in `crates/calendar/tests/fixtures/`):
1. Timed event with offset `+01:00`: start and end equal the epoch ms of the same instants in UTC.
2. Recurring weekly meeting, `singleEvents=true` response: three occurrences, three ids (`abc_20261207T090000Z`, …), the right three dates.
3. Occurrence moved by hand (own `start` differs from `originalStartTime`): the event at the new time, not at the original one.
4. All-day event 2026-12-08 to 2026-12-09 in `Europe/Paris`: start 2026-12-08 00:00 local, end 2026-12-09 00:00 local, `all_day`.
5. Same all-day event in `America/Los_Angeles`: local midnights of that zone (different epoch ms from case 4).
6. All-day event on the day of a daylight-saving change: 23 h or 25 h between the two midnights, not 24.
7. Multi-day all-day event (3 days): one event, end = third midnight after start.
8. `outOfOffice` event: busy (`free` false), `response` as given.
9. `focusTime` event: busy.
10. `workingLocation` all-day event with `transparency: transparent`: `free` true.
11. Ordinary meeting with `transparency: transparent`: `free` true; same meeting with the field absent: `free` false.
12. Attendee list where `self` is `declined`: `Declined`; the other attendees' statuses are ignored (an invitation declined by someone else changes nothing).
13. `needsAction` → `NoResponse`; `tentative` → `Tentative`; `accepted` → `Accepted`.
14. Event with no `attendees` field: `Accepted`.
15. `status: cancelled` item (a deleted occurrence): absent from the result.
16. Event carrying the private marker: `own` true; same event with the marker and a new start (the tool's block moved by hand): `own` true, new times, same id.
17. Event without the marker but titled like a block: `own` false.
18. Item with `end.dateTime` equal to `start.dateTime`: whole read `Refused`; item with unknown `responseStatus: "x"`: `Refused`; item with no `start`: `Refused`.
19. Empty `items` array and missing `items` key: empty list.

## RG-ST10-2: The list request `@Invariant` (`google.rs`)
- `GET https://www.googleapis.com/calendar/v3/calendars/primary/events` with `singleEvents=true`, `timeMin` = `from` and `timeMax` = `to` as RFC 3339 UTC, `maxResults=250`, `fields` restricted to the keys the mapping reads. The API semantics (events whose end is after `timeMin` and whose start is before `timeMax`) equal the port's `[from, to)` overlap.
- Pages are followed through `nextPageToken`, at most 10 pages (`ponytail:` ceiling 2 500 events per read; beyond it the read is `Refused`, never truncated).
- One `events` call has a **total budget of 40 s** (credential read, refresh and pages together; it must end before ST-11's 60 s watchdog): past it, `Unreachable`. Each curl call keeps its own 15 s limit, clamped to the budget left.
- A request with `from >= to` returns an empty list without any call.
- The same event id appearing on two pages is returned once.

Cases:
20. Fixture with `nextPageToken` then a second page: both pages' events, the second request carries the token (checked on the recorded request).
21. 11th page requested: `Refused`.
22. The request URL, parsed, has `singleEvents=true`, exact `timeMin` and `timeMax` for a given window, `primary` as calendar.
23. `from == to`: no HTTP call (the fake transport counts zero).
24. Duplicate id across pages: once.
24b. Fake clock and fake transport where each page takes 15 s: the third call is clamped to the budget left (10 s); result `Unreachable` at 40 s, not 150 s.

## RG-ST10-3: Errors map to the port's three `@Invariant`
| Cause | Port error |
|---|---|
| connect or transfer failure, timeout, curl missing, HTTP 5xx, 429, 403 with reason `rateLimitExceeded`, `userRateLimitExceeded`, `quotaExceeded` | `Unreachable` |
| refresh fails with `invalid_grant` (revoked, expired), HTTP 401, other 403 (insufficient scope, API not enabled), no credential stored, keychain unreadable or past its deadline | `CredentialsUnavailable` |
| HTTP 400, 404, 410, unparseable body, format error of RG-ST10-1, page ceiling | `Refused` |
- `create` and `delete` return `Refused` (read-only story; no write scope is held).

Cases: 25. Each row of the table, one test on a fake transport (literal status, body and expected error). 26. Refresh answered `invalid_grant`: `CredentialsUnavailable`, the stored credential is **kept** (the pilot reconnects; a transient Google error must not delete it). 27. 403 `accessNotConfigured`: `CredentialsUnavailable`. 28. `create` and `delete`: `Refused`, no HTTP call.

## RG-ST10-4: Credentials `@Invariant` (`credential.rs`)
- One credential per account, key service `openarbitre.calendar`, account `google:<account id>` (S8). Secret = JSON `{client_id, client_secret?, refresh_token}`.
- The **list of connected accounts** is a plain index file `$XDG_CONFIG_HOME/openarbitre/calendar-accounts` (one account id per line, no secret), written by `connect` and `disconnect`. `list` reads it, so building the agenda never enumerates or reads the keychain (the `keyring` crate has no attribute search to rely on). An id in the index without an item is `CredentialsUnavailable` at read time; an item without an index line is unused.
- **No function returns, prints or exports a credential outside the crate**: the store exposes `save`, `delete`, `list` (ids only) and the crate's own `access_token()`; the CLI surface offers no `get`. The `Debug` of every type holding a secret prints `<redacted>`.
- Reads and writes have a deadline (10 s, run on a thread; S8 Q1: a dialog would otherwise hang the caller): past it, `CredentialsUnavailable`.
- Access tokens live in memory for the process, refreshed 60 s before `expires_in`; never written.
- Other systems than macOS: a 0600 file `$XDG_CONFIG_HOME/openarbitre/calendar.google.<account id>` (S8 fallback), created with mode 0600 before the content is written; documented limit: readable by any process of the user.

Cases: 29. `save` then `list`: the id, and no secret in the list; the index file holds the id and nothing else; an index id with no item reads as `CredentialsUnavailable`. 30. `delete` removes it; `delete` of an unknown id is not an error. 31. The `Debug` string of a credential contains neither the refresh token nor the client secret (literal marker values). 32. A reader that never answers (test double) returns `CredentialsUnavailable` at the deadline, not later. 33. File fallback: mode is `0600`; a pre-existing file with mode `0644` is replaced with `0600`. 34. Refresh response with `expires_in: 3599`: a second `events` call within the hour makes no second token request (counted); one 3 540 s later does.

## RG-ST10-5: Connect (OAuth loopback with PKCE) `@Invariant` (`oauth.rs`)
```
connect(client_id, secret?):
  verifier = 64 random chars of [A-Za-z0-9-._~]; challenge = base64url(sha256(verifier)), no padding
  state    = 32 random bytes, hex
  listener = tiny_http on 127.0.0.1, port chosen by the system
  open browser on https://accounts.google.com/o/oauth2/v2/auth?client_id&redirect_uri=http://127.0.0.1:<port>
        &response_type=code&scope=<scope set>&code_challenge&code_challenge_method=S256
        &state&access_type=offline&prompt=consent
  wait for one GET with code and state (deadline 180 s); answer a short page; close the listener
  state differs -> that request gets 400 and the wait goes on (a stray local request or a web page probing the port cannot abort the flow); at the deadline the error is `state_mismatch` if one was seen, else `timeout`
  error=... , or no code (with the right state) -> nothing stored
  POST https://oauth2.googleapis.com/token  grant_type=authorization_code, code, code_verifier, redirect_uri, client_id [, client_secret]
  response lacks refresh_token or id_token or email -> nothing stored
  account id = email of the id_token payload; save credential; print "connected <account id>"
```
- `prompt=consent` forces a refresh token on a reconnect; `access_type=offline` is requested although the native-app page lists it only implicitly (Google returns refresh tokens "always" to installed apps; the parameter is harmless).
- The id_token comes straight from the token endpoint over TLS: its payload is decoded, not signature-verified. Google's OpenID Connect page allows it: "since you are communicating directly with Google over an intermediary-free HTTPS channel and using your client secret ... you can be confident that the token you receive really comes from Google" (<https://developers.google.com/identity/openid-connect/openid-connect>, step 5; the statement assumes a client secret, which a Desktop client may lack, hence the checks below). `ponytail:` ceiling: nothing trusts the email beyond naming the credential; verify against Google's keys if it ever gates access.
- Cheap checks on the payload, all refusing with nothing stored: `aud == client_id`, `iss` is `https://accounts.google.com` or `accounts.google.com`, `exp` in the future, `email_verified` not `false`.
- The account id (email) is validated before it names anything (keychain account, index line, file name): `[A-Za-z0-9._%+@-]`, at most 254 characters, no `..`; anything else is refused (a newline would forge an index line, a `/` would escape the store directory).
- A refresh answer that carries a new `refresh_token` replaces the stored one (Google may rotate); one without keeps the old.
- The listener answers only `GET /` with the two expected parameters; any other request gets 404 and does not end the wait.
- The URL printed on a headless machine: the URL is also printed so the pilot can open it by hand (it contains no secret: the challenge, not the verifier).

Cases: 35. The authorization URL, parsed: exact parameters and scope set; `redirect_uri` has the listener's actual port. 36. `challenge` for the RFC 7636 appendix B verifier equals `E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM`. 37. Callback with another `state`: 400, the wait goes on; a later callback with the right state succeeds; with none, `state_mismatch` at the deadline, nothing stored. 37b. id_token with another `aud`, an expired `exp`, or an account id holding `/` or a newline: nothing stored. 37c. Refresh answer with a new `refresh_token`: stored; without: old kept. 38. Callback `?error=access_denied`: nothing stored, error `consent_denied`. 39. No callback in the deadline (shortened in the test): nothing stored, `timeout`. 40. Token response without `refresh_token`: nothing stored, `no_refresh_token` (hint: revoke the app in the Google account and retry). 41. Success with a fixture id_token (`{"email":"pilot@example.com"}` payload): stored as `google:pilot@example.com`. 42. A stray request (`/favicon.ico`) before the real callback does not end the wait. 43. The code, verifier and state appear in no error text nor output (grep the captured output for the literals). 44. `connect` twice for the same account replaces the credential (one item).

## RG-ST10-6: Network `@Invariant` (PROP-2, CONTRIBUTING "Network clients")
- Requests go through `curl` (arbitration A-3) with a fixed argument vector, never a shell, and **without** `--noproxy` or `-x`: curl honors `HTTPS_PROXY`, `https_proxy`, `ALL_PROXY`, so the observer sees every connection.
- **Binary**: `/usr/bin/curl` by absolute path on macOS (never a `PATH` lookup: a same-user `curl` placed earlier on `PATH` would receive the secrets on stdin; launchd's `PATH` is `/usr/bin:/bin:/usr/sbin:/sbin`, no `PATH` is set by ST-11's plist). Other systems: `curl` from `PATH`. Tests substitute it through `ARBITRE_CURL`, read **only** under `cfg(feature = "test-actions")` (shipped builds ignore it, as `ARBITRE_TEST_NOW`).
- **First argument is `-q`** (`--disable`: `~/.curlrc` is read unless it is the first parameter, [curl manpage](https://curl.se/docs/manpage.html)); then `--proto =https --proto-redir =https --max-redirs 0 --tlsv1.2`, never `-L`, `-k`, `-v`, `--trace*`. The child's environment drops `CURL_HOME`, `CURL_CA_BUNDLE`, `SSL_CERT_FILE`, `SSL_CERT_DIR` (proxy variables stay).
- Secrets travel on curl's standard input as a config (`--config -`, "make curl read the file from stdin"), never as an argument, so they are absent from the process list; the request body is a config `data` line (stdin is taken by the config, so no `--data @-`), form-encoded by us; values are escaped for the config grammar (inside double quotes only `\\ \" \t \n \r \v` are escapes, per the manpage) and any value containing a control character is refused before the call.
- **curl's standard error is never surfaced**: it is read and discarded; the failure is classified from the exit code only (6, 7, 28, 35, 52, 55, 56, 60 and the TLS family: `Unreachable`; any other: `Unreachable` with the code number, never the text), because curl echoes the offending config line in some parse errors.
- `--connect-timeout 5 --max-time 15`; the status is read with `-w '\n%{http_code}'` and the body is parsed whatever the status (Google's error reasons are in the body).
- Hosts: `oauth2.googleapis.com` (token, revoke) and `www.googleapis.com` (events). `ALLOWED` of `crates/cli/tests/conformance.rs` gains `("calendar", "oauth2.googleapis.com")` and `("calendar", "www.googleapis.com")`.

Cases (added by the independent read): 45b. The fake curl records argv: its first argument is `-q`, it contains `--proto`, `=https`, `--max-redirs`, and none of `-L`, `-k`, `-x`, `--noproxy`; and its environment has none of the four scrubbed variables when the test sets them. 45c. The fake curl exits 2 with a stderr holding the secret literal: the surfaced error and output contain no literal. 45d. `ARBITRE_CURL` set in a build without `test-actions`: ignored (a unit test of the resolver, both cfgs).

Cases: 45. Through the binary with the observer in open mode and a fake `curl` (test double on `PATH`): a calendar read records exactly one attempt per call and only the two hosts. 46. Cut mode: the read fails `Unreachable`, no data. 47. The fake curl's recorded argv and environment contain none of the secret literals; its stdin does. 48. A secret containing a newline or quote is refused (control) or escaped (quote) so the config cannot be injected with an extra option (`url = …`). 49. Without `curl` on `PATH`: `Unreachable`, message names curl. 50. Mutating kinds: the calendar actions declare `requires_network: calendar` where an action reads the agenda (already declared by ST-09's actions; the conformance test accepts the rows above).

## RG-ST10-7: No secret surface `@Invariant`
- The CLI adds `arbitre calendar connect | status | disconnect`, **outside the action catalogue** (like `background-task`): not an MCP tool, not an HTTP action. `status` prints the account id, scope, time of last read, counts per kind, never a title.
- Errors, logs and the `Debug` of every type are free of tokens, secrets, codes and verifiers. A token response that fails to parse is reported by field name only, never by echoing the body.
- `status` also says which account the planner uses ("used: <id>"), so a second `connect` never silently changes it (BL-2).

Cases: 51. The catalogue (`arbitre actions`, MCP tool list, serve action list) has no `calendar` action. 52. `status` output on a fixture credential: contains the id and counts, none of the secret literals, no event title. The secret-free outputs are checked by the literal-marker tests of cases 31, 43, 47 and 52 (a grep over source text is rejected by AGENTS.md).

## RG-ST10-8: Per-account keys `@Invariant` (BL-2)
- Every function takes the account id; `Plan` is built with the **first** connected account in id order (`list`), and BL-2 later builds one adapter per account. No other code assumes a single account.

Cases: 54. Two credentials saved (`google:a@example.com`, `google:b@example.com`): `list` returns both, in order; `delete` of one leaves the other. 55. The wiring picks `a@example.com`, and a read through it requests with that account's refresh token (fake transport records which).

## RG-ST10-9: The job reads the real calendar (inherits ST-11 DA F-6) `@Invariant`
Case 56 (manual, recorded in the PR body, macOS): after `connect`, install the ST-11 job (`background-task install`), `launchctl kickstart` it with the pilot's session otherwise idle, and the log shows the calendar read (`agenda read`, no credential signal); then the same after the binary is rebuilt (the keychain may ask again: S8 gesture 1, report what happened). Case 57: a plain `arbitre plan day` after `connect` shows `agenda: read` and a capacity below the setting on a day with meetings.

## Properties
- P-1 (events): for any generated item list that maps, every returned event has `start < end`, ids unique, and the result for a window equals the result of the whole list filtered by overlap (API filtering is trusted; the test covers the mapping's own ordering independence: shuffling the items gives the same set).
- P-2 (secrets): for random token strings, none appears in any output of the connect, status and read paths of the fake setup.
