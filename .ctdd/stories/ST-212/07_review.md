# ST-212 — Review (draft, paused on machine load)

## Verdict

Draft: APPROVED on the code read and the wrong cases; final checks (fmt, clippy, full nextest set, merge of `origin/main`) not run yet.

## Findings

| Id | Severity | Where | Finding |
|---|---|---|---|
| R-1 | Minor (test, reported, not edited) | `crates/cli/tests/network.rs` `open_mode_records_and_forwards` | Only asserts `" 200"`, which the stub also sends: it no longer proves forwarding (wrong case 8 left it green). Rule 4 forwarding is proven by `open_mode_forwards_localhost` and `open_mode_loopback_forms` (listener accepts). |
| R-2 | Minor | `support/network.rs` `stub` | The 100 ms discard is an idle timeout per read, not a total: a client writing more often than every 100 ms keeps the thread alive. No caller does. |
| R-3 | Minor, pre-existing | `support/network.rs` `serve` header drain | No read timeout: a client that never sends the blank line holds its thread. Unchanged by ST-212. |
| R-4 | Fixed (docs) | `CONTRIBUTING.md`, `amendment.md` | "no test sets it" was inexact (`live_switch_other_values_stub` sets other values in a child); now "no test sets it to `1`". Wording aligned with ST-207: "the observer is a proxy, not a network barrier". |
| R-5 | Fixed (docs) | `support/network.rs` header | Two `//!` blocks merged into one (the `frozen` line pre-existed). |

Adversarial read of the loopback decision: names are never resolved (`localhost` literal only, case-insensitive; `localhost.` is stubbed); IPv4-mapped forms canonicalised (`::ffff:127.0.0.1` forwarded to `127.0.0.1`, `::ffff:8.8.8.8` stubbed); `0.0.0.0`, `2130706433`, zone ids and unbracketed `::1` are stubbed; userinfo (`u@127.0.0.1`) fails the IP parse and is stubbed (safe side); port 0 fails the loopback connect and closes. Record happens before the stub decision (wrong case 6). Only outside connect: the `live` branch. Callers prove the same as before (amendment table; attempts recorded before the stub).

## Wrong cases (each broken once, `--test network`, restored, `git diff crates/` clean)

| # | Break | Failing test(s) |
|---|---|---|
| 1 | drop `to_canonical()` | `open_mode_loopback_forms` |
| 1b | treat any `::ffff:` as loopback | `open_mode_loopback_forms` |
| 2 | forward `0.0.0.0` (unspecified) | `open_mode_loopback_forms` |
| 3 | `live` = variable set at all (not exactly `1`) | `live_switch_other_values_stub` |
| 4 | stub never closes (no shutdown, 5 s hold) | 7 tests incl. `stub_closes_the_tunnel`, rules 1, 2, 3, 5 |
| 5 | `502` -> `200` for plain HTTP | `open_mode_answers_plain_http_with_502` |
| 6 | stub before record | 6 tests incl. rules 1, 2, 3, 5 |
| 7 | real connect for outside targets | 7 tests incl. rules 1, 2, 3, 14 |
| 8 | stub loopback too | `open_mode_forwards_localhost`, `open_mode_loopback_forms` (not `open_mode_records_and_forwards`: R-1) |
| 9 | `localhost` case-sensitive | `open_mode_forwards_localhost` |
| 10 | rule 7 run without the variable | `live_open_mode_reaches_the_real_network` fails with "set ANVIL_LIVE_NETWORK=1"; with `=1` by hand: passes |

Not done: plan wrong case (vi) (skip the drain, 50 loops).

## Offline run (T-5)

Profile `offline.sb` (deny `network-outbound` to remote IP except `localhost`); checked first: `curl https://example.com` and `curl http://1.1.1.1` fail under it, pass outside it.
`--test network --test calendar --test conformance` under it: 45 run, 43 passed, 2 failed: `check_7_parity_across_surfaces` (fails on the start commit too) and `check_5_every_subset_works_alone` ("no hang", the 10 s CLI timeout, load average ~11; `check_5` and `check_6_*` also timed out online, and `check_6_network_open` timed out with the old `network.rs` as well). To rerun alone on a quiet machine.
Limit: the profile proves the observer users opened no outside IP connection in this run; it does not cover name lookups (mDNSResponder) nor prove the whole suite isolated; the proxy alone proves nothing about clients that ignore it.

## Ponytail

- `support/network.rs`: `shrink:` the `200 Connection Established` literal is written twice (`serve`, `stub`); one `const`. `net: -1 line possible.`
- `network.rs` (tests): `use` block mid-file (after the old tests); move up. Otherwise lean.

## Checks

`--test network`: 13 passed, 1 skipped (ignored live test). Remaining: `cargo fmt --check`, clippy, nextest network/calendar/diff_summary/sandbox/mcp/conformance, merge `origin/main`, `anvil diff summarize`, push, PR body, ready.
