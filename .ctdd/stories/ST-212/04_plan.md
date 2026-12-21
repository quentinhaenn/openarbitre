# ST-212 — Plan

PR split: **one PR** (code ~30 lines, tests ~80, docs). Branch `story/st-212-network-stub`. Mandatory stop 1: pilot signature of the amendment before merge. Roles: **S** = story session; **C** = fresh coder (Sonnet: the file is in the frozen contract). Size: S 25 min, M 40 (T-1 +10 min for I-6/I-7).

| Task | Who | Size | Brief |
|---|---|---|---|
| T-1 skeleton and red tests | S | M | Rules 1 to 5, 9, 14, 15 (and 16 if the pilot agrees) as tests in `crates/cli/tests/network.rs` (reuse its `connect`, `proxy` helpers; add a `read_until_eof` helper: 2 s read timeout, `WouldBlock`/`TimedOut` panics "stub kept the tunnel open", EOF = `Ok(0)`; I-6). Rule 7 ignored test. Red against current `network.rs` (rules 1, 2, 3, 14, 15 fail; rule 5 only on its `200` assertions). Rules 4, 8, 9, 10 green already. No edit to any other test file. |
| T-2 implement | C (Sonnet) | M | Rules 1 to 6, 14, 15. File: `crates/cli/tests/support/network.rs` only. Per `03_archi.md`: `live` read by `start_live()` only (double condition), `start(mode)` never reads it, `loopback_addr()` helper, stub branch in `serve` in the order of 03_archi (drain, reply, `shutdown(Write)`, discard until EOF/100 ms, drop). Reuse `target()`. Never touch a test; report a wrong test. |
| T-3 docs | S | S | Apply `amendment.md` (a) to `CONTRIBUTING.md`, (b) to `network.rs` comments; grep `forward` and the resolve/connect grep (rules 13, I-4), outputs in the PR. No `zones.toml` (I-13). |
| T-4 wrong cases | S | S | (i) reinstate the real connect for outside targets: rules 1 and 2 must fail; (ii) stub loopback too: rule 4 and `open_mode_records_and_forwards` fail; (iii) make `live` always true: rule 1 fails; (iii-b) make `start(Mode::Open)` read the variable again: rule 18 fails; (iv) `502`->`200`: rule 3 fails; (v) drop the `eq_ignore_ascii_case`/canonical handling: the mapped-address and `LOCALHOST` tests fail; (vi) skip the drain, loop the stub tests 50 times (`for i in $(seq 50)`) and look for a flaky `200`; (vii) a stub that never closes: rule 14 must fail. Say so in the PR ("wrong case tried"). |
| T-5 offline run | S | S | Run the callers with outside networking cut (below) and again with it open; same results. Record both in the PR body. |
| T-6 review, PR | S | S | `reviewer` + `ponytail-review`, `07_review.md`; draft PR; body states the amendment and the per-caller table; `anvil diff summarize` before push. |

`state.json`: tasks T-1..T-6 with `pr: 1`.

Wording rule (pilot): no document or PR text presents the proxy alone as isolating the suite; the offline run is a separate by-hand check.

## Checks (each touched crate: `anvil`, the cli test crate)

```
export CARGO_TARGET_DIR=/Users/quentin-pro/Perso/openarbitre/target-c
cargo fmt --check
cargo clippy -p anvil --all-targets --all-features -- -D warnings
cargo nextest run -p anvil --all-features --status-level fail
cargo nextest run -p anvil --all-features --test network --test calendar --test conformance --test sandbox --test mcp --test diff_summary --status-level fail
```

Offline run (T-5, macOS, by hand): wrap the second nextest command in `sandbox-exec -p '(version 1)(allow default)(deny network-outbound (remote ip))(allow network-outbound (remote ip "localhost:*"))' <command>`; expected: same pass count as online. The profile proves no outside connect, not no name lookup (the lookup goes through mDNSResponder, outside that rule; I-4). `ANVIL_LIVE_NETWORK=1 cargo test -p anvil --all-features --test network -- --ignored --exact live_open_mode_reaches_the_real_network` once by hand for rule 7. No `Cargo.toml` change, so no `make graph`.

## Risks and wrong cases

See `03_archi.md` risks and T-4. Extra case (double condition): with `ANVIL_LIVE_NETWORK=1` left in the shell, the default suite still stubs (`start(Mode::Open)` never reads it; rule 18); only observers from `start_live()`, used by ignored live tests, forward outside.
