# Implementation plan: ST-10, Google calendar read

Traceability: `01_story.md` (AC-1.1 to 3.4), `02_specs.md` (RG-ST10-1 to 9, cases 1 to 57), `03_archi.md`. Mutation testing is suspended (sprint v4.1): catch-up on `events.rs`, `oauth.rs`, `credential.rs`. Each behaviour has one test tried against one broken variant, listed in the PR ("wrong case tried").

## Cycle
Full (zone Full for credentials and the mapping; unattended job reads credentials). Size M (v3), likely at the top of M because of the OAuth flow; the pilot's gesture is a hard prerequisite only for the real checks (T-8, T-9), never for the code.

## Dependencies
- ST-09 merged (`Agenda`, `Plan::with_agenda`). ST-11 PR 1 independent; ST-11 PR 2 and 3 (the job) need this story for case 56 (A-8 of ST-11: they start after it).
- **Foundation amendment** for `keyring` (decided by Quentin before T-2). Everything else is already in the tree.
- The Google project and client (`docs/google-calendar-setup.md`, Quentin): needed from T-8 on. Spike S3-L is folded into that gesture; S3-V stays with ST-15b.

## PR split
- **PR 0, this one, `st-10/docs`**: story to plan, the setup guide. Docs only.
- **PR 1, `st-10/read`: the mapping and the read** (T-1 to T-3). Crate `arbitre-calendar` with `events.rs`, `http.rs`, `google.rs` on a fake transport, `credential.rs` on an in-memory and the file store, no OAuth yet; the wiring and the `ALLOWED` rows. **Not useful alone for the pilot** (no way to connect yet); it merges on its own because each behaviour is tested and the diff stays reviewable. Zones: Full/Std/Gen as in `zones.toml`.
- **PR 2, `st-10/connect`: consent and keychain** (T-4 to T-6). `oauth.rs`, keychain store (`keyring`, amendment), `arbitre calendar connect|status|disconnect`, `modules.rs` wiring by stored account. After PR 1 and the amendment. Useful: the pilot connects and the capacity follows the real calendar.
- **PR 3, `st-10/real`: real checks and records** (T-7 to T-9). Decision record, the manual runs (cases 56, 57, ACL check) recorded in the body, doc fixes from what the real console showed. After PR 2 and Quentin's gesture. Small.

## Tasks

| Task | PR | Content | Files | Cases |
|---|---|---|---|---|
| T-1 | 1 | Crate skeleton; `events.rs` pure mapping on the synthetic fixtures (timed, recurring, moved occurrence, all-day in 2 zones and DST, multi-day, outOfOffice, focusTime, workingLocation, transparency, response statuses, cancelled, own, refusals); unit tests on literals; fixtures checked against the Events resource reference; property P-1 | `crates/calendar/**`, `Cargo.toml` | 1-19, P-1 |
| T-2 | 1 | `http.rs` (curl runner, argv, stdin config with escaping and control-char refusal, deadline, status split) tested with a fake `curl` script; `google.rs` (request URL, pagination and ceiling, dedupe, error table, token refresh and in-memory cache, read-only `create`/`delete`) on a fake `Transport`; `credential.rs` types, redacted `Debug`, deadline wrapper, memory and 0600-file stores | `http.rs`, `google.rs`, `credential.rs` | 20-34, 47-49 |
| T-3 | 1 | Wiring `wiring/calendar.rs` (`Agenda` impl and conversions) **and the `modules.rs` line that builds the agenda from the first stored account** (moved here from T-6: cases 45, 46, 55 run through the binary and need it; PR 1 reads the index and the 0600 file store, selected on every OS by `ARBITRE_CALENDAR_STORE=file` under `test-actions`, the keychain store joins in PR 2), `ALLOWED` rows, binary test with fake `curl` (`ARBITRE_CURL`) and the observer (open and cut mode); review; PR | `wiring/calendar.rs`, `modules.rs`, `conformance.rs`, `tests/calendar.rs` | 45, 45b-d, 46, 50, 54, 55 |
| T-4 | 2 | `oauth.rs` pure part: verifier, challenge (RFC 7636 vector), URL, token request body and response parse, id_token email, `state` check; unit tests | `oauth.rs` | 35-36, 40-41 |
| T-5 | 2 | Loopback listener and `connect` flow on a local fake token server (tiny_http as fake Google: the `curl` hosts are overridden by a test-only base-URL variable under `test-actions`); stray request, timeout, denied, mismatch; no secret in outputs (P-2) | `oauth.rs`, `calendar_cmd.rs` | 37-39, 42-44, 53 |
| T-6 | 2 | Keychain store with `keyring` (amendment): `save`, `delete`, `list` from the index file; **ACL measurement** (byte-identical copy reads, `security -w` raises the dialog; 15 s timeouts; dialogs closed with `pkill SecurityAgent`; decision recorded, fallback to `security-framework` if unbound); `status`, `disconnect` (revoke call; if the revoke is unreachable the local credential is still deleted and the output says the token was not revoked at Google); catalogue has no calendar action; review; PR | `credential.rs`, `calendar_cmd.rs`, `modules.rs` | 29-33, 51, 52 |
| T-7 | 3 | Decision record `docs/decisions/ST-10-google-calendar.md` (curl, scopes, id_token, one item, ACL result) | `docs/decisions/` | - |
| T-8 | 3 | **Needs the gesture.** Real run: `connect`, `status` counts compared with the fixtures' coverage (a kind never seen in the fixtures becomes a new fixture), `plan day` with meetings; fix the setup guide to what the console showed | doc, fixtures | 41, 57 |
| T-9 | 3 | Real job check: `background-task install`, `kickstart`, log shows the read; rebuild the binary and observe the keychain behaviour (S8 gesture 1); wrong cases; review; PR with log excerpts | | 56 |

Order: T-1, T-2 (T-1 and the pure half of T-2 are independent: two subagents in parallel), T-3 (PR 1); T-4, T-5, T-6 (PR 2; T-4 can start beside PR 1); T-7 to T-9 (PR 3).

## Wrong cases to try (T-1, T-2, T-5, T-6)
Treat `transparent` as busy; drop `outOfOffice`; map `needsAction` to `Accepted`; use UTC midnights for all-day; read `end.date` as inclusive; skip the cancelled filter; ignore `nextPageToken`; return a truncated list past the ceiling instead of `Refused`; delete the credential on `invalid_grant`; accept any `state`; store without a refresh token; pass the secret as an argument; skip the control-character refusal; read the keychain without the deadline; honor `--noproxy` (observer sees nothing).

## Risks
- **Real Google behaviour differs from the synthetic fixtures** (field spellings, `eventType` on old events, `attendees` for the organizer): T-8 compares with a real calendar through `status` counts and refreshes fixtures.
- **Refresh tokens expire after 7 days** if the project cannot be Internal (External + Testing): the pilot reconnects weekly; recorded in the guide. Check at T-8 which user type the Workspace allowed.
- **`keyring` item not bound to the binary**: T-6 measures it; fallback named. An unsigned `arbitre` rebuilt by `cargo build` asks the keychain again (S8 gesture 1, signing is ST-35's packaging).
- **`curl` absent** on some machines: `Unreachable` with its name in the message; a Rust client is the upgrade (A-3).
- **The generic conformance replays every action** with the observer: the two `ALLOWED` rows must land with the first PR that can reach the network (PR 1's binary test uses a fake `curl`, so the first real host appears in PR 2/3; add the rows in PR 1 anyway, they are inert).
- **`fields=` on `events.list`** is a standard Google system parameter but is not in the fetched parameter table: T-8 confirms it on a real call; if refused, drop it (full items, same mapping).
- **launchd's `PATH`** is minimal; `/usr/bin/curl` and `/usr/bin/open` are on it on macOS. Case 56 proves it.
- **Case 56 needs a Mac session** and the gesture: it gates PR 3 only.

## Added by the independent read
- T-2 also covers cases 45b-d (argv first `-q`, `--proto`, no redirect, scrubbed env, stderr never surfaced, `ARBITRE_CURL` honored only under `test-actions`). T-4/T-5 cover 37b-c and the account-id validation. Wrong cases to add: drop `-q`; follow redirects; surface curl's stderr; resolve `curl` from `PATH`; accept an id_token for another `aud`; end the wait on a wrong `state`.
- T-6 measurement, precise: `keyring` 4.x exposes no ACL API (its docs and the `apple-native-keyring-store` page say nothing of access control), so the ACL is whatever `SecItemAdd` gives on the legacy file keychain. Measure with the built binary: (1) write, read from a byte-identical copy (must pass); (2) `security find-generic-password -s openarbitre.calendar -w` under `timeout 15` (must raise the dialog); (3) read from a differently built binary (must raise it). Also record which crates the `keyring` features really pull (`cargo tree -e normal`): the amendment lists them all. If (2) or (3) passes without a dialog: fall back to `security-framework` with an explicit `SecAccess`; the file store is **not** an acceptable macOS fallback (S8 Q5).
- The `test-actions` base-URL override of T-5 and `ARBITRE_CURL` are `cfg(feature = "test-actions")`, never a runtime variable of a shipped build.
