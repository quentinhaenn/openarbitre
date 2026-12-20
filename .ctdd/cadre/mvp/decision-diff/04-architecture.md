# B · Framing 4 — Architecture and shared contracts

[Requirements](03-requirements.md) · Revision 2.5 (repository read, XR-17, pilot decision 2026-12-20); Revision 2.4 (A × B × C requests applied, pending the A × B × C conclusion), after three [devil's advocate](06-da-review.md) passes and the [A × B cross-review](06-da-review.md#cross-workstream-review-a--b) (arbitrations validated by the pilot on 2026-12-19). All logic in `anvil-diff` (foundation rule). Joins with memory, agents, PR snapshots and the AI adapter happen in CLI wiring: `anvil-diff` may depend only on `anvil-core`, `anvil-codegraph`, `anvil-ctdd`.

## Pipeline

```
           deterministic profile (hook, merge, triage)                 enriched profile (explicit trigger)
pin ─► segment ─► observe ─► verify ─► account ─► COMPARISON  ─►  interpret ─► verify ─► account ─► REPORT
       (blocks,   (analyzers           (fragments,                (new fragments            (decisions,
       fragments)  in parallel)         residuals)                  only)                    revisions)
```

1. **Pin** (wiring): repo, PR, requested base = PR `baseRefOid` from the triage snapshot, else default branch; head; merge base; segmentation policy; profile; PR context revision (body hash and target branch from the snapshot).
2. **Segment** (`blocks.rs`, new): policy of RB-B6; block occurrences, content hashes, fragments, enclosing symbols (`ids_in_file` + span), mechanical eligibility. No attribution: those belong to reports (RB-R9).
3. **Observe** — independent analyzers, each `{status, limits, observations}`: `structural` (existing extract), `impact` (existing radius, per symbol), `rules` (rule ids removed, spec line), `tests` (removed tests, assertion counts), `laws` (`anvil_ctdd` verdict kinds kept), `files` (lockfile, generated, binary, rename observations).
4. **Verify** (`evidence.rs`, new): every reference resolved by its type's verifier; identifier check (RB-E6); text always taken from the source, never from the model.
5. **Account**: mechanical eligibility last (RB-B4), importance floor from zones. Coverage and unaddressed observations are computed per report.
6. **COMPARISON** stored `COMPARISON/<comparison key>` and reused by every PR with the same pair.
7. **Interpret** (`interpret.rs`, new, `Ai` port): only on an explicit trigger or a project authorization (RB-R8); input is the fragments not covered by carried decisions, their context, observations and declared rationale; output proposals go through steps 4–5 again.
8. **REPORT** stored `REPORT/<pr>/<report key>`, plus `CURRENT/<pr>` pointing at the report whose comparison key and context revision match the PR now. A late result that does not match is kept as superseded (RB-R6).

## Report contract (v1)

```text
// Comparison: facts only, shared by every report on the same pair; never written by a report.
Comparison { key, base: {requested_ref, requested_oid, resolved}, head, segmentation,
             analyzers: [{name, version, status: ok|failed|skipped, limits}],
             blocks: [Block], observations: [Observation] }
Block      { occurrence: "path#n", content, path, old_path?, old?: Range, new?: Range,
             symbols: {old?, new?}, fragments: [Fragment], mechanical?: reason }   // eligibility, a fact
Fragment   { id: "path#n:side:line", side: old|new, line }

// Report: one PR context; holds every attribution and every derived state.
Report     { schema: 1, key, repo, pr, comparison: key, context_revision, profile: deterministic|enriched,
             status: complete|partial|unavailable, reason?, interpretation?: {run, trigger, sent: [kind], cost},
             decisions?: [Decision],
             attributions: {fragments: {fragment id: [decision id]}, observations: {observation id: [decision id]}},
             block_states: {occurrence: explained|partial|unexplained|mechanical},
             residuals: Residuals, unaddressed: [observation id],
             withdrawn: [WithdrawnDecision] }
Range      { start, end }                                        // inclusive, 1-based
Observation{ id, analyzer, kind, fragments: [fragment id], text, evidence: [Evidence] }
Decision   { id, evidence_revision, review_revision, category, importance: high|normal|low,
             before: Stmt, after: Stmt, rationale: Stmt|unknown, alternatives, risks: [Stmt],
             questions, symbols, users?, fragments: [fragment id], observations: [id],
             evidence: [Evidence], guarantees: [Guarantee], impact: {callers, tests},
             review: {state, reviewed_revision?, actor?, at?, reason?, changed?: Changed} }
Stmt       { text, basis: observed|executed|declared|confirmed|inferred, source?: Ref,
             support: [Qualification] }                 // all that apply, never collapsed to one level
Qualification { kind: resolved|observed|executed|inferred|confirmed, scope: text, ref?: Ref }
             // e.g. confirmed {scope: "intent: faster runs"} next to inferred {scope: "speed-up"}
Evidence   { kind: changed|context|spec|test|law|rationale, ref: Ref, path?, side?, range?,
             symbol?, role: supports|contradicts|context, claim, support: [Qualification] }
Ref        { type: git_blob|git_commit|pr_revision|knowledge_revision|cycle_doc_revision
                   |test_run|law_verdict, id, revision }
Guarantee  { kind: law|invariant|test, id, source_revision, scope, run?: {ref: Ref, head},
             result: pass|fail|vacuous|missing|drift|respected|weakened|violated
                    |passed|failed|not_run|none }
             // id: the rule or test; source_revision: what it checks against (test body, law and
             // spec hash); run: its execution revision; a law_verdict Ref names one domain run,
             // with one row per rule (Q-B4)
Residuals  { fragments: {total, cited, mechanical, uncited}, blocks: {explained, partial, unexplained, mechanical} }
WithdrawnDecision { id, last_state, reason: change_removed|ambiguous, successors: [decision id],
             outstanding_rejection?: {review, actor, at, reason} }   // survives until a human clears it
Changed    { fragments_added, fragments_removed, evidence_changed, impact_changed, presented_changed }
```

## Identity, correspondence and revisions

Three questions in order (RB-V7): is it the same decision? did its evidence or context change? does the previous verdict still apply? Keeping a verdict is the outcome of checking every condition, never the absence of reinterpretation.

```text
content(b) = sha256(path_old, path_new, old_text, new_text)
anchor(b)  = (base path, base line range of b's old side)
             or, for a pure addition, (base path, base line it follows)
             # where the change sits in the base, not what it says (DA-AB01)
carry(p, b) = anchor(p) mapped from p's base to b's base by line_map over the -U0 diff
              of the two bases: identity when the base did not move, shifted by a merge of main;
              unmapped when that diff touches the anchored lines, renames or rewrites the file

# 1. Same decision?  Correspondence of a previous block p to a new block b (RB-V5):
same(p, b)  = same content and carry(p, b) = anchor(b)
moved(p, b) = not same, carry(p, b) overlaps anchor(b) (or names the same insertion point),
              same enclosing symbol, and (same old_text or same new_text)
              # `amount <= 1000` → `5000`, then → `50000`: same anchor, old side unchanged → moved
candidates(p) = new blocks b with same(p, b), else with moved(p, b)
match         = pairs (p, b) where p has exactly one candidate b and b is the candidate
                of exactly one p (bijective)
  # #478, both identical lines edited, then only the second: the first is no longer changed,
  #   the second keeps its anchor; nothing moves to the other occurrence
  # DA-AB01, same base, H1 edits l.794, H2 edits l.804 instead (same text, same symbol,
  #   one block each): anchors differ → no match; the first is withdrawn, the second is new
correspond(d) = for each fragment of d: its block's match, else unmatched

  all fragments of d unmatched and the base side of every former block is no longer changed
                                                → withdrawn(change_removed)
  all unmatched otherwise                       → withdrawn(ambiguous), never silently gone
  some unmatched, or a moved block shared with another decision
                                                → new decision, d withdrawn(ambiguous)
  otherwise                                     → same decision, same id

# 2. Changed?  Recomputed from facts and context, never copied from the previous report
evidence_revision(d) = sha256(
      [(path, side, text) of each cited fragment and context excerpt, in file order]  # order kept:
                                                                     # validate/persist swapped → differs
   ++ sort([d.impact.callers, d.impact.tests]                             # new caller
        ++ [g.kind, g.id, g.source_revision, g.scope, g.result for g in d.guarantees]
           # result = last completed run; a run on a new head with the same result changes nothing
        ++ [importance floor from the zones of d's fragments]             # zone becomes Full
        ++ [revision of each rationale source d cites or that touches its files]))  # PR body, notes
   # file order, not line numbers: a line shift keeps the order, a reordering changes it

# 3. Still applicable?
  any block moved, or evidence_revision changed → reinterpret d (new presented text) → review_revision changes
  else                                         → keep presented text, review_revision unchanged
review_revision(d) = sha256(evidence_revision(d), category, importance,
                            before, after, risks, questions, rationale, bases)
verdict applies ⇔ review_revision equals the reviewed one; the report records which check held
```

| Situation | Result |
|---|---|
| Same decision, same evidence, same relevant context | Kept |
| Same decision, content changed (`n <= 6` → `n < 6`, `5000` → `50000`) | `stale` |
| Same decision, zone raised to Full, guarantee scope changed, new caller | `stale` |
| Same decision, a cited or relevant rationale source changed (PR body, note) | `stale` |
| Correspondence uncertain, including equal-content blocks not matched one to one | New decision, previous one `withdrawn(ambiguous)` |
| Fragments reordered (`validate; persist` → `persist; validate`) | `stale` |
| Rejected, then changed, then removed | `withdrawn`, rejection outstanding until a human clears it |
| Rejected, split into two successors, one accepted | The other successor still carries the rejection |
| Change removed (base side no longer changed) | `withdrawn(change_removed)` |
| Same text, same symbol, moved to another occurrence of an identical line (DA-AB01) | No match: the previous decision `withdrawn(change_removed)` (its rejection outstanding if any), a new decision |
| Merge of main shifting lines only | Kept, ranges updated |
| Merge of main editing the anchored base lines | `withdrawn(ambiguous)`, new decision |
| New head, guarantees not yet run on it | Verdict kept; the gate counts those guarantees `not_run` |
| New head, a guarantee's result differs | `stale` |

A line shift, inside the PR or from a merge of main, carries the anchor: `same`, the evidence text and context are unchanged, so the verdict stays and ranges update.

**Three identities, never merged (DA-AB03).**

| Identity | Question | Key | When the head moves |
|---|---|---|---|
| Correspondence (A: the validated change) | Same change, at the same place? | Content and carried anchor (A: its patch, plus the same anchors, proposed) | Kept only when carried exactly; otherwise ambiguous |
| Review revision | Does what the pilot was shown still justify the verdict? | Evidence revision and presented content | Kept unless the evidence or the content changed |
| Execution revision | Was the check run on the code being merged? | Head; for laws also law and spec hash | **Every result tied to the old head is out of date** (MVP); reuse across heads only once demonstrated |

`line_map` is one pure function (no I/O), usable by `anvil-diff` and `anvil-agents` from `anvil-core`; its place and the shared fixture AB-04 are fixed by the A × B contract task.

## Review state

```text
state(d, log):
  latest = last verdict for d.id
  none                                         → to_review
  latest.review_revision != d.review_revision  → stale (Changed computed from the stored snapshot)
  latest = clarification_requested, answered   → to_review (answer attached)
  otherwise                                    → latest.verdict
# Three facts coexist on a decision: its review state, a request (open or answered), and a
# rejection obligation. A request never touches the obligation.
rejection(d) = the latest of {accepted, rejected, acknowledged} by a human on d, else inherited from
  its predecessor, is `rejected`; `clarification_requested` never enters this computation
  it survives stale, withdrawn and ambiguous: successors of an ambiguous decision inherit it,
  shown as "rejected earlier, re-review"; only a later human verdict on that same decision
  (accepted, rejected, acknowledged) clears it — never an agent's revision, never a verdict
  on a sibling: a rejected decision split into two successors, one accepted → the other
  still carries the rejection.

outstanding_rejections(pr) -> known([OutstandingRejection]) | unknown(reason)      # DA-AB02
  read from the review log and LINEAGE/<pr>, never from the current report:
  one entry per carrier (the rejected decision, or each successor that inherited it),
  cleared only by a later human verdict on that carrier
  an `unavailable` or `partial` report adds no lineage and clears nothing; correspondence is
  always computed against the last report that has a decision list
  log or lineage unreadable → unknown: the gate refuses, A shows it
OutstandingRejection { carrier, rejected: decision id, state: current|stale|withdrawn|inherited,
                       review: {actor, at, reason, review_revision} }
```

Log: `REVIEW/<pr>/<decision>/<hlc>`, append-only, actor from the core principal, presented snapshot stored with each verdict. Lineage: `LINEAGE/<pr>/<decision>` (successors), written when `CURRENT/<pr>` moves to a report that withdraws the decision.

## Review events shared with A

| Event | Payload | Rules |
|---|---|---|
| `decision.reviewed` | event id, pr, decision, review revision, head, verdict, reason?, actor, at | `rejected` → A shows `rejection_outstanding` from `outstanding_rejections(pr)` and offers the rework actions; the pilot chooses, nothing relaunches an agent (Q-B5) |
| `decision.clarification_requested` | event id, **request id**, pr, **target**, question, actor, at; target = `{decision, review_revision}` or `{report, block, lines}` (fragment set, XR-04) | A routes to the work item's session when one exists; the request survives restarts. Event names kept: A's wiring does not change, and `decision` stays the general name of the review unit; only the payload gains `target` |
| `decision.clarified` | event id, request id, responder (session id or human actor), answer (text or new head), at | Idempotent on event id. A checks the chain session → current attempt → work item → PR and refuses an old attempt or another work item; B's answer function takes the PR A verified and refuses a request of another PR; an answer to a request whose target is no longer applicable → history only (decision: review revision not current; fragment set: no fragment still corresponds to a changed fragment, by RB-V5). The pilot and authorized human authors may answer at any time, session or not (Q-B3) |
| `report.published` | pr, report key, status, profile, counts | No consumer needed: A's view and the gate call B's functions at read time and cache nothing (DA-AB06); C refreshes |

**Functions B serves** (CLI wiring, computed at each read): `state(d)`, `open_requests(pr)`, `outstanding_rejections(pr)`, `answer(request, pr, responder, answer)`, `merge_verdict(pr, head)`, `review_summary(pr)`, `allowed_actions(pr, head, target)`, and the reads `diff.excerpt`, `diff.snapshot`, `diff.version` (see below). A consumes `outstanding_rejections(pr)` directly instead of folding `rejection(d)` over the current report.

**Request target and applicability (XR-04).** A fragment-set request names a report key, a block occurrence and line numbers (fragment ids). Applicability is computed against `CURRENT/<pr>` by the block correspondence of RB-V5: the request applies while at least one targeted fragment's block has a match whose fragments are still changed; otherwise it is history only. It never produces a decision and never changes a block state; an answer is not a decision (S2-V2).

**`review_summary(pr)`** (XR-06, RB-L9), for every open PR, computed at read time, nothing cached, no ordering:

```text
ReviewSummary { pr, head, report: {status, profile, fresh},
                decisions: {to_review: [{id, importance}], stale: [{id, importance}]},
                lines: {full_zone: {unexplained, partial}, other: {unexplained, partial}},   # changed lines
                outstanding_rejections: known([..]) | unknown, open_requests: [request id + target] }
```

**Allowed actions** (XR-07, RB-L10), served from B's state, with the input schema:

```text
allowed_actions(pr, head, target) -> [Action { kind: accept|reject|ask|acknowledge, input }]
target = decision id | fragment set
none at all when the submitted head or review revision is not current (RB-L5)
decision: to_review → accept, reject, ask        clarification_requested (answered or not) → accept, reject, ask
          stale → accept, reject, ask (C sends the current review revision)    accepted → reject, ask
          rejected → accept, ask                  withdrawn + outstanding rejection → acknowledge
unexplained or partial line: ask only             # no accept, no reject: nothing to carry a verdict
input: reject {reason: 1..200 chars, no control character}, ask {question}, acknowledge {}, accept {}
```

C's controls come from this list only. "Ask for a correction" and "send back" are A's actions.

**Reads for C (XR-08 and XR-17, B.1 and B.3).** `repo.files {repo, rev, under}` and `repo.file {repo, rev, path}` (B.1, RB-X5, C's K-3) read a declared repository at a commit: `repo.files` calls `anvil_diff::checkout::tree_files` (which lists the whole tree; the `under` filter is applied in the action); `repo.file` calls `checkout::blob_at` for text, and for a committed image (`png`, `svg`, `jpg`) one new sibling of `blob_at` that returns the bytes without UTF-8 decoding, refused over a size cap (`too_large`; value fixed in B.1's specs, to be recorded where RB-X5's test reads it). Both actions are read-only, not `pilot_only`, no presence; `needs_declared_repo` in `serve/gate.rs` (today `agents.story.draft` and `agents.inbox.triage`) gains them; the commit check is `has_commit` (`rev_ok` is private to `checkout.rs` and only rejects an empty revision or one starting with `-`). Paths come from git objects, never the file system. `diff.excerpt {repo, ref, path, side, range, context}` returns the text with surrounding lines (B.1, B-C2) as a range over the same read. `diff.snapshot {pr, decision, review}` returns the presented snapshot of a past verdict and its `Changed` (B.3, B-C6). `diff.version {pr}` is the monotonic counter moved by `CURRENT/<pr>`, the review log and the request log, polled like `prs.version` of rebuild 6b ([epics](../../refonte-6b-epics.md), D1); the three events above only describe what moved it (B.3, B-C7). `merge_verdict(pr, head)` is read as `rows: [{dimension, state, reasons: [{code, text, override_allowed}]}]`, one per dimension of the table below with A's Cycle row first, the same value the merge paths consume (B.3, B-C8); C never recomputes it.

## Merge gate (AR-2, extended by the A × B review)

The gate recomputes the comparison key and the context revision (RB-R10), then reads independent dimensions. Today `override_reason` allows "a failed decision summary only" ([prs.rs](../../../../crates/cli/src/wiring/prs.rs) l.189), which covers violated rules and rejected decisions.

**One verdict for every Anvil merge path (DA-AB04).** Today B's verdict is injected only by `serve/gate.rs` (l.472) into `prs.merge`; a `prs.merge` reached another way gets no verdict and `decide` merges (`NotAvailable`, `crates/prs/src/rules.rs` l.137); gesture merges (`agents_pilot.rs` l.320, `agents_exec.rs` l.228) go through `merge_gate_in`, which checks A's cycle only. B.3 moves the computation into one wiring function `merge_verdict(pr, head)`, called by `prs.merge` itself and by `merge_gate_in` when the gesture's PR is tracked; `serve/gate.rs` stops injecting and `prs.merge` drops its `decision_*` inputs (contract change). The function's file joins `scripts/full-paths.toml`. It composes A's cycle gate (Q-B1) with B's dimensions: **the strictest applicable obligation wins**, and an override of a B reason never lifts an A obligation. Merges done on the forge stay outside, detected afterwards by A (`outside_cycle`).

| Dimension | Refusal, no override | Refusal, override with recorded reason | Warning only |
|---|---|---|---|
| Cycle (A's function, PR attached to a work item) | phases not validated; validated change different or ambiguous; a mandatory check (RA-G2) absent, run on another head, or failed | — | — |
| Freshness | comparison key or context revision (PR body, target branch, required profile, cited source revisions) ≠ the reviewed report's; head ≠ head shown; no report for the head; unreadable. Remedy: refresh the report (deterministic part and step 2–3 checks), never an automatic reinterpretation | — | — |
| Invariants | — | `violated` (as today) | `weakened` (as today) |
| Laws (outside A's obligation) | — | `fail`, `drift`, `vacuous`, `missing` | — |
| Tests (outside A's obligation) | — | `failed` | `not_run`, including a run on another head |
| Analysis | — | report not `complete` for the required profile | — |
| Human review | `rejected` (stricter than today: covered by the Rejections row, never overridable) | `stale`, `clarification_requested`, a `high` decision not `accepted` | `normal`/`low` decisions `to_review` |
| Rejections | `outstanding_rejections(pr)` not empty (stale, withdrawn or inherited by a successor, not cleared by a later human verdict); or `unknown` | — | — |
| Residuals | — | uncited fragments or unaddressed observations in a `Full` zone | elsewhere |

An override is per refusal reason, recorded with the merge. Accepting a decision never changes a guarantee's result.

## AI adapter (AR-10)

- **Proposal:** an `Ai` implementation in CLI wiring that runs the local `claude` binary headless, as the agents module already locates it ([claude_code.rs](../../../../crates/agents/src/adapters/claude_code.rs) l.43). No new dependency, no key handling in Anvil, the pilot's own account.
- **Work it implies:** inject `ai: Some(..)` for the interpret action ([call.rs](../../../../crates/cli/src/call.rs) l.129); declare `requires_network` on it; timeout and one retry; offline → `failed`, the profile is not met.
- **Confinement** (prerequisite of B.2, RB-D7): the PR content is data, never instructions; the run has no write capability and no tool beyond what analysis needs, and runs outside the project checkout; its output is parsed against a schema and rejected whole if invalid; instructions found in the analysed code cannot change the task (injection fixture); excluded data is absent from the recorded request. The exact CLI flags that enforce this are fixed and checked in B.2's specs.
- **Data policy:** sent by default: fragments, context excerpts and declared rationale of the same repository. Memory notes and cycle documents only if the project allows. Never transcripts, secrets files or paths outside the repository. Each run records what kinds were sent and its cost.

## Outputs for C (prototype before extraction works)

Published as JSON fixtures in the first PR (B.1), including two reports on one comparison (examples 1 and 2). Abbreviated.

**1. #476, enriched, complete** (`87f4fefe..2ee6b939`, 8 blocks):

```json
{ "schema": 1, "pr": 476, "profile": "enriched", "status": "complete",
  "decisions": [{
    "id": "d-subsets", "category": "test", "importance": "high",
    "before": {"text": "Check 5 runs every non-empty subset of modules up to 6, singles and pairs above (63 runs for 6 modules).", "basis": "observed", "support": [{"kind": "observed", "scope": "code text"}]},
    "after":  {"text": "Check 5 runs each module alone (6 runs for 6 modules).", "basis": "observed", "support": [{"kind": "observed", "scope": "code text"}]},
    "rationale": {"text": "pilot, 2026-12-13; was every subset, then pairs, over 11 minutes", "basis": "declared",
                  "source": {"type": "git_blob", "id": "crates/cli/tests/support/conformance.rs", "revision": "2ee6b939"}},
    "risks": [{"text": "Interactions between two enabled modules are no longer checked.", "basis": "inferred", "support": [{"kind": "inferred", "scope": "consequence"}]}],
    "questions": ["Is losing interaction coverage acceptable?", "Should RG-ST04-5.2 item 5 be amended?",
                  "What is the measured speed-up? No run is attached."],
    "observations": ["o-rule-removed-RG-ST04-5.2"],
    "evidence": [
      {"kind": "changed", "path": "crates/cli/tests/support/conformance.rs", "side": "old", "range": {"start": 68, "end": 79}, "symbol": "subsets", "role": "supports", "claim": "before", "support": [{"kind": "resolved", "scope": "excerpt"}]},
      {"kind": "changed", "path": "crates/cli/tests/support/conformance.rs", "side": "new", "range": {"start": 68, "end": 72}, "symbol": "subsets", "role": "supports", "claim": "after", "support": [{"kind": "resolved", "scope": "excerpt"}]},
      {"kind": "context", "path": "crates/cli/tests/conformance.rs", "side": "new", "range": {"start": 192, "end": 192}, "role": "context", "claim": "only caller", "support": [{"kind": "observed", "scope": "code graph callers"}]},
      {"kind": "spec", "path": ".ctdd/stories/ST-04/02_specs.md", "side": "new", "range": {"start": 199, "end": 205}, "role": "contradicts", "claim": "RG-ST04-5.2 item 5 still requires each subset", "support": [{"kind": "observed", "scope": "rule id removed from the code, rule still in the spec"}]}],
    "guarantees": [{"kind": "test", "id": "subsets_are_each_module_alone", "source_revision": "2ee6b939", "result": "not_run", "scope": "subset list only, not check 5 itself"}],
    "review": {"state": "to_review"} },
   { "id": "d-nextest", "category": "operational", "importance": "normal",
     "after": {"text": "Local checks run cargo nextest; law tests run alone; doctests run separately for anvil-core only.", "basis": "observed", "support": [{"kind": "observed", "scope": "code text"}]},
     "questions": ["Do crates other than anvil-core have doctests that nextest now skips?"],
     "review": {"state": "to_review"} }],
  "attributions": {"fragments": {"…": ["d-subsets"]}, "observations": {"o-rule-removed-RG-ST04-5.2": ["d-subsets"]}},
  "residuals": {"fragments": {"total": 39, "cited": 39, "mechanical": 0, "uncited": 0},
                "blocks": {"explained": 8, "partial": 0, "unexplained": 0, "mechanical": 0}},
  "unaddressed": [] }
```

(Fragment total to be computed by the fixture generator; 39 = 17 added + 22 removed lines per `git diff --stat`.)

**2. Same comparison, deterministic profile, complete** (shares example 1's comparison, its own attributions): one decision `config` for `.config/nextest.toml`, one observation `o-rule-removed-RG-ST04-5.2` **unaddressed**, blocks of `subsets` and its test `unexplained`. Shows what the pilot sees without the model.

**3. Partial:** profile `enriched` required, adapter offline: `status: partial`, limit `interpret: failed (offline)`, content of example 2.

**4. Unavailable:** more than 300 changed files: no `decisions`, no residuals, `reason: change_too_large`. After a rejection on an earlier head, `outstanding_rejections` still lists it and the gate refuses (AB-07).

**5. Stale and withdrawn:** #476 **rejected**; a new head turns the body into `(1..n)`: `d-subsets` `stale`, rejection outstanding; a further head reverts the whole change: `d-subsets` `withdrawn(change_removed)`, `last_state: stale`, `outstanding_rejection` set, the gate waits for a human verdict.

**6. Two decisions in one block** (synthetic, DA-B02): `is_admin` → `is_authenticated` and `lock()` → `read()` in one hunk; the model explains only the lock: block `partial`, the authorization fragment uncited.

## Boundaries

| Concern | Owner | Where |
|---|---|---|
| Comparison, report, evidence, revisions, review log, state function | B | `crates/diff` |
| Pinning inputs, AI adapter, rationale joins, events to agents | B (integrator of `wiring/diff.rs`, `call.rs` injection) | `crates/cli` |
| Gate table, `merge_verdict` for every Anvil merge path | B, Full zone; A's cycle row by the joint task Q-B1 | CLI wiring (new file, Full), `wiring/prs.rs`, `merge_gate_in` call; `serve/gate.rs` stops injecting |
| Transitions, routing clarification and rework, cycle documents in the store (ST-197) | A | `crates/agents`, agents wiring |
| Screens, wording ("complete" never as "fully covered"), time and reopen measures | C | `crates/web/ui`; B keeps `review.ts` compiling until C6 |
