<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/brand/anvil-banner-dark.jpg">
  <img alt="Anvil: software arbitration and invariant engine" src="docs/brand/anvil-banner.jpg">
</picture>

# Anvil

**Own the software your AI agents build, without drowning in it.** Anvil weighs your workload against your real capacity, brings you the decisions only you can make, and shows what changed and why. Local-first, in Rust.

- **What fits today?** Your tasks against the capacity you set, per day. When a day overflows, Anvil proposes what stays and what moves; you decide. Planned work becomes focus blocks in Google Calendar.
- **What needs you?** One queue for the decisions and permissions your agents wait for. Routine progress stays out of it.
- **What changed, and why?** Pull requests read as decisions rather than raw diffs, rules checked against the code, and a memory of past decisions linked to the files they concern.

Direction, priorities and scope: [docs/product-direction.md](docs/product-direction.md). Positioning: [docs/positioning.md](docs/positioning.md).

> **Status: early, used by its author, under an engine-first rebuild** ([docs/decisions/engine-first-refonte.md](docs/decisions/engine-first-refonte.md)). Commands, records and screens may change, GitHub workflows are off, and there is no release: build it from source. Developed on macOS; presence proofs, and so every pilot-only action that needs one, work only there.

## Principles

- **Independent of any AI.** Agents and assistants reach it through the CLI and MCP; the engine's checks run without a model.
- **Local-first.** Your data is a SQLite store on your machine. No telemetry ([PRIVACY.md](PRIVACY.md)).
- **All logic in the library crates, never in the interface.** CLI, MCP server and web interface call the same actions.
- **You decide.** An urgent item, an overloaded day or an agent's risky command becomes a question for you, never settled alone.

## What it does

Modules are enabled per device ([Modules](#modules)). Run `anvil <command> --help` for the actions of each.

| Command | Module or foundation | What it does |
|---|---|---|
| `plan` | module | Tasks, load per day against a capacity, the one thing to do now, what stays or moves when a day overflows, focus blocks written to Google Calendar. |
| `prs` | module | Pull requests waiting for you, read from a stored snapshot that `prs refresh` fetches with `gh`. |
| `diff` | module | Import, call and type boundaries of the repository, and the decision summary of a commit or pull request. |
| `code` | module | Code map, symbols, impact of a change and context slices for an agent (Rust and TypeScript, tree-sitter). |
| `law` | module | Compiles `laws/*.law` into specs and runs the tagged tests: one verdict per rule. |
| `agents` | module | Agent sessions, work items and their phases, gestures that only you can grant, usage and limits. |
| `inbox` | module | Frictions and needs noted on the spot, triaged later. |
| `kg`, `memory` | foundation | Shared project memory: findings, decisions, traps and conventions, linked to the files they concern. |
| `project`, `environment`, `item`, `roadmap`, `source` | foundation | Projects and environments, the items behind every list, the forecast, and reconciliation with the forge. |

The web interface (`anvil serve`) opens on four places: Needs you, Work (Review, Agents, Roadmap & C-TDD), Laws and Knowledge. The More menu holds the rest, including Agenda, Inbox, Projects and Settings. Calendar and pull requests are fetched when a screen that shows them is opened or refreshed; no timer calls Google or GitHub.

Documentation: [diff check](docs/diff-check.md) (also a GitHub Action, `action.yml`), [Google Calendar setup](docs/google-calendar-setup.md), [glossary](docs/glossary.md), design decisions in [docs/decisions/](docs/decisions/).

## Stack

- Rust: the library crates and the `anvil` binary (CLI, MCP server, local web server).
- Interface in React and TypeScript (`crates/web/ui`, built into `crates/web/dist`, not committed). Node is needed only to build it, never to build the Rust side ([docs/decisions/ST-45-interface-stack.md](docs/decisions/ST-45-interface-stack.md)).
- SQLite for the store; tree-sitter for code analysis.

## Building

The toolchain is pinned in `rust-toolchain.toml`; `rustup` picks it up.

```sh
cargo build --release
scripts/build-ui.sh   # the interface; needs Node
cargo test --workspace --all-features
```

### Signing on macOS

A locally built binary is ad-hoc signed and changes identity at every build, so the keychain asks again for the calendar credential each time. `scripts/sign.sh` signs `target/release/anvil` as `dev.anvil.anvil` with a self-signed ECDSA P-384 identity, `anvil-local`, created in the login keychain on first run; allow once, and rebuilds keep it. Run it after each `cargo build --release`. macOS does not import Ed25519 or ML-DSA identities. A distributed binary would need an Apple Developer ID instead.

## Modules

A module is enabled per device, and `plan`, `agents` and `inbox` are on by default. Calling a module that is not enabled exits 4 with the command that enables it. The build's modules and their default state are listed by `anvil module list`.

```sh
anvil module enable --module <id>    # changed: true, then false if run again
anvil module disable --module <id>   # hides the module; its data is kept
anvil module list                    # every module of the build and its state
```

`--module` accepts only the ids of the build's modules; the foundation (`anvil`) is always on and cannot be disabled. `enable` and `disable` appear only in a build that has a module to toggle. Enabling a module re-checks its existing data and lists the problems in its output (`problems`); it still succeeds. The enabled state is stored in the store, one record per device, so enabling a module on your laptop does not enable it on your phone.

In CI, use a throwaway store and enable only what the job needs (here, decision diff):

```sh
store="$(mktemp -d)/anvil.db"
anvil module enable --module diff --store "$store"
anvil diff … --store "$store"
```

`--store` may come before or after the command words. `ANVIL_STORE` works too (store location: end of "Exit codes"). Adding a module: see [CONTRIBUTING.md](CONTRIBUTING.md#adding-a-module).

## Use from an assistant

`anvil mcp` serves the actions to an assistant over MCP (JSON-RPC on standard input and output, one message per line; `--store PATH` or `ANVIL_STORE` picks the store). Each action is a tool named like the action with `.` written `_` (`fake-a.put` is `fake-a_put`); pilot-only actions are never listed. Disabled modules are absent from the list and refused by name (`module_not_enabled`). The list follows the enabled state at each request. Writes are authored `assistant`, and `ANVIL_SESSION` in the server's environment is the caller. The result of a call is the CLI's `--json` document, as `structuredContent` and as text.

```json
{
  "mcpServers": {
    "anvil": {
      "command": "anvil",
      "args": ["mcp"],
      "env": { "ANVIL_SESSION": "claude-session-1" }
    }
  }
}
```

Give each assistant session its own `ANVIL_SESSION` value.

## Exit codes

Every command ends with one of five exit codes. The table never changes: altering it is a foundation amendment.

| Category | JSON `category` | Exit code | Meaning |
|---|---|---|---|
| `Success` | — | 0 | The action ran. |
| `Refusal` | `refusal` | 1 | The action understood the command and declined (unknown item, invalid transition, business rule). |
| `Usage` | `usage` | 2 | The command is malformed or an option does not fit its schema. Nothing ran, the store is untouched. |
| `ToolError` | `tool_error` | 3 | The tool failed (store unavailable, crash, unwritable output). |
| `ModuleNotEnabled` | `module_not_enabled` | 4 | The action belongs to a module that is not enabled. |

With `--json`, standard output carries exactly one document, whatever the outcome. Its shape never changes:

- success: `{"data": <output>, "format": 1, "ok": true}`;
- failure: `{"error": {"category": "<JSON category>", "code": <exit code>, "id": "<error id>", "message": "<text>"}, "format": 1, "ok": false}`, plus a top-level `"data"` key only when the failure carries structured details.

Keys are sorted and no whitespace is written. Messages are not stable. These error ids never disappear: `storage_full`, `storage_corrupted`, `storage_busy`, `storage_incompatible_version`, `storage_unavailable`, `write_rejected`, `no_default_store`, `store_not_named`, `catalog_invalid`, `output_mismatch`, `internal_error`, `output_failed`. Other ids (usage ids in particular) may change.

An existing store that cannot be read makes every command exit 3 (`storage_corrupted` or another store id), help and usage errors included: without its state, `anvil` cannot tell a malformed command from a module that is not enabled. Only `--version` still exits 0. The file is never written.

A failed command changes nothing, with one exception: if a mutating command commits and then cannot write its result (`output_failed`, exit 3), the change has been applied.

Store location: `--store <PATH>`, else a non-empty `ANVIL_STORE`, else the platform default (`$XDG_DATA_HOME/anvil/anvil.db` when absolute, else `$HOME/.local/share/anvil/anvil.db` on Linux and other Unix; `$HOME/Library/Application Support/anvil/anvil.db` on macOS). With none of these usable, the command fails with `no_default_store` (exit 3). A development build refuses the platform default with `store_not_named` (exit 3): name the store ([why](docs/decisions/store-isolation.md)).

## The local interface

`anvil serve` listens on `127.0.0.1:8406` (`--port` changes it) and serves the PWA and a JSON API over the same catalogue as the CLI: `GET /api/<action>?input=<json>` for reads, `POST /api/<action>` for writes, `GET /api/actions`, `GET /api/changes?since=<n>`. It never creates the store; run any `anvil` command once first. Only the loopback address is bound; requests with a foreign `Host`, `Origin` or `Sec-Fetch-Site` are refused. Residual risk: a local process can still talk to it (no header cap, connection cap or read timeout in `tiny_http`). Design and thresholds: [docs/decisions/ST-35-serve.md](docs/decisions/ST-35-serve.md).

On macOS, keep it running as a per-user launchd agent:

```sh
cargo build --release
bash scripts/sign.sh                   # signs target/release/anvil with the anvil-local identity
codesign -dv target/release/anvil      # check: Authority=anvil-local, not Signature=adhoc
codesign -dr - target/release/anvil    # check: designated => identifier "dev.anvil.anvil" ...
bash scripts/build-ui.sh               # builds the interface and runs `anvil serve install`
```

Deploy in exactly this order. An unsigned (ad-hoc) binary makes the keychain ask again at every build. Keep the `anvil-local` identity between builds, and sign only trusted builds meant for deployment. If `scripts/sign.sh` would create the identity (it prints "creating"), ask the pilot first; never change keychain-wide permissions.

`serve install` copies the interface next to the store (`<data>/web/`), writes `~/Library/LaunchAgents/dev.anvil.serve.plist` for the binary you ran it with (run it again after moving the binary) and loads it; `--port` and `--store` are recorded in it. Open `http://localhost:8406`: the page shows what waits for you and follows changes made from a terminal; it is installable (Dock icon) but has no offline mode. The agent restarts after a crash no sooner than every 30 seconds and not after a clean stop. Logs: `~/Library/Logs/anvil-serve.log`. Status: `launchctl print gui/$(id -u)/dev.anvil.serve`. Remove it with `anvil serve uninstall` (the store, the interface copy and the log stay).

### Presence window

Answers to an agent (go, send back, done, choose, settings) need an open presence window: a Touch ID proof at `http://localhost:8406` (not `127.0.0.1`: WebAuthn needs the host name). Enrol once from Settings, then "Open window". The window lasts 15 minutes (`anvil.presence_minutes`, 1 to 480), ends when the screen locks, and is never reopened by an unlock. A go on a critical target asks for a fresh touch; a production go also needs the target typed and 30 seconds since the command last changed. macOS only: elsewhere the window refuses to open. Why: [docs/decisions/ST-36-presence.md](docs/decisions/ST-36-presence.md).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md), including the policy on AI-assisted contributions. This project was itself developed with generative AI. To report a vulnerability, see [SECURITY.md](SECURITY.md).

## License

[Apache 2.0](LICENSE).
