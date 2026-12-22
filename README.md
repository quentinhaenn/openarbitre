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

Modules are enabled per device ([docs/cli.md](docs/cli.md#modules)). Run `anvil <command> --help` for the actions of each.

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

## Stack

- Rust: the library crates and the `anvil` binary (CLI, MCP server, local web server).
- Interface in React and TypeScript (`crates/web/ui`, built into `crates/web/dist`, not committed). Node is needed only to build it, never to build the Rust side ([docs/decisions/ST-45-interface-stack.md](docs/decisions/ST-45-interface-stack.md)).
- SQLite for the store; tree-sitter for code analysis.

## Getting started

The toolchain is pinned in `rust-toolchain.toml`; `rustup` picks it up. Node is needed only for the interface.

```sh
cargo build --release
target/release/anvil plan capacity set --minutes 360     # six hours of work a day
target/release/anvil plan add "Review the login change" --minutes 45
target/release/anvil plan day                            # today's load against your capacity
target/release/anvil plan now                            # the one thing to do now
```

For the web interface on macOS, follow [docs/local-interface.md](docs/local-interface.md): the binary is signed before it is installed. For an assistant, `anvil mcp` serves the same actions over MCP: [docs/cli.md](docs/cli.md#use-from-an-assistant).

## Documentation

- [Command line, modules, MCP and exit codes](docs/cli.md)
- [Local interface, signing and presence](docs/local-interface.md)
- [Google Calendar setup](docs/google-calendar-setup.md)
- [Diff check](docs/diff-check.md), also a GitHub Action (`action.yml`)
- [Glossary](docs/glossary.md) and [design decisions](docs/decisions/)

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md), including the policy on AI-assisted contributions. This project was itself developed with generative AI. To report a vulnerability, see [SECURITY.md](SECURITY.md).

## License

[Apache 2.0](LICENSE).
