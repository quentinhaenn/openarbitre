# MVP shared contracts — index

[General orchestrator](README.md) · [Scenarios](scenarios/README.md) · [A × B × C review](cross-review-abc.md) · 19 December 2026

An index, not a definition. Each contract is defined once, in the source named here; this file says where, who owns it, who consumes it, which story delivers it and what proves the integration. When a source changes, its owner updates the row.

Sources: A revision 3.4 `a14819f2` and B revision 2.4 `cb9acab5`, both on `main` (`76a66ab5`); A × B (`cross-review-ab.md`, validated); C `03ea9aeb` (#489, consolidated and synchronised on A 3.4 and B 2.4). C's paths resolve once #489 merges.

**Status:** *defined* (normative text exists and the streams agree) · *proposed* (orchestrator proposal, pilot to decide) · *deferred* (after the study).

## Identities and revisions

| Contract | Source of truth | Owner | Consumers | Story | Status | Proof |
|---|---|---|---|---|---|---|
| Work item, attempt, session, `rev` | `cycle/03-requirements.md` §2–§4 | A | B (submissions), C | S-A1, S-A2 | defined | A scenarios 4–6, 13, 17 |
| Validated change (patch + anchors), `rebind` | `cycle/03-requirements.md` §2, RA-T7 | A | B (gate Cycle row), C | S-A1 | defined | AB-04, S2-V7 |
| `line_map` (anchor carrying) | `cross-review-ab.md` next actions | contract task (B, ST-199) | A, B | contract task | defined; input is RB-B6's pinned command (pilot, 2026-12-20): a rename invalidates the old path's anchors, a copy keeps the unchanged source's anchors and carries no verdict to the destination | `F-AB04` |
| Comparison key, context revision | `decision-diff/03-requirements.md` RB-R9, RB-R10 | B | C, gate | B.1 | defined | S3 acceptance 3 |
| Review revision, presented snapshot | RB-V6, `decision-diff/04-architecture.md` "Identity…" | B | A (requests), C | B.3 | defined | S2-V6 |
| Execution revision (head; law and spec hash) | RA-G2, RA-G3; RB-G1 | A (records), B (guarantees) | C, gate | S-A5, B.2 | defined | S1-V8 |
| Correspondence of decisions across heads | RB-V5 | B | C ("What changed") | B.2 | defined | S2-V7, AB-04 |

## Shared information and actions

| Contract | Source of truth | Owner | Consumers | Story | Status | Proof |
|---|---|---|---|---|---|---|
| Blocking view, conditions, allowed W actions | `cycle/04-architecture.md` §6 | A | C | S-A3 (+ facts in S-A5, S-A6) | defined | A 04 §6 row tests |
| Needs you = A's pilot-owned conditions ∪ B's `review_summary(pr)`; order is C's pure rule | XR-06; A §6; RB-L9; C RC-W3 | A, B (facts), C (composition) | C | S-A3, B.3, C.2 | defined; band owner while a correction runs: XR-19 | S4 acceptance 1 |
| Session lifecycle words | `cycle/03-requirements.md` §5, §6 | A | C | S-A2 | defined; C A-C2 aligned | S4-V9, V10 |
| Report contract v1 | `decision-diff/04-architecture.md` "Report contract" | B | C | B.1 | defined | B fixtures 1–6 |
| Excerpt text read `diff.excerpt` | RB-X1 | B | C | B.1 | defined | S2 step 4 |
| Allowed review actions `allowed_actions(pr, head, target)` | RB-L10 | B | C | B.3 | defined | S2 acceptance 3 |
| Verdicts, review log, lineage | RB-L1–L8 | B | A, C | B.3 | defined | AB-05–07 |
| `outstanding_rejections(pr)` | RB-L7 | B | A, gate, C | B.3 | defined | S4-V2, V3, V4 |
| Requests on a decision or a fragment set | RB-L3, RB-L4; RA-Q1–Q6 | B (request), A (delivery) | C | B.3, S-A6 | defined | AB-08–11, S2 step 5 |
| Correction request with citations, return to a phase | RA-T8; Q-B5 | A | C | S-A1 (store, check PR and lines), S-A6 (decision ids) | defined | S2-V3, V4 |
| Review summary per PR | RB-L9 | B | C | B.3 | defined | S3 step 1, S4-V8 |
| `unrouted` requests | RA-Q2 | A | C | S-A6 | defined | S3-V4 |
| Common merge verdict, every Anvil path, readable as rows | `cross-review-ab.md` matrix; RB-L8, RB-X4; RA-T7 | B (verdict), A (Cycle row) | C (gate panel) | B.3 + joint Q-B1 | defined | AB-12, AB-13 |
| Snapshot of a past verdict `diff.snapshot` | RB-X2 | B | C | B.3 | defined | S4 step 8 |
| Refresh `diff.version` (polled like `prs.version`) | RB-X3; A 04 §5.2 | B, A | C | B.3, S-A6 | defined | S2-V6 |

## Laws

| Contract | Source of truth | Owner | Consumers | Story | Status | Proof |
|---|---|---|---|---|---|---|
| `law.status` v2 (verdict records, `stale`, `explored`; per rule `resolves`, `checks`, examples with mark; `law_hash`, `spec_hash`) | RA-G3, RA-G8, RA-G10 | A | B, C | S-A5 PR 1 | defined | S1 step 2 |
| Diagnostics shape | RA-G7 | A | C | S-A5 PR 1 | defined | S1 step 3 |
| `law.check {repo, domain, text, worktree?}`, read-only, no presence | RA-G11 | A | C | S-A5 PR 1 | defined | S1-V1 |
| `law.save {repo, worktree, path, base, text}`, pilot-only, never `main`, `conflict {theirs}`, `copy_busy {session, state}` (`lost` included); commits the law file alone, author the pilot; moving the next base bumps `rev`; a create-only intent settled first by the next save or the reconciler (one lock per work item); result `{hash, commit, next_base, rev}` | RA-G12, RA-G13 | A | C | S-A5 PR 2 | defined | S1-V2, V3 |
| Guarantee words | RA-G9 | A | B, C | S-A5 | defined; C RC-L10 aligned | S1-V6 |
| Law hashes at plan validation | RA-G5 | A | C | S-A5 PR 2 | defined | S1-V4 |
| Rule evaluation for the Bench | C A-C7 (optional) | — | C | none in the MVP | deferred: `evaluated` rows read "not evaluable" | S1-V9 |

## Documents and knowledge

| Contract | Source of truth | Owner | Consumers | Story | Status | Proof |
|---|---|---|---|---|---|---|
| Tasks and plan in the store: `agents.progress.list` without the `repo` input; rows `source: store` (records) or `source: repo` (hand-run stories, `repo` filled) | RA-K1, RG-197-8, RG-197-30 | A | C | S-A4 PR 1 | defined; C.5 consumes this shape | S6 task part |
| Cycle documents in the store, `cycle_doc_revision` (`DocRef`, `latest_doc_ref`, `doc_ref_exists`); reads `agents.story.doc.show` (C.6) and `agents.story.documents` (C.5) | RA-K1–K3, RA-B4, RG-197-21 | A | B, C | S-A4 PR 2 | defined: `docs/contract/ST-197.md` | S5 step 3 |
| Repository files at a revision: `repo.files {repo, rev, under}`, `repo.file {repo, rev, path}` (text; committed images as bytes) | K-3; [cross-review-abc.md XR-17](cross-review-abc.md#2-objections) | B | C | B.1 | defined by the pilot 2026-12-20; B 2.5 in progress | S5 steps 3, 5 |
| Knowledge graph actions (`anvil.kg.*`), unchanged | `crates/cli/src/wiring/kg.rs` | existing module, no change in the MVP | C | — | defined | S5 steps 1, 2, 8 |
| Graph provenance and relation word in `kg.read` | C K-2 | — | C | — | deferred: neighbours by hop, "not exposed yet" | S5-V1 |
| Diagram display | XR-10 (pilot, 2026-12-19) | C | — | C.6 | defined: PlantUML and Mermaid sources shown labelled; committed image beside its source when one exists; no renderer | S5 step 4 |
| Markdown reader (tables, links, images as data) | C RC-K3, C-AR-5b | C | — | C.6 | defined | S5 step 3 |
| Search: graph statements + document titles and headings | C RC-K2 | C | — | C.6 | defined; full text deferred (K-4) | S5 step 1 |

## Presentation

| Contract | Source of truth | Owner | Status |
|---|---|---|---|
| Places Needs you · Work · Laws · Knowledge, direction G, treatment G3 (G1, G2 variants) | pilot decision 2026-12-19; C `07-breakdown.md` C-AR-6, 7, 18 | C | defined (More holds settings and older screens, not a place) |
| Registers, layers, verdict control labels | C RC-F3, RC-R7 | C | defined |
| Local measurement events | C RC-M1–M4 | C | defined, descriptive only; study measures in the new protocol (XR-15) |

## Dependencies between contracts

```
contract task (line_map, fixtures F-*) ──► S-A1 (validated change) ──► B.3 gate Cycle row
                                      └──► B.1 (anchors, diff.excerpt, repo.file*) ──► B.2 ──► B.3 (lineage, rejections, summary, actions, reads)
S-A5 PR 1 (law.status v2, law.check) ──► C.4 (reader, editor, check)    S-A5 PR 2 (law.save) ──► C.4 (save)
S-A3 (blocking view) + B.3 (review_summary) ──► C.2 (Needs you), C.5 (Work)
B.1 fixtures ──► C.3 (start)          B.3 + S-A6 + merge_verdict rows ──► C.3 wiring
anvil.kg.* (today) ──► C.6            repo.file* (B.1) ──► C.6 documents, diagrams    S-A4 ──► C.6 store documents
```
