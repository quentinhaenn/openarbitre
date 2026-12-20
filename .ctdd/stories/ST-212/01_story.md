# ST-212 — The default test suite never opens a connection to an outside host

Full cycle (decision below). Owner: story session; pilot signature before merge (mandatory stop 1). Nothing is implemented in this phase.

## Need

`Observer::start(Mode::Open)` (`crates/cli/tests/support/network.rs`) records the target of each CONNECT or absolute-URI request, then **really connects** to it (`TcpStream::connect((host, port))`). So today `cargo nextest run -p anvil` talks to `oauth2.googleapis.com:443` and `www.googleapis.com:443` (calendar.rs: 13 Open tests; conformance `check_6_network_open`, which runs the real `curl` on every declared-network action). Consequences: the suite depends on the machine's network (offline, a captive portal or a firewall changes what the tests see), a test run sends packets to a third party, and a future adapter story adds a new real host to every developer's run.

What the tests prove must stay: which hosts the binary tries to reach, through the proxy, with the scrubbed environment. None of it needs the real host: the fake curl of calendar.rs reads only the `200` line of the CONNECT reply, then answers from files; the conformance test checks only `at.host` against `ALLOWED`.

## Acceptance criteria

- AC-1. In `Mode::Open`, a target that is not loopback is recorded exactly as today, then the CONNECT is completed against a **local stub** (reply `200`, tunnel closed); no socket is opened to the target, its name is not resolved.
- AC-2. Loopback targets are still forwarded for real (the observer's own self-test keeps its local listener).
- AC-3. `ANVIL_LIVE_NETWORK=1` restores real forwarding; a test that truly needs a real host sits behind it with `#[ignore = "<reason>"]` and a story id. None exists today; one ignored self-test proves the switch.
- AC-4. Guard tests in `crates/cli/tests/network.rs` fail if Open mode ever resolves or connects to a non-loopback target without the variable (a `.invalid` name and a TEST-NET address).
- AC-5. The observer API (`Observer::start`, `env`, `take`, `Attempt`, `Mode`) keeps its exact signatures; `ALLOWED` rows and the 13 calendar Open tests, `check_6_network_open`, `check_6_network_cut` and every Cut caller pass unchanged.
- AC-6. `CONTRIBUTING.md` ("Network clients") and the doc comments of `network.rs` state the new semantics (`amendment.md`).

## Scope

In: `crates/cli/tests/support/network.rs` (serve path of Open, private helpers, doc comments), `crates/cli/tests/network.rs` (new tests), `CONTRIBUTING.md` ("Network clients"), this story. Out: every other test file (no edit; behaviour table in `amendment.md`), the binary, `ALLOWED`, the Cut mode, clients that ignore the proxy variables (still outside the observer, as documented), CI configuration.

## Cycle decision: FULL

The light cycle (`docs/decisions/light-cycle.md`) requires size S or M, zones `Gen`/`Std`, and no frozen contract. Here:

- `crates/cli/tests/support/network.rs` is named in the frozen contract ("Test tooling under `crates/cli/tests/support/`", CONTRIBUTING.md line 105), and so is the "Network clients" section it points to. Editing the section is a **foundation amendment**, and the contract is thawed only for the engine-first rebuild (a change "states itself and its migration in its PR"). That alone excludes the light cycle.
- `scripts/full-paths.toml` lists no file of this story; the Full zone follows from `zones.toml` (a file not listed gets Full, so the story ships a `zones.toml` listing only `CONTRIBUTING.md` as Std, if the pilot agrees, and the test files as Std tooling; `network.rs` under `support/` stays Full by omission, being frozen).
- Size M, but one change in a Full zone → full cycle. Reviews: the devil's advocate pass is on the plan (policy since 2026-12-08), the code is merged on local checks green plus the pilot's signature.

**Mandatory stop 1: pilot signature before merge** (contract amendment). Stop 2 (optional): none.

## Files and zones

| File | Zone | Change |
|---|---|---|
| `crates/cli/tests/support/network.rs` | Full (frozen contract, omitted from zones.toml) | Open serve path, doc comments |
| `crates/cli/tests/network.rs` | Std | guard + stub + live tests |
| `CONTRIBUTING.md` | Std file, contract text | "Network clients" amendment |
| `.ctdd/stories/ST-212/*` | Gen | cycle files |
| calendar.rs, conformance.rs, diff_summary.rs, sandbox.rs, mcp.rs | untouched | behaviour table in `amendment.md` |

## Questions for the pilot

1. Stub shape: the serving thread itself answers `200` then closes (no second listener, no counter). OK, or do you want a real `127.0.0.1` stub listener the tunnel is piped to (more faithful, one more thread, lets a client read "something")? Recommendation: the thread itself.
2. Real `curl` (conformance `check_6_network_open`) gets `200` then EOF, so TLS fails (curl exit 35 or 56) and the action reports a network error; the test checks hosts only. Accept, or serve a canned TLS answer (impossible without a certificate the client trusts)? Recommendation: accept.
3. Absolute-URI plain HTTP to an outside host gets `502 Bad Gateway`, empty body. OK?
4. `localhost` and `127.0.0.0/8`, `::1` are loopback and forwarded. `localhost.` or a name resolving to loopback is not (stubbed). OK?
5. `ANVIL_LIVE_NETWORK` is read by the Observer, only the value `1` counts. OK? Should the ignored live test run in no pipeline at all (recommendation), or in a manual make target?
6. The "default suite with outside networking cut" check: automated by the two guard tests (names, TEST-NET), plus a manual `sandbox-exec` run in the plan (not CI). Enough, or do you want it scripted?
7. Contract line 105 unchanged (API unchanged); only the "Network clients" section changes. Confirm this is the amendment you sign.
