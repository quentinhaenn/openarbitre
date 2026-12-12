# OpenArbitre

A local-first toolkit, written in Rust, for the decisions you have to arbitrate yourself. It has two modules: **planning** and **decision diff**.

> **Status: early development.** Only the foundation's merge engine (`arbitre-core`) exists today. Nothing is usable yet.

## Principles

- **Independent of any AI.** Models plug in through MCP and through a plain API. A single adapter talks to Claude, GPT, Mistral or a local model.
- **Local-first.** Your data lives on your machine. A self-hosted sync server only copies it to your phone.
- **All logic in the foundation, never in the interface.** The PWA, CLI, MCP server, native app and sync server all reuse the same library.

## Architecture

| Part | Contents |
|---|---|
| Foundation | local SQLite storage, sync, CLI, MCP server, multi-model AI adapter, module mechanism |
| Planning module | sorted stack of tasks, load per day, focus blocks in the calendar |
| Decision diff module | invariant compiler (no LLM), extraction of the decisions in a PR, delta between iterations |

Modules depend on the foundation only, never on each other. Build order: foundation, then planning, then decision diff.

### Planning

- Holds your tasks, pending decisions and dated commitments.
- Shows the load per day in hours against a capacity (7.5 h minus the meetings in your calendar). An overloaded day is visible.
- Two views: the sorted stack, and blocks in your calendar. The calendar is the authority on *when*; the stack is the authority on order, durations and what is not yet scheduled.
- Calendar blocks are titled `Focus — <subject>`, with no sensitive detail.
- The tool proposes durations and remembers your corrections.
- It plans on Monday and recomputes every morning. A non-urgent item goes to the first free day without moving anything else. An urgent item or an overloaded day raises a question to you: the tool never settles it alone.

### Decision diff

Review the decisions an agent made rather than its code. Declarative invariants are checked in CI without any LLM, and an onboarding skill proposes invariants with evidence and counterexamples. Rust is supported first, Python right after.

### Agent gestures

The `agents` module lets any agent tool hand over what only the pilot can do, as items: `arbitre agents gesture authorize|by-hand|decide`, listed by `arbitre agents gesture list`; refused deposits are kept in `arbitre agents refusal list`. At the end of a phase, `arbitre agents report` turns the points left into items (remaining ones for the agents, blocking ones for the pilot) and the framing questions into one batch. A session reads what became of its gestures with `arbitre agents reply --tool T --copy PATH [--gesture ID]`, closes one sent back to it with `arbitre agents gesture resolve` (`--as withdrawn` retires its own), and deposits again from its new head when a go went stale. Once the pilot has given the go, any permitted session runs it with `arbitre agents gesture run --gesture ID`: the exact authorized command, once, in the working copy, bounded by `D_exec`; the outcome shows in `agents reply`. `arbitre agents exec recover` closes a run whose process is gone. Design, lease and ceilings: [docs/decisions/ST-37-executor.md](docs/decisions/ST-37-executor.md).

### Work items: the enforced cycle and the end

A work item (`--chantier`) follows ordered phases kept in OpenArbitre, never in a branch: by default story, specs, plan, devil's advocate, code, review (the pilot can set another cycle, per repository). A session is launched only in a role the current phase allows; it hands its phase over with `arbitre agents chantier submit`, the pilot validates, resumes or sends back to an earlier phase, and may amend the phases that are not validated. A merge go is refused until every phase is validated. `arbitre agents chantier show|list|resources` read the phases and what a work item created (copies, sessions, Compose projects, space). Once its review is merged, `arbitre agents chantier end` returns what is proven recoverable and puts the rest in one question to the pilot; unsaved work (a modified or untracked file, a running go, a live session) is never removed. Design, rules and limits: [docs/decisions/ST-39-chantier.md](docs/decisions/ST-39-chantier.md).

### Sources and reconciliation

A gesture that cites a `code_review` or `ci_run` is checked against the forge by `arbitre source refresh` (read-only `gh api`, authenticated `gh` required). A merged or closed review, or a passed CI run, as the main object closes the gesture; a closed secondary object only flags it; an unreachable forge leaves everything as it was and shows the gesture as `unknown` (`arbitre source status`: `due`, `age`, `unknown`). Nothing runs by itself: no timer, no resident thread, a read never calls the forge; only `source refresh` does, at most 20 calls (`sources.budget`), 5 s each (`sources.timeout`), skipping objects read less than 120 s ago (`sources.max_age`). By-hand gestures nobody can verify join one grouped question only when the pilot flags them (`source suspect`, answered by `source answer`; both pilot-only). Limits: a CI run counts only when it passed; branches, secrets and other non-forge objects are not readable. Design: [docs/decisions/ST-34-sources.md](docs/decisions/ST-34-sources.md).

### Shared memory

Sessions and the pilot keep what they learn about a project: `arbitre memory assert` records a finding, decision, trap or convention with the files it concerns, `search` finds it (words of any form, accents ignored, 20 per page), `read` shows every attestation, `withdraw` and `restore` take it out and bring it back without erasing anything, `classify` labels a file or session, `vocabulary` lists the base classes. Each piece carries who said it and the git revision and file fingerprints of the writer's copy; it is **verified** for the pilot and for a session launched by OpenArbitre (proven by its token); a launched session is bound to the project of its repository and told about the memory in its launch message. A project, its environment and its repositories are declared by the pilot only (`memory project set`, interface only). A search covers one project and never shows another's. The vocabulary grows from what sessions write (a name used by three distinct verified authors becomes a question for the pilot), two statements that cannot both hold become a question, freshness is derived from file contents at the reader's place, and the stack carries one grouped item "Knowledge to arbitrate (N)". Design, formats and measured display time: [docs/decisions/ST-41-memory.md](docs/decisions/ST-41-memory.md), [docs/decisions/ST-42-memory-vocabulary.md](docs/decisions/ST-42-memory-vocabulary.md).

`arbitre project list` groups what waits for the pilot and the started sessions by project: a request goes to the project of its session's repository (`proven` when its depositor is a launched session, else `declared`), anything else to `unassigned`; a bound session sees only its own project. Nothing is stored: moving a repository between projects moves its open requests at the next reading. [docs/decisions/ST-49-project.md](docs/decisions/ST-49-project.md).

## Stack

- Rust everywhere: foundation, CLI (`arbitre plan`, `arbitre diff`), MCP server.
- Front end in React and TypeScript (`crates/web/ui`, built into `crates/web/dist`, not committed), shipped as a PWA. Node is needed only to build the interface, never to build the Rust side ([docs/decisions/ST-45-interface-stack.md](docs/decisions/ST-45-interface-stack.md)). Tauri may come later for an installable app with the same interface.
- Code analysis (decision diff): tree-sitter and Ruff's parser.

## Building

The toolchain is pinned in `rust-toolchain.toml`; `rustup` picks it up.

```sh
cargo test --workspace
scripts/ci.sh   # the full verification, same as CI
```

### Signing on macOS

A locally built binary is ad-hoc signed and changes identity at every build, so the keychain asks again for the calendar credential each time. `scripts/sign.sh` signs `target/release/arbitre` as `dev.openarbitre.arbitre` with a self-signed ECDSA P-384 identity, `openarbitre-local`, created in the login keychain on first run; allow once, and rebuilds keep it. Run it after each `cargo build --release`. macOS does not import Ed25519 or ML-DSA identities. A distributed binary would need an Apple Developer ID instead.

## Modules

A module is enabled per device. **Nothing is enabled on a fresh device**: `arbitre --help` shows only `module`, and calling a module that is not enabled exits 4 with the command that enables it. One module ships: `plan` (`arbitre plan add|edit|done|delete|reopen|list|show`).

```sh
arbitre module enable --module <id>    # changed: true, then false if run again
arbitre module disable --module <id>   # hides the module; its data is kept
arbitre module list                    # every module of the build and its state
```

`--module` accepts only the ids of the build's modules; the foundation (`arbitre`) is always on and cannot be disabled. `enable` and `disable` appear only in a build that has a module to toggle. Enabling a module re-checks its existing data and lists the problems in its output (`problems`); it still succeeds. The enabled state is stored in the store, one record per device, so enabling a module on your laptop does not enable it on your phone.

In CI, use a throwaway store and enable only what the job needs (here, decision diff):

```sh
store="$(mktemp -d)/arbitre.db"
arbitre module enable --module diff --store "$store"
arbitre diff … --store "$store"
```

`--store` may come before or after the command words. `ARBITRE_STORE` works too (store location: end of "Exit codes"). Adding a module: see [CONTRIBUTING.md](CONTRIBUTING.md#adding-a-module).

## Use from an assistant

`arbitre mcp` serves the actions to an assistant over MCP (JSON-RPC on standard input and output, one message per line; `--store PATH` or `ARBITRE_STORE` picks the store). Each action is a tool named like the action with `.` written `_` (`fake-a.put` is `fake-a_put`); pilot-only actions are never listed. Disabled modules are absent from the list and refused by name (`module_not_enabled`). The list follows the enabled state at each request. Writes are authored `assistant`, and `ARBITRE_SESSION` in the server's environment is the caller. The result of a call is the CLI's `--json` document, as `structuredContent` and as text.

```json
{
  "mcpServers": {
    "arbitre": {
      "command": "arbitre",
      "args": ["mcp"],
      "env": { "ARBITRE_SESSION": "claude-session-1" }
    }
  }
}
```

Give each assistant session its own `ARBITRE_SESSION` value.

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

Keys are sorted and no whitespace is written. Messages are not stable. These error ids never disappear: `storage_full`, `storage_corrupted`, `storage_busy`, `storage_incompatible_version`, `storage_unavailable`, `write_rejected`, `no_default_store`, `catalog_invalid`, `output_mismatch`, `internal_error`, `output_failed`. Other ids (usage ids in particular) may change.

An existing store that cannot be read makes every command exit 3 (`storage_corrupted` or another store id), help and usage errors included: without its state, `arbitre` cannot tell a malformed command from a module that is not enabled. Only `--version` still exits 0. The file is never written.

A failed command changes nothing, with one exception: if a mutating command commits and then cannot write its result (`output_failed`, exit 3), the change has been applied.

Store location: `--store <PATH>`, else a non-empty `ARBITRE_STORE`, else the platform default (`$XDG_DATA_HOME/arbitre/arbitre.db` when absolute, else `$HOME/.local/share/arbitre/arbitre.db` on Linux and other Unix; `$HOME/Library/Application Support/arbitre/arbitre.db` on macOS). With none of these usable, the command fails with `no_default_store` (exit 3).

## The local interface

`arbitre serve` listens on `127.0.0.1:8406` (`--port` changes it) and serves the PWA and a JSON API over the same catalogue as the CLI: `GET /api/<action>?input=<json>` for reads, `POST /api/<action>` for writes, `GET /api/actions`, `GET /api/changes?since=<n>`. It never creates the store; run any `arbitre` command once first. Only the loopback address is bound; requests with a foreign `Host`, `Origin` or `Sec-Fetch-Site` are refused. Residual risk: a local process can still talk to it (no header cap, connection cap or read timeout in `tiny_http`). Design and thresholds: [docs/decisions/ST-35-serve.md](docs/decisions/ST-35-serve.md).

On macOS, keep it running as a per-user launchd agent:

```sh
cargo build --release
scripts/build-ui.sh   # builds the interface into crates/web/dist (not committed; needs Node)
target/release/arbitre serve install    # prints address, agent, interface, log
```

`serve install` copies the interface next to the store (`<data>/web/`), writes `~/Library/LaunchAgents/dev.openarbitre.serve.plist` for the binary you ran it with (run it again after moving the binary) and loads it; `--port` and `--store` are recorded in it. Open `http://localhost:8406`: the page shows what waits for you and follows changes made from a terminal; it is installable (Dock icon) but has no offline mode. The agent restarts after a crash no sooner than every 30 seconds and not after a clean stop. Logs: `~/Library/Logs/arbitre-serve.log`. Status: `launchctl print gui/$(id -u)/dev.openarbitre.serve`. Remove it with `arbitre serve uninstall` (the store, the interface copy and the log stay).

### Presence window

Answers to an agent (go, send back, done, choose, settings) need an open presence window: a Touch ID proof at `http://localhost:8406` (not `127.0.0.1`: WebAuthn needs the host name). Enrol once from Settings, then "Open window". The window lasts 15 minutes (`arbitre.presence_minutes`, 1 to 480), ends when the screen locks, and is never reopened by an unlock. A go on a critical target asks for a fresh touch; a production go also needs the target typed and 30 seconds since the command last changed. macOS only: elsewhere the window refuses to open. Why: [docs/decisions/ST-36-presence.md](docs/decisions/ST-36-presence.md).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md), including the policy on AI-assisted contributions. This project was itself developed with generative AI. To report a vulnerability, see [SECURITY.md](SECURITY.md).

## License

[Apache 2.0](LICENSE).
