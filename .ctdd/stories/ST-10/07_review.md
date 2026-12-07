# Review: ST-10, Google calendar read

## PR 1 (`st-10/read`): mapping, hardened curl transport, read, file store, wiring

Reviewer skill and `ponytail:ponytail-review` invoked on the PR 1 diff (T-1 to T-3).

### Verdict: APPROVED after the fixes below

### Conformity (specs)
| Rule | Status | Notes |
|---|---|---|
| RG-ST10-1 (cases 1-19, P-1) | covered | literal epoch values in `crates/calendar/tests/events.rs`; DST 23 h and 25 h, two zones |
| RG-ST10-2 (cases 20-24, 24b) | covered, one reading | see R-2 |
| RG-ST10-3 (cases 25-27) | covered | each table row on the fake transport; credential kept on `invalid_grant` |
| RG-ST10-4 (cases 29-33, 34) | covered for file store and memory | keychain store is PR 2 |
| RG-ST10-6 (cases 45-49) | covered | binary test with fake curl and observer, curl-level argv, env, stdin, stderr, injection |
| RG-ST10-8 (cases 54, 55) | covered | |
| RG-ST10-5, 7, 9 | out of PR 1 | PR 2 and 3 |

### Findings
- R-1 (minor, fixed): clippy `collapsible_if` in the token cache check, now a let chain.
- R-2 (minor, deliberate): case 24b says "the third page is not requested". The request of the third call is made with a timeout clamped to the 10 s left (RG-ST10-2 "clamped to the budget left"), and it fails at 40 s. The test asserts the clamped timeouts `[15 s, 15 s, 10 s]` and a 40 s total. A stricter reading (no call under 15 s left) needs a spec change.
- R-3 (minor, open): `CalError::Unreachable` keeps its text (names curl when missing, case 49) but the `Agenda` port has no place for it, so `plan.day` shows only `agenda_unreachable`. Case 49 is tested at the transport level.
- R-4 (minor, accepted): on a non-unix target the file store cannot set mode 0600 (`cfg(unix)`). The repo is unix-only today (`libc`).
- R-5 (minor, accepted): a rotated refresh token that fails to save is dropped silently (next refresh uses the old one).
- R-6 (minor): `write_exec` is reused from the CLI test support, so the curl-level tests live in `crates/cli/tests/calendar.rs` rather than in the calendar crate (no duplicate helper).

### Ponytail review
- `Backend` trait: two implementations (memory, file) plus the keychain one in PR 2, kept (the deadline test double is a third).
- `Store::memory` is public for tests of other crates; kept (the wiring test uses it).
- Nothing else to cut: no config for a constant, no factory, no new dependency.
net: -0 lines possible.

### Wrong cases tried
See the PR body (22 mutations, all caught).

## Independent review (PR 1, head 9984c86)

Read from the diff and the specs, not from the PR body.

### Findings
- I-1 (minor, fixed): the doc comment above `ALLOWED` in `crates/cli/tests/conformance.rs` was reworded. The file is frozen (`CONTRIBUTING.md`, "Frozen contract" and "Network clients": an adapter story's only change is its rows). The comment is back to the original text; the diff is the two rows.
- I-2 (decision, no change): case 24b. "The third page is not requested" and "`Unreachable` at 40 s" cannot both hold when each call takes 15 s: refusing a call under 15 s left would end the read at 30 s. The specs also say each call is "clamped to the budget left", and the token refresh counts in the budget, so the calls are token (15 s), page 1 (15 s), page 2 (clamped to 10 s, fails at 40 s). Code and test follow the clamp rule and the 40 s total; "third page" should read "third call". Left as is.
- I-3 (minor, open): `crates/calendar/src/http.rs` is zone `Gen` (`zones.toml`, `03_archi.md`): never mutated, yet it carries every curl hardening flag. The behaviour tests in `crates/cli/tests/calendar.rs` catch the flag mutations below, so nothing is unprotected today; `Std` may be preferable when mutation resumes.
- I-4 (minor, open): the `test-actions` gate of `ARBITRE_CALENDAR_STORE` in `wiring/calendar.rs::store` is a `cfg!` read inside a function and every test build has the feature, so no test fails if the gate is dropped. The `ARBITRE_CURL` gate is split into `resolve(over, allowed)` and tested for both values; the same split would cover the store variable (PR 2 reworks `store()` for the keychain).
- Checked and sound: argv has `-q` first, `--proto =https --proto-redir =https --max-redirs 0 --tlsv1.2`, no `-L`, `-k`, `-v`, proxy flags; `CURL_*` and `SSL_CERT_*` scrubbed; stderr is `Stdio::null()`; secrets only on stdin as config, control characters refused, quote and backslash escaped, form values percent-encoded (no `@file` read through `data`); no `Debug` on `Request`, `Response` or `Google`, `Credential` prints `<redacted>`, no error carries a body or curl text; the file store writes a new 0600 file then renames, and the account id is validated on `save`, `delete`, `load` and on every index line. No new dependency (`Cargo.lock` adds only `arbitre-calendar`); a crate under `crates/*` joins the workspace by glob and "Adding a module" allows a module crate. `events.rs` and `credential.rs` are Full by omission in `zones.toml`.

### Wrong cases tried (11, all caught)
`ARBITRE_CURL` honoured without the feature (`case_45d`); curl budget clamp removed (`case_24b`); `..` check removed, then character check removed, in `valid_account` (account id test); `Debug` of `Credential` printing secrets (`case_31`); control-character refusal removed (`config_escapes...`); page ceiling off by one (`case_21`); `-q` replaced, `--proto-redir` replaced (`cases_45b_47`); `SSL_CERT_*` scrub removed (`cases_45_55`); curl stderr inherited (`case_45c`).

### Ponytail review
Nothing to cut beyond the above. `CalError::Unreachable(String)` text is dropped by the wiring (R-3), kept for case 49.
net: -0 lines possible.

## PR 2 (`st-10/connect`): consent, keychain store, `calendar connect | status | disconnect`

Reviewer skill and `ponytail:ponytail-review` invoked on the PR 2 diff (T-4 to T-6). Foundation amendment: `keyring` 4.2.0 (`docs/decisions/ST-01-dependencies.md`).

### Verdict: APPROVED after the fixes below; two open points for the pilot (R-3, R-4)

### Conformity (specs)
| Rule | Status | Notes |
|---|---|---|
| RG-ST10-5 (cases 35-44) | covered | pure part and listener unit-tested in `oauth.rs`; flow through the binary with a fake browser and fake `curl` (`crates/cli/tests/calendar.rs`) |
| RG-ST10-4 keychain store | partial | `Keychain` backend compiled and exercised by hand only (R-3); file store and deadline unchanged from PR 1 |
| RG-ST10-7 (cases 51, 52, P-2) | covered | no `calendar` tool in MCP or `--help`; literal markers (code, verifier, tokens, client secret, id_token) absent from connect, status, disconnect and `plan day` output |
| RG-ST10-8 | covered | `status` names the first account as used and reads with its token |
| RG-ST10-9 (56, 57) | out of PR 2 | PR 3 |

### Findings
- R-1 (minor, fixed): the last mutation run left a stale build (restored file older than the artifact); every test was re-run after `touch`.
- R-2 (minor, accepted): `disconnect` counts a revoke as done only on a 2xx; Google answers 400 for an already revoked token, so the output then says "not revoked" although the token is dead. Safe direction.
- R-3 (open, pilot): ACL measurement of T-6 is partial. Done with a throwaway item and the test binary (`credential::tests::keychain_probe`, `#[ignore]`): `keyring` write succeeded with no dialog; a read from the same binary and from a byte-identical copy returned the secret with no dialog; the item was deleted. NOT done: `security find-generic-password -w` (must raise the dialog) and a read from a differently built binary: the auto-mode classifier denied reading a keychain secret through `security` and `pkill SecurityAgent`, and it would put a dialog on the pilot's screen. Whether the item is bound to the binary stays unmeasured; the `security-framework` fallback (A-7) is not triggered nor excluded. To run at T-9 or by the pilot.
- R-4 (open, deviation): `status` prints account ids, the scope, `used`, and counts over the next 14 days by `CalEvent` field (all-day, free, own, declined). The spec's "time of last read" and counts per `eventType` are not there: `CalEvent` keeps no kind and nothing records a last read. Both serve T-8 (real calendar vs fixtures), so they move to PR 3 with the field they need.
- R-5 (minor, accepted): the setup guide's signing section was checked against `man codesign` and on an ad-hoc binary (`codesign -dv` shows `Signature=adhoc`, `-d -r-` shows `cdhash`); the identity-signed output (`Authority=`, a certificate requirement) is from the manual's wording, not run: this machine has no code signing identity.
- R-6 (follow-up from the independent review, done): `ARBITRE_CALENDAR_STORE` now has the `resolve(over, allowed)` split (`file_selected`, tested both ways), as does `ARBITRE_OPEN`; `http.rs` moved to zone Std in `zones.toml` (not a CI-gated file, no `ci-change` needed).

### Ponytail review
- `Store::system` is the one place that picks keychain or files; no trait added (the `Backend` trait already existed).
- `query`, `b64url` are `pub` for the binary tests; kept (one helper each, no second copy).
- No abstraction for the browser: a closure. No new dependency beyond `keyring` (`getrandom`, `sha2`, `tiny_http` inherited).
net: -0 lines possible.

### Wrong cases tried (17, all caught)
oauth (unit): state check removed (4 tests); challenge without sha256 (`case_36`); store without refresh token (`case_40`); `exp` not checked and `aud` not checked and email not validated (`case_37b`, wrong-audience test); stray request ends the wait (`cases_37_42`); disconnect keeps the credential when the revoke fails; `state` dropped from the consent URL (`case_35`); `error` honoured before the state check (`classify_needs_the_state...`). CLI: store selector honoured without the feature (`the_store_selector_counts_only...`); `ARBITRE_OPEN` honoured without the feature; `connect` prints the client secret (P-2 test); `status` counts `free` wrongly; `disconnect` hides the not-revoked note; `--secret-stdin` ignored; `status` marks the last account as used.

## PR 3 (`st-10/calendar-read`): `plan.day.timeline`, Today timeline, decision record, live test

Reviewer skill and `ponytail:ponytail-review` invoked on the PR 3 diff (T-7; T-8 and T-9 blocked on the pilot gesture).

### Verdict: APPROVED after the fix below

### Conformity
| Item | Status | Notes |
|---|---|---|
| Crate rule | ok | `timeline` reads through `&dyn Agenda` only; no calendar-crate import |
| Contract, add-only | ok | one line in `CONTRIBUTING.md`; open read action, no error id, no frozen type changed; output documented in `timeline_props` |
| Free and declined excluded | ok | `!e.free && response != Declined`; own blocks kept; empty or inverted events dropped; wrong case (filter removed) fails the test |
| Local minutes, day boundary | ok after R-1 | events crossing midnight clip to 0 / 1440 (tested both sides) |
| `#[ignore]` | ok | reason and story id (`ST-10 T-8 (pilot gesture)`) |
| UI greying | ok | `TIMELINE_NEEDS`, `NotYet` without the action |

### Findings
- R-1 (MAJOR, fixed): minutes were elapsed time since local midnight, so on a DST day (23 or 25 hours) every event after the change was drawn one hour off against the `H:00` grid, and `to` could reach 1380 or 1500 instead of the documented 0 to 1440. Now the wall-clock minute through `jiff`, 0 and 1440 outside the day. Test `the_timeline_uses_wall_clock_minutes_on_a_dst_day_and_clips_at_midnight` (Europe/Paris, 2026-03-29, plus an event from the previous day and one into the next): fails on the old code, passes now.
- R-2 (MINOR, fixed): the "touching events" UI test caught neither `>=` to `>` in cluster closing nor `<=` to `<` in lane choice. Now two identical events followed by one touching both (`[[0,2],[1,2],[0,1]]`); each mutation tried, each fails the UI suite.
- R-3 (MINOR, accepted): the now line and grid placement in `Timeline.tsx` have no test (DOM, no harness in the repo); `place`, `hours`, `toTimeline` are tested.
- R-4 (open, carried from PR 2 R-4): `calendar status` still lacks last-read time and counts per `eventType`; they serve T-8.
- Note (pilot decision 2026-12-07, follow-up story): event titles must flow everywhere, AI included. The timeline carries none by design here; not a defect of this PR.

### Ponytail review
Lean already: one closure, one action, no new dependency (`jiff` already used). net: -0 lines possible.

### Checks
`cargo fmt --check`, clippy `-D warnings` (arbitre-plan, arbitre-calendar, arbitre) clean; `arbitre-plan` + `arbitre-calendar` 348 passed, 2 ignored; UI 192 passed, build OK, dist unchanged.

### Conformance (`arbitre --test conformance`)
Not related to this diff (no `crates/cli` file touched). Run alone with `--test-threads=1`, it still fails and differently each time: shared target dir run: check_5 (`disable fake-a`, usage error) and check_7; own target dir run: check_5 and check_6 with `no hang` (the per-run timeout of `run_timed`), 8 of 10 passing, 141 s and 239 s. The machine carries several agents (load around 6) and the suite spawns the binary hundreds of times; the failures are timeouts or a binary rebuilt under it by another session, not logic. To confirm on a quiet machine: GitHub `ci` is the gate.
