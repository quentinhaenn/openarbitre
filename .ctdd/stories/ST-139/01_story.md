# ST-139: agents, code pack pre-injected in each task prompt

Chantier 4, epic E4.4 (context pack). Audit 4.2 / Design D point 1, Part III chantier 4 item 2 last bullet. Hard dependencies on chantiers 2 and 3.

## Need
A cheap model solves a closed task only if it needs no exploration. The launch message of a task (`machine.rs::message`) lists files to read, no code. It must carry the pack: sealed red tests, the target function, neighbour signatures, memory traps.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| no pre-injection of `code.slice` + `memory.context_for` | confirmed | `machine.rs:60-86` `message` builds a list of paths only; neither primitive exists (no `crates/codegraph`; `grep -rn context_for crates` empty) |
| haiku redoubtable once the pack exists | untestable here | depends on chantier 2 and 3 outputs; measured in the epic's last task, not claimed |

## Rules
**RG-139-1 Pack section.** The launch message gets a `Pack:` section when a pack is available: the sealed tests (from ST-132 `locks.json`: ids and paths), then the slice of each `Symbols` entry of the task, then memory notes, each block capped at 4000 characters, total 12000, truncation marked `[truncated]`.

**RG-139-2 Absent means absent.** Without codegraph or memory (chantier 2 or 3 not landed, or a failed call) the message is byte-identical to today's. A failing source never refuses a launch.

**RG-139-3 Data, not instructions.** Pack text is fenced and prefixed by a fixed sentence saying it is data; note text from memory goes through `strip_control` (`key.rs`).

**RG-139-4 Per task.** The pack is built for the tasks of the current epic's work item; `Symbols`/`Files` come from `ctdd::extract` (ST-130).

## Acceptance criteria
AC-1 message with a pack equals the literal in the test; AC-2 without sources, the existing machine tests are unchanged; AC-3 a source error leaves the launch intact.

## Out of scope
Producing the slice (chantier 2) and `context_for` (chantier 3); a token-budget optimiser.

## Dependencies
ST-130, ST-132 (sealed ids), chantier 2 `code.slice`, chantier 3 `memory.context_for`. Starts last; the interface (`Pack` port) is written now with fakes so the story is testable before them.
