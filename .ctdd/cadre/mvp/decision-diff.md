# B — Review the decisions in a change

[General orchestrator](README.md) · Proposed breakdown for pilot review · Baseline `cbe0c9e7`

**Framing (2026-12-19, revision 2.2 validated by the pilot on 2026-12-19; revision 2.3 applies the A × B cross-review, its arbitrations validated by the pilot on 2026-12-19; revision 2.4: A × B × C requests applied, pending the A × B × C conclusion; revision 2.5: repository read (XR-17, pilot decision 2026-12-20); no implementation launched):** [audit](decision-diff/01-audit.md) · [gaps](decision-diff/02-gaps.md) · [requirements](decision-diff/03-requirements.md) · [architecture and contracts](decision-diff/04-architecture.md) · [epic and stories](decision-diff/05-breakdown.md) · [devil's advocate](decision-diff/06-da-review.md).

**Outcome.** A reviewer can identify important product, business, authorization, data, architecture, algorithm, concurrency, reliability, performance, operational and test decisions. Each decision leads to the smallest sufficient set of excerpts, supporting or conflicting evidence and an explicit account of what remains unexplained. Full code and raw diff remain reachable.

## Starting point

- [Rebuild 2](../refonte-2-epics.md) and [rebuild 3](../refonte-3-epics.md) supply code graph, diff and memory. [Rebuild 6b](../refonte-6b-epics.md) supplies snapshots and PR triage. Preserve these inputs.
- [extract/mod.rs](../../../crates/diff/src/extract/mod.rs) detects dependencies, public APIs, modules, migrations and configuration. See case_12_body_only_decides_nothing in [extract_cases.rs](../../../crates/diff/tests/extract_cases.rs). A meaningful body change can escape the current decision list.
- [summary.rs](../../../crates/diff/src/summary.rs) carries file/line locations. SummaryDecision::digest uses category, summary and sorted files. It cannot alone identify the code examined. [review.ts](../../../crates/web/ui/src/review.ts) drops locations in the decision mapping and [Review.tsx](../../../crates/web/ui/src/screens/Review.tsx) shows file names. Preserve existing head checks and stale-review handling.
- [ST-25](../../../docs/decisions/ST-25-eval-set.md) defines 40 PR cases scored by category/file. Check their labels and [ST-26 progress](../../stories/ST-26/state.json) before reuse. This unit cannot measure whether a reviewer understood a decision.

## Proposed packages

| ID | Depends on | Work and review evidence |
|---|---|---|
| B1 | All three approvals | Freeze a first report contract with A2 and C. Give C6 realistic complete, empty, partial, unavailable and stale examples early. Start from the worked example below. |
| B2 | B1 | Label a small real corpus independently of predictions. Include a body-only compromise, business boundary, architecture change, removal of a test, cross-file concurrency change and cosmetic control. Keep held-out cases private. |
| B3 | B1, parallel with B2 | Extract deterministic observations on both snapshots. Add precise old/new ranges, relevant unchanged context, callers, tests, laws and memory references. Preserve each analyzer's errors. |
| B4 | B2, B3 | Group observations into decisions, select sufficient excerpts, surface contradictory evidence and unexplained changes. Evaluate blind against B2. Retain deterministic results when interpretation is unavailable. |
| B5 | A2, B1 then B4 integration | Bind review to evidence revisions. Exercise accept, reject, clarify, rework and re-review. Demonstrate that meaningful evidence changes invalidate applicable approval and incidental line movement keeps traceability. |

## Proposed output contract

- **Report** — schema version, repository, PR, requested base and head, resolved comparison base, analysis inputs, analyzers with status and limits, decisions, changed-block inventory and residuals. Distinguish zero decisions from no analysis. Never present a stale or partial result as complete.
- **Decision** — stable identity, evidence revision, category, behavior before and after, importance, affected users and symbols, known rationale or unknown, documented alternatives, risks and outstanding questions. Label inferred interpretations separately from observations and recorded intent.
- **Evidence** — source kind, immutable reference, path, side, inclusive line range, symbol if available, role and relationship to the claim. Support multiple files, deleted lines and unchanged context. Show enough surrounding code to check an interpretation. A transcript reference must respect project permissions. Do not copy private conversations into public PRs.
- **Guarantee** — law or test, result, revision, scope and missing cases. Preserve the difference between no evidence, observed failure and success within a limited scope.
- **Review** — actor, decision identity, reviewed revision, head, verdict, reason and timestamp. Record what changed since a previous judgment. If correspondence is ambiguous, ask for re-review.
- **Residuals** — account for every changed block once in coverage totals, even when several decisions cite it. Expose linked, explained mechanical and unexplained blocks. Give a reason for mechanical classification. Keep unknowns visible even after every extracted decision is accepted.

## Worked case and counterexamples

**PR #476, base 87f4fefe, head 2ee6b939.** The conformance check now tests each module alone. Previously it tested all non-empty subsets up to six modules and singles plus pairs above six. For six modules the selection falls from 63 subsets to six. Show the old and new subsets function in crates/cli/tests/support/conformance.rs, its caller and changed assertions in crates/cli/tests/conformance.rs. The code comment records the pilot's speed motivation. Actual speedup remains unknown without a run. Ask whether losing interaction coverage is acceptable. Keep the nextest configuration visible separately.

**Cross-file illustration.** For Mutex to RwLock, link declaration, read and write sites and contention tests. Never infer measured performance gains from a type change. Test a new head where the same files and summary remain but a relevant condition changes. The previous approval must not silently cover it.

## Execution and exit

Pin inputs first. Run syntax, graph, law/test and historical lookups concurrently when independent. Group, select, verify references and publish a versioned report. A failed analyzer yields a visible limit. Ignore late results for superseded revisions. Keep report generation separate from human review and use A's transition conventions.

- [ ] Replay #476 and verify each excerpt against the exact Git object. Navigate from a decision to raw evidence and residuals.
- [ ] Measure important decisions found/expected, review-worthy candidates/all candidates, inaccurate explanations, excerpt sufficiency, omitted changes, lines reopened and reviewer time. Report denominators and misses. Agree on the benchmark and acceptance thresholds before scoring.
- [ ] Test partial analysis, stale revision, body-only change, misleading rationale and approval invalidation. An empty report cannot imply safety.
- [ ] Demonstrate clarification through A and review through C on a real change.

[Delta](https://zed.dev/blog/introducing-delta) connects conversation and code. [Conductor](https://www.conductor.build/docs/reference/diff-viewer) keeps review close to files. [Pierre Diffs](https://diffs.com/) is a candidate for annotated rendering. Approve the report boundaries, real cases and residual accounting. A general-purpose semantic oracle is outside the proposed MVP.
