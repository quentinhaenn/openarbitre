# ST-120: specs (crosses core, memory, cli)

- RG-120-1 `reach::allowed(p: &Principal, own: Option<&Scope>, requested: &Scope, access) -> Result<(), ActionError>`; `reach::everywhere` (My agent, ST-71) is kept and is `Pilot`-or-reads-all only.
- RG-120-2 `fresh::alert(trace, attestations: &[(&str, bool)], corrected)`: alerts iff latest trace is a withdrawal not made by the verified pilot and some attestation is `("user", true)`.
- RG-120-3 `fresh::alert_edge(retired_by: Option<(&str, bool)>, attested: (&str, bool))`: same rule.
- RG-120-4 `identity(principal, proven) -> Result<(String, bool), ActionError>` in the wiring: `Pilot` gives `("user", true)`, `LocalCli` `("cli", false)`, `AgentSession{id}` gives `(id, proven)` unless `id` is reserved, `UntrustedClient` is refused `memory_scope_forbidden` before any write.
- INV-120-1 No path from a process-controlled string to author `user` with `verified = true`.
- INV-120-2 The pilot's own withdrawal never alerts (unchanged).
