# ST-141: specs

- RG-141-1 `serve` start draws 32 random bytes, hex; the PTY gets them as `ARBITRE_PILOT_TERMINAL` (after the `ARBITRE_` strip); `<store dir>/pilot-terminal` holds `sha256(token)` hex, mode 0600, rewritten at each start, removed at stop.
- RG-141-2 `principal_of` (CLI): session present gives the chantier 4 rules; no session and `sha256(env token)` equal to the file gives `Pilot`; otherwise `LocalCli`. A missing file means no match.
- RG-141-3 CLI surface: `pilot_only` is refused `pilot_only` for every principal.
- RG-141-4 `reach::allowed`: `Pilot` any scope read and write; `LocalCli` and `UntrustedClient` every scope refused `memory_scope_forbidden`; agent rules unchanged (ST-120).
- RG-141-5 Orchestrator thread: `Pilot` or the proven orchestrator session; else refusal `thread_forbidden` (existing id `THREAD_FORBIDDEN`).
- INV-141-1 No agent launcher environment contains `ARBITRE_PILOT_TERMINAL`.
- CASE-141-1 token matches: `Pilot`. CASE-141-2 token wrong: `LocalCli`. CASE-141-3 token set, file absent: `LocalCli`. CASE-141-4 `ARBITRE_SESSION=s1` and the right token: the session rule wins (`Agent`), the token is ignored.
