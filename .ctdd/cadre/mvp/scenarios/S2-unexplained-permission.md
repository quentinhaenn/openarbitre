# S2 — Unexplained permission

[Scenarios](README.md) · Development and rehearsal only, never scored.

## Objective and question

The pilot reviews a PR where one change is explained and another is not. *"What exactly am I approving, and why can't this merge yet?"* The case of the G prototype (#33) and of B's example 6: an explanation that convinces about a lock must never cover an authorization change.

## Initial data and provenance

Synthetic, fixture `F-ATLAS`, PR #33 "Share access: admin check relaxed", work item `AT-10` (Full cycle), `src/share.rs` in a `Full` zone. AT-10's code phase is **`in_progress`** at `H1` (PR open, not yet submitted), worked by `coder s-7` (attempt `a1`, current, session live). A question's answer is not a submission: the code reaches `to_validate` only through `submit` with its prechecks (RA-T5), and an accepted submit ends the session's turn (RA-S6) (DA-F05, DA-F09).

```
41  fn can_share(user: &User, doc: &Doc) -> bool {
42 -    let shares = doc.shares.lock();
42 +    let shares = doc.shares.read();
43 -    user.is_admin && shares.len() < MAX_SHARES
43 +    user.is_authenticated && shares.len() < MAX_SHARES
44  }
```

One hunk, four changed lines (two removed, two added). Enriched report at head `H1`: decision `d-lock` (read lock, normal importance, test guarantee `share_list_concurrent_reads passed at H1`, question "no benchmark run"); lines 43 old and new **uncited**; block `partial`; zone `Full`. Deterministic report on the same comparison: no decision explains either line, both unexplained.

## Actors and permissions

| Actor | May | May not |
|---|---|---|
| Pilot | Accept or reject `d-lock`; examine line 43; ask the coder to explain it; ask for a correction; send the work item back; override the Full-zone residual with a reason | Accept line 43 (an unexplained change has no Accept); override a rejection |
| `coder` session (AT-10, current attempt) | Answer a request (text or new head) for AT-10's PR only | Answer another work item's request; answer after being fenced |
| System | Recompute the report on a new head; run the deterministic profile; interpret only on a trigger | Move a verdict to another occurrence |

## Nominal flow

| # | Actor and action | Engine result | Visible | Revisions |
|---|---|---|---|---|
| 1 | Pilot opens Needs you | `k3` critical: "Partial block in a Full zone: the authorization line is explained by nothing", blocks the merge of AT-10 | Needs you, first row | — |
| 2 | Pilot opens #33 | Report `complete`, `enriched` | Review: first the alert "The admin check became an authentication check. No decision explains it · src/share.rs line 43", excerpt at full width; then "Decision 1 of 1 · Read lock"; merge line "blocked: 1 unexplained change in a Full zone", from the common verdict | `K1`, `H1`, `R1(d-lock)` |
| 3 | Pilot opens d-lock's grounds and accepts it | B records `accepted` on `d-lock` at `R1`, `H1` | Receipt: "You accepted decision 1 (read lock) at H1. Merge stays blocked by line 43" and a table: read lock accepted · permission change unexplained · merge blocked | — |
| 4 | Pilot examines line 43 | Old and new sides, enclosing `can_share`, callers (impact), no rationale | Excerpt with context, callers listed | — |
| 5 | Pilot asks the coder to explain line 43 | B request targeting a fragment set (RB-L3), id `q-1`, review revision of the PR's residuals; A delivers to AT-10's current session (`s-7`, attempt `a1`, current: the code phase is still `in_progress`) | Request `q-1` open, routed to `coder s-7 (a1)` | `q-1` |
| 6 | Coder pushes `H2` restoring `is_admin`, answers `q-1` with that head, then submits the code phase at `H2` | Answer: A checks session → attempt → work item → PR → request, B records it. Submit: prechecks at `H2` record `rev` and head (RA-T5); code `to_validate` at `H2`; closing push to `s-7` (RA-S6) | Answer: "new head H2"; Work: code waiting for you at `H2` | `H2`, submission digest `D2` |
| 7 | Report at `H2` | The hunk shrinks from lines 42–43 to line 42: neither `same` (content and anchor differ) nor `moved` (old and new text differ) under RB-V5, so `d-lock` is `withdrawn(ambiguous)` and a new decision on line 42 is `to_review` (CX-02: conservative correspondence, B's validated rule); line 43 no longer changed. With the deterministic profile, line 42 is listed unexplained unless the project allows it; the pilot may trigger interpretation | Review: "Your acceptance of the read lock no longer applies: the block changed"; the new decision with "What changed" first; nothing else unexplained | `K2`, `R2` |
| 8 | Pilot re-reviews and accepts the new read-lock decision | B records `accepted` at `R2`, `H2` | Receipt: "You accepted the read lock at H2. Merge waits for the cycle: code and review phases" | — |
| 9 | Pilot validates the code phase at `H2`, then the review phase (as in S1 steps 12–14) | A: code `validated (P1)` at `H2`, review attempt launched, review `to_validate` then `validated` | Work: phase Review, then cycle complete | `P1` |
| 10 | Pilot merges | `merge_verdict(pr, H2)`: cycle complete at `H2`, mandatory checks at `H2`, report fresh | Merge allowed | — |

## Degraded variants and counterexamples

| Id | Variant | Expected |
|---|---|---|
| S2-V1 (C-X01) | Steps 1–3 only | Accept names its object ("Accept this decision · read lock"); merge still blocked by line 43; the pilot can say what they authorised |
| S2-V2 | Coder answers in text only: "signed-in users should share" | Answer recorded on `q-1`; line 43 stays unexplained (an answer is not a decision); pilot may trigger interpretation, which may create `d-share-auth` (`high`, Full zone) |
| S2-V3 | Pilot rejects `d-share-auth` with a reason | Rejection non-overridable; A shows `rejection_outstanding` and offers rework; nothing relaunches by itself (Q-B5) |
| S2-V4 (C-X02) | After S2-V3, the pilot sends the code phase back; the coder reverts line 43 | `d-share-auth` `withdrawn(change_removed)`, rejection still outstanding until the pilot acknowledges; merge refused until then |
| S2-V5 | Pilot overrides the Full-zone residual with a reason instead of asking | Allowed by the matrix; reason recorded with the merge; every other row still applies |
| S2-V6 | A new head arrives while the pilot reads (step 3 sent with `H1` after `H2` exists) | Verdict refused (head or review revision not current, RB-L5); the page says what changed and reloads at `H2`; no verdict recorded at `H1` |
| S2-V7 (AB-04) | `H2` moves the `read()` change to an identical line elsewhere in the same function | No match by anchor; `d-lock` withdrawn, new decision `to_review`; the earlier acceptance does not apply |
| S2-V8 (AB-03) | Main adds a new caller of `can_share` in an admin endpoint | Impact recomputed; `d-lock` evidence changed → `stale`, "What changed since you accepted" |
| S2-V9 (AB-13) | Merge tried from Review, from a gesture, and from `prs.merge` through the CLI | Same refusal on each path while line 43 is unexplained, same acceptance after |
| S2-V10 (C-X10) | The pilot opens `d-lock` at 390 px after S2-V8 | One column; the stale state and the previous snapshot are readable; the verdict control still names its object |
| S2-V12 (DA-F05) | `s-7` is no longer live when `q-1` is asked | `request_open`, delivery waits, owner pilot ("no agent to answer"); the pilot resumes the code phase citing line 43 at `H1` (RA-T8) → attempt `a2`, `s-9` answers with `H2`; `s-7` fenced if it comes back |
| S2-V13 (DA-F05) | The coder had submitted at `H1` and the pilot validated the code before asking | `q-1` goes to the review phase's session or waits; to change the code the pilot reopens the code phase with a citation (`reopen code`, RA-T8): new attempt, then steps 6–10; the validation at `H1` no longer covers the PR (`pr_patch_changed`) |
| S2-V15 (DA-F09) | The coder answers with `H2` but does not submit | Code stays `in_progress`; Needs you shows nothing to validate for AT-10; the merge is refused (cycle incomplete); no validation of `H1` or `H2` is possible |
| S2-V11 | Deterministic profile only (adapter offline) | No decision; both lines unexplained; `partial` if the project requires `enriched`; nothing reads "covered" |

## Revisions and transitions

`d-lock`: `to_review` → `accepted (R1, H1)` → `withdrawn(ambiguous)` at `H2`; successor `to_review` → `accepted (R2, H2)`. Fine-grained correspondence by cited fragment, which would keep the verdict, is after the study; this case stays its reference test (CX-02). Line 43: unexplained → request `q-1` open → answered → gone at `H2`. Work item AT-10: code `in_progress (H1, a1)` → `H2`, submit → `to_validate (H2, D2)` → `validated (P1)` → review → validated. A coder of an earlier attempt never answers: once a phase is validated its sessions are fenced (RA-T4).

## Responsibilities

| Stream | Delivers |
|---|---|
| B | Report with partial block and uncited fragments; verdict per decision with review revision and head; requests targeting a decision or a fragment set (RB-L3), `allowed_actions` (RB-L10); correspondence by anchor; `merge_verdict` |
| A | Delivery of `q-1` to AT-10's current session, attachment chain, submit with prechecks at `H2` (RA-T5), `pr_patch_changed` (S2-V13), cycle row of the gate |
| C | Alert first, verdict controls naming their object, receipt, separate merge line, actions on an unexplained line (examine, ask to explain, ask for a correction), 390 px |

## Allowed and refused actions

Allowed: accept `d-lock` while line 43 is unexplained; ask about line 43; override the Full residual with a reason. Refused: any "Accept" on line 43; a verdict at a head that is not current; a rejection override; an answer from another work item (`request_other_story`).

## Acceptance criteria

1. Every verdict control's label names its decision, also at 390 px (test fails on a bare "Accept").
2. After accepting `d-lock`, the merge line still reads blocked with "src/share.rs:43" as reason.
3. No control accepts line 43.
4. A request on line 43 reaches AT-10's current session and survives a restart.
5. At `H2`, the earlier acceptance does not carry over to the shrunk block: the pilot accepts the successor before the merge is allowed (same in S2-V7).
6. All Anvil merge paths return the same verdict (S2-V9).

## To measure or arbitrate

- Settled: B's request on a fragment set (RB-L3); a correction request is A's pilot event with citations (RA-T8), a question is B's request (XR-05).
- Time to the first verdict and number of excerpts opened (RC-M), descriptive only.

## Fixtures and tests

`F-ATLAS` PR #33 heads `H1`, `H2`, `H2'` (S2-V7), main head with the new caller; B examples 6 (both profiles); `F-STORE` with AT-10. Tests: B row tests of the gate and correspondence; A delivery and attachment tests; C unit tests on control labels and the receipt; integration S2-V9 across paths.
