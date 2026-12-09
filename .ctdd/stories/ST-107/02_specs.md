# ST-107: specs

## RG-107-1 `fill_defaults`
- RG-107-1.1 `fill_defaults(action, raw)`: an omitted required list becomes `[]`, an omitted boolean `false` (the rule `mcp/call.rs:~45-60` applies today, moved); a required string or other kind left missing stays missing (refused later by `conforms`); an undeclared key is left in place (refused by `conforms`, `catalog.rs:372`). A non-object `raw` is a `FillError`.
- CASE-107-1 action with required list `states`: `{}` gives `{"states": []}`; `{"states":["a"]}` unchanged. CASE-107-2 required boolean `all` omitted gives `false`; given `true` stays. CASE-107-3 required string `question` omitted stays absent. CASE-107-4 `{"zzz":1}` keeps `zzz`.

## RG-107-2 Dispatcher
- RG-107-2.1 Order: (1) `check_pilot(action, &principal)` (ST-105: `pilot_only`, and `principal_forbidden` for `UntrustedClient` on a `mutating` action); (2) `fill_defaults`; (3) `conforms(input)`; (4) execution through the module lookup (`call.rs`); (5) `conforms(output)`, `Usage` becomes `internal_error`.
- RG-107-2.2 A failure is typed (`DispatchError`: pilot, fill, input, action); each surface maps it to its own ids (AC-4).
- RG-107-2.3 Inter-module: `Env` offers `dispatcher().call(&env.principal, name, input)`; `arbitre_forecast::call` and the `arbitre_pilot` hand call use it. The inner call carries the outer principal (a session stays a session; the old `caller: None` is gone). Same five steps, so an inner output that breaks its schema is `output_mismatch`.
- CASE-107-9 `arbitre.forecast` called as `Agent{Some("s1")}`: the inner plan read runs as that agent (does not consume the pilot's announcement). CASE-107-10 an inner call with an input that breaks the callee's schema is refused by `conforms`, not executed. CASE-107-11 an inner call to a `mutating` action as `UntrustedClient` is `principal_forbidden`.
- CASE-107-5 HTTP `arbitre.memory.search` without `states` returns the same `Output` as the CLI and MCP with the same raw input. CASE-107-6 an output that breaks its schema is `output_mismatch` on every surface. CASE-107-7 a `pilot_only` action from `LocalCli` and from `Agent` is refused `pilot_only` before any store write (store bytes unchanged). CASE-107-8 an action returning `Usage` is `internal_error`.
