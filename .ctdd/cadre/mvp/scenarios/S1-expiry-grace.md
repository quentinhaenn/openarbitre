# S1 — Expiry grace

> **Amended 2026-12-21 (pilot).** C.4 keeps reading and verification through `law.check`; the full editor and `law.save` are postponed. Steps 3 and 7, V2, V3, V13, V14 and the acceptance criteria change as set out in [scope-reduction-2026-12-21.md](../scope-reduction-2026-12-21.md#3-s1-amendment). The text below is the original until the owners apply it.

[Scenarios](README.md) · Development and rehearsal only, never scored.

## Objective and question

The pilot changes a business rule and follows it to a merged, verified implementation. *"Readers who opened a shared document before noon may keep reading until 12:15. Can I change that rule safely, and see that what was built obeys it?"*

## Initial data and provenance

Synthetic, fixture `F-ATLAS` (generated repository "Atlas, secure document sharing"; C's prototype data made real).

| Item | Value |
|---|---|
| Rule | `laws/sharing.law`, `REF-01` "No new page through an expired link", verdict `pass`, 14 distinct cases, minimum 10, 3 tests, at `B0'` (the commit of the instrumented copy, whose parent is `B0`: `B0` plus the `rt::case` calls in `tests/expiry.rs`; a verdict needs a clean, named commit, and F-ATLAS does not call the runtime); the instrumented verdict and its provenance (execution revision, law and spec hashes, command and output) come from S-A5 PR 1, F-ATLAS supplies the law, spec and tests |
| Proposed text (v2) | adds `\unless request.opened_at < link.ends_at \and request.at < link.grace_ends` |
| Code | `atlas::share::Link { ends_at, status }`; no `grace_ends` field yet |
| Tests | `tests/expiry.rs`: `next_page_refused_after_noon`, `first_open_refused`, `refusal_names_link_expired` |
| Work item | `AT-12 Grace period`, Full cycle, worktree `atlas/at-12-grace`, sheet phase waiting for the pilot |
| Ask | `k1` decide: "REF-01 v2 proposed by spec-writer", blocks AT-12 T-3 and T-4 |

## Actors and permissions

| Actor | May | May not |
|---|---|---|
| Pilot | Read everything; check a draft; save a law to a named worktree (presence); validate or send back a phase (`rev`); accept or reject decisions; merge through the common gate | Save to `main`; override a non-overridable gate row |
| `spec-writer` session (AT-12, current attempt) | Propose the law text, edit `.spec` in its worktree, submit the sheet | Validate its own sheet; act after being fenced |
| `coder` session (AT-12, current attempt) | Implement, run tests, submit the code phase | Change or delete a locked test; edit the law after plan validation without raising `law_changed_since_plan` |
| System | Run `law verify`, mandatory checks, B's deterministic profile | Interpret with the model without a trigger or authorization (B AR-7) |

## Nominal flow

| # | Actor and action | Engine result | Visible to the pilot (place) | Revisions |
|---|---|---|---|---|
| 1 | Pilot opens Needs you | `k1` first among *Yours*, reason and what it blocks | Needs you: "Grace period after a share link expires · blocks T-3, T-4" | — |
| 2 | Pilot opens `REF-01` | `law.status v2` for `sharing` | Laws: rule in words (current and proposed), source, hallmark `pass · 14 distinct cases, minimum 10 · 3 tests · B0'` | law hash `L0`, spec hash `S0`, execution revision `B0'` |
| 3 | Pilot opens the proposed text as a draft on `atlas/at-12-grace` | `law.check {text}` returns one `resolve` diagnostic, code `missing` ("unresolved name"), on line 12, on the exact span of `link.grace_ends` (15 characters, 1-based, inclusive; pinned in F-ATLAS `expected.json`, confirmed by S-A5 PR 1): no Rust item for `link.grace_ends` | Laws editor: diagnostic on its range, in the panel; Bench shows the proposed column **not evaluable: unresolved name link.grace_ends**, declared examples only | draft base `L0` |
| 4 | Pilot reads the Bench | Rows 12:00 and 12:15 with provenance (`generated` from `\example`, `declared` from the sheet); uncovered situations listed (page streamed across 12:00, downloaded content, clock skew) | Bench: provenance word on every row; no evaluated value | — |
| 5 | Pilot sends the sheet back to its writer with a note "add `grace_ends` to Link and resolve it" | A: `resume` on the sheet phase (`rev` checked; `back-sheet` is refused from the sheet itself, CX-01), new attempt `a2`, old session fenced | Work item: phase Sheet, attempt 2, note shown | attempt `a2` |
| 6 | `spec-writer` (a2) adds the `\resolve`, submits | sheet `to_validate`, submission digest recorded | Needs you: `k1` again, "sheet resubmitted" | sheet digest `D1` |
| 7 | Pilot checks and saves REF-01 v2 | `law.check` clean; `law.save {worktree, path, base: L0, text}` → the law file committed alone in the sheet's copy, author the pilot; refused `copy_busy` while a live session works there; the commit becomes the work item's next base (RA-G12, pilot decision 2026-12-20) | Laws: saved, verdicts of REF-01 read "stale: law changed" | law hash `L1` |
| 8 | Pilot validates the sheet | A records the law and spec hashes of the cited domains at the commit the next copy starts from (RA-G5, CX-06) | Work: phase Devil's advocate | validated sheet `D1`, `L1`, `S1` |
| 9 | `devil-advocate` submits; pilot validates | phase `da` validated | Work: phase Skeleton | — |
| 10 | `skeleton`, in a copy that starts from the law commit, writes the red tests (12:00 and 12:15); pilot validates | test lock sealed; the law at the new head is `L1` | Work: phase Code | head `H0`, tests locked |
| 11 | `coder` implements the grace, submits | mandatory checks at submit or at the gate: cited tests pass, `law verify sharing` no blocking verdict at `L1`, test lock holds | Work item: `gates` with each check `enforced`, its result and its head | head `H1` |
| 12 | Pilot validates the code phase | change validated | Work: phase Review | validated change `P1` |
| 13 | `reviewer` submits the C-TDD review; B's deterministic report on the PR | review phase `to_validate`; decision on `REF-01` behaviour with guarantee `law REF-01 pass at H1`, tests `passed at H1` | Review: the C-TDD review and the decisions side by side, each with its own control and owner | comparison `K1`, review revision `R1` |
| 14 | Pilot validates the review phase (A) and accepts the decision (B) | two records: A's phase validation; B's verdict with `R1` and `H1` | Receipt names both acts: "Review phase validated · decision accepted at H1 · merge allowed" | — |
| 15 | Pilot merges | `merge_verdict(pr, H1)`: cycle complete (five phases validated), law at `H1` equals `L1`, mandatory checks at `H1`, report fresh, no rejection | Merge done; work item ends | — |

## Degraded variants and counterexamples

| Id | Variant | Expected |
|---|---|---|
| S1-V1 (C-X07) | Step 3 as written: unresolved name (code `missing`) | Diagnostic on its range; Bench proposed column "not evaluable" with the reason; no invented value; save allowed (a draft may be incomplete) but the sheet's `law verify` blocks code submit |
| S1-V2 (C-X08) | Between steps 3 and 7, the `spec-writer` saves another edit to `sharing.law` | `law.save` refused `conflict {theirs}` because base `L0` ≠ current; three-way view base · theirs · mine; nothing written |
| S1-V3 | Pilot tries to save to `main` | Refused before any write |
| S1-V4 | Law edited after step 8 (Full, before the skeleton seal) | `law_changed_since_plan`; code submit refused until the sheet is reopened |
| S1-V5 | Coder edits `next_page_refused_after_noon` or adds `#[ignore]` | Test lock refuses at submit or at the cycle gate (`test_changed`) |
| S1-V6 | Coder's tests exercise REF-01 with 4 distinct cases | `vacuous`-class result below minimum, worded "4 distinct cases reported by tests, minimum 10"; never shown as success |
| S1-V7 (AB-12) | A cited test fails; pilot tries B's override on the Tests row | Merge refused: A's obligation wins over B's override |
| S1-V8 (AB-02, C-X06) | Main merged into the branch without touching the PR's lines | Validation kept (same patch, anchors carried); report refreshed; every execution result of `H1` out of date; merge waits for checks at `H2`; the pilot sees why |
| S1-V9 | Rule evaluation (A-C7) absent | Bench shows declared and generated rows only, the evaluated column "not evaluable"; nothing else blocks |
| S1-V10 | Pilot opens step 7 at 390 px | Rule readable in words; editing stays functional with Check, Save and Read in a toolbar (C RC-L11) |
| S1-V11 (CX-06) | `serve` restarts between steps 7 and 10, or an agent changes the law afterwards | The law commit and the recorded hashes are stored; at every code submit and at the gate the law at the head is compared with `L1`: `law_changed_since_plan` before the seal, `law_locked` after it, never a silent pass |
| S1-V13 | Pilot saves while the sheet's session is still live, or `lost`, in its copy | `copy_busy {session, state}`, nothing written |
| S1-V14 (DA-F02) | Tab 1 shows the sheet to validate; in tab 2 the pilot saves the law, which moves the next base; back in tab 1 they validate | `rev_stale`; the page shows the new base and the save's commit |
| S1-V12 (CX-01) | Pilot tries to merge after accepting the decision while the review phase is not validated | `merge_verdict` refuses: cycle incomplete, not overridable |

## Revisions and transitions

Sheet: `to_validate (a1)` → `resume` → `in_progress (a2)` → `to_validate (a2, D1)` → `validated`; then `da`, `skeleton` (`H0`), `code` (`H1`, `P1`) and `review`, each `to_validate` → `validated`. Law: `L0` → `L1`; REF-01 verdict `pass@B0'` → `stale` → `pass@H1/L1/S1`. Code: `in_progress` → `to_validate (H1, P1)` → `validated`. Report: `K1/R1`, decision `to_review` → `accepted`. Work item: `ended`.

## Responsibilities

| Stream | Delivers |
|---|---|
| A | `law.status` v2 (verdicts with execution revision, `stale`, diagnostics with file and range), RA-G5 law hashes, test lock, mandatory checks, cycle gate; `law.check` (RA-G11) in S-A5 PR 1, `law.save` (RA-G12, RA-G13) in S-A5 PR 2 |
| B | Guarantees carrying law verdicts and test runs with their execution revision; decision linked to the rule (rule ids observed, `law_verdict` refs, Q-B4) |
| C | Needs you row, law reader and editor, diagnostics on range, draft lifecycle and three-way conflict, Bench with provenance, review and receipt |

## Allowed and refused actions (summary)

Allowed: check a draft without presence (C-AR-10, if the action is not `pilot_only`); save with presence to a named worktree; validate with `rev`. Refused: save to `main`; save on a changed base; validate with a stale `rev` (`rev_stale`); a fenced session's submit (`session_fenced`); merge with checks not at the current head.

## Acceptance criteria

1. From Needs you, the pilot reaches REF-01 in one step and reads current and proposed rule in words.
2. The unresolved name shows on line 12, on the exact span of `link.grace_ends` (15 characters, 1-based, inclusive; pinned in F-ATLAS `expected.json`, confirmed by S-A5 PR 1), and the Bench says "not evaluable" with that reason (test fails if any evaluated value is shown).
3. A save on a changed base writes nothing and shows the three sides.
4. After the save, REF-01's verdict reads stale until the next verify; after verify at `H1`, it reads `pass` with `H1`.
5. A locked test edit is refused; a failing cited test blocks the merge even with a B override.
6. After merging main (S1-V8), the merge waits for checks at the new head and the pilot can say why.
7. The merged head obeys 12:00 and 12:15 boundaries (tests at `H1`).
8. The five phases of the Full cycle are each validated by the pilot; accepting the decision alone never allows the merge (S1-V12).

## To measure or arbitrate

- Step 4, `generated` rows: Atlas's `sharing.spec` has no `\example`, so S-A5 PR 1 proves those rows on a synthetic law only; a C.4 fixture closes the gap.
- Settled: `law.check` (S-A5 PR 1, no presence) and `law.save` (S-A5 PR 2) owned by A.
- Settled 2026-12-20: `law.save` commits the law file alone, author the pilot; the next phase starts from that commit (CX-06).
- Cost of rerunning checks after each merge of main (A's remark, S-A5 measurement).

## Fixtures and tests

`F-ATLAS` heads `B0`, `H1`, `H2` (main merged); `F-STORE` with AT-12. Tests: A wiring tests for RA-G4, RA-G5, RA-G2 at the gate; `law.save` conflict test; C unit tests on the draft reducer, diagnostic placement and Bench provenance; B guarantee mapping test; integrated rehearsal steps 1–15 on real engines.
