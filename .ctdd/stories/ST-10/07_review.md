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
