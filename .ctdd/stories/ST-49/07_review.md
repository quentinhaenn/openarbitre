# Phase 8 review: ST-49 PR 1 (server, T-1 to T-4)

`reviewer` and `ponytail:ponytail-review` invoked on the diff; both returned instructions only, applied by hand (their axes and formats followed).

## Reviewer: APPROVED with reservations

| Rule | Status | Notes |
|---|---|---|
| RG-ST49-1.1, INV-1 | covered | `membership.rs` unit rows 1, 5 to 9 and a proptest over permutations |
| RG-ST49-1.3 (rows 2 to 4, 25, 26) | covered | unit (`a_request_follows_the_first_rule_that_matches`) and binary rows 2, 3, 25 |
| row 27 | unit only | no surface deposits an unverified request that names an existing session (report points are the only ones, and carry no `repo`) |
| RG-ST49-1.4, INV-2 | covered | proptest, and totals against `gesture list` in the binary test |
| RG-ST49-2.1/2.2, INV-3 | covered | counts are lengths by construction; rows 12 to 16, 22 in binary tests |
| row 17 | covered | a gesture record without an item is skipped (the only undecodable case the wiring can meet: it reads text fields only) |
| INV-4 | covered | two requests differing only in `repo` read identically |
| RG-ST49-4.1, INV-5 | covered | rows 18 to 20, no foreign name, id or path in the bound reading |
| PROP-1 | covered | repository moved, only the two project writes in the log |
| PROP-3 | gap (MAJOR, accepted) | no counting store: the action is a fixed set of whole-category reads; the measure (50 ms, 300 requests, 50 sessions) stands in |

- [MINOR] R-1: `critical` and `live` travel in two maps beside the pure `Request` and `Session`; acceptable, the pure rule has no use for them.
- [MINOR] R-2: the `recipient == Pilot` condition of `waiting()` is exercised by an agent-addressed report point (wrong case tried).

## Ponytail review

`arbitre_project.rs`: lean; the `alone` local could be inlined (kept for reading). No new type beyond the two fact structs the plan names. `net: -1 line possible.`

## Wrong cases tried

membership: unambiguity check inverted, `Proven` basis dropped for verified requests. Wiring: item `Active` check removed, recipient check removed, `critical` forced false, `live` forced true, bound-session filter disabled, `unassigned` shown to a bound session, module-disabled check removed, item-less record not skipped. Each failed one test. (A mutation script that restored files with an old mtime made cargo reuse a stale binary once; fixed with `touch`.)

## Mutation catch-up (suspended this sprint)

`crates/memory/src/membership.rs` (Full). Std files: `arbitre_project.rs` and the two accessors.
