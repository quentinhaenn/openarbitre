# Conformance tests: surfaces, time and network

## Adding a surface

One file `crates/cli/tests/support/surfaces/<name>.rs` that implements `Surface`, and one line in `all()` of `surfaces/mod.rs`. `actions()` must read what the user sees (CLI: `--help`; MCP: `tools/list`), not the catalogue. No other test file changes.

A surface that is the GUI overrides `pilot()` to `true`: it alone may offer the pilot-only actions (names from `anvil.test.pilot-actions`); every other surface must not.

The conformance test then runs, per surface, checks 1 and 2 (actions visible when enabled, gone when disabled) and 7 (same actions and same result document as the other surfaces). Checks 3 to 6 and the explicit call of a disabled module (exit 4) run on the CLI only.

## Pinned time: `ANVIL_TEST_NOW`

In a build with `test-actions`, `ANVIL_TEST_NOW=<ms since the epoch>` replaces the system time of the binary's clock; the time zone still comes from the system (`TZ`). The conformance test sets it in `Env.vars` so that comparisons between runs and surfaces are byte-exact. Shipped builds ignore it.

## Network clients

- Tests observe the network through `Observer` (`crates/cli/tests/support/network.rs`): a local proxy that every spawned process reaches through `HTTP_PROXY`, `HTTPS_PROXY` and `ALL_PROXY` (both cases), with `NO_PROXY` empty. It records each attempt (host, port); call `take()` after each command to get that command's attempts.
- **Cut mode refuses connections at the proxy; it does not cut the network.** A client that ignores the proxy variables (raw TCP, its own DNS, some WebSocket stacks) goes around the observer and is neither recorded nor refused. Such a client needs its own observation support before its story can pass.
- **Open mode records and stubs; it does not forward outside.** It records each attempt, then completes a CONNECT to a **local stub** for any target that is not loopback (the literal `localhost`, an IP literal in `127.0.0.0/8` or `::1`, or the IPv4-mapped form of one; no other name is resolved to decide): reply `200 Connection Established`, then the tunnel is closed; a plain absolute-URI request gets `502 Bad Gateway`. The observer never resolves nor contacts the outside host, so for the traffic it sees the default suite does not depend on the network and sends nothing to a third party. **The observer is a proxy, not a network barrier, and this is not network isolation of the suite**: it sees only traffic that honours the proxy variables; a client that ignores them goes around it, and the proxy alone proves nothing about it. The guarantees are: the observer opens no outside connection for the traffic it sees, the suite also runs with outside networking cut (offline run), and reaching outside needs the live switch below. Loopback targets are forwarded for real, to the address decided (never re-resolved); a loopback listener is trusted not to forward outside, and a test that binds one is responsible for that. A client therefore sees a closed tunnel (a TLS client fails its handshake): a test asserts which hosts are tried, never what they answer.
- A test that truly needs an outside host builds its observer with `Observer::start_live()` and carries `#[ignore = "<reason>"]` and a story id; it runs by hand, in no pipeline. Live forwarding needs both conditions: that explicit constructor in the test code **and** `ANVIL_LIVE_NETWORK=1` (set by the person running it in the shell, read by `start_live()` alone from the test process environment and nowhere else, only the exact value `1`; no test sets it to `1`). Without the variable `start_live()` stubs like open mode; `Observer::start(Mode::Open)` never reads it and stubs even when it is set.
- So no network client may disable the proxy settings, and each adapter story asserts in its own `tests/<adapter>.rs`, through `Observer`, that its traffic **is** recorded.
- In open mode, the conformance test accepts only hosts listed in `ALLOWED` (`crates/cli/tests/conformance.rs`) for a network kind the action declares: the hosts an action may **try** (seen at the proxy), not hosts it reaches. An adapter story adds its `(kind, host)` rows there; that is the only change it makes to the file.
