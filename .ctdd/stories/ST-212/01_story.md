# ST-212 — The proxy observer opens no outside connection in the default suite

Full cycle (decision below). Owner: story session; pilot signature before merge (mandatory stop 1). Nothing is implemented in this phase.

## Need

`Observer::start(Mode::Open)` (`crates/cli/tests/support/network.rs`) records the target of each CONNECT or absolute-URI request, then **really connects** to it (`TcpStream::connect((host, port))`). So today `cargo nextest run -p anvil` talks to `oauth2.googleapis.com:443` and `www.googleapis.com:443` (calendar.rs: 13 Open starts, fake curl). Conformance `check_6_network_open` sees no attempt in the default build (no action declares a network kind: only `fake.rs` `push`, kind `relay`, never configured, opens no socket), so it proves the same before and after (amended by I-1); it is vacuous until an adapter declares a kind, which is not this story's to fix (the file is frozen and unedited). Consequences: the suite depends on the machine's network (offline, a captive portal or a firewall changes what the tests see), a test run sends packets to a third party, and a future adapter story adds a new real host to every developer's run.

**Limit, stated up front (pilot rule):** the proxy observer is not proof that the whole suite is network-isolated. It sees only clients that honour the proxy variables; a client that ignores them goes around it (the existing CONTRIBUTING.md sentence). The exit of this story is: *the observer opens no outside connection for the traffic it sees*, plus the offline run and the live-network switch. It does not claim that no test process reaches the network.

What the tests prove must stay: which hosts the binary tries to reach, through the proxy, with the scrubbed environment. None of it needs the real host: the fake curl of calendar.rs reads only the `200` line of the CONNECT reply, then answers from files; the conformance test checks only `at.host` against `ALLOWED`.

## Acceptance criteria

- AC-1. In `Mode::Open`, a target that is not loopback is recorded exactly as today, then the CONNECT is completed against a **local stub** (reply `200`, tunnel closed); no socket is opened to the target, its name is never resolved by the observer (amended by I-4: design property, checked by grep at review).
- AC-2. Loopback targets are still forwarded for real (the observer's own self-test keeps its local listener).
- AC-3. `ANVIL_LIVE_NETWORK=1` restores real forwarding; a test that truly needs a real host sits behind it with `#[ignore = "<reason>"]` and a story id. None exists today; one ignored self-test proves the switch.
- AC-4. Guard tests in `crates/cli/tests/network.rs` fail if Open mode connects to a non-loopback target without the variable (a `.invalid` name and a TEST-NET address); "never connects" (amended by I-4).
- AC-5. The observer API (`Observer::start`, `env`, `take`, `Attempt`, `Mode`) keeps its exact signatures; `ALLOWED` rows and the 13 calendar Open tests, `check_6_network_open`, `check_6_network_cut` and every Cut caller pass unchanged.
- AC-7. Neither the story, the amendment nor the PR presents the proxy alone as isolating the suite (limit above, repeated in the "Network clients" text).
- AC-6. `CONTRIBUTING.md` ("Network clients") and the doc comments of `network.rs` state the new semantics (`amendment.md`).

## Scope

In: `crates/cli/tests/support/network.rs` (serve path of Open, private helpers, doc comments), `crates/cli/tests/network.rs` (new tests), `CONTRIBUTING.md` ("Network clients"), this story. Out: every other test file (no edit; behaviour table in `amendment.md`), the binary, `ALLOWED`, the Cut mode, clients that ignore the proxy variables (still outside the observer, as documented), CI configuration.

## Cycle decision: FULL

The light cycle (`docs/decisions/light-cycle.md`) requires size S or M, zones `Gen`/`Std`, and no frozen contract. Here:

- `crates/cli/tests/support/network.rs` is named in the frozen contract ("Test tooling under `crates/cli/tests/support/`", CONTRIBUTING.md line 105), and so is the "Network clients" section it points to. Editing the section is a **foundation amendment**, and the contract is thawed only for the engine-first rebuild (a change "states itself and its migration in its PR"). That alone excludes the light cycle.
- `scripts/full-paths.toml` lists no file of this story; the Full zone follows from `zones.toml` (a file not listed gets Full, so the story ships no `zones.toml` (none exists in the repo; `CONTRIBUTING.md` and `support/network.rs` stay Full by omission, and the pilot signs the amendment anyway; amended by I-13)).
- Size M, but one change in a Full zone → full cycle. Reviews: the devil's advocate pass is on the plan (policy since 2026-12-08), the code is merged on local checks green plus the pilot's signature.

**Mandatory stop 1: pilot signature before merge** (contract amendment). Stop 2 (optional): none.

## Files and zones

| File | Zone | Change |
|---|---|---|
| `crates/cli/tests/support/network.rs` | Full (frozen contract, no zones.toml entry) | Open serve path, doc comments |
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

## Questions to the pilot

1. Sign the amendment of "Network clients" (`amendment.md`: a, b)? Recommendation: sign.
2. Conformance `check_6_network_open` sees no attempt in the default build (no action declares a network kind). A future adapter whose real curl goes through Open gets `200` then EOF (TLS fails); the test reads hosts only. Accept? Recommendation: accept (amended by I-1; the earlier wording claimed a real curl/TLS path that never runs).
3. Stub answers: `200` + close for CONNECT, `502` empty for plain HTTP, no TLS. Accept? Recommendation: accept.
4. `ALLOWED` meaning clarified to "hosts an action may try". Accept? Recommendation: accept.
5. Loopback = literal `localhost` (ASCII case-insensitive), an IP literal that is loopback after canonicalisation (127.0.0.0/8, `::1`, IPv4-mapped forms); the upstream connect uses the decided address (amended by I-2). Accept?
6. A loopback listener is trusted not to forward outside (amended by I-3). Accept?
7. Optional re-run of the test binary with `ANVIL_LIVE_NETWORK=0` to cover "any other value" (I-9, ~10 lines). Add? Recommendation: add.

## Interaction with ST-207 (PR #521, `crates/cli/tests/ai_live.rs`)

Read on `origin/story/st-207-adapter`: steps 1, 3 and 4 start `Observer::start(Mode::Open)`; steps 0 and 2 start `Mode::Cut`. Steps 3 and 4 are already gated by `ANVIL_LIVE_PAID` (`paid_gate(step)`, value exactly the step number).

Agreed wording (to be adopted by ST-207):

- Steps 1, 3 and 4 need `ANVIL_LIVE_NETWORK=1` to reach outside. A helper `live_network_gate()` in `ai_live.rs` returns early with a printed reason unless `std::env::var("ANVIL_LIVE_NETWORK") == Ok("1")` (same pattern as `paid_gate`); it only reads, it never sets. Steps 3 and 4 need both gates (`ANVIL_LIVE_NETWORK=1` and `ANVIL_LIVE_PAID=<step>`).
- Steps 0 and 2 (`Mode::Cut`) stay without outside network and need neither variable for the network.
- The live switch is set by the person in the shell for the run; a test cannot enable it for the rest of the suite (no `set_var`, RG-ST212-17). The observer reads it at `Observer::start`, so under it every `Mode::Open` observer of that process forwards outside: a live run is `--ignored <step>` only, never the default suite.
- Merge order: ST-212 first is preferred, ST-207 may land first. If ST-207 lands first, its steps work with the old observer (it always forwards) and the gate is harmless; once ST-212 lands they keep working only with the variable set (without it the stub answers `200` then closes and `claude` reports a connection error). If ST-212 lands first, steps 1, 3 and 4 get the stub until ST-207's gate is in place and the variable is set: they fail loudly and spend nothing, since steps 3 and 4 also need `ANVIL_LIVE_PAID`.
- The proxy observer proves which hosts the binary tries; it cuts nothing for a client that ignores the proxy. Steps 1, 3 and 4 do not claim network isolation of the suite.

