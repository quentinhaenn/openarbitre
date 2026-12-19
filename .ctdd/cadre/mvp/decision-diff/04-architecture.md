# B · Framing 4 — Architecture and shared contracts

[Requirements](03-requirements.md) · Revision 2, after the [devil's advocate](06-da-review.md). All logic in `anvil-diff` (foundation rule). Joins with memory, agents, PR snapshots and the AI adapter happen in CLI wiring: `anvil-diff` may depend only on `anvil-core`, `anvil-codegraph`, `anvil-ctdd`.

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
Guarantee  { kind: law|invariant|test, id, revision, scope,
             result: pass|fail|vacuous|missing|drift|respected|weakened|violated
                    |passed|failed|not_run|none }
Residuals  { fragments: {total, cited, mechanical, uncited}, blocks: {explained, partial, unexplained, mechanical} }
WithdrawnDecision { id, last_state, reason: change_removed|ambiguous, successors: [decision id],
             outstanding_rejection?: {review, actor, at, reason} }   // survives until a human clears it
Changed    { fragments_added, fragments_removed, evidence_changed, impact_changed, presented_changed }
```

## Identity, correspondence and revisions

Three questions in order (RB-V7): is it the same decision? did its evidence or context change? does the previous verdict still apply? Keeping a verdict is the outcome of checking every condition, never the absence of reinterpretation.

```text
content(b) = sha256(path_old, path_new, old_text, new_text)

# 1. Same decision?  Correspondence of a previous block p to a new block b (RB-V5):
same(p, b)  = same content and same enclosing symbol, and if several: same ordinal and neighbours
moved(p, b) = not same, but same enclosing symbol and (same old_text or same new_text)
              # `amount <= 1000` → `5000`, then → `50000`: the old side is unchanged → moved
candidates(p) = new blocks b with same(p, b), else with moved(p, b)
match         = pairs (p, b) where p has exactly one candidate b and b is the candidate
                of exactly one p (bijective); every block of a group of equal-content blocks
                whose sizes differ between heads is unmatched           # #478: second of two edited
                                                                        # → both unmatched, never swapped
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
   ++ sort(
   ++ [d.impact.callers, d.impact.tests]                                  # new caller
   ++ [g.kind, g.id, g.revision, g.result, g.scope for g in d.guarantees]
   ++ [importance floor from the zones of d's fragments]                  # zone becomes Full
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

A line shift matches `same`, the evidence text and context are unchanged, so the verdict stays and ranges update.

## Review state

```text
state(d, log):
  latest = last verdict for d.id
  none                                         → to_review
  latest.review_revision != d.review_revision  → stale (Changed computed from the stored snapshot)
  latest = clarification_requested, answered   → to_review (answer attached)
  otherwise                                    → latest.verdict
rejection(d) = the latest human verdict on d, else inherited from its predecessor, is `rejected`
  it survives stale, withdrawn and ambiguous: successors of an ambiguous decision inherit it,
  shown as "rejected earlier, re-review"; only a later human verdict on that same decision
  (accepted, rejected, acknowledged) clears it — never an agent's revision, never a verdict
  on a sibling: a rejected decision split into two successors, one accepted → the other
  still carries the rejection.
```

Log: `REVIEW/<pr>/<decision>/<hlc>`, append-only, actor from the core principal, presented snapshot stored with each verdict.

## Review events shared with A

| Event | Payload | Rules |
|---|---|---|
| `decision.reviewed` | event id, pr, decision, review revision, head, verdict, reason?, actor, at | `rejected` → A hands the reason to the work item as rework |
| `decision.clarification_requested` | event id, **request id**, pr, decision, review revision, question, actor, at | A routes to the work item's session when one exists; the request survives restarts |
| `decision.clarified` | event id, request id, responder (session id or human actor), answer (text or new head), at | Idempotent on event id. Answer to a non-current revision → history only. No session → any human author answers from the UI |
| `report.published` | pr, report key, status, profile, counts | C refreshes; A may gate a phase on it |

## Merge gate (AR-2)

The gate recomputes the comparison key and the context revision (RB-R10), then reads independent dimensions. Today `override_reason` allows "a failed decision summary only" ([prs.rs](../../../../crates/cli/src/wiring/prs.rs) l.189), which covers violated rules and rejected decisions.

| Dimension | Refusal, no override | Refusal, override with recorded reason | Warning only |
|---|---|---|---|
| Freshness | comparison key or context revision (PR body, target branch, required profile, cited source revisions) ≠ the reviewed report's; head ≠ head shown; unreadable. Remedy: refresh the report (deterministic part and step 2–3 checks), never an automatic reinterpretation | — | — |
| Invariants | — | `violated` (as today) | `weakened` (as today) |
| Laws | — | `fail`, `drift`, `vacuous`, `missing` | — |
| Tests | — | `failed` | `not_run` |
| Analysis | — | report not `complete` for the required profile | — |
| Human review | `rejected` (stricter than today: covered by the Rejections row, never overridable) | `stale`, `clarification_requested`, a `high` decision not `accepted` | `normal`/`low` decisions `to_review` |
| Rejections | any lineage with an outstanding rejection (stale, withdrawn or inherited by a successor) not cleared by a later human verdict | — | — |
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
    "guarantees": [{"kind": "test", "id": "subsets_are_each_module_alone", "revision": "2ee6b939", "result": "not_run", "scope": "subset list only, not check 5 itself"}],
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

**4. Unavailable:** more than 300 changed files: no `decisions`, no residuals, `reason: change_too_large`.

**5. Stale and withdrawn:** #476 **rejected**; a new head turns the body into `(1..n)`: `d-subsets` `stale`, rejection outstanding; a further head reverts the whole change: `d-subsets` `withdrawn(change_removed)`, `last_state: stale`, `outstanding_rejection` set, the gate waits for a human verdict.

**6. Two decisions in one block** (synthetic, DA-B02): `is_admin` → `is_authenticated` and `lock()` → `read()` in one hunk; the model explains only the lock: block `partial`, the authorization fragment uncited.

## Boundaries

| Concern | Owner | Where |
|---|---|---|
| Comparison, report, evidence, revisions, review log, state function | B | `crates/diff` |
| Pinning inputs, AI adapter, rationale joins, events to agents | B (integrator of `wiring/diff.rs`, `call.rs` injection) | `crates/cli` |
| Gate table | B, Full zone | `crates/cli/src/serve/gate.rs`, `wiring/prs.rs` override reasons |
| Transitions, routing clarification and rework, cycle documents in the store (ST-197) | A | `crates/agents`, agents wiring |
| Screens, wording ("complete" never as "fully covered"), time and reopen measures | C | `crates/web/ui`; B keeps `review.ts` compiling until C6 |
