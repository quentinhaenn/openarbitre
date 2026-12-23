# Command line, modules and MCP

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

`--store` may come before or after the command words. `ANVIL_STORE` works too (store location: end of "Exit codes"). Adding a module: see [../CONTRIBUTING.md](../CONTRIBUTING.md#adding-a-module).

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

Store location: `--store <PATH>`, else a non-empty `ANVIL_STORE`, else the platform default (`$XDG_DATA_HOME/anvil/anvil.db` when absolute, else `$HOME/.local/share/anvil/anvil.db` on Linux and other Unix; `$HOME/Library/Application Support/anvil/anvil.db` on macOS). With none of these usable, the command fails with `no_default_store` (exit 3). A development build refuses the platform default with `store_not_named` (exit 3): name the store ([why](decisions/store-isolation.md)).
