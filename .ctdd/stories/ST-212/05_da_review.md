# ST-212 — Independent devil's advocate pass (fresh agent)

Read against: `crates/cli/tests/support/network.rs`, the callers of `Observer` (`calendar.rs`, `conformance.rs`, `diff_summary.rs`, `sandbox.rs`, `mcp.rs`, `network.rs`), `support/mod.rs`, `CONTRIBUTING.md` ("Network clients", line 105), `AGENTS.md`. Documents only; nothing was run except `anvil module list` on the existing debug binary.

Counts: blocker 0, major 5, minor 8.

## Question 1 — does a test lose coverage?

### I-1 (major) The premise about `check_6_network_open` is false, so the amendment table describes behaviour that never happens

Attack. `01_story.md` and `amendment.md` say `check_6_network_open` "runs the real `curl` on every declared-network action", reaches "real TLS to Google", and after the change "curl gets `200` then EOF, handshake fails (exit 35/56), actions return a network error". Checked: the only `requires_network` outside tests is `fake.rs:106` (`push`, kind `relay`, "never configured": it never opens a socket). No real action declares `calendar`/`ai`. `anvil module list` on the current binary lists no action with `requires_network`. The test calls every action with a minimal input, and `plan calendar refresh` with no account makes no call (`cal-ghost`/`cal-none` show "no credential, no call"). So the Open loop sees `take()` empty today, online or offline; the assertion `for at in o.take()` is vacuous today and stays vacuous after. What it still proves, before and after: no foundation action tries the network (first `assert!(o.take().is_empty())`), and any attempt that does appear is on an `ALLOWED` host for a declared kind. Nothing is lost by ST-212 (no curl, no stub is involved), but the story must not claim an exercised curl/TLS path, and Question 2 to the pilot is moot.

Fix. Replace the conformance row of the table and Question 2 (exact text below). Add to the story that the check is vacuous in the default build until an adapter declares a network kind, and that this is not ST-212's to fix (the file is frozen and unedited). Accept the finding, with the text change.

Replacement, `amendment.md` table row for `conformance.rs`:
`| conformance.rs check_6_network_open | in the default build no action declares a network kind, so the observer sees no attempt (offline or not); an action that did would be recorded, then stubbed | unchanged: attempts are recorded before the stub decision, so the hosts-vs-ALLOWED assertion is intact; a real curl behind a future adapter gets 200 then EOF and reports a network error, the test reads hosts only | none; ALLOWED unchanged |`

Replacement, `01_story.md` Question 2: `2. Conformance check_6_network_open sees no attempt in the default build (no action declares a network kind). A future adapter whose real curl goes through Open gets 200 then EOF (TLS fails); the test reads hosts only. Accept? Recommendation: accept.`
Replacement, `01_story.md` Need, last sentence of paragraph 1: drop "conformance `check_6_network_open`, which runs the real `curl` on every declared-network action" and write "the calendar tests (13 Open starts, fake curl)". Same for the "conformance test checks only `at.host`" sentence: keep, it is true.

### I-1b (minor, accept) Calendar tests lose nothing
The fake curl reads only the status line (`read -t 5`), then `cat`s a file. Offline today there is no `200` and the tests still pass because `FAKE_NEED_TUNNEL` is set only in the Cut test; online the real forward to googleapis ran for nothing. After: `200` always, same attempts, same counts (`seen.len() == argv count` still holds: the attempt is pushed before the reply). No assertion depends on bytes from the real host. Confirmed no coverage loss. One consequence to state: the Cut test (`case_46`) remains the only test of the "no `200`" path; keep it unchanged.

## Question 2 — can loopback forwarding be abused?

Walked each form through the current `target()` and the planned `loopback()`:

| Input | Parsed host | `loopback()` as planned | Verdict |
|---|---|---|---|
| `localhost.evil.com`, `127.0.0.1.nip.io`, any name | the name | false (not IP, not `localhost`) | stubbed, never resolved. Safe |
| `LOCALHOST`, `Localhost` | as sent | false (case-sensitive `==`) | stubbed: safe but a legit test silently loses forwarding (I-10) |
| `localhost.` | `localhost.` | false | stubbed, as the spec says |
| `::ffff:8.8.8.8` / `[::ffff:8.8.8.8]:443` | v6 mapped | `Ipv6Addr::is_loopback` = `::1` only: false | stubbed. Safe |
| `::ffff:127.0.0.1` | v6 mapped | false | stubbed (fail-safe); see predicate below |
| `0.0.0.0`, `[::]` | unspecified | false | stubbed. Safe |
| `2130706433`, `0x7f.1`, `127.1`, `0177.0.0.1` | not a `IpAddr` parse | false | stubbed. Safe (std parses strict dotted decimal only) |
| `127.0.0.1.` (trailing dot) | not an IP | false | stubbed |
| `http://127.0.0.1@evil.com/` | `127.0.0.1@evil.com` (no `:`) | false | stubbed. Safe |
| `http://evil.com:80@127.0.0.1/`, `http://127.0.0.1:80@evil.com/` | `target()` returns `None` (`80@...` fails `parse`) | n/a | no record, no reply, connection dropped. Safe |
| `http://u:p@127.0.0.1:80/` | `u:p@127.0.0.1` | false | stubbed (a loopback userinfo URL loses forwarding; acceptable) |
| `fe80::1%lo0`, `::1%lo0` | zone fails `IpAddr` parse | false | stubbed. Safe |
| `127.0.0.53`, any `127/8` | loopback | true | forwarded (local only) |
| non-default ports | any | irrelevant to the predicate | forwarded for loopback |

The planned predicate is on the parsed literal and never resolves a name: good. Two real gaps, plus one structural:

### I-2 (major) Forwarding to `localhost` re-resolves the name; the connect must use the parsed address
Attack. `03_archi.md` keeps `TcpStream::connect((attempt.host.as_str(), port))` for the forwarded case. For the literal `localhost` that goes through `getaddrinfo`: `/etc/hosts` edited, a resolver search domain, or a VPN/DNS agent can map `localhost` to a non-loopback address, and the test run then connects outside while the predicate said "loopback". The decision and the connect must be on the same value.
Fix. Decide once, connect to what was decided: `fn loopback_addr(host) -> Option<IpAddr>`: `localhost` (ASCII case-insensitive, exact, no trailing dot) maps to `127.0.0.1` (then `::1` as a second try if the first fails); otherwise `host.parse::<IpAddr>()` kept only if `ip.to_canonical().is_loopback()`; the returned canonical `IpAddr` is what `TcpStream::connect(SocketAddr::new(ip, port))` receives. In live mode only, `connect((host, port))` by name as today. `to_canonical` is stable (rust-version 1.99). Mapped `::ffff:127.0.0.1` is then forwarded to `127.0.0.1` (canonical), `::ffff:8.8.8.8` stays stubbed.
Recommended exact predicate (replace the `loopback(host)` bullet of `03_archi.md`): "`loopback_addr(host) -> Option<IpAddr>`: `Some(127.0.0.1)` when `host.eq_ignore_ascii_case("localhost")`; else `host.parse::<IpAddr>()` and `Some(ip.to_canonical())` iff `ip.to_canonical().is_loopback()` (127.0.0.0/8, `::1`, and IPv4-mapped forms of them); `None` otherwise. A name is never resolved on the stub path. The upstream connect uses the returned address, never the host string."
Amendment text (a), new bullet: replace "(`localhost`, `127.0.0.0/8`, `::1`)" by "(the literal `localhost`, an IP literal in `127.0.0.0/8` or `::1`, or the IPv4-mapped form of one; no other name is resolved to decide)". Add a spec rule and tests: `CONNECT [::ffff:8.8.8.8]:443`, `CONNECT 0.0.0.0:443`, `CONNECT 2130706433:443` (stubbed, `200`, attempt recorded), `CONNECT [::ffff:127.0.0.1]:<port>` (forwarded to the local listener). Accept.

### I-3 (minor) A loopback listener that itself forwards outside defeats the stub
Attack. A test stub, a dev proxy (Squid, cntlm, an `ssh -D` on `127.0.0.1:1080`) or a local VPN client listening on loopback is forwarded to for real, and may reach outside. No predicate can see that. Today's tests only forward to listeners they bind themselves.
Fix. One sentence in the amendment bullet: "A loopback listener is trusted not to forward outside; a test that binds one is responsible for that." No code. Accept with the sentence.

### I-4 (minor) Structural: nothing proves the name is not resolved
Attack. AC-4 says the guard fails if Open mode "ever resolves or connects". A mutation `let _ = (host, port).to_socket_addrs(); stub()` leaves both guard tests green (`.invalid` gives NXDOMAIN, the stub still answers); only the connect is observable. The T-5 `sandbox-exec` profile denies `remote ip` traffic of the process, but the name lookup goes through the mDNSResponder socket, outside that rule, so it would not catch it either. A DNS query leaks the hostname to the resolver, which is part of what the story promises not to do.
Fix. Reword AC-4 and RG-ST212-1: "fails if Open mode connects to a non-loopback target without the variable"; keep "never resolved" as a design property verified at review by the grep `to_socket_addrs|connect\(\(|ToSocketAddrs|lookup` on `support/network.rs`, with the only hits being the loopback (by `SocketAddr`) and the `live` branches; put that grep output in the PR (extend rule 13). Reword the sandbox line of the plan: "proves no outside connect, not no lookup". Accept.

### I-5 (minor, accept) Port and host-header tricks
Ports are not restricted for loopback; the target is the request line, the `Host` header is ignored: both fine. A second request pipelined on the same connection after a loopback CONNECT is opaque bytes to the loopback listener: no escape unless the listener is a proxy (I-3).

## Guard and test strength

### I-6 (major) Rules 1 and 14 can pass vacuously on a timeout
Attack. The existing `connect()` helper does `s.read(&mut buf).unwrap_or(0)`: a timeout, a reset and a clean EOF all become "empty". Rule 14 says "read returns 0 or error": a stub that never closes (thread parked, socket open) makes the read time out (`WouldBlock`/`TimedOut`) and the test passes. Same for "then EOF within 2 s" of rules 1 to 3. A stub that forgets `shutdown`/drop is not caught.
Fix. In `read_until_eof` (T-1), `set_read_timeout(2 s)` and treat `ErrorKind::WouldBlock | TimedOut` as a failure of the test (`panic!("stub kept the tunnel open")`); EOF means `Ok(0)`; `ConnectionReset` counts as closed only for the byte written after the reply. Rule 14 must first assert the first line is `200` (else it passes on old code, where the client sees EOF because the connect failed), then write one byte, then expect `Ok(0)` or `ConnectionReset/BrokenPipe`, never a timeout and never data. Edit `02_specs.md` rules 1 and 14 accordingly: "EOF (`read` returns `Ok(0)`, not a timeout)". Accept.

### I-7 (major) Stub reply racing a TCP reset (order of drain, reply, close)
Attack. `serve` returns right after `Cut`; the header drain loop sits after it. `03_archi.md` says the stub decision is taken "after recording" without placing it relative to the drain loop. Closing a socket with unread bytes in its receive buffer sends RST, which can destroy the `200` before the client reads it (the existing test comment on Cut: "a later fragment would be reset" is the same effect). Real `curl` and the fake curl both send CONNECT then wait, but a client that pipelines the ClientHello makes `early` non-empty. Flaky `200` is exactly the failure mode rules 1 to 3 would show under load.
Fix. Stub path order, stated in `03_archi.md`: record, drain headers (existing loop), write the reply, `shutdown(Write)`, then read and discard until EOF or a 100 ms read timeout, then drop. The `early` bytes are discarded, never forwarded. For the plain-HTTP `502`: `Content-Length: 0` and `Connection: close`. Add to RG-ST212-14. Accept.

### I-8 (minor) Rule 5 is not red on the old code, and its "arrival order" is racy
Attack. The attempt is pushed before the connect, so `take()` of one or two CONNECTs to outside targets is already green on old code unless the test also asserts the `200`; plan T-1 claims rule 5 is red. The accept thread spawns a thread per connection, so two parallel clients have no defined arrival order.
Fix. `stub_adds_no_attempt` connects sequentially (read the reply of the first before the second connection) and asserts the `200` for each. Say rule 5 is "green on old code except its `200` assertions", fix the T-1 sentence. Accept.

### I-9 (minor) The `== "1"` switch cannot fail in default runs
Attack. Mutation `is_ok()` or `== Ok("0")`-style variants of the `live` read survive: rules 1 to 3 only cover "unset". Specs rule 6 admits it. A one-line refactor would allow a test but needs a new `pub` item (rule 9 forbids).
Fix. Accept the gap, say so in the PR ("`live` parse: unset side covered, `1` side manual"); do not add a process-wide `set_var`. Optionally a test re-running its own binary (`std::env::current_exe()` with `ANVIL_LIVE_NETWORK=0`, `--exact open_mode_stubs_a_name_that_cannot_resolve`) covers "any other value": cheap, no new `pub`. Recommend adding it (about 10 lines); reject if the pilot prefers less.

### I-10 (minor) `ANVIL_LIVE_NETWORK` is inherited by the binary under test
Attack. `support::cmd`/`on` do not `env_clear`: a shell exporting `ANVIL_LIVE_NETWORK=1` for the live run passes it to every spawned `anvil` and fake curl. Nothing reads it today (grep over the repo: no hit outside ST-212), `Observer::env()` does not export it, so no leak by design; the risk is a future story reading it.
Fix. Add to the architecture risk (4): "the observer reads it in the test process only; the binary must never read it (none does; grep in the PR)". Do not edit `support/mod.rs`. Accept as is.

### I-11 (minor) Case: `localhost` in upper case
See I-2: `eq_ignore_ascii_case` removes the surprise; DNS is case-insensitive. Included in the predicate above.

## Process and documents

### I-12 (major) `amendment.md` (b) has an empty `//!` block, so T-3 "verbatim" cannot be applied
Attack. The AFTER of (b) is an empty fenced block (the header text was lost). The coder or S would invent it, and RG-ST212-13 says "applied verbatim".
Fix. Replace the empty block with: 
```
//! Local proxy that records every connection attempt of the processes under test (CONTRIBUTING.md,
//! "Network clients"). Open mode forwards loopback targets and stubs every other one (`200` then
//! close for CONNECT, `502` for plain HTTP): no name is resolved, no outside socket is opened,
//! unless `ANVIL_LIVE_NETWORK=1` is set in the test process (hand runs only, ST-212).
```
Accept.

### I-13 (minor) `zones.toml` is promised, planned nowhere
`01_story.md` says the story "ships a `zones.toml` listing only `CONTRIBUTING.md` as Std, if the pilot agrees", but the Files table, the plan and the pilot questions have no such task. Either add a question 8 and a T-3 line, or delete the sentence (recommend: delete, `CONTRIBUTING.md` already gets Full by omission and the pilot signs the amendment anyway). Accept.

## Estimates and wrong cases

Estimates are fair (S/M for ~40 lines plus ~10 tests); add 10 minutes to T-1 for I-6/I-7 (timeout-aware helper, drain order). Wrong cases T-4 (i) to (iv) are right; add (v) drop the `eq_ignore_ascii_case`/canonical handling and watch the mapped-address test fail, (vi) keep the stub but skip the drain and look for flaky `200` in 50 loops (`for i in $(seq 50)`), (vii) a stub that never closes: rule 14 must fail (I-6). The "Extra wrong case" (variable set in the shell) correctly fails loudly, not vacuously: `.invalid` yields no `200`.

## Verdict

Go after amendments: no blocker. Apply I-1, I-2, I-6, I-7, I-12 (major) before T-1; I-4 wording, I-8, I-13 and the I-3/I-10 sentences are one-line edits. The design (decide on the parsed literal, never resolve, record before stubbing, single `live` branch) holds against every address form tried; its weak points are the connect-by-name for `localhost` and tests that a hung stub would pass.

## Disposition of the independent pass

Verified first: the only non-test `requires_network` is `crates/cli/src/wiring/fake.rs:106` (`push`, kind `relay`, never configured, no socket); `check_6_network_open` loops only over `o.take()`; `support::cmd` does `env_remove` of two variables, no `env_clear`; no `zones.toml` exists in the repo.

| I-n | Decision | Where applied or reason |
|---|---|---|
| I-1 | accept | 01 Need + Q2; 02 design answers + rule 12; amendment table row of `check_6_network_open` (same proof before and after) |
| I-1b | accept | amendment calendar row (attempt pushed before reply; `case_46` sole no-`200` test) |
| I-2 | accept | 02 loopback def + rule 15; 03 `loopback_addr` + connect on the decided `SocketAddr`; 04 T-2, wrong case (v); amendment (a) loopback wording |
| I-3 | accept | 02 design answers; 03 risk 5; amendment (a) sentence |
| I-4 | accept | 01 AC-1/AC-4 ("never connects"); 02 design answers (grep at review, rule 13); 04 T-3, sandbox note |
| I-5 | accept | no change needed (confirmed; covered by I-3) |
| I-6 | accept | 02 rules 1, 2, 14; 04 T-1 helper (timeout panics, `Ok(0)`), wrong case (vii) |
| I-7 | accept | 02 rule 14 stub order; 03 serve path; 04 T-2, wrong case (vi) |
| I-8 | accept | 02 rule 5 (sequential, asserts `200`); 04 T-1 red list |
| I-9 | accept (optional test kept, pilot may drop) | 02 rule 16; 01 Q7; PR note on the `1` side |
| I-10 | accept | 03 risk 4 |
| I-11 | accept | folded into I-2 (`eq_ignore_ascii_case`) |
| I-12 | accept, with a nuance | the block was not empty in the file read (a 4-line text existed); replaced by the DA's supplied 4-line text |
| I-13 | accept (delete the sentence) | 01 Cycle decision and Files table: no `zones.toml` |

Rejected: none.
