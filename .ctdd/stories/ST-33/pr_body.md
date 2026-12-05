# ST-33: gesture deposit (draft PR bodies, one section per PR)

## PR 1: crates, git adapter, keys, gesture rules (T-1 to T-3)
- `arbitre-sources::git::Git`: `head`, `tracked_clean` real (`git -C <copy>`, argument vector, `core.fsmonitor=false`); the other `Repo` methods return `Failed("not implemented, ST-38a")`.
- `arbitre-agents`: `key.rs` (FNV-1a-64 ids, canonical keys, `strip_control`, `rel_dir`), `settings.rs`, `gesture.rs` (`check` then `Gesture::seal`), `refusal.rs`.
- Trade-offs: ids are FNV, not collision-proof, the stored key is the guard (`key.rs` `id`). Settings read only `critical_targets` (draft/preprod accepted, Q-ST33-3). Commands are multi-line, cap 4096 (Q-ST33-2); a lone `\r` is refused. A non-git directory is a tool error (`Failed`), not a refusal.
- Wrong case tried: `>` to `>=` on the command cap, `command_rules` fails. Not tried: shell string for git (the `;` test is written, the mutation was not run).
- CI: needs the `CI-33` rows in `graph.py`; the graph check fails locally without them.

## PR 2: deposit end to end (T-5)
- `wiring/agents.rs`: `agents.gesture.authorize|by-hand|decide|list`, `agents.refusal.list`; real `Git` in the binary; acceptance on a real temporary git repository (`tests/agents_deposit.rs`, 19 tests).
- Order: validate, key, read generations, copy facts, one `apply_items` (item, extension, edges). A refusal writes only `agents/refusal/<id>`. Replay adds missing `--unblocks` edges only. A racing identical deposit re-reads (3 attempts) and reports `already deposited`.
- Trade-offs: `--command` is declared first in `authorize` because the frozen conformance walker takes a usage line ending in `<COMMAND>` for a group (comment in place). Text output is the foundation's `key: value` rendering, not the one `deposited <id>` line of UX-4; `--json` carries the facts. Taken-id detection reads the foundation's message ("taken").
- Wrong case tried: none run on the "refusal writes nothing" rule beyond the assertions on record counts.

## PR 3: reports, framing batch, revalidate, docs (T-4, T-6, T-7)
- `report.rs` (identity, ids), `agents.report`: remaining to agents, blocking to the pilot, done adds nothing, framing questions `QUESTION|a=x|b=y` under one parent (needs `--phase`). Atomic; a refused report writes nothing (and no refusal record).
- `revalidate` reports `gesture_record_invalid` and `settings_invalid`; error ids and glossary in `CONTRIBUTING.md`; README paragraph.
- Wrong case tried: lowercase dropped from the title normalization (3 report tests fail); point id keyed on the session (replay test fails).
