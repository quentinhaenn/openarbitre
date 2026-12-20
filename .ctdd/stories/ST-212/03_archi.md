# ST-212 — Architecture

One file changes in code: `crates/cli/tests/support/network.rs`.

- `Observer::start` reads `ANVIL_LIVE_NETWORK` once (`std::env::var("ANVIL_LIVE_NETWORK").as_deref() == Ok("1")`) and passes a private `live: bool` to `serve` (the closure already copies `mode`; `Mode` itself is unchanged, so the public API is).
- `serve` keeps: read request line, `target()`, record the attempt, `Cut` returns. New decision after recording: `upstream = loopback(&attempt.host) || live`. If true, today's path (connect, write `200`, pipe). If false: write the stub reply (`200` for CONNECT, `502` empty for plain HTTP) to the client, shut the socket down, return. No listener, no second thread, no counter: the serving thread **is** the stub.
- `loopback(host)`: `host == "localhost"`, or `host.parse::<IpAddr>()` with `is_loopback()` (covers `127.0.0.0/8` and `::1`). A name that is not an IP and not `localhost` is outside (never resolved).
- Open + CONNECT + live: unchanged code, the only remaining `TcpStream::connect` on a request-derived host.
- Doc comments updated per `amendment.md`; a `//!` header added (the file has none).

Rejected: a real stub listener (a thread and a port for a result a closed socket gives); a counter exposed on `Observer` (changes the frozen API); a resolver hook (no such seam in std); seccomp or `unshare` (not portable to macOS, the pilot's machine).

Risks: (1) a future test that expects real data from an outside host silently gets EOF: it must use the live switch, and the guard tests document it; (2) a client that ignores the proxy still escapes (already documented, unchanged); (3) `localhost` inside a client that resolves it to `::1` while the listener is IPv4: unchanged behaviour (the observer does the connect by name as today); (4) the env var is read in the test process, not forwarded to the binary under test (the observer's `env()` does not export it).
