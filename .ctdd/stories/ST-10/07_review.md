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
