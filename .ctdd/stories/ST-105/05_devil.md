# ST-105: devil's advocate (findings applied, pilot decision 2026-12-09)

1. `pilot_only` admits `Pilot` only: same set as today (`module.rs:196`, `UiUser` only), not widened to `LocalCli`. Applied: RG-105-1.3, AC-2.
2. MCP always maps to `Agent { session: Option<String> }`, session or not; each surface keeps its author. Applied: AC-3, RG-105-1.2.
3. Red test: CLI and MCP without a session are refused `pilot_only`. Applied: CASE-105-5, T-2.
4. `UntrustedClient` was cut as YAGNI, then restored by the pilot's Definition of Done (four variants). Kept: refused `pilot_only` and every write, with a red test; nothing builds it from HTTP until chantier 5. Still dropped: `memory_scope_forbidden`. Applied: AC-2b, RG-105-1.3.
5. The `LocalCli` hole (empty `ARBITRE_SESSION`) is open and said so; a test pins `LocalCli` as unbounded in memory. Applied: story, CASE-105-7, T-5.
6. `memory/reach.rs` unchanged; only `arbitre_memory.rs:549` (with 342 and 365, the same reader) and `mcp/call.rs:134` move. Applied: architecture, T-4.
7. `Context` sites migrate in ONE commit, no two-field step; the coder brief gives each reader's exact expression. Applied: T-3, T-4.
