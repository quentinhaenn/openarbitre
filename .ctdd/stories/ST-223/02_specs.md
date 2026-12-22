# ST-223 specs (v4, after two reviews and the pilot's arbitration of 2026-12-22)

Terms. *Current report*: the report of the last head seen, named by `CURRENT/<pr>`, whatever its status. *Predecessor*: the last report with a decision list (ST-207 C6). *Carrier*: a decision that owes a rejection. Parts A, B, C and E's table are pure (`crates/diff`), computed at each read; nothing is cached.

**Principle (pilot, 2026-12-22): a technical transformation of the change must never be enough to cancel a human decision.** Splitting, moving, removing, putting back, renaming or rebasing lines changes how a rejection is tracked, never whether it is owed; only an act of the pilot on that content clears it. Where a rule below falls short, it is a stated ceiling with a condition, not a choice.

## A. Review revision and state

- **RG-ST223-1** `review_revision(d)` = sha256 of the canonical encoding of the evidence revision (ST-207 D1), category, importance, before, after, rationale, risks, questions, alternatives, each statement with its basis and the text of its quote, never the quote's id or revision (they change at each head or rebase). No editorial exemption. *(C-1)* It also covers the role and claim the model gives each source, which the pilot reads; not what Anvil itself says of the changed lines.
- **RG-ST223-2** `state(d, log)`: no verdict gives `to_review`; a verdict at another review revision gives `stale`; `clarification_requested` with an answer gives `to_review`; `acknowledged` on a live decision gives `to_review`, whatever its revision *(C-2, D-10)*, or `clarification_requested` when a question at this revision has neither an answer nor a later acceptance at this revision *(C-5)*; else the verdict.
  Facts and stripped decisions keep their id across heads with new content (ST-207 C3, C7), so an acceptance becomes `stale` through the review revision and never survives a content change.
- **RG-ST223-3** `changed(snapshot, d)` lists the presented fields and the evidence parts that differ, with both values.
- **RG-ST223-4** `checks(d)` names each condition that held when a verdict is kept (RB-V7); served by `diff.reviews`.

## B. Log, lineage, rejections

- **RG-ST223-5** Verdict record `review-log/<pr>/<decision>/<stamp>`: `{decision, verdict, reason?, head, report, review_revision, snapshot, at}`; `accepted`, `rejected`, `clarification_requested` or `acknowledged`. Never updated or deleted. The actor is the core principal, never an input.
- **RG-ST223-6** One file lock is held from the read to the write of every `CURRENT` move, verdict, request, answer and override (the store has no conditional write; same pattern as `agents_session.rs::lock`). Under it, a report is published only if it was computed against the predecessor still in force; otherwise it is recomputed. A report whose head or context revision is no longer the PR's is stored aside and never becomes current (RB-R6).
- **RG-ST223-7** `CURRENT/<pr>` always moves to the report of the head, `unavailable` included. The predecessor moves only to a report with a decision list, and in the same `apply` the lineage is written: `lineage/<pr>/<decision>/<report>` = `{reason, successors, review_revision, blocks}`, `blocks` holding each former block as `followed`, `gone` or `unmapped`; a block whose exact text is changed elsewhere in the file, at a place no other former block matches, is `unmapped`. The record carries its time, on the clock of the log. A lineage never clears anything.
- **RG-ST223-8** A decision owes a rejection when the latest of `accepted`, `rejected`, `acknowledged` on it is `rejected`; with none of the three it owes if one of its predecessors was rejected and not accepted since. An `acknowledged` clears the withdrawn decision alone: its successors still inherit the rejection. `clarification_requested` never counts.
- **RG-ST223-9** The successors of a withdrawn decision that owes all carry. It stays a carrier itself, until acknowledged, when it has no successor, or while one of its former blocks is still changed, or `unmapped`, and cited by no successor. An `accepted` on one successor clears that one only. *(C-3)* A successor takes the rejection over only while it owes it itself, or once the pilot **accepted** it, at its current review revision, after the first lineage record that names it since the rejection it owes was given (its own, or the latest one it inherits). An acceptance older than the succession or than the rejection, an acceptance of another content, or the acknowledgement of a successor clears nothing but, for the last, that successor.
- **RG-ST223-10** `outstanding_rejections(pr)` is `known([...])`, one entry per carrier and one per open objection (RG-24), or `unknown(reason)` when a log, lineage, objection or old review record of the PR cannot be read.
- **RG-ST223-24** (D-9) A rejection recorded with `diff.review` never disappears. Every old record of the PR in state `rejected` is an *objection to re-examine*, whether or not its decision still exists with the same content: today one whose decision changed silently stops applying. The old records are read where they are, never copied, changed or deleted; none is attached to a new decision by Anvil, because the two kinds of decision have no common identity. An objection stays open, and counts as an outstanding rejection, until the pilot resolves it (`diff.objection.resolve`) with a reason: `settled`, or `moved` to a named decision, which must already carry a rejection by the pilot at its current review revision. An old record that does not decode gives `unknown`, never silence.
- **RG-ST223-11** An id used once in a PR is never given to another decision, withdrawn ones included (ST-207 B2); so an identical change that comes back after an acknowledgement is a new decision, `to_review`.

## C. Requests and allowed actions

- **RG-ST223-12** Request `request/<pr>/<id>`: target `{decision, review_revision}` or `{report, block, fragments}`, question, at. Answer `answer/<pr>/<request>/<event>`, the event id being an input: responder, text or new head, applicable, at. A repeated event id is a no-op.
- **RG-ST223-13** A decision target applies while its review revision is current; a fragment target until its block is `gone` *(C-4: a block that cannot be followed keeps its question open; the pilot can close it by answering)*. Otherwise the answer is recorded with `applicable: false`.
- **RG-ST223-14** `answer(request, pr, event, responder, answer)` refuses `request_not_found` and `request_other_pr`; the caller (A) has checked the session. An answer never changes a decision, a block or a rejection.
- **RG-ST223-15** `allowed_actions(pr, head, target)` follows `04-architecture.md` "Allowed actions"; empty when the head or review revision is not current. For a withdrawn carrier the current revision is the one in its lineage record (without one, that of its last verdict, else the word `unrecorded`: a damaged store never leaves a rejection nobody can clear), and the only action is `acknowledge`. When the current report is `unavailable`, a carrier of the predecessor is served the same way: `acknowledge`, with the text "clears your rejection; this head is not analysed". (D-10) That gesture and the override of the analysis row are distinct: neither does the other's work, and accepting that an analysis is unavailable leaves every rejection owed. Its input names the decision and requires a reason in this case. The writes call this same function.

## D. Actions (module `diff`)

| Action | Who | Effect |
|---|---|---|
| `diff.verdict {pr, head, decision, review_revision, verdict, reason?}` | pilot-only | RG-5; `reason` 1 to 200 characters, no control character, required for `rejected`, refused otherwise |
| `diff.ask {pr, head, decision?, review_revision?, block?, fragments?, question}` | pilot-only | RG-12, plus `clarification_requested` for a decision |
| `diff.answer {pr, request, event, answer}` | pilot-only | RG-14, the pilot as responder; sessions answer through A |
| `diff.objection.resolve {pr, objection, outcome, decision?, reason}` | pilot-only | RG-24; `outcome` is `settled` or `moved`, `decision` only with `moved` |
| `diff.override {pr, head, report, version, codes, reason}` | pilot-only | RG-21 |
| `diff.reviews {pr}`, `diff.actions {pr, head, target}` | read | RB-L9, L10 |
| `diff.snapshot {pr, decision, review}`, `diff.version {pr}` | read | RB-X2, X3 |
| `diff.gate {pr, head}` | read | rows of part E |

- **RG-ST223-16** Each refusal has its id and writes nothing: `review_stale_head`, `review_stale_revision`, `review_not_allowed`, `review_reason_invalid`, `report_not_current`, `override_not_allowed`, `request_not_found`, `request_other_pr`, `objection_not_found`, `objection_target_invalid`.
- **RG-ST223-17** `diff.version` counts the `CURRENT` moves, log, request, answer and objection resolution records of the PR; none is ever deleted, so it only grows. Overrides are not counted.
- **RG-ST223-18** `diff.review` (verdicts on summary decisions) and its use in the gate are removed in the PR that switches the Review screen to `diff.verdict`, never before; RG-24 and the new gate land in that same PR, so that no commit on `main` protects a rejection less than the one before. The stored records stay.
- **RG-ST223-25** (D-6) A refusal is never shown as blocking before every merge path honours it. Until PR 3, `diff.gate` answers `enforced: false` with "Shown for information: Anvil does not apply this yet", `diff.verdict` answers the same sentence with a rejection, and the Review screen keeps the present verdicts, the ones that block. `enforced` becomes true in PR 3, once `prs.merge`, the grant and the run of a gesture all call the verdict (AC-7 tests).

## E. One merge verdict

- **RG-ST223-19** `merge_verdict(facts) -> rows` is pure, one row per dimension: state `ok`, `warning` or `refused`, reasons `{code, text, override_allowed}` as in the signed matrix. A fact that cannot be read is refused without override. With an `unavailable` report the review and residuals rows are `warning: not analysed` and the analysis row alone refuses.

| Row | Source of the fact | In the MVP |
|---|---|---|
| cycle | A's `cycle_gate` (ST-208 PR 2), work item found by repository and branch | an unreadable lookup refuses. The row is never `ok` while one of its mandatory checks is `absent`, and they have no source until S-A5 PR 2 (frozen): so in the MVP it is at best a `warning`, reason `checks_absent`, with a validated work item (D-7). Without a work item: `warning`, reason `no_work_item`, since no cycle was followed |
| freshness | `CURRENT/<pr>`; comparison key and context recomputed; base ref, base commit, head and body as the forge gives them now | complete |
| rejections | RG-10 | complete |
| invariants | the same computation as `diff.summarize` today, called by the facts function | complete, as today |
| laws, tests | none: `guarantees` is empty (ST-207 B12) | (D-7, temporary) four states told apart: `absent` (Anvil knows no check), `not_run` (a check without a result at this head), `failed`, `passed`. In the MVP every row is `absent`: a warning, never `ok`, and no sentence concludes anything good from it. `failed`, `missing` and `vacuous` refuse as in the matrix once a source exists |
| analysis | report status against the required profile | complete; an `unavailable` report is overridable, so a very large PR is not stuck |
| review | RG-2 on the current report, and the open questions on lines that still apply. A question on a decision counts through its state only *(C-5)*: it stops refusing once the pilot accepts that decision, after the question and at its current revision | complete |
| residuals | the report's accounting and zones | complete |

- **RG-ST223-20** Where it runs. (a) `call::execute` for `prs.merge` and `agents.gesture.grant`; (b) `envelope_run` just before `agents.take`, because a gesture run by an agent executes in its own process and never passes through `call::execute`. It applies to every `code_review` object, whatever its position, of a gesture whose scope is `merge` or `production`; one refusal refuses the gesture; head and base are read from the forge at that moment; an unreadable head refuses. A refusal in (b) is recorded as the outcome of the gesture, because the requester stops waiting after 10 s. `serve/gate.rs` stops injecting and the `decision_*` inputs leave the schema of `prs.merge`.
- **RG-ST223-21** An override is a record of the pilot for one `{pr, head, report, version}`: it lifts only the codes it names, each with `override_allowed`. Any later verdict, request, answer or report moves the version and voids it. The merge verdict reads it, so `prs.merge` and gestures take it the same way and no merge input carries one. (D-8) It is bound to the report and the revision: it holds only for the report id, the head commit and the version it was given for, and is void as soon as one of them differs. Its reason is required. No rejection reason, objection to re-examine or `unknown` rejections is ever overridable, nor lifted by an override of another row. It is recorded with the merge: in the commit trailer for `prs.merge`, in the outcome record for a gesture, whose stored command is never edited.
- **RG-ST223-22** `prs.merge` requires the report key and version the pilot saw (`report_not_current` otherwise) and compares base ref, base commit, head and body hash of its own forge read with those the verdict used.
- **RG-ST223-23** The hook ignores whether the module `diff` is enabled: off gives the refusal `diff_module_off`, whose text names the remedy.

Stated ceilings: a rejected change accepted through its successor, then removed altogether, is owed once more, until one acknowledgement; a hunk moved to another file reads as `gone`; `gone` is for good: a rejected part undone, then put back as it was, comes back as a new decision `to_review`, not as a rejection owed, once the successor of the rest is accepted; a successor that cites only some lines of a block stands for the whole block; an override names codes, not the items behind them; a gesture's command text is not parsed, so one deposited with a `draft` scope or without its pull request object can still merge unseen; a gesture's command does not pin the head, so a push between the verdict and the merge is not seen (`prs.merge` pins it); merges on the forge are detected afterwards by A.

## Decisions of the pilot (2026-12-22, decision lot 2, relayed by the orchestrator)

D-1 to D-5 accepted. D-6 accepted with RG-25, ST-208 PR 2 being prioritised. D-7 accepted for the MVP only, with the four states. D-8 accepted, bound to report and revision, never over a rejection. **D-9 refused as proposed**, replaced by RG-24. D-10 accepted as two distinct gestures (RG-15). The amended text was not read again by a reviewer.

| Id | Question | Proposal, as amended |
|---|---|---|
| D-1 | The PR body is part of freshness but Anvil does not store it, and the read before a merge lacks the base commit | Add both to the existing GitHub reads and keep the body in B's store. Cost: when the base moves or the body is edited, even for a typo, the report must be refreshed before the merge. Until it is stored, freshness refuses, as the matrix says; so this ships in PR 2, before the gate of PR 3 |
| D-2 | Required profile by default | `deterministic`: Anvil merges without a model; a project may require `enriched` |
| D-3 | Without a model, most Full-zone PRs have unexplained lines and need a named override with a reason | Keep the signed matrix; review the row if more than half of the merges of a month need this override |
| D-4 | Requirement RB-L7 says a `partial` report adds no lineage; but a partial report shows decisions the pilot can reject | Amend: only an `unavailable` report adds none. Lineage never clears a rejection (RG-8, 9) |
| D-5 | Module `diff` off | Refuse merges through Anvil with the remedy (RG-23). Today they pass unchecked |
| D-6 | The merge part needs A's validated-change function (ST-208 PR 2, not merged) | PR 1 and PR 2 go ahead; PR 3 waits for it. Cost: until PR 3, gestures stay unchecked and a rejection made with `diff.verdict` blocks no merge |
| D-7 | Some rows are weaker than the signed matrix in the MVP: mandatory checks have no source (frozen), laws and tests have no result | Accept, shown as warnings that say so, never as `ok`; the rows refuse as signed once a source exists |
| D-8 | The matrix allows an override for a partial analysis and does not name an `unavailable` one | Allow it, with a reason: otherwise a very large PR can never merge through Anvil |
| D-9 | Rejections already recorded with `diff.review` | Refused: dropping them. Each becomes an objection to re-examine, owed until the pilot resolves it (RG-24) |
| D-10 | A rejected decision whose PR became too large to analyse | The pilot may clear it by a gesture of its own, with a reason, told that this head is not analysed; accepting the missing analysis never does it; if a later report shows the decision again, it is `to_review` |

## Conditions before the merge gate goes live (pilot, 2026-12-22)

The ceiling "`gone` is for good" is accepted for PR 1 only, because PR 1 wires no rule to a real action. **PR 2 is not merged, and no gate reads these rules, before all five hold:**

1. A change rejected, removed, then put back is recognised: PR 2 proposes a content hash per block in `Report.withdrawn[]` as a contract row.
2. Accepting the rest of the decision does not lift the rejection of the content put back.
3. That case is told apart from an explicit acknowledgement by the pilot, which does clear it.
4. A regression test runs the whole sequence: reject, remove, accept the rest, put back.
5. The same content moved to another file, read as `gone` today, is examined and settled the same way or stated with its reason.

## Clarifications made at PR 1 (2026-12-22), confirmed by the pilot

The independent review of PR 1 found places where the rules said two things, or allowed what the pilot's arbitration forbids. The code follows the text above; each is reversible. **Confirmed by the pilot on 2026-12-22, with two precisions: C-2 never erases a rejection debt still active; C-5 holds only for an explicit acceptance, given after the question, on the decision concerned and at its current revision. The history is kept: nothing is deleted from the log.** The counter-review of the same day tightened C-3 and C-5 to meet them.

| Id | Rule | Effect on the merge |
|---|---|---|
| C-1 | RG-1: the role and claim of each source are part of what was shown | Stricter |
| C-2 | RG-2: an acknowledged decision that comes back is `to_review`, as D-10 says, not `stale` | Looser for a `normal` or `low` decision: a warning instead of a refusal that can be overridden |
| C-3 | RG-9: only an acceptance given since the rejection and the naming, at the current revision, takes a rejection over; the acknowledgement of a successor does not | Stricter; without it a rejection vanished without any act of the pilot |
| C-4 | RG-13: a question on lines that cannot be followed stays open | Stricter |
| C-5 | RG-19: a question on a decision the pilot then accepts, at its current revision, no longer refuses; an acknowledgement leaves it open | Looser; the matrix refuses `clarification_requested`, which the decision no longer is |
