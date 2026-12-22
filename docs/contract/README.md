# Frozen-contract additions, one file per story

A story that adds to the frozen contract (error ids, actions, records, add-only fields; see `CONTRIBUTING.md`, "Frozen contract") writes its entry in `docs/contract/ST-xx.md`, not in `CONTRIBUTING.md`: two stories no longer edit the same lines. Entries written before ST-89 are in [before-ST-89.md](before-ST-89.md). A story adding a `pilot_only` action also adds `crates/cli/tests/pilot_only/ST-xx.txt` (one action name per line).
