# S4 — Interrupted orchestration

[Scenarios](README.md) · Development and rehearsal only, never scored.

## Objective and question

Several agents work while things break: a session is lost, the server restarts, an answer arrives late, a rejected decision is revised. *"Who owes what now, which session still has authority, and does my refusal still hold?"*

## Initial data and provenance

Synthetic, fixtures `F-STORE` (store snapshot, simulated launcher with fault injection) and `F-ATLAS` (PRs).

| Work item | Phase | Attempt, session | PR |
|---|---|---|---|
| AT-10 Share access | Code `in_progress` | a2, `coder s-7` live | #33 at `H1`, **two independent hunks** (DA-F04): the read lock at `src/share.rs` l.42 (`d-lock`), the authorization check at l.51 in `may_share` (`d-share-auth`, `high`); S2's single-hunk shape is variant S4-V14 |
| AT-11 Download receipts | Code `in_progress` | a1 `coder s-4` live | #34 |
| AT-12 Grace period | Sheet `in_progress` | a1 `spec-writer s-9` live | none yet |
| — | — | — | #37 opened outside Anvil, no work item |

## Actors and permissions

Pilot (resume, declare ended or lost, answer any request at any time, review); sessions (act only for their own work item and current attempt); system (reconciler, delivery, `serve` restart); simulated launcher (can crash, return no reference, list a session late).

## Nominal flow

| # | Event | Engine result | Visible (Needs you, Work) | Revisions |
|---|---|---|---|---|
| 1 | Pilot rejects `d-share-auth` on #33 ("no authorization change in this story") | B: `rejected`; `outstanding_rejections(#33)` = 1; A: `rejection_outstanding` on AT-10, actions offered, **no relaunch** | Needs you: AT-10 "1 decision rejected: what next?" | `R(d-share-auth)` |
| 2 | Pilot asks `q-2` on `d-lock` ("benchmark?") | B request `q-2`; A delivery record, delivered to `s-7` (a2) | `q-2` routed to `coder s-7` | `q-2` |
| 3 | `serve` restarts and cannot read the tool list for 5 minutes; the pilot declares `s-7` lost (RA-S5, presence) | `observation_unavailable since T`, then `s-7` `lost` (never deleted) | AT-10, owner pilot: leading condition `rejection_outstanding` (step 1, not yet cited, RA-W2), `session_lost` shown with it, "the coder may still be running"; actions: declare ended, then resume with cites; `q-2` waits | — |
| 4 | Pilot declares `s-7` ended and resumes AT-10 with a note citing the rejected decision (RA-T8) | A: new attempt a3, `s-7` fenced; launch message lists `q-2` and the rejected decision with the tasks whose files it touches | AT-10 under *Waiting on others*: `working`, owner `s-11`; the rejection listed as "under correction", merge still refused (XR-19, A 3.5) | attempt `a3`, session `s-11` |
| 5 | `s-7` comes back and answers `q-2` | `session_fenced`; nothing recorded by B | Nothing changes for the pilot except a refused event in the history | — |
| 6 | `s-4` (AT-11) answers `q-2` | `request_other_story`; nothing recorded | — | — |
| 7 | `s-11` (a3) pushes `H2` changing `d-share-auth`'s code and answers `q-2` with text | Report at `H2`: `d-share-auth` `stale`, rejection still outstanding; `q-2` answered for `R(d-lock)` still current → recorded | Needs you: AT-10 "rejected earlier, changed since: re-review"; `q-2` answered | `H2` |
| 8 | Pilot re-reviews and accepts the new version of `d-share-auth` | Rejection cleared on that carrier only; `d-lock` is still `to_review` with `q-2`'s answer attached (B: `clarification_requested`, answered → `to_review`) | Needs you: AT-10 "1 decision to review: the coder answered your question"; a satisfied request is not a decision | — |
| 9 | Pilot reads `q-2`'s answer and accepts `d-lock` | B records `accepted` on `d-lock` at its current review revision | Needs you: nothing for AT-10's review; merge per gate (cycle, checks) | — |

## Degraded variants and counterexamples

| Id | Variant | Expected |
|---|---|---|
| S4-V1 (AB-05, C-X02) | Step 7, then `H3` removes the change | `withdrawn(change_removed)`; rejection outstanding; merge refused until the pilot acknowledges |
| S4-V2 (AB-06, C-X04) | `H2` splits `d-share-auth` into two successors; pilot accepts the first | The second still carries the rejection; merge refused |
| S4-V3 (AB-07, C-X03) | `H2` touches 300+ files: report `unavailable` | No decision list; `outstanding_rejections` still lists the rejection; AT-10 still shows it; merge refused |
| S4-V4 | B's log unreadable | `rejection_unknown` on AT-10; merge refused without override |
| S4-V5 (AB-11) | `s-11` answers `q-2` after `d-lock` became stale | Recorded as history only; `d-lock` stays stale |
| S4-V6 (AB-08) | `q-2` asked, interruption, resume, answer | One request, one delivery record, answer attached to `q-2` |
| S4-V7 | Delivery fails 5 times | `delivery_failed`, owner pilot, "answer yourself" |
| S4-V8 (C-X09) | Pilot asks on #37 (no work item) | Request in `unrouted`, reachable from Work |
| S4-V9 (CX-07) | At step 3 the tool list is readable and `s-7` is not in it | `ended (not_found)`, not `lost`; `rejection_outstanding` leads with `no_live_session` shown; resume offered directly; nothing auto-relaunched |
| S4-V13 (XR-19) | During step 4, `s-11` is lost | The rejection leads again, owner pilot, with `session_lost` shown |
| S4-V10 (C-X05) | Launcher returns no reference, session listed later by name | `lost`, then adopted; one session only, attempt kept |
| S4-V11 | Pilot answers `q-2` from the UI while `s-7` is live (Q-B3) | Recorded with the pilot as responder; delivered to the live session |
| S4-V12 | Pilot validates with a stale `rev` while the reconciler moved the item | `rev_stale`, the current state shown |
| S4-V14 (DA-F04) | #33 in S2's shape: lock and authorization in **one hunk** | At `H2` the shared hunk changes: `d-lock` and `d-share-auth` `withdrawn(ambiguous)` (RB-V5); successors `to_review`, the one carrying the authorization inherits the rejection (RB-L6); `q-2`'s answer recorded as history (RB-L3), `d-lock`'s successor needs a new review; merge refused until the pilot re-reviews and clears the rejection on its carrier |

## Revisions and transitions

AT-10: a2 (`s-7`) → `observation_unavailable` → declared `lost` → ended → a3 (`s-11`); `d-share-auth`: `rejected` → `stale` (inherits) → `accepted` (or V1/V2/V3 paths); `q-2`: open → delivered → answered.

## Responsibilities

| Stream | Delivers |
|---|---|
| A | Reconciler, `lost`, fencing, attempts, attachment chain and errors, delivery records, conditions `rejection_outstanding`, `rejection_unknown`, `request_open`, `delivery_failed`, `unrouted`, `observation_unavailable` |
| B | Lineage, `outstanding_rejections(pr)` independent of the current report, `unknown`, requests and answers with history |
| C | Work frame separating what the agent does, what the system observes and what the pilot may do; attempts listed; actions served by A; rejection reading "rejected earlier, re-review" |

## Allowed and refused actions

Allowed: resume, declare ended or lost, answer any request (pilot), acknowledge a withdrawn rejection. Refused: answers from fenced sessions or other work items; any automatic relaunch after a rejection; merge with a rejection outstanding or unknown.

## Acceptance criteria

1. After steps 3–4, the pilot names which session has authority and why (screen or `chantier.show` output recorded).
2. Steps 5 and 6 change nothing in B's log (test asserts the log length).
3. In S4-V2 and S4-V3 the merge is refused and the reason names the rejection.
4. No step relaunches an agent without a pilot action or an owed launch.
5. Two stories active at once in the integration test (AB-09, AB-10).
6. After step 8, `d-lock` is still listed to review with the answer attached; an answered request never counts as a verdict (DA-F10).

## To measure or arbitrate

- Delivery tries and the 5-minute observation threshold are A's values; measured in the rehearsal, not tuned here.

## Fixtures and tests

`F-STORE` (AT-10, AT-11, AT-12, sim launcher), `F-ATLAS` #33 heads `H1`–`H3`, #37. Tests: A scenarios 1, 3, 4, 5, 9, 12, 13, 16, 18; S-A6 exit (AB-01, 05, 07–10); B.3 lineage and `outstanding_rejections`; C Work frame on A-C2/A-C3 fixtures; integrated rehearsal steps 1–8.
