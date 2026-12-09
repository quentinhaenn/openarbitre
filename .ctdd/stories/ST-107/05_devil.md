# ST-107: devil's advocate (findings applied, pilot decision 2026-12-09)

1. One `conforms` path with `fill_defaults`. Applied: RG-107-1, RG-107-2.
2. Pilot-only needs `Pilot` only, through `check_pilot(&Principal)`; `UntrustedClient` (restored by the Definition of Done) is refused every write there, tested at the Dispatcher too.
2b. Definition of Done: the inter-module path is unified and tested explicitly (CASE-107-9..11).
3. Scope correction (pilot): the audit 5.6 input fixes (`plan.capacity.show` environment, `memory.search` states, `memory.answer` domain and codomain) and the UI-input guard are out of chantier 1: 5.6 to chantier 5, the guard to chantier 6. The guard, when it comes, wraps `fetch` in `api.ts`, dumps each `(action, input)` to JSON and checks it in Rust with `fill_defaults` plus `conforms`; it will not claim to catch #371. Recorded for then; nothing built here.
4. Heavy for one coder: split into two runs of one PR if needed. Applied: plan header.
