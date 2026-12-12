# ST-174: Laws (C-TDD)

Chantier 6, epic U. Light cycle (size M, zone Gen, UI only). Shares one PR with ST-173.

## Need
The Laws tab shows, per domain of `law.status`, the `.law` with its diagnostics inline, the name-resolution table, the model-check result, the skeleton lock and the last verdicts; the pilot can compile (check) and verify.

## Acceptance criteria
- AC-1 Diagnostics sit on their line (1-based) of the `.law` text; one outside the text is listed apart.
- AC-2 Diagnostics of kind `resolve` form the name-resolution table; `model_check` give the model-check result (none = passed, only when a spec exists).
- AC-3 Verdict badges: PASS ok; FAIL, DRIFT bad; VACUOUS, MISSING, other warn.
- AC-4 Skeleton lock reads "free" or "locked by <ids>".
- AC-5 Compile sends `{check:true, repo}` (writes nothing). Verify sends `{repo}` and runs as a background task (idle, running, done, failed); a second start while running is ignored.
- AC-6 In a story page: the rules and verdicts of its domain.

## Out of scope
Writing a `.law`; engine changes.
