# B · Framing 4 — Architecture and shared contracts

[Requirements](03-requirements.md) · All logic in `anvil-diff` (foundation rule); joins with memory, agents and PR snapshots in CLI wiring, because `anvil-diff` may depend only on `anvil-core`, `anvil-codegraph`, `anvil-ctdd`.

## Pipeline

```
pin ──► inventory ──► observe ──► interpret? ──► verify ──► account ──► publish
         (blocks)     (analyzers   (Ai port,     (refs vs    (residuals,
                       in parallel) new blocks    Git objects) revisions)
                                    only)
```

1. **Pin** (wiring → `anvil-diff`): repo, PR, requested base = PR `baseRefOid` from the triage snapshot, else default branch; head; resolved merge base; contract version. Report key = `(head, resolved base, contract)`.
2. **Inventory** (`blocks.rs`, new): hunks of `base..head` trees, renames detected; per block `id = sha256(path_old, path_new, old_text, new_text)[..16]` (no line numbers, so a block keeps its id across heads); Rust symbol by `ids_in_file` + span; closed mechanical classification (RB-B4).
3. **Observe** — independent analyzers, each returning `{status, limits, observations}`:
   - `structural` — existing `extract` (five detectors), unchanged;
   - `impact` — existing `radius`, now attached to blocks (callers, tests per symbol);
   - `rules` — rule ids removed between old and new text, spec line lookup (RB-G2);
   - `tests` — removed tests, assertion count per changed test (RB-G3);
   - `laws` — existing `untested_rules` from `anvil_ctdd::contract`;
   - `rationale` (wiring) — commit messages, PR body, memory notes for touched files (`context_for`), passed in as data.
4. **Interpret** (`interpret.rs`, new; `Ai` port injected by wiring): only blocks not covered by a carried-over decision (RB-V3). Optional: absent, timed out or over budget → limit, blocks stay unexplained.
5. **Verify** (`evidence.rs`, new): every cited range resolved against the pinned blob; text extracted from Git, never from the AI answer; unverifiable items dropped with a limit (RB-E2).
6. **Account**: residuals (RB-B3), importance floor from zones (RB-D4), evidence revisions (RB-V1).
7. **Publish**: store `REPORT/<head>/<base>`; the PR's current head comes from the triage snapshot, so a report for another head reads as superseded (RB-R6).

The pre-push hook runs steps 1–3, 5–7 (status `partial`, limit `interpretation: pending`). Opening the review or the triage runs step 4 and republishes.

## Report contract (v1)

```text
Report     { schema: 1, repo, pr?, base: {requested_ref, requested_oid, resolved},
             head, status: complete|partial|unavailable, reason?,
             analyzers: [{name, version, status: ok|failed|skipped|pending, limits: [text]}],
             decisions?: [Decision], blocks: [Block], residuals: Residuals,
             previous?: {head, report_key} }
Block      { id, path, old_path?, old: Range?, new: Range?, symbols: {old?, new?},
             class: linked|mechanical|unexplained, mechanical_reason?, decisions: [id] }
Range      { start, end }                                   // inclusive, 1-based
Decision   { id, revision, category, importance: high|normal|low,
             before: Stmt, after: Stmt, rationale: Stmt|unknown, alternatives: [Stmt],
             risks: [Stmt], questions: [text], symbols: [text], users?: text,
             blocks: [block id], evidence: [Evidence], guarantees: [Guarantee],
             review: {state, verdict_at?, actor?, reviewed_revision?, reason?, changed?: Changed} }
Stmt       { text, basis: observed|recorded|inferred, source?: Ref }
Evidence   { kind: changed|context|spec|test|law|rationale, ref: Ref, path, side: old|new,
             range: Range, symbol?, role: supports|contradicts|context, claim: text }
Ref        { object: blob|commit, oid }
Guarantee  { kind: test|law, id, revision, result: passed|failed|not_run|none, scope: text }
Residuals  { total, linked, mechanical, unexplained }      // linked+mechanical+unexplained = total
Changed    { blocks_added: [id], blocks_removed: [id], evidence_changed: [path:range] }
```

Every block appears once in `blocks`; a decision only points to blocks, so a block cited by two decisions is counted once.

## Evidence revision and identity across heads

```text
revision(d) = "1:" + sha256( sort( [ e.kind, e.path, e.side, sha256(text(e)) ] for e in d.evidence
                                 ++ [ g.kind, g.id, g.result ]            for g in d.guarantees ) )[..16]

carry(prev_report, new_blocks):
  for d in prev_report.decisions:
     if every b in d.blocks has the same id in new_blocks:
        e' = relocate(d.evidence)            # find the same text in the new blob; unique match only
        keep d.id, evidence e', recompute revision        # same text → same revision
     else: d goes back to interpretation with its surviving blocks
  after interpretation, a new decision inherits an old id only when it holds
  exactly the surviving blocks of one old decision; otherwise new id and the old
  verdict is reported stale: ambiguous (RB-V4)
```

- A line shift: blocks keep their ids (no line numbers), evidence text is found again, revision unchanged, verdict still applies, ranges updated.
- `n <= 6` → `n < 6` on a new head: the block's new text changes, so its id changes, the decision is reinterpreted, its revision changes, the verdict becomes `stale` with `Changed.blocks_added/removed`.
- Generated prose never enters the revision, so rewording by a second interpretation cannot invalidate a verdict.

## Review state

```text
state(d, log) = latest = last review in log for d.id
  none                                        → to_review
  latest.revision != d.revision               → stale (changed = diff of the two evidence sets)
  latest.verdict = clarification_requested
        and an answer is recorded             → to_review (answer attached)
  otherwise                                   → latest.verdict
```

Review log: `REVIEW/<pr>/<decision>/<hlc>` append-only, actor from the core principal. `diff.review` refuses when the submitted head or revision is not current (RB-L5).

## Review events shared with A

B emits, A owns transitions and the agent side, C renders. To agree in A2/B1:

| Event | Payload | Owner of the effect |
|---|---|---|
| `decision.reviewed` | pr, decision, revision, head, verdict, reason?, actor, at | B stores; A: `rejected` → rework for the work item |
| `decision.clarification_requested` | same + question | A routes the question to the work item's session, survives restart |
| `decision.clarified` | pr, decision, answer ref (text or new head), at | B attaches the answer; a new head re-runs the report |
| `report.published` | pr, head, status, counts | C refreshes; A may gate a phase on it |

## Merge gate (proposal, AR-2)

`gate.rs` refuses unless the report of the shown head is `complete`, no decision is `rejected`, `stale` or `clarification_requested`, and every `high` decision is `accepted`. "Merge anyway" with a reason stays and is recorded. Unexplained blocks are shown, not blocking.

## Outputs for C (C6 prototype before extraction works)

The five examples below are the B1 fixtures, published as JSON with the B story's specs. Abbreviated here.

**1. Complete — #476** (`87f4fefe..2ee6b939`, 8 blocks, 2 decisions, 0 unexplained):

```json
{ "schema": 1, "pr": 476, "head": "2ee6b939", "status": "complete",
  "base": {"requested_ref": "main", "requested_oid": "87f4fefe", "resolved": "87f4fefe"},
  "decisions": [{
    "id": "d-subsets", "category": "test", "importance": "high",
    "before": {"text": "Check 5 runs every non-empty subset of modules up to 6, singles and pairs above (63 runs for 6 modules).", "basis": "observed"},
    "after":  {"text": "Check 5 runs each module alone (6 runs for 6 modules).", "basis": "observed"},
    "rationale": {"text": "pilot, 2026-12-13; was every subset, then pairs, over 11 minutes", "basis": "recorded",
                  "source": {"object": "blob", "oid": "<support/conformance.rs@2ee6b939>"}},
    "risks": [{"text": "Interactions between two enabled modules are no longer checked.", "basis": "inferred"}],
    "questions": ["Is losing interaction coverage acceptable?", "Should RG-ST04-5.2 item 5 be amended?",
                  "What is the measured speed-up? No run is attached."],
    "blocks": ["b-doc", "b-body", "b-test"],
    "evidence": [
      {"kind": "changed", "path": "crates/cli/tests/support/conformance.rs", "side": "old", "range": {"start": 70, "end": 79}, "symbol": "subsets", "role": "supports", "claim": "before"},
      {"kind": "changed", "path": "crates/cli/tests/support/conformance.rs", "side": "new", "range": {"start": 70, "end": 72}, "symbol": "subsets", "role": "supports", "claim": "after"},
      {"kind": "context", "path": "crates/cli/tests/conformance.rs", "side": "new", "range": {"start": 192, "end": 192}, "role": "context", "claim": "only caller"},
      {"kind": "changed", "path": "crates/cli/tests/conformance.rs", "side": "old", "range": {"start": 353, "end": 360}, "role": "supports", "claim": "old assertions 7 and 63 removed"},
      {"kind": "spec", "path": ".ctdd/stories/ST-04/02_specs.md", "side": "new", "range": {"start": 204, "end": 204}, "role": "contradicts", "claim": "RG-ST04-5.2 item 5 still requires each subset"}],
    "guarantees": [{"kind": "test", "id": "subsets_are_each_module_alone", "revision": "2ee6b939", "result": "not_run", "scope": "subset list only, not check 5 itself"}],
    "review": {"state": "to_review"}
  }, {
    "id": "d-nextest", "category": "operational", "importance": "normal",
    "before": {"text": "Local checks run cargo test.", "basis": "observed"},
    "after":  {"text": "Local checks run cargo nextest; law tests run alone; doctests run separately for anvil-core only.", "basis": "observed"},
    "rationale": {"text": "law tests miss their reads under load", "basis": "recorded"},
    "questions": ["Do crates other than anvil-core have doctests that nextest now skips?"],
    "blocks": ["b-nextest", "b-agents-44", "b-agents-55", "b-make-2", "b-make-6"],
    "review": {"state": "to_review"} }],
  "residuals": {"total": 8, "linked": 8, "mechanical": 0, "unexplained": 0} }
```

**2. Complete, zero decisions** — a comment-only PR: `decisions: []`, every block `mechanical` with reason `comment-only`, residuals `{total: 3, linked: 0, mechanical: 3, unexplained: 0}`.

**3. Partial** — interpretation pending (hook) or AI unreachable: `status: partial`, analyzer `interpret` `pending|failed`, structural decisions only, other blocks `unexplained`. The UI must never show it as reviewed-complete.

**4. Unavailable** — more than 300 changed files: `status: unavailable`, `reason: change_too_large`, no `decisions` key, `blocks` empty, residuals absent.

**5. Stale verdict** — #476 accepted at `2ee6b939`; a new head turns `(0..n).map(|i| vec![i])` into `(1..n)`: `d-subsets` has a new revision, `review: {state: "stale", reviewed_revision: "1:…", changed: {blocks_added: ["b-body'"], blocks_removed: ["b-body"]}}`. A second new head that only adds an import above keeps `accepted` with updated ranges.

## Boundaries

| Concern | Owner | Where |
|---|---|---|
| Report, blocks, evidence, revision, review log, state function | B | `crates/diff` |
| Inputs from PR snapshot, memory, AI, events to agents | B (integrator of `wiring/diff.rs`) | `crates/cli/src/wiring/diff.rs` |
| Merge gate rule | B, Full zone | `crates/cli/src/serve/gate.rs` |
| Transitions, routing clarification and rework to sessions | A | `crates/agents`, agents wiring |
| Screens, excerpt rendering, time and reopen measures | C | `crates/web/ui` (B keeps `review.ts` mapping compiling until C6 replaces it) |
