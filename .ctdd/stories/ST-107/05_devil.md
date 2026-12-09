# ST-107: devil's advocate (findings applied, pilot decision 2026-12-09)

1. One `conforms` path with `fill_defaults`. Applied: RG-107-1, RG-107-2.
2. Pilot-only needs `Pilot` only, through `check_pilot(&Principal)`; `UntrustedClient` (restored by the Definition of Done) is refused every write there, tested at the Dispatcher too.
2b. Definition of Done: the inter-module path is unified and tested explicitly (CASE-107-9..11).
3. Scope correction (pilot): the audit 5.6 input fixes (`plan.capacity.show` environment, `memory.search` states, `memory.answer` domain and codomain) and the UI-input guard are out of chantier 1: 5.6 to chantier 5, the guard to chantier 6. The guard, when it comes, wraps `fetch` in `api.ts`, dumps each `(action, input)` to JSON and checks it in Rust with `fill_defaults` plus `conforms`; it will not claim to catch #371. Recorded for then; nothing built here.
4. Heavy for one coder: split into two runs of one PR if needed. Applied: plan header.

## Scope note (pilot, 2026-12-09)
- No overflow into the deferred 5.6: `http_fills_omitted_list` runs on the fake action `arbitre.test.echo` (required `flag` and `tag`), not on `arbitre.memory.search`. The 5.6 input fixes (`memory.search` states, `memory.answer`) stay in chantier 5.
- One exception, so the Dispatcher breaks no existing call: the forecast calls `plan.capacity.show` between modules with an `environment` that the action's schema does not declare (`arbitre_forecast.rs::week_of`). The Dispatcher's `conforms` would refuse it. Red test `forecast_capacity_call_passes_the_dispatcher`; the coder declares `environment` as an optional input of `plan.capacity.show` (the existing `dayplan::environment_prop()`), server side only: no UI or `api.ts` change. The rest of the 5.6 `plan.capacity.show` item (UI side) stays in chantier 5.
