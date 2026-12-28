# ST-212 — Amendment (exact text)

Contract line 105 (`Test tooling under crates/cli/tests/support/ ... the observer API (Observer::start(Mode::{Open, Cut}), env(), take() ...`): existing signatures unchanged (RG-ST212-9); one additive item, the list becomes `(Observer::start(Mode::{Open, Cut}), Observer::start_live(), env(), take() ...` (double condition, RG-ST212-6).

## (a) CONTRIBUTING.md, "Network clients"

BEFORE (bullet 1 last sentence and bullet 2 are kept; bullet 4 is the rule on `ALLOWED`):

```
- **Cut mode refuses connections at the proxy; it does not cut the network.** A client that ignores the proxy variables (raw TCP, its own DNS, some WebSocket stacks) goes around the observer and is neither recorded nor refused. Such a client needs its own observation support before its story can pass.
```
```
- In open mode, the conformance test accepts only hosts listed in `ALLOWED` (`crates/cli/tests/conformance.rs`) for a network kind the action declares. An adapter story adds its `(kind, host)` rows there; that is the only change it makes to the file.
```

AFTER (insert a new bullet after the "Cut mode" bullet; reword the last bullet):

```
- **Open mode records and stubs; it does not forward outside.** It records each attempt, then completes a CONNECT to a **local stub** for any target that is not loopback (the literal `localhost`, an IP literal in `127.0.0.0/8` or `::1`, or the IPv4-mapped form of one; no other name is resolved to decide): reply `200 Connection Established`, then the tunnel is closed; a plain absolute-URI request gets `502 Bad Gateway`. The observer never resolves nor contacts the outside host, so for the traffic it sees the default suite does not depend on the network and sends nothing to a third party. **The observer is a proxy, not a network barrier, and this is not network isolation of the suite**: it sees only traffic that honours the proxy variables; a client that ignores them goes around it, and the proxy alone proves nothing about it. The guarantees are: the observer opens no outside connection for the traffic it sees, the suite also runs with outside networking cut (offline run), and reaching outside needs the live switch below. Loopback targets are forwarded for real, to the address decided (never re-resolved); a loopback listener is trusted not to forward outside, and a test that binds one is responsible for that. A client therefore sees a closed tunnel (a TLS client fails its handshake): a test asserts which hosts are tried, never what they answer.
- A test that truly needs an outside host builds its observer with `Observer::start_live()` and carries `#[ignore = "<reason>"]` and a story id; it runs by hand, in no pipeline. Live forwarding needs both conditions: that explicit constructor in the test code **and** `ANVIL_LIVE_NETWORK=1` (set by the person running it in the shell, read by `start_live()` alone from the test process environment and nowhere else, only the exact value `1`; no test sets it to `1`). Without the variable `start_live()` stubs like open mode; `Observer::start(Mode::Open)` never reads it and stubs even when it is set.
```
```
- In open mode, the conformance test accepts only hosts listed in `ALLOWED` (`crates/cli/tests/conformance.rs`) for a network kind the action declares: the hosts an action may **try** (seen at the proxy), not hosts it reaches. An adapter story adds its `(kind, host)` rows there; that is the only change it makes to the file.
```

Bullet 3 ("So no network client may disable the proxy settings ... **is** recorded") stays true as written.

## (b) `crates/cli/tests/support/network.rs`

BEFORE: no `//!` header (the file starts with `use std::ffi::OsString;`).
AFTER (first lines):

```
//! Local proxy that records every connection attempt of the processes under test (CONTRIBUTING.md,
//! "Network clients"). Open mode forwards loopback targets and stubs every other one (`200` then
//! close for CONNECT, `502` for plain HTTP): no name is resolved, no outside socket is opened,
//! unless built by `Observer::start_live()` with `ANVIL_LIVE_NETWORK=1` set (hand runs only, ST-212).
//! A proxy, not a network barrier: sees only proxy-honouring traffic, not isolation of the suite.
```

`Mode::Open` doc, BEFORE: `/// Forward every connection.`
AFTER: `/// Record every attempt; forward loopback targets, stub the others (never reads `ANVIL_LIVE_NETWORK`).`

`Mode::Cut` doc: unchanged (`/// Refuse every connection.`). `Observer::start` doc: unchanged.

New, `Observer::start_live` doc: `/// Open mode that also forwards outside targets iff `ANVIL_LIVE_NETWORK` is exactly `1` (hand-run live tests).`

## (c) Other docs

No `docs/contract/` file (no action, record, error id or type changes). `docs/glossary.md`: no term. The PR body carries the table below and the note "ST-212 amends the 'Network clients' section of the frozen contract; the observer API keeps its signatures and gains `Observer::start_live()`".

## Per-caller behaviour after the change

| Caller | Today | After | Edit |
|---|---|---|---|
| `calendar.rs` (13 `Mode::Open` starts: lines 150, 195, 207, 230, 240, 249, 258, 492, 600, 612, 629, 675, 717; 1 Cut at 218) | fake curl sends `CONNECT <host>:443`, reads the status line, answers from files; the observer also really connects to googleapis (offline: no `200`, test still passes because `FAKE_NEED_TUNNEL` is set only in the Cut test) | same attempts, same hosts, same counts (the attempt is pushed before the reply); `200` now always comes from the stub; no assertion depends on bytes from the real host; the Cut test (`case_46`) stays the only test of the no-`200` path | none |
| `conformance.rs` `check_6_network_open` | in the default build no action declares a network kind (only `fake.rs` `push`, kind `relay`, never configured, opens no socket), so the observer sees no attempt, offline or not; an action that did would be recorded, then stubbed | unchanged: the test proves the same before and after (no attempt from foundation actions; any attempt on an `ALLOWED` host for a declared kind). Attempts are recorded before the stub decision, so the hosts-vs-ALLOWED assertion is intact; a real curl behind a future adapter gets `200` then EOF and reports a network error, the test reads hosts only. `check_6_network_cut` and other Cut starts unchanged | none; `ALLOWED` unchanged |
| `diff_summary.rs` (Cut, line 339) | no attempt asserted | unchanged | none |
| `sandbox.rs` (Cut, lines 323, 337) | `take() == []` | unchanged | none |
| `mcp.rs` (Cut, line 368) | at most one attempt | unchanged | none |
| `network.rs` (Cut x2, Open x1 at line 78) | `open_mode_records_and_forwards` forwards to a local listener | unchanged (loopback forwarded, RG-ST212-4); new tests added (rules 1 to 3, 5, 7, 9, 14, 16, 18); the live self-test uses `start_live()` | additions |
| `support/mod.rs` | `pub mod network;` | unchanged | none |
| `crates/calendar/tests/google.rs` | greps URLs only, no Observer | unchanged | none |
| Adapter stories (calendar, later ones) | assert through Observer that traffic IS recorded | still true: recording happens before the stub decision | none |

Grep basis: `rg "Observer|Mode::Open|support::network" crates` lists exactly these files; each use read before this table.

## Sign-off

Signed 2026-12-21 (pilot), including the double-condition lines of `signature_delta.md`.
