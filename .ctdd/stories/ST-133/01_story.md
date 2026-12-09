# ST-133: ctdd, compiled story contract for Decision-Diff

Chantier 4, epic E4.1. Audit 4.1.3, Design C pass 3. Needs ST-130, ST-131.

## Need
`03_architecture.md` and `zones.toml` are prose and config nobody compiles. Decision-Diff cannot tell which public symbol a PR added outside the story's planned scope.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| 4.1.3 architecture and zones not compiled for `crates/diff` | confirmed | `crates/diff/src/zones.rs:53` reads `zones.toml` for zones only; nothing reads `03_*.md` or task `Files`/`Symbols`; `invariants.rs` is a separate file format |
| `uncovered` alert in PR review | belongs to chantier 2 | `crates/diff` owns the alert; this story only produces its input |

## Rules
**RG-133-1 Scope.** `compile` returns `CompiledContract { story, rules, scope_files, scope_symbols, zone_floor }`. `scope_files` is the sorted, de-duplicated union of the tasks' `Files`; `scope_symbols` the same for `Symbols`; `rules` the RG and INV ids in line order.

**RG-133-2 Floor.** `zone_floor` maps each scope file to the strictest zone of the story's `zones.toml` that covers it (`Full` for uncovered), through the same glob as `crates/diff`; ctdd takes the zones as a closure, not a dependency.

**RG-133-3 Stable text.** `to_json` is canonical: sorted keys, no whitespace, the same bytes for the same input. A change of any task file changes the bytes.

**RG-133-4 Action.** `ctdd.compile { story }` (read only, add to the action table) returns the JSON and the ST-131 gaps; refuses an unknown story `story_unknown`.

## Acceptance criteria
- AC-1 Two runs give identical bytes; AC-2 the action works from CLI, MCP and HTTP through the dispatcher (chantier 1).

## Out of scope
The `uncovered` alert itself and PR display (chantier 2 and 6); compiling prose of `03_architecture.md` (open question for the pilot: a `Scope:` bullet convention is enough for now).

## Dependencies
ST-130, ST-131. Chantier 1 dispatcher (for AC-2 only; T-1 is independent). Chantier 2 consumes the output.
