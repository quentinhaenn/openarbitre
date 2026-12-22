# ST-223 devil's advocate (2026-12-22, Opus)

On the first draft of `02_specs.md` and `04_plan.md`: 15 objections (5 blocking, 8 major, 2 minor), all accepted. The review read the code and ran nothing. The revised text had a second review, below.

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

## Second review (2026-12-22, another Opus reviewer, on the text after the fold)

Verdict: ready after edits. It read code and texts and ran nothing. 3 blocking, 7 major, 5 minor, all accepted and folded in; the edits themselves were not reviewed again.

| Id | Finding | Folded into |
|---|---|---|
| B1 | acknowledging a withdrawn decision cleared its live successors | RG-8, 9 |
| B2 | a block that cannot be mapped counted as gone | RG-7, 9; T-2 |
| B3 | only the first object of a gesture was checked | RG-20 |
| M1 | a late report of an older head could become current | RG-6 |
| M2 | a rejection on a PR too large to analyse had no exit | RG-15, D-10 |
| M3, M4 | rows of an `unavailable` report; open requests on lines | RG-19 |
| M5 | a refusal at run time could be lost | RG-20 |
| M6 | acceptances stale at each head because of the quote's revision | RG-1 |
| M7 | no event id in the inputs | RG-12, 14, table D |
| m1 to m5 | trailer, old rejections, the gap before PR 3, owner of `CURRENT`, head not pinned | RG-21, D-9, D-6, T-5, ceilings |
| Decisions missing | | D-7 to D-10 |
