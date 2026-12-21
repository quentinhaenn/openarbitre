# ST-212 — Review

## Verdict

APPROVED (reviewer + ponytail-review on `git diff 8df0351b..HEAD`, after the double condition c8cd0415). No blocking or major finding; minor findings below are recorded, not fixed (test file or frozen file outside the signed delta). Merge after the pilot signs the amendment (`signature_delta.md`); ST-207 (#521) merges after this.

## Rules covered

Rules 1 to 5, 9, 14 to 16, 18: tests in `crates/cli/tests/network.rs`, each seen failing on a wrong case below. Rule 6: rules 1 to 3, 16, 18 (the `1` side of `start_live()` is rule 7, by hand). Rule 7: ignored live test, wrong case 10. Rules 8, 10: existing tests, unchanged. Rules 11, 12: offline run (T-5) and the amendment's per-caller table; no caller edited. Rule 13: `rg forward CONTRIBUTING.md docs/ crates/cli/tests/support` hits only the amended lines (CONTRIBUTING.md 172, 173; `network.rs` 2, 17, 43). Rule 17: `rg ANVIL_LIVE_NETWORK crates` hits the `start_live` read (`support/network.rs` 47), its docs (4, 17, 43) and the `network.rs` child and ignored tests only; no `set_var`. Lookup grep `rg 'to_socket_addrs|connect\(\(|ToSocketAddrs|lookup' crates/cli/tests/support/network.rs`: one hit, the `live` branch (`connect((attempt.host.as_str(), attempt.port))`); loopback connects use the decided `SocketAddr`.

## Findings

| Id | Severity | Where | Finding |
|---|---|---|---|
| R-1 | Fixed (test, boy-scout) | `crates/cli/tests/network.rs` `open_mode_records_and_forwards` | Only asserted `" 200"`, which the stub also sends (wrong case 8 left it green). Now `ping` must reach the loopback listener and `pong` come back (wrong case 12). |
| R-6 | Fixed (pilot, Codex read of 1c6c5c96) | `support/network.rs` `Observer::start` | Read `ANVIL_LIVE_NETWORK` for every Open observer: a variable left in the shell made ordinary `Mode::Open` tests (calendar included) forward outside. Now double condition: only the additive `Observer::start_live()` reads it (RG-ST212-6, 17, 18). `live_switch_other_values_stub` and `live_open_mode_reaches_the_real_network` moved onto `start_live()` (the first through the ignored child probe `live_observer_probe`, also with the variable unset); `open_mode_ignores_the_live_variable` added. |
| R-4 | Fixed (docs) | `CONTRIBUTING.md`, `amendment.md` | "no test sets it" was inexact (`live_switch_other_values_stub` sets other values in a child); now "no test sets it to `1`". Wording aligned with ST-207: "the observer is a proxy, not a network barrier". |
| R-5 | Fixed (docs) | `support/network.rs` header | Two `//!` blocks merged into one (the `frozen` line pre-existed). |
| R-2 | Minor | `support/network.rs` `stub` | The 100 ms discard is an idle timeout per read, not a total: a client writing more often than every 100 ms keeps the thread alive. No caller does. |
| R-3 | Minor, pre-existing | `support/network.rs` `serve` header drain | No read timeout: a client that never sends the blank line holds its thread. Unchanged by ST-212. |
| R-7 | Minor (test, reported, not changed) | `network.rs` `open_mode_loopback_forms` | Reads the 39-byte reply of the mapped-loopback CONNECT without asserting it equals `STUB_200`; forwarding is still proved by `accepted_within_2s`. One `assert_eq!` would close it. |

Adversarial read of the loopback decision: names are never resolved (`localhost` literal only, case-insensitive; `localhost.` is stubbed); IPv4-mapped forms canonicalised (`::ffff:127.0.0.1` forwarded to `127.0.0.1`, `::ffff:8.8.8.8` stubbed); `0.0.0.0`, `2130706433`, zone ids and unbracketed `::1` are stubbed; userinfo (`u@127.0.0.1`) fails the IP parse and is stubbed (safe side); port 0 fails the loopback connect and closes. Record happens before the stub decision (wrong case 6). Only outside connect: the `live` branch, reachable only from `start_live()` with the variable at exactly `1`. Callers prove the same as before (amendment table; attempts recorded before the stub).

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
| 11 | `start(Mode::Open)` reads the variable again (double condition removed) | `open_mode_ignores_the_live_variable` (child `open_mode_stubs_a_name_that_cannot_resolve` gets an empty reply under `=1`) |
| 12 | stub loopback too (after R-1) | `open_mode_records_and_forwards` ("bytes back from the local listener": EOF), `open_mode_forwards_localhost`, `open_mode_loopback_forms` |

Not done: plan wrong case (vi) (skip the drain, 50 loops).

## Offline run (T-5)

Profile `offline.sb` (deny `network-outbound` to remote IP except `localhost`); checked first: `curl https://example.com` and `curl http://1.1.1.1` fail under it, pass outside it.
`--test network --test calendar --test conformance` under it: 45 run, 43 passed, 2 failed: `check_7_parity_across_surfaces` (hang timeout under load; passes alone, see Checks) and `check_5_every_subset_works_alone` (the 10 s CLI "no hang" timeout under load average ~11; see Checks).

**Limit.** The observer is a proxy, not a network barrier: it sees only traffic that honours the proxy variables, and the proxy alone proves nothing about clients that ignore them. The offline profile proves the observer's users opened no outside IP connection in that run; it does not cover name lookups (mDNSResponder) and does not prove the whole suite isolated.

## Ponytail

- `support/network.rs` `serve`/`stub`: `shrink:` the `200 Connection Established` literal is written twice; one `const`. Not applied: frozen file, outside the signed delta.
- `network.rs` (tests): `stub_closes_the_tunnel` hand-builds the CONNECT that `connect_request` already builds (`shrink:` ~4 lines); the ST-212 `use` block sits mid-file. Test file: left as is.
- net: -5 lines possible. Otherwise lean.

## Checks

On cff16f69 (merge of `origin/main` into c8cd0415), `CARGO_TARGET_DIR=target-c`, one cargo command at a time; another session's nextest ran in parallel (load average 6 to 17):

- `cargo fmt --check`: clean.
- `cargo clippy -p anvil --all-targets --all-features -- -D warnings`: clean.
- `cargo nextest run -p anvil --all-features --status-level fail` (first run, fail-fast): stopped at 596/1610 on `check_5_every_subset_works_alone` ("no hang", load 17). Rerun `--no-fail-fast`: 1610 run, 1608 passed, 2 failed (`check_7_parity_across_surfaces`: "server closed stdout (hang or crash)"; `check_5_every_subset_works_alone`: "no hang"), 11 skipped.
- Each rerun alone: `check_5_every_subset_works_alone` PASS (94 s), `check_7_parity_across_surfaces` PASS (75 s). Both are load timeouts, not ST-212 failures; neither touches the observer's open path in a way the stub changes (amendment table).
- No tracked file dirtied by the runs.
- Earlier, after R-6: `--test network` 13 passed + live probes, 1 skipped (ignored live test); red step seen: `open_mode_ignores_the_live_variable` failed on the skeleton.
