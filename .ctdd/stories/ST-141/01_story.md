# ST-141: closing the `LocalCli` hole, and a path for the pilot's terminal

Chantier 5, epic E5-A. Needs ST-140, ST-144 (same file, `terminal.rs`), chantier 3 ST-120 (`reach` on `Principal`), chantier 4 ST-136 (principal from the token; `LocalCli` cannot read a thread).

## Need
Chantier 1 left a hole on purpose: an empty or unset `ARBITRE_SESSION` is `LocalCli`, and memory reads `LocalCli` as unbounded (`memory/src/reach.rs:14-30`; pinned by ST-105 T-5 `cli/tests/memory.rs::local_cli_is_unbounded_in_memory`). The pilot's shell opened by `serve` is stripped of every `ARBITRE_*` variable (`terminal.rs:225-232`), so it cannot be told from an agent that unset the variable. Chantier 4 ST-136 makes the no-session CLI `LocalCli`, which loses the pilot's read of orchestrator threads (`agents_orchestrator.rs:351`).

## Verdict
Confirmed; the residual stays by design: an agent with a shell and the same user can read another process's environment. What is closed is the one-line bypass (clearing a variable), and the terminal gets an explicit proof instead of "no proof".

## Acceptance criteria
- AC-1 `serve` creates a random terminal token at start; the PTY shell gets it as `ARBITRE_PILOT_TERMINAL`; a digest of it sits in a 0600 file next to the store, removed at stop. No launcher of an agent session passes it (ST-135 sanitiser).
- AC-2 A CLI call with no session and a matching token is `Pilot`; a wrong token or no token is `LocalCli`.
- AC-3 The CLI never admits a `pilot_only` action, whatever the principal (Touch ID stays the only way).
- AC-4 `LocalCli` is refused every memory scope (`memory_scope_forbidden`); `Pilot` reaches every scope. The ST-105 pin is flipped.
- AC-5 `agents.orchestrator.thread` answers `Pilot` and the orchestrator's own session, and refuses `LocalCli`, `UntrustedClient` and other sessions.

## Contract change (thawed until v2)
`reach::allowed` and the thread read take the principal rule above. A no-proof terminal loses memory access: question 2. A terminal-proven `Pilot` writes memory as `user`, verified: question 6.

## Tasks
T-1 token, T-2 CLI builds `Pilot`, T-3 CLI never admits `pilot_only`, T-4 flip the memory pin, T-5 thread read. See `04_plan.md`.

## Out of scope
A proof for terminals outside `serve`; confining roles with a shell (chantier 4, by design).
