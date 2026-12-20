# ST-212 — Specs

Rules `RG-ST212-n`, in `crates/cli/tests/network.rs` unless stated. "Stub reply" = the bytes `HTTP/1.1 200 Connection Established\r\n\r\n`. "Outside" = not loopback. Loopback = host `localhost`, an IPv4 literal in `127.0.0.0/8`, or `::1`.

| Id | Rule | Test (wrong case it must fail on) |
|---|---|---|
| 1 | Open, `CONNECT nowhere.invalid:443`: reply first line `HTTP/1.1 200 Connection Established`, then EOF (read returns 0) within 2 s; `take()` = `[Attempt{host:"nowhere.invalid", port:443}]`. The name is never resolved. | `open_mode_stubs_a_name_that_cannot_resolve`; old code fails (DNS error, no `200`). |
| 2 | Open, `CONNECT 192.0.2.1:443` (TEST-NET-1): `200` within 2 s, then EOF; `take()` = `[Attempt{host:"192.0.2.1", port:443}]`. | `open_mode_stubs_an_unroutable_address`; old code hangs or refuses. |
| 3 | Open, outside absolute-URI request `GET http://nowhere.invalid:8080/x`: reply first line `HTTP/1.1 502 Bad Gateway`, header `Content-Length: 0`, connection closed; `take()` = `[Attempt{host:"nowhere.invalid", port:8080}]`. | `open_mode_answers_plain_http_with_502`. |
| 4 | Open, loopback target: forwarded to the real local listener, reply `200`, bytes both ways (existing `open_mode_records_and_forwards` unchanged and green); same for `localhost:<port>`. | existing test + `open_mode_forwards_localhost`. Wrong case: stub everything, the listener never gets a connection. |
| 5 | A stubbed attempt yields exactly one `Attempt` (the stub adds none); two CONNECTs to different outside targets give two attempts in arrival order. | `stub_adds_no_attempt`. |
| 6 | `ANVIL_LIVE_NETWORK=1` (exactly `1`) in the test process at `Observer::start` selects real forwarding of outside targets; any other value or unset selects the stub. No in-process test sets the variable (process-wide, racy across test threads): the unset side is rules 1 to 3; the `1` side is rule 7, run by hand. | rules 1 to 3 (wrong case: `live` always true makes rule 1 fail); rule 7. |
| 7 | The live self-test `live_open_mode_reaches_the_real_network`: `#[ignore = "real network: needs ANVIL_LIVE_NETWORK=1 and internet (ST-212)"]`; it panics at once with a clear message if the variable is not `1`; with it, `CONNECT example.com:443` gets `200` and the TCP tunnel carries bytes. Run by hand only, in no pipeline. | manual; wrong case: run `--include-ignored` without the variable, it must fail, not pass vacuously. |
| 8 | Cut mode unchanged: attempt recorded, connection closed with no reply (existing `cut_mode_records_and_refuses`). | existing tests. |
| 9 | API frozen: `Observer::start: fn(Mode) -> Observer`, `Observer::env: fn(&Observer) -> Vec<(OsString, OsString)>`, `Observer::take: fn(&Observer) -> Vec<Attempt>`; `Attempt {host: String, port: u16}`, `Mode {Open, Cut}` with derives `Debug, Clone, Copy, PartialEq, Eq` (`Attempt`: `Debug, Clone, PartialEq, Eq`). No new `pub` item in `support::network`. | `observer_api_is_unchanged`: binds the three fn pointers to those exact types and builds `Attempt`, `Mode` literally. |
| 10 | `env()` unchanged: `HTTP_PROXY`, `HTTPS_PROXY`, `ALL_PROXY` (both cases) = `http://127.0.0.1:<port>`; `NO_PROXY`/`no_proxy` empty (existing `env_points_every_client_at_the_proxy`). | existing. |
| 11 | Callers: `calendar.rs` (13 Open starts), `conformance.rs` (`check_6_network_open`, `check_6_network_cut`, other Cut starts), `diff_summary.rs`, `sandbox.rs`, `mcp.rs` pass with no edit, with the machine's outside network unreachable. Verified by the offline run of the plan (T-5), not by a unit test. | T-5 run; wrong case: reinstate `TcpStream::connect((host, port))` for outside targets and watch rules 1 and 2 fail. |
| 12 | `ALLOWED` rows keep their meaning: "hosts an action may *attempt* for a declared kind", seen at the proxy; they no longer imply the host is reached. `check_6_network_open` is unedited. | T-5 run + doc (amendment (a)). |
| 13 | Doc: `amendment.md` text is applied verbatim to `CONTRIBUTING.md` and `support/network.rs`; no other doc mentions open-mode forwarding (grep `forward` in `CONTRIBUTING.md docs/ crates/cli/tests/support`). | review (phase 8) with the grep output in the PR. |
| 14 | Stub tunnel closes the connection in both directions after the reply: a client that writes after the reply gets a reset or EOF, never data; the observer thread ends (no thread left after the client closes). | `stub_closes_the_tunnel`: write 1 byte after `200`, read returns 0 or error. |

Literals: timeouts 2 s on the client side of the tests (`set_read_timeout`). Port of `nowhere.invalid`/`192.0.2.1`: 443; plain http: 8080. `.invalid` is reserved by RFC 6761 (never resolves); `192.0.2.0/24` by RFC 5737 (never routed).

## Design answers (recommendations, for the pilot)

- TLS: the stub does none. The calendar tests never speak TLS (fake curl: CONNECT, read the status line, `cat` a file). Only the conformance run uses the real `curl`; it gets `200` then EOF, TLS handshake fails, the action returns a network error, and the test only reads hosts. Nothing to present a certificate for.
- Answer: `200` + close for CONNECT; `502` + empty body for plain HTTP. Not a canned success: a client must never believe it reached Google.
- Guard detection without seccomp or counters: two targets that **cannot** be reached from any machine (`.invalid`, TEST-NET-1). Old code fails them (DNS error or hang); new code answers `200`. A real outside connect is therefore impossible to hide: it either times out the test or fails it. The only route out is the single `if live` branch, covered by rule 6.
- `ALLOWED` rows: kept, meaning clarified (rule 12).
- Frozen contract tests: the observer API does not change (rule 9); `conformance.rs` is not edited.
