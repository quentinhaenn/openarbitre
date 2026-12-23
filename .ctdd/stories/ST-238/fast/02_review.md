# ST-238, fast Verify: review and measurement (2026-12-23)

Independent review of `c6a12fc9`, by reading only. No critical or high finding, and no sequence found where a verdict becomes laxer, except the one the sheet accepts: a test that failed only because an unnamed test ran beside it.

Medium, already true before this change, left to a follow-up: a check id present in two programs (lib and bin) can `PASS` when one of them aborts without printing a status line, because the exit status is not read. The list now says how many outcomes to expect, so the fix is to compare the counts.

## Same tree, old Verify against new

Tree of `c6a12fc9`, same machine, same build folder, empty stores. Old: the binary built from `main` at `f53a661a`.

| Run | Seconds | Tests started |
|---|---|---|
| Old, cold (build included) | 889 | whole suites of `anvil` and `anvil-agents` |
| Old, already built | 586 | the same |
| New, already built | 12, then 11 | 50 names (13 in `anvil`, 37 in `anvil-agents`) |

The new Verify was not timed cold: it compiles the same programs, so it saves the run, not the build.

The four records are equal in every field except `at` and `commands`: same verdict, distinct cases, tests and minimum for the 14 rules, same hashes. The raw trace lines were not kept, so they were not compared one by one.

Both answer `law_verify_failed`: `REF-05` (3 cases of 10) and `REF-04` (1 of 10) are `VACUOUS`, on `main` as well.
