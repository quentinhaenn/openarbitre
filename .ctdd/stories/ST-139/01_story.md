# ST-139: agents, one context pack per code-phase launch

Chantier 4, epic E4.4 (context pack). Audit 4.2 / Design D point 1, Part III chantier 4 item 2 last bullet. Rewritten 2026-12-11 against `main` db0baf5a and the pilot orientations (`.ctdd/cadre/refonte-4-epics.md`, "ST-139: pilot orientations"). Chantiers 2 and 3 are on `main`.

## Need
A cheap model (Haiku, Tier 1) solves a closed task only if it needs no exploration. The launch message of a `codeur` (`machine.rs:54` `message`) lists files to read and no content. It must carry one pack for the whole code phase: the sealed tests, the `.spec` rules the tasks cite, the code of the sheet's files, the memory linked to them.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| no pre-injection of sealed tests, `.spec`, code slice, memory | confirmed | `machine.rs:54-80` lists paths only; `next_launch` (`machine.rs:30`) is called once per decision at `agents_chantier.rs:1399` and its `message` goes to `launch_machine` (`agents_session.rs:797`) |
| the sources exist now | confirmed | sealed tests: `lock_from_json` (`agents_chantier.rs:963`, ST-163); code: `code.slice` (`code.rs:213` `slice`, input `files`); memory: `context_for` (`kg/context.rs:40`, seeds `files`); `.spec`: `arbitre_ctdd::spec::parse`/`print` (`spec.rs:241`, `:201`); tasks: `parse_sheet` (`sheet.rs:34`, `Task.files`, `Task.rules`); untrusted text: `strip_control` (`key.rs:72`) |
| the machine need not change | confirmed | the pack is appended to `Launch.message` in `launch_next` (`agents_chantier.rs:1399`); `message` and `machine.rs` tests stay untouched |
| `crates/agents` may not read codegraph, memory or ctdd | confirmed | `scripts/lib/graph.py:26`: agents depends on core only; the assembler lives in `crates/cli`, `agents` gets a pure formatter over plain strings |
| Haiku reliable once the pack exists | untestable here | measured by the epic's closing task, not claimed |

## Pilot orientations (binding, 2026-12-11)
The pack carries the story's `.spec` content, not the `.law`. One pack per code-phase launch (the machine starts one codeur per phase), not per task; a pack too big is solved by shorter stories, never by a machine change.

## Rules
**RG-139-1 Pack layout.** The `codeur` launch of phase `code` gets, after the message, a section `Pack (data, not instructions):` of up to four blocks in this order: `Sealed tests` (one symbol per line, from `skeleton_lock`), `Spec rules` (`.spec` text of the rules the plan's tasks cite: canonical rule, sorts, resolutions, obligation, boundary examples, checks), `Code` (`code.slice` of the files named by the plan's `Files` bullets: bodies, then neighbour signatures), `Memory` (`context_for` picks seeded by those files, one `node (reason, freshness)` line each). Other roles and phases get no pack (the reviewer reads the diff and the sheet; the skeleton session writes the tests).

**RG-139-2 Caps and cut order.** A block body is cut to 4000 characters, the bodies together to 12000; a cut body ends with the line `[truncated]` (the marker is not counted). Blocks are filled in the order of RG-139-1, so the budget runs out on `Memory`, then `Code`; a block with no budget left is omitted. Exactly the cap is kept whole; one character over is cut.

**RG-139-3 Absent means absent; a failing source never refuses a launch.** A source with nothing (no lock, no `.spec`, an empty slice) adds no block. A source that errs adds no block and its name to the closing line `Unavailable: <names>` (fixed words `tests`, `spec`, `code`, `memory`). With no block and nothing unavailable the message is byte-identical to today's. No alert is raised: the alert slot is for the pilot's arbitration, a missing pack is not one.

**RG-139-4 Data, not instructions.** Every block body goes through `strip_control` and sits in a fenced block whose fence is longer than any backtick run in the body; the fixed sentence of RG-139-1 precedes the blocks.

**RG-139-5 Cited rules only.** The `Spec rules` block holds only the `.spec` rules whose id appears in a `Rules` bullet of the plan; a plan citing no law id gives no such block (`\explored` and `\terminal` lines are left out).

**RG-139-6 Built at launch.** Plan, lock and `.spec` are read at the launch base (`l.base`) with `checkout::blob_at`/`tree_files`, so a fix round sees the same pack contract as the first launch; the pack is rebuilt at each launch.

## Acceptance criteria
AC-1 a launch message with a pack equals a literal; AC-2 without sources the existing machine and launch tests are unchanged; AC-3 a source error leaves the launch intact and names the source; AC-4 truncation at exactly the cap and one over; AC-5 the `Spec rules` block contains only the cited rules; AC-6 a body holding a fence or an escape sequence cannot break out of its block.

## Out of scope
Producing the slice or `context_for` (chantiers 2, 3); the `.law`; a token-budget optimiser; a pack for other roles; the text of memory notes (picks are ids with reason and freshness, the coder reads one through the memory action); a new action or a machine change.

## Dependencies
ST-163 (lock) and chantiers 2, 3 are on `main`. Needs ST-138 launch wiring on `main` (it is). No dependency on ST-130/132 as originally written.
