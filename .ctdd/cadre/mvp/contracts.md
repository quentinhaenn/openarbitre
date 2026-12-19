# MVP shared contracts — index

[General orchestrator](README.md) · [Scenarios](scenarios/README.md) · [A × B × C review](cross-review-abc.md) · 19 December 2026

An index, not a definition. Each contract is defined once, in the source named here; this file says where, who owns it, who consumes it, which story delivers it and what proves the integration. When a source changes, its owner updates the row.

Sources read: A `c3a773aa` (#488), B `ace8d53a` (#486), A × B `766f543f` (#487), C `00c61900` (#489, consolidation in progress). A and B are on `main` (`76a66ab5`); C's paths resolve once #489 merges.

**Status:** *defined* (normative text exists and the streams agree) · *to define* (a consumer needs it, no source yet) · *disputed* (sources disagree; see the objection).

## Identities and revisions

| Contract | Source of truth | Owner | Consumers | Story | Status | Proof |
|---|---|---|---|---|---|---|
| Work item, attempt, session, `rev` | `cycle/03-requirements.md` §2–§4 | A | B (submissions), C | S-A1, S-A2 | defined | A scenarios 4–6, 13, 17 |
| Validated change (patch + anchors), `rebind` | `cycle/03-requirements.md` §2, RA-T7 | A | B (gate Cycle row), C | S-A1 | defined | AB-04, S2-V7 |
| `line_map` (anchor carrying) | `cross-review-ab.md` next actions | Contract task | A, B | Contract task | to define | `F-AB04` |
| Comparison key, context revision | `decision-diff/03-requirements.md` RB-R9, RB-R10 | B | C, gate | B.1 | defined | S3 acceptance 3 |
| Review revision, presented snapshot | RB-V6, `decision-diff/04-architecture.md` "Identity…" | B | A (requests), C | B.3 | defined | S2-V6 |
| Execution revision (head; law and spec hash) | RA-G2, RA-G3; RB-G1 | A (records), B (guarantees) | C, gate | S-A5, B.2 | defined | S1-V8 |
| Correspondence of decisions across heads | RB-V5 | B | C ("What changed") | B.2 | defined | S2-V7, AB-04 |

## Shared information and actions

| Contract | Source of truth | Owner | Consumers | Story | Status | Proof |
|---|---|---|---|---|---|---|
| Blocking view, conditions, allowed W actions | `cycle/04-architecture.md` §6 | A | C | S-A3 (+ facts in S-A5, S-A6) | defined | A 04 §6 row tests |
| Ask list for Needs you | C `03-requirements.md` A-C1 | — | C | — | **disputed** (XR-06) | S4 acceptance 1 |
| Session lifecycle words | `cycle/03-requirements.md` §5, §6 | A | C | S-A2 | **disputed** with C A-C2 (XR-13) | S4-V9, V10 |
| Report contract v1 | `decision-diff/04-architecture.md` "Report contract" | B | C | B.1 | defined | B fixtures 1–6 |
| Excerpt text read | C `03-requirements.md` B-C2 | B | C | B.1 | to define (XR-08) | S2 step 4 |
| Allowed review actions per decision or line | — | B | C | B.3 | to define (XR-07) | S2 acceptance 3 |
| Verdicts, review log, lineage | RB-L1–L8 | B | A, C | B.3 | defined | AB-05–07 |
| `outstanding_rejections(pr)` | RB-L7 | B | A, gate, C | B.3 | defined | S4-V2, V3, V4 |
| Requests: question on a decision | RB-L3, RB-L4; RA-Q1–Q6 | B (request), A (delivery) | C | B.3, S-A6 | defined | AB-08–11 |
| Requests: question on an unexplained line | — | B | A, C | B.3 | to define (XR-04) | S2 step 5 |
| Correction and return to a phase | Q-B5; A pilot events | A | C | S-A1, S-A6 | to define (XR-05) | S2-V3, V4 |
| Review summary per PR (for Needs you, Work) | — | B | C | B.3 | to define (XR-06) | S3 step 1, S4-V8 |
| `unrouted` requests | RA-Q2 | A | C | S-A6 | defined | S3-V4 |
| Common merge verdict, every Anvil path | `cross-review-ab.md` matrix; RB-L8; RA-T7 | B (verdict), A (Cycle row) | C (gate panel) | B.3 + joint Q-B1 | defined; gate read for C to define (XR-08) | AB-12, AB-13 |
| Events and refresh | B 04 "Review events"; A 04 §5.2 (read at read time) | B, A | C | B.3, S-A6 | defined (C B-C7 to align, XR-08) | S2-V6 |

## Laws

| Contract | Source of truth | Owner | Consumers | Story | Status | Proof |
|---|---|---|---|---|---|---|
| `law.status` v2 (verdict records, `stale`, `explored`) | RA-G3, RA-G8 | A | B, C | S-A5 PR 1 | defined; C's extra fields **disputed** (XR-02) | S1 step 2 |
| Diagnostics shape | RA-G7 | A | C | S-A5 PR 1 | defined | S1 step 3 |
| `law.check` | C A-C5 | **none** | C | none | **to define (XR-01)** | S1-V1 |
| `law.save` (base revision, worktree, never `main`, presence) | C A-C5; A 04 §6 says "existing file writes" (none exist) | **none** | C | none | **disputed (XR-01)** | S1-V2, V3 |
| Guarantee words | RA-G9 | A | B, C | S-A5 | defined; C RC-L10 **disputed** (XR-03) | S1-V6 |
| Law hashes at plan validation | RA-G5 | A | C | S-A5 PR 2 | defined | S1-V4 |
| Rule evaluation for the Bench | C A-C7 (optional) | — | C | none in the MVP | deferred (XR-12) | S1-V9 |

## Documents and knowledge

| Contract | Source of truth | Owner | Consumers | Story | Status | Proof |
|---|---|---|---|---|---|---|
| Cycle documents in the store, `cycle_doc_revision` | RA-K1–K3, RA-B4 | A | B, C | S-A4 | defined | S5 step 3 |
| Knowledge graph actions (`anvil.kg.*`) | existing `crates/cli/src/wiring/kg.rs` | existing module; MVP owner **to designate** (XR-09) | C | — | to define | S5 |
| Diagram display (Mermaid in documents) | — | C | — | — | to arbitrate (XR-10) | S5 acceptance 4 |
| Markdown reader | C RC-D1–D3 | C | — | C.1 | defined | S5 step 3 |

## Presentation

| Contract | Source of truth | Owner | Status |
|---|---|---|---|
| Places, direction G, treatment G3 (G1, G2 variants) | pilot decision 2026-12-19; C `07-breakdown.md` C-AR-6, 7, 18 | C | **to align** with the pilot's four places (XR-11) |
| Registers, layers, verdict control labels | C RC-F3, RC-R7 | C | defined |
| Local measurement events | C RC-M1, RC-M2 | C | defined; study use **to define** (XR-15) |

## Dependencies between contracts

```
contract task (line_map, fixtures F-*) ──► S-A1 (validated change) ──► B.3 gate Cycle row
                                      └──► B.1 (anchors) ──► B.2 (correspondence) ──► B.3 (lineage, outstanding_rejections)
S-A5 PR 1 (law.status v2, diagnostics) ──► C.4 (reader)     law.check/law.save (XR-01) ──► C.4 (editor)
S-A3 (blocking view) ──► C.2 (Needs you), C.5 (Work)        B review summary (XR-06) ──► C.2, C.5
S-A4 (documents in store) ──► Knowledge reader (XR-09)      B.1 fixtures ──► C.3 (start)   B.3 + S-A6 ──► C.3 wiring
```
