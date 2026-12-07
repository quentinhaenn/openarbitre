# Architecture: ST-30, multi-provider AI adapter

One new crate, `arbitre-ai`; one new wiring file; one first word. **No change to `arbitre-core`, `.github/`, `scripts/`, `.arbitre/`**, no frozen type, schema or id; **no new dependency** (default of A-1). Not a foundation amendment, no `ci-change` label. If Quentin picks an in-process HTTP client in A-1 (b or c), the amendment is a separate PR with the label, opened first, and this plan's T-3 changes (see A-1).

## Reuse (read before write)
- **The `Ai` port, `AiError`, `Network::Ai`, `Context.ai`** (`crates/core/src/{ai,catalog,module}.rs`): implemented, not touched. `AiError -> ActionError` and its four ids already exist (frozen text).
- **Out-of-catalogue first words** (`main.rs`: `mcp`, `status-line`, `serve`): `ai` is one more `if words.first() == Some(&"ai")` before the catalogue, as `status-line` is (ST-43). The core's `RESERVED_WORDS` (`catalog.rs`) is frozen and does not hold `status-line` either; INV-ST30-1 is protected by a cli test over `modules::ids`, not by the core.
- **`arbitre-sources` precedent** (`forge.rs`, `git.rs`): the I/O adapter calls the system tool (`gh`, `git`) through `std::process::Command`, with a deadline; a crate that depends on `arbitre-core` only. `arbitre-ai` does the same with `curl`.
- **`store::location`** (`crates/cli/src/store.rs`): the platform base directory logic (`HOME/Library/Application Support`, `XDG_DATA_HOME`). The base is extracted into `store::data_dir(env, os)` (visibility and a small extraction; behaviour unchanged, covered by the existing location tests) and reused for the device directory: a third copy is avoided.
- **`ARBITRE_CLAUDE`-style test seam** (ST-38a): an environment variable honoured only with `test-actions` replaces the binary (`ARBITRE_CURL`), the remote base URL (`ARBITRE_TEST_AI_ENDPOINT`) and the device directory (`ARBITRE_AI_DIR`); none is read in a shipped build (F-17).
- **The observer** (`tests/support/network.rs`) and **conformance `ALLOWED`** (`tests/conformance.rs`, "an adapter story adds its rows"): PROP-2 is proved with them, not with a new tool. `tiny_http` (already a workspace dependency, used by `serve`) is the provider stub for PROP-8/9 (dev-dependency of `arbitre-ai`).
- **`fake.rs`** (`test-actions` module, two instances): the vehicle for an action that declares `ai`, as `push` declares `relay`.
- **`std::io::IsTerminal`**: the terminal check, standard library.

## Target changes
| File | Change | Zone |
|---|---|---|
| `crates/ai/Cargo.toml` (new) | deps `arbitre-core`, `serde_json`; dev `tiny_http`, `arbitre-core` with `sim` | n/a |
| `crates/ai/src/lib.rs` (new) | `pub mod`s, `request(...)`, re-exports | Std |
| `crates/ai/src/provider.rs` (new) | `Provider`, table, `parse`, `port`, `Settings` (+ codec), `permitted` | Full |
| `crates/ai/src/consent.rs` (new) | `Consent`, `to_body`, `from_body`, `warning`, `confirmed`, `may_prompt`, atomic write, and read with owner, mode and symlink checks, of the two files | Full |
| `crates/ai/src/wire.rs` (new) | `Wire` bodies and answers (Anthropic, OpenAI-style), `curl_config`, status and exit mapping | Std |
| `crates/ai/src/adapter.rs` (new) | `Adapter` (`impl Ai`), the `curl` run with deadline | Std |
| `crates/cli/src/wiring/ai.rs` (new) | `run(args)` for `ai use|consent|revoke`, terminal gate, `ai::error`, device directory | Std |
| `crates/cli/src/main.rs` | `mod ai` (`#[path]`), one `if` for the first word | existing |
| `crates/cli/src/call.rs` | `ai: Some(&adapter)` instead of `None` | existing |
| `crates/cli/src/store.rs` | extract `data_dir` | existing |
| `crates/cli/src/wiring/fake.rs` | `ask` action on `fake-a`, `fake-b` (test-actions) | existing |
| `crates/cli/Cargo.toml` | dep `arbitre-ai`, test `ai` with `required-features` | n/a |
| `crates/cli/tests/ai.rs` (new), `crates/ai/tests/*.rs` | tests | tests |
| `crates/cli/tests/conformance.rs` | `ALLOWED` gets `("ai", "api.anthropic.com")`, `("ai", "api.openai.com")`, `("ai", "api.mistral.ai")` (the const is the declared extension point) | tests |
| `docs/decisions/ST-30-ai.md`, `CONTRIBUTING.md`, `docs/` user page | decision record; first word `ai`, variables `ARBITRE_AI_DIR`, `ARBITRE_CURL`, `ARBITRE_TEST_AI_ENDPOINT`, key variables, glossary rows (`provider`, `consent`), the consent limit | doc |

## Boundaries
- **`provider.rs` and `consent.rs` are pure** (strings and records in, results out); only the two read/write functions of `consent.rs` touch the disk, with the directory passed in. The rule `permitted` has no I/O and no environment: the adapter feeds it.
- **The adapter is the only place that starts `curl`**, and only after `permitted` and the request check. `wiring/ai.rs` never calls the network.
- **No surface sees the settings or consent**: they are not records, not actions; `call::call` only passes the adapter. A new action that wants the AI declares `ai` and reads `ctx.ai` (ST-31).
- **Modules depend on the foundation only**: `arbitre-ai` does not know any module; `arbitre` wires it.

## Data model
- `<device dir>/ai.json`: `{"model":"<id>","port":11434,"provider":"local"} (canonical JSON, sorted keys, `port` only for `local`; no URL is stored). 0600, directory 0700.
- `<device dir>/ai-consent.json`: `{"at":<unix ms>,"provider":"claude"}`. 0600. Written by `ai consent` only.
- Device dir: in a shipped build only `store::data_dir(env, os)/arbitre` (the directory of the default Store file). Not derived from `--store`.

## Flows
1. **Choose**: `arbitre ai use claude --model <id>` -> validate -> write `ai.json`.
2. **Consent**: `arbitre ai consent claude` -> not a terminal? refuse. Print `warning`; read a line; `confirmed`? write `ai-consent.json`.
3. **Call**: an action reads `ctx.ai` -> `Adapter::complete` -> read both files -> `permitted` -> request check -> key -> `curl` with the config on stdin -> status/exit mapping -> `{"text"}`.
4. **No consent / no settings / no key**: step 3 stops at `permitted` or the key, no process.

## Key decisions
- **System `curl`, not an HTTP crate** (A-1): the repository has no HTTP client in `Cargo.lock`; adding one is a foundation amendment (`reqwest` pulls `aws-lc-rs`, a C build, and `tokio`; `ureq` pulls a TLS stack) for a story whose first consumer is two stories away. `curl` honours the observer's proxy variables, so PROP-2 is checkable. Ceiling (`ponytail:` in `adapter.rs`): secret transport through a child process and a binary found at `/usr/bin/curl` then `PATH`; upgrade: `ureq` via a foundation amendment if ST-19 needs a client (swap the runner). Conditions on the default (second DA pass): config on stdin holds constants only and the body goes in a 0600 `O_EXCL` file (F-15); `-q` first, allow-listed child environment, curl stderr to null, `--proto-redir` (F-16); a port, not a URL (F-18). Earlier wording: swap `adapter.rs`'s runner for an in-process client when ST-19 brings one, the wire layer stays.
- **Settings in a device file, not an action** (A-2): an action is on the MCP surface; a provider an assistant can configure is an exemption an assistant can open (F-41).
- **"Local" is the constant `127.0.0.1` plus a stored port** (A-4, F-18): no URL parser, no `localhost` resolution, and remote endpoints are constants.
- **Consent is a typed provider name at a terminal** (A-5); the three limits (shell, pty, same-user file write) are documented, not hidden; files are trusted only if owned by the user and not group- or world-writable (F-17).
- **Consent read per call, files not records** (nothing synced, revoke at once).
- **Two wire formats cover four providers** (H-2).

## Alternatives rejected
- A catalogue action `ai.provider.set`: on the MCP surface (F-41).
- A `local: bool` stored flag: an assistant-reachable file could flip it; the destination is a code constant instead.
- A consent record in the Store: synced to other devices (consent is per device) and writable by actions.
- `reqwest` per the ST-01 table, now: C toolchain, `tokio`, a foundation amendment, for no consumer yet.
- A `Provider` trait with four implementations: one adapter, a table and two body builders (`AGENTS.md`: no trait with a single implementation).
- Keyring for keys: not in the lock either, and ST-01 itself records it needs a feature flag; environment variables are what the vendors' own tools use (A-6).

## Risks
- Real vendor wire formats are asserted from documentation, not exercised: one `#[ignore]` live test run by hand (DA F-13).
- `curl` availability and version differences (`--config -` and `--noproxy` are old, stable options).
- The first consumer (ST-31) will want richer requests (several messages): the request shape is add-only by design (RG-ST30-5, other keys ignored).
