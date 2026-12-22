# ST-223 devil's advocate (2026-12-22, Opus)

On the first draft of `02_specs.md` and `04_plan.md`: 15 objections (5 blocking, 8 major, 2 minor), all accepted. The review read the code and ran nothing. The revised text has not had a second pass.

| Id | Objection | Folded into |
|---|---|---|
| O-1 | an agent's gesture run bypasses `call::execute` | RG-20 |
| O-2 | gesture without head; `production` scope skipped | RG-20, ceilings |
| O-3 | `acknowledge` unreachable | RG-15 |
| O-4 | unserialised writes | RG-6, 8 |
| O-5 | override unavailable to gestures; paths named wrongly | RG-21, AC-7 |
| O-6 | reused ids | RG-2, 11 |
| O-7 | large PR stuck; partial reports and lineage | RG-7, D-4 |
| O-8 | partly covered rejection cleared | RG-9 |
| O-9 | freshness weaker than the matrix; stale base | RG-22, D-1, T-7 |
| O-10 | A's function not on `main` | D-6, row cycle |
| O-11 | rows without a source | RG-19 table |
| O-12 | override wider than what was seen | RG-21, 22 |
| O-13 | Review screen broken in between | RG-18, T-10 |
| O-14 | module off | RG-23, D-5 |
| O-15 | counts, names, cuts | plan, table D |
