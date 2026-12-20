# ST-212 — Plan

PR split: **one PR** (code ~30 lines, tests ~80, docs). Branch `story/st-212-network-stub`. Mandatory stop 1: pilot signature of the amendment before merge. Roles: **S** = story session; **C** = fresh coder (Sonnet: the file is in the frozen contract). Size: S 25 min, M 40.

| Task | Who | Size | Brief |
|---|---|---|---|
| T-1 skeleton and red tests | S | M | Rules 1 to 5, 9, 14 as tests in `crates/cli/tests/network.rs` (reuse its `connect`, `proxy` helpers; add a `read_until_eof` helper if needed). Rule 7 ignored test. Red against current `network.rs` (rules 1, 2, 3, 5, 14 fail). Rules 4, 8, 9, 10 green already. No edit to any other test file. |
| T-2 implement | C (Sonnet) | M | Rules 1 to 6, 14. File: `crates/cli/tests/support/network.rs` only. Per `03_archi.md`: `live` read at `start`, `loopback()` helper, stub reply branch in `serve`. Reuse `target()`. Never touch a test; report a wrong test. |
| T-3 docs | S | S | Apply `amendment.md` (a) to `CONTRIBUTING.md`, (b) to `network.rs` comments; grep `forward` (rule 13). |
| T-4 wrong cases | S | S | (i) reinstate the real connect for outside targets: rules 1 and 2 must fail; (ii) stub loopback too: rule 4 and `open_mode_records_and_forwards` fail; (iii) make `live` always true: rule 1 fails; (iv) `502`->`200`: rule 3 fails. Say so in the PR ("wrong case tried"). |
| T-5 offline run | S | S | Run the callers with outside networking cut (below) and again with it open; same results. Record both in the PR body. |
| T-6 review, PR | S | S | `reviewer` + `ponytail-review`, `07_review.md`; draft PR; body states the amendment and the per-caller table; `anvil diff summarize` before push. |

`state.json`: tasks T-1..T-6 with `pr: 1`.

## Checks (each touched crate: `anvil`, the cli test crate)

```
export CARGO_TARGET_DIR=/Users/quentin-pro/Perso/openarbitre/target-c
cargo fmt --check
cargo clippy -p anvil --all-targets --all-features -- -D warnings
cargo nextest run -p anvil --all-features --status-level fail
cargo nextest run -p anvil --all-features --test network --test calendar --test conformance --test sandbox --test mcp --test diff_summary --status-level fail
```

Offline run (T-5, macOS, by hand): wrap the second nextest command in `sandbox-exec -p '(version 1)(allow default)(deny network-outbound (remote ip))(allow network-outbound (remote ip "localhost:*"))' <command>`; expected: same pass count as online. `cargo test -p anvil --all-features --test network -- --ignored` with `ANVIL_LIVE_NETWORK=1` once by hand for rule 7. No `Cargo.toml` change, so no `make graph`.

## Risks and wrong cases

See `03_archi.md` risks and T-4. Extra wrong case: set `ANVIL_LIVE_NETWORK=1` in the shell and run the default suite: rules 1, 2 then pass through real forwarding only if the machine is online (`.invalid` still fails), which is why the guard names are unresolvable: the default suite must not be run with the variable set in CI (note in the PR).
