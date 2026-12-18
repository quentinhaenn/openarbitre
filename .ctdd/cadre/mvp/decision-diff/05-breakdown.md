# B · Framing 5 — Epic and story

[Architecture](04-architecture.md) · Pilot guidance (2026-12-19): do not over-split; one epic and one PR when reviewable.

## One epic, one story, one PR

**Epic B — Decision Diff.** A reviewer follows each decision of a PR to its exact excerpts, its supporting and contradicting evidence, and what stays unexplained; a verdict holds only for the evidence it was given on.

**Story (id allocated at launch) — Decisions with evidence, bound reviews.** Full C-TDD cycle: the story touches `Full` paths (`crates/diff/src/{lib,summary}.rs`, `crates/cli/src/serve/gate.rs`), so the devil's advocate runs on the plan. One PR holds plan and code.

Brief packages are tasks of this story, not stories:

| Brief | Task in the plan (indicative, the planner refines) | Requirements | Waits on |
|---|---|---|---|
| B1 | Contract types, the five fixtures of [04](04-architecture.md#outputs-for-c-c6-prototype-before-extraction-works) as JSON | RB-R1–R3, RB-E1, RB-D1 | approval |
| B3 | Block inventory and mechanical classes | RB-B1–B5 | B1 |
| B3 | Analyzers `rules`, `tests`; `impact` attached to blocks; per-analyzer status | RB-G1–G3, RB-R2, RB-R4 | B1 |
| B4 | Evidence verification, relocation, revision | RB-E2–E4, RB-V1, RB-V3, RB-V4 | blocks |
| B4 | Interpretation through the `Ai` port, deterministic fallback | RB-D2–D6, RB-R7 | evidence |
| — | Pinning, storage, supersession, wiring inputs (PR base, rationale, memory) | RB-R1, RB-R5, RB-R6 | B1 |
| B5 | Review log, state function, events | RB-V2, RB-L1–L5 | A2 events agreed |
| B5 | Merge gate | AR-2 | state function |
| — | Keep `review.ts` mapping compiling (locations kept), no new screen | RB-E4 | contract |
| B2 | Scorer on the B corpus, one scored run | RB-M1–M3 | pilot labels |
| exit | #476 replay, partial, stale, body-only, misleading rationale, invalidation cases | brief exit list | all |

**Pilot task, outside the PR — B2 labels.** Label the corpus before any prediction exists; held-out cases kept outside the repository. Proposed corpus in AR-5.

**C gets the examples now.** The five examples in [04](04-architecture.md) are enough for C2/C6 prototypes once approved; the full JSON fixtures land in the story's first task and C reads them from the branch before the merge.

**Split rule.** If A2's events are not agreed when the story reaches its B5 tasks, or the diff stops being reviewable, the B5 tasks move to a second story and PR. Nothing else is split.

**Size.** L. The cost driver is the pilot: arbitrations below, then about two hours of labelling.

## Exit (from the brief)

- [ ] #476 replayed: 8 blocks, 2 decisions, the `RG-ST04-5.2` contradiction shown, every excerpt checked against the Git object, navigation decision → raw diff → residuals.
- [ ] Scored run on the B corpus with denominators and misses, against thresholds frozen beforehand.
- [ ] Partial analysis, stale revision, body-only change, misleading rationale and approval invalidation exercised by tests; an empty report never reads as safe.
- [ ] One real clarification through A and one review through C (with A5/C6, integrated rehearsal).

## Arbitrations for the pilot (step 7)

| Id | Question | Recommendation | Why |
|---|---|---|---|
| AR-1 | Use the `Ai` port to group blocks into decisions and write before/after? | Yes, labelled `inferred`, every reference verified, deterministic fallback, residuals never decided by the AI | Without it, business, authorization and concurrency decisions stay unreachable (G-1); the safeguards keep it short of an oracle (C-1) |
| AR-2 | Merge gate: block unless the report is complete and every `high` decision accepted, none rejected, stale or awaiting clarification? | Yes, "merge anyway" with reason kept | Today a `to_review` decision lets the merge through (G-9) |
| AR-3 | Transcripts as evidence? | Out of the MVP | No permission model yet (C-5) |
| AR-4 | ST-26: close T-6..T-8 (labelling 40 cases at category/file level)? | Close as superseded by B2; keep the harness | Those labels cannot measure decisions or excerpts (G-13) |
| AR-5 | Corpus and thresholds | 8 cases: #476, its stale variant, one real body-only compromise, one business boundary, one architecture change, one test removal, a synthetic Mutex→RwLock fixture, one cosmetic control; 3 held out. Thresholds: important decisions found ≥ 80 %, zero logic block classified mechanical, residual totals exact, zero unverifiable excerpt published | Small and labelled in ~2 h; thresholds target what the pilot must trust |
| AR-6 | Symbol mapping beyond Rust? | No; other languages get blocks with file-level anchors | YAGNI; blocks already guarantee nothing escapes |
| AR-7 | Interpretation on push or on demand? | On demand; the hook stores the deterministic report | Cost and latency per push (C-4) |

## Side finding

#476 (merged) contradicts `RG-ST04-5.2` item 5 in [ST-04 specs](../../../stories/ST-04/02_specs.md) l.204: the spec still requires each subset. Either amend the rule or restore the check; outside B's scope.
