# Cross-workstream review A × B

[General orchestrator](README.md) · 19 December 2026 · Owner: general orchestrator · **Arbitrations validated by the pilot on 2026-12-19**

The reference both streams correct their framing from. Review by the devil's advocate of A at revision 3.2 (`68760df7`, #488) and B at revision 2.2 (`f9129cfa`, #486), both validated individually by the pilot, same base `225e5c23`. Facts checked by the orchestrator on the code and both framings; detail in [B 06](decision-diff/06-da-review.md#cross-workstream-review-a--b).

**Verdict.** Compatible architecture; both breakdowns kept (six A stories, three B stories, no new epic); integration contract to consolidate before development; development waits for these corrections and the review with C.

## Ownership

| Information | Authority |
|---|---|
| Phase, task, attempt, session; C-TDD document and its revision; law execution and result | A |
| Decision extracted from the code, its evidence; question, answer and human verdict | B |
| Delivery of a question to an agent | A |
| Final merge authorization | Composition of A's and B's rules (below) |
| Presentation and interaction | C |

Modules never depend on each other (`CADRAGE.md`): joins happen in CLI wiring, through store records and pure functions.

## Objections

| Id | Severity | Objection | Correction required | A | B |
|---|---|---|---|---|---|
| DA-AB01 | 🔴 | A validation (A) and a verdict (B) can stay on the wrong occurrence: an edit moved between the two identical assertions of `agents_setup_tests.rs` l.794/l.804 keeps A's patch identity and B's correspondence. Reproduced: same normalised patch for both heads, one block each side for B | Distinguish content identity from occurrence identity: anchor each change in the base file, carry the anchor across base moves (a pure `line_map` over the `-U0` diff of the two bases); uncertain correspondence invalidates A's validation and B's verdict; a line shift after merging main stays valid. Fixture AB-04 shared, kept as a permanent counterexample | Done in A 3.3 (`ecb19393`) | Done in 2.3 (RB-V5) |
| DA-AB02 | 🔴 | A rejection can disappear from A's view: RA-Q5 folds `rejection(d)` over the current report, and an `unavailable` report has no decision list; same for decisions only in `withdrawn` | B serves `outstanding_rejections(pr)`, from its log and a stored lineage (present, stale, withdrawn, inherited after a split, earlier than an unavailable report); A and the merge gate consume it; unreadable → explicit `unknown`, merge refused | Done in A 3.3 (`ecb19393`) | Done in 2.3 (RB-L7) |
| DA-AB03 | 🔴 | Change validity and guarantee validity are merged: RA-G2 may reuse a result for the same patch while main changed what it runs against | Three identities: validated change (A), execution revision (head; law and spec hash), review revision (B). MVP: a head change invalidates every execution result tied to the old head; reuse later, once demonstrated | Done in A 3.3 (`ecb19393`) | Done in 2.3 (RB-G1, RB-V1) |
| DA-AB04 | 🟠 | Merge paths apply different rules: gesture merges go through `merge_gate_in` (A's cycle only); `prs.merge` gets B's verdict only from `serve/gate.rs` l.472, and merges with none from any other caller (`rules.rs` l.137) | One verdict for every Anvil merge path, composing A and B; one test matrix run on each path. Forge merges stay a known MVP limit, detected after the fact by A | Done in A 3.3 (`ecb19393`) | Done in 2.3 (RB-L8) |
| DA-AB05 | 🟠 | Clarification may reach the wrong attempt or story | Check the whole chain session → current attempt → work item → PR → request → decision revision. Old forbidden attempt → A refuses. Allowed attempt, outdated revision → B keeps history only. Integration test with two stories active | Done in A 3.3 (`ecb19393`) | Done in 2.3 (RB-L3) |
| DA-AB06 | 🟠 | A's contract says `report.published` does nothing, yet a new report can make a decision stale, split a rejection, change evidence, make a question obsolete | A's next view and the next merge check read B's facts at read time; no new event infrastructure | Done in A 3.3 (`ecb19393`) | Done in 2.3 (04 events) |
| DA-AB07 | 🟠 | Story exits not aligned (S-A6 on fixtures, B.3 round trip with A5, Q-B1) | S-A6 validates transport on the common fixtures; B.3 validates its log, verdicts and gate on the same fixtures; Q-B1 is delivered with B.3, using S-A1's function; the real integration is a common exit of both epics; an unchecked `prs.merge` is an incomplete MVP exit | Done in A 3.3 (`ecb19393`) | Done in 2.3 (05) |

## Arbitrations (validated by the pilot, 2026-12-19)

| Question | Recommended decision |
|---|---|
| Q-B1 Merge gate | Mandatory for every PR attached to a work item; the same checks on every Anvil merge path |
| Q-B2 Answer authentication | A authenticates and checks the session's attachment; B records and judges applicability |
| Q-B3 Human answer | The pilot can answer at any time; a session never takes that away; other authorized human authors as B planned |
| Q-B4 Law verdict | One reference per domain run, results identifiable per rule |
| Q-B5 Rejection and rework | B owns the rejection; A shows it and offers the matching rework; the pilot chooses the phase to return to. A rejection never relaunches an agent by itself |
| Q-B6 Patch or head | Keep both mechanisms, plus the execution revision of DA-AB03 |
| AR-2 extension | The merge matrix below |

## Common merge matrix (extends B's AR-2)

| Situation | Refusal, no override | Override with reason | Warning |
|---|:---:|:---:|:---:|
| Cycle incomplete on an attached PR | ✅ | | |
| Validated change now different or ambiguous | ✅ | | |
| Mandatory A check absent, run on another head, or failed | ✅ | | |
| Report out of date, missing for the head, or freshness unverifiable | ✅ | | |
| Outstanding human rejection | ✅ | | |
| Rejection state unverifiable | ✅ | | |
| Invariant violated, outside A's obligations | | ✅ | |
| Law failing, outside A's obligations | | ✅ | |
| Test failed, outside A's obligations | | ✅ | |
| Partial analysis | | ✅ | |
| Open clarification | | ✅ | |
| Important decision not accepted | | ✅ | |
| Stale decision | | ✅ | |
| Unexplained fragment in a `Full` zone | | ✅ | |
| Normal decision not reviewed | | | ✅ |
| Optional test not run | | | ✅ |
| Unexplained fragment outside `Full` zones | | | ✅ |

**Composition:** the strictest applicable obligation wins. An override granted on a B reason never lifts an A obligation on the same check.

## Common scenarios

Contract examples both streams test against, then replayed in the integrated rehearsal with C.

| Id | Scenario | Expected | Tested in |
|---|---|---|---|
| AB-01 | Normal submission, validation, report, acceptance | Merge allowed | S-A6, B.3 |
| AB-02 | Main merged, the change untouched | Validation kept, report refreshed, execution checks rerun | S-A1, S-A5, B.2 |
| AB-03 | Main adds a sensitive caller | Impact recomputed, affected decision stale | B.2 |
| AB-04 | Edit moved between two identical occurrences | A and B invalidate when ambiguous | S-A1, B.1, B.2 |
| AB-05 | Rejection, change, withdrawal | Rejection still shown and blocking | S-A6, B.3 |
| AB-06 | Rejection, split in two, one successor accepted | The other rejection still active | B.3 |
| AB-07 | Rejection, then analysis unavailable | Rejection still shown and blocking | S-A6, B.3 |
| AB-08 | Question, interruption, resume, answer | One request, answer correctly attached | S-A6 |
| AB-09 | Answer from an old attempt | Session refused | S-A6 |
| AB-10 | Answer from another story | Attachment refused | S-A6, B.3 |
| AB-11 | Allowed answer to an outdated revision | History only | B.3 |
| AB-12 | Mandatory test failed, B override given | Merge refused | B.3 (Q-B1) |
| AB-13 | Merge tried through several Anvil paths | Same result for the applicable rules | B.3 (Q-B1) |
| AB-14 | Merge outside Anvil | Bypass detected and reported | S-A1 |

Story ids S-A1..S-A6 and B.1..B.3 are the approved framing labels; story numbers are allocated at launch.

## Launch order

```
       A × B contract (this document) and common fixtures
                │
       ┌────────┴────────┐
      S-A1              B.1
       ├── S-A2 ── S-A3  ├── B.2
       ├── S-A4          │
       ├── S-A5          │
       ▼                 ▼
      S-A6 ◄─────────► B.3   joint task Q-B1
                │
       Integrated rehearsal A × B × C
```

S-A5 PR 1 can start at once, as A's framing says. One designated integrator for shared files: `call.rs`, `prs.rs` and the CLI wiring entry points.

## Risks after A × B

| Risk | Assessment |
|---|---|
| A — state machine disconnected from real agents | 🟠 Recovery scenarios well worked; attachments and merge paths still to prove |
| B — persuasive explanation hiding a decision | 🟠 Residual fragments and support levels promising; occurrence identity was the weak point (DA-AB01) |
| C — illusion of understanding and control | ⚪ To examine with C, especially when data is unavailable or contradictory |
| **New, cross-stream** — two subsystems each meet their local contract and together conclude wrongly on the validity of a human decision | DA-AB01 is the example; the common scenarios are the guard |

## Next actions

1. ~~Pilot validates the arbitrations and the matrix~~: done 2026-12-19, Q-B1..Q-B6 and the matrix as written.
2. ~~Both streams correct their framing~~: done, A revision 3.3 (`ecb19393`, #488), B revision 2.3 (`6ed3ae72`, #486). No disagreement with this document.
3. **Contract task, before S-A1 and B.1:** the shared pure `line_map` (in `anvil-core`) and the common fixtures, AB-04 first. Outside the nine stories; its owner is designated at launch.
4. Known cost (A's remark): execution results are tied to the head, so every merge of main reruns the mandatory checks before merge, even with an unchanged change; S-A5's measurement includes it.
5. Cross-workstream review with C, then the launch gate.
