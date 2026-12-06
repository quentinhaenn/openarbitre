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

# Phase 8 review: ST-49 PR 2 (interface, T-5 and T-6)

`reviewer` and `ponytail:ponytail-review` applied by hand to the interface diff.

## Reviewer: APPROVED with reservations

| Rule | Status | Notes |
|---|---|---|
| RG-ST49-3.1 (client states nothing) | covered | `projects.ts` maps ids and server counts; no path or repository string is read; `projects.test.ts` covers rows 23 and 24 (order kept, unknown id ignored, "no project" bucket) |
| availability on an older server | covered by design | `useProjects().real` follows the catalogue; every screen falls back to the greyed `projects` part or to its earlier look |
| DA F-7 | covered | a `declared` request shows "placed by what the agent said" (Needs, project home), a `proven` one nothing |
| states (empty, loading, service down) | covered | `Loading`, `Empty`, existing service-down banner; project home with no row says "No such project" |
| keyboard | native | selects, links and buttons only; checked headless that the sidebar project links render |
| counts equal lists | **gap (MAJOR, found in the browser)** | the server counts every waiting request, including reports from agents (`form` point), which `toCard` does not turn into cards (pre-existing: Needs you never lists them). A project can read "3 waiting" with 2 rows; the project home says so in one line. Decision for Quentin: see `arbitrations.md` A-9 |

- [MINOR] the project filter lives in each screen's state, not in the route; a shared link does not carry it.

## Ponytail review

No new dependency. `useProjects` is one hook over the existing `useRead`; `SessionRow` and `useSessionAct` are moved out of `Sessions.tsx`, not duplicated; `Row` exported from `Needs.tsx` for the project home. `net: 0 lines possible.`

## Wrong cases tried

`only` inverted, unlisted placement named as a project, critical threshold moved, `proven` basis misread: each failed one `projects.test.ts` test.

## Checked in a headless browser

Temporary store (never the real one) with 3 projects, 2 launched sessions, 4 requests (proven, declared, no project, critical) and a report point: overview cards ("Needs you now" on the critical one, top 2 requests), menu counts, project home of a busy and an empty project, Needs and Sessions filters. Screenshots not committed.
