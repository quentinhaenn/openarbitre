# ST-105: specs

## RG-105-1 Principal
- RG-105-1.1 `enum Principal { Pilot, LocalCli, Agent { session: Option<String> }, UntrustedClient }`, `no_std`, in `arbitre_core` (`core/src/principal.rs`). `author()`: `Pilot` to `UiUser`, `LocalCli` to `CliUser`, `Agent` and `UntrustedClient` to `Assistant`. `session() -> Option<&str>`: `Some` only for `Agent { session: Some(s) }`. `is_pilot()`: only `Pilot`.
- RG-105-1.2 Constructor at the surfaces, in `cli/src/call.rs` (the one place that reads `ARBITRE_SESSION`): `principal_of(author: Author, session: Option<String>) -> Principal`. `UiUser` gives `Pilot` (session ignored); `CliUser` gives `Agent { Some(s) }` when a non-empty session is set, else `LocalCli`; `Assistant` gives `Agent { session }`. The core type never reads the environment.
- RG-105-1.3 `check_pilot(action, &Principal)`: refusal `pilot_only` (same message as today) if `action.pilot_only && !principal.is_pilot()`; else refusal `principal_forbidden` if `action.mutating` and the principal is `UntrustedClient`; else `Ok`. `principal_of` never returns `UntrustedClient` (RG-105-1.2): only tests build it.
- INV-105-1 A missing or empty variable never yields `Pilot`.
- CASE-105-1 author mapping: `Pilot` to `UiUser`, `LocalCli` to `CliUser`, `Agent{None}` and `Agent{Some("s1")}` to `Assistant`.
- CASE-105-2 `session()`: `None` for `Pilot`, `LocalCli`, `Agent{None}`; `Some("s1")` for `Agent{Some("s1")}`.
- CASE-105-3 `check_pilot` on a `pilot_only` action: `Pilot` Ok; `LocalCli`, `Agent{None}`, `Agent{Some("s1")}` refused id `pilot_only`; on a non-`pilot_only` action all four Ok.
- CASE-105-3b `UntrustedClient`: refused `pilot_only` on a `pilot_only` action; refused `principal_forbidden` on every `mutating` action that is not `pilot_only`; Ok on a non-mutating action. `Agent{Some("s1")}` on a `mutating`, non-`pilot_only` action stays Ok.
- CASE-105-4 `principal_of(CliUser, None)` and `(CliUser, Some(""))` give `LocalCli`; `(CliUser, Some("user"))` gives `Agent{Some("user")}`, never `Pilot`; `(Assistant, None)` gives `Agent{None}`; `(UiUser, Some("x"))` gives `Pilot`.
- CASE-105-5 (red) the CLI binary on a catalogue action with `pilot_only: true`, no `ARBITRE_SESSION`: exit 1, id `pilot_only`; the MCP `tools/call` of the same action without a session: `pilot_only`. Same with `ARBITRE_SESSION=s1`.

## RG-105-2 readers (behaviour kept exactly)
- RG-105-2.1 Each old `ctx.caller` read becomes the expression given in `04_plan.md` T-4: `Pilot`, `LocalCli` and `Agent{None}` behave as `caller == None` did, `Agent{Some}` as `Some`.
- CASE-105-6 per site, literal: `clear_shown` returns `vec![]` for `Agent{Some("s1")}` and clears for `Pilot`, `LocalCli`, `Agent{None}`; `plan.show` consumes the announcement for the same three; project edit (`plan/src/lib.rs:613`) refused for author `Assistant` or `Agent{Some}`; `calendarsync` `pilot` true only for author != `Assistant` with no session; agents and inbox `by` is `"pilot"` without a session, `"s1"` with.

## RG-105-3 LocalCli pin
- RG-105-3.1 A memory write outside any bound scope succeeds for `LocalCli` today; a test names it and says chantier 5 flips it.
- CASE-105-7 `reach::allowed(None, &scope("p","e"), Access::Write)` is `Ok(())`; a CLI memory write to scope `("other","env")` without `ARBITRE_SESSION` succeeds. Test name `local_cli_is_unbounded_in_memory`.
