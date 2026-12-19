# B · Framing 5 — Epic and stories

[Architecture](04-architecture.md) · Revision 2.2, **validated by the pilot on 2026-12-19** (see below). Pilot guidance (2026-12-19): do not over-split; one epic and one PR when reviewable. The devil's advocate argued the single PR is not reviewable and validated three PRs on its second pass ([06](06-da-review.md)); AR-11 asks the pilot.

## Recommended: one epic, three stories, three PRs

**Epic B — Decision Diff.** A reviewer follows each decision of a PR to its exact excerpts, its supporting and contradicting evidence and what stays unexplained; a verdict holds only for what the pilot was shown.

Why not one PR: the scope holds a new segmentation model, an AI adapter that does not exist yet (`ai: None`), revision matching, a persistence change, a gate change and a cross-module protocol, over several `Full` paths. Each story below has an exit that can be judged alone. Each runs the full C-TDD cycle (Full zones); the devil's advocate reviews each plan.

| Story (ids at launch) | Scope | Requirements | Waits on | Exit |
|---|---|---|---|---|
| **B.1 Facts and evidence** | Contract types and fixtures for C; segmentation, occurrences, fragments; analyzers `rules`, `tests`, `files`, `impact` per symbol, `laws` with ctdd kinds; reference types and verifiers; mechanical last; comparison store and keys; deterministic profile; `review.ts` kept compiling | RB-R1–R7, R9, RB-B*, RB-E*, RB-D3–D4, RB-G*, RB-M2 (deterministic part) | approval | #476 → 8 blocks, 39 fragments under hostile Git configuration, rule observation citing l.199–205; #478 occurrences distinct; nothing lost; fixtures published, including two reports on one comparison |
| **B.2 Interpretation** | `Ai` adapter (AR-10), injection and data policy, explicit trigger and authorization, grouping into decisions, rationale bases, support levels, carry-over and correspondence, evidence revision, report store, scored run | RB-R8, RB-D1–D2, D5–D7, RB-E5–E6, RB-V1, V3–V5, V7, RB-M1, M3 | B.1; pilot labels; confinement requirements (RB-D7) written in B.2's specs before any adapter code | Corpus scored against frozen thresholds; synthetic counterexamples green; limits documented |
| **B.3 Review and governance** | Review revision and snapshot, append-only log, state function, withdrawn and acknowledgement, events and clarification with A, gate table, merge recheck | RB-V2, V6, RB-L*, RB-R10, RB-M4 | B.2; A2 events agreed | No stale verdict applied silently; clarification round trip with A5; gate table tested row by row |

**Pilot task — labels.** Label the corpus before B.2 runs anything on it; held-out cases outside the repository.

**C gets data early.** B.1's fixtures are the first task of B.1; C reads them from the branch before the merge. The six examples of [04](04-architecture.md#outputs-for-c-prototype-before-extraction-works) suffice for C2.

**Parallelism.** B.2's adapter and data-policy tasks can start with B.1 (no shared file); grouping waits for B.1's contract. B.3's state function can be written against fixtures while A2 settles the events.

## Fallback if the pilot keeps one PR (AR-11)

One story, tasks in the order above, and the split rule of revision 1: B.3's tasks leave for a second PR if A2 is late or the diff stops being reviewable.

## Exit of the epic (from the brief)

- [ ] #476 replayed in both profiles; every excerpt checked against its object; navigation decision → raw diff → residuals.
- [ ] Scored run with denominators and misses against thresholds frozen beforehand.
- [ ] Partial analysis, stale revision, body-only change, misleading rationale, valid but irrelevant citation, two decisions in one block, approval invalidation, withdrawn rejection: tested.
- [ ] One real clarification through A and one review through C (integrated rehearsal).

## Arbitrations for the pilot

| Id | Question | Recommendation | DA v1 → v2 |
|---|---|---|---|
| AR-1 | Interpretation by the model to group fragments into decisions? | Yes, with adapter contract, data policy, support levels separating evidence from interpretation | ✅ → ✅ |
| AR-2 | Gate | The table in [04](04-architecture.md#merge-gate-ar-2): only freshness and a human rejection (current, or outstanding through stale, withdrawn or inherited) refuse without override; `rejected` is never overridable; everything else overridable with a recorded reason, per reason. Stricter than today on stale, clarification, unaccepted `high`, laws and Full-zone residuals | 🔴 → 🟠 principle validated; context freshness added in 2.1 |
| AR-3 | Transcripts | Out of the MVP; reference types stay open | ✅ → ✅ |
| AR-4 | ST-26 | Close only the labelling task G-3 and T-6/T-7; keep the 40 cases, harness and scorer for the structural analyzer | 🟠 → ✅ |
| AR-5 | Corpus and thresholds | 8 cases (3 held out, #476 and its variant never held out) + automated counterexamples. Thresholds: important recall ≥ 80 %, review-worthy precision ≥ 70 %, known critical decision missed = 0, critical claim shown as established when inferred = 0, sufficient excerpts ≥ 80 %, logic fragment classed mechanical = 0, unverifiable reference published = 0, fragment accounting exact. Exploratory criteria, not a validated benchmark | 🟠 → ✅ |
| AR-6 | Symbols beyond Rust | No; other fragments anchored to the file, limit shown | ✅ → ✅ |
| AR-7 | When interpretation runs | Explicit trigger or prior project authorization; never on opening a list; cost logged | ✅ → ✅ |
| AR-8 | Coverage unit | The changed line (fragment); blocks `explained`, `partial`, `unexplained`, `mechanical`; deterministic observations must be addressed. Accepted limit: one line can hold two decisions (measured, not solved) | new → ✅ |
| AR-9 | What makes a verdict stale | Any change of the review revision: fragment or context text, impact set, guarantee result, revision or scope, category, importance, before, after, risks, questions, rationale. No editorial exemption: kept decisions are never reworded. Keeping is checked condition by condition (04 table) | new → 🟠 algorithm fixed in 2.1 |
| AR-10 | Adapter | Local `claude` binary headless, behind the `Ai` port, built in CLI wiring; data policy and confinement of 04; offline = profile not met | new → 🟠 confinement added in 2.1 |
| AR-11 | One PR or three | Three stories, three PRs, one epic | ✗ single PR → ✅ |

## Pilot validation

2026-12-19, pilot in the framing session, on revision 2.2 (`a07d77b8`): AR-1 to AR-11 approved as recommended, breakdown B.1/B.2/B.3 approved. Two precisions integrated without a new framing iteration: `rejected` removed from the overridable reasons of the gate (AR-2); counterexample added to DA-B21, a rejected decision split into two successors of which one is accepted keeps the rejection on the other (RB-L6, RB-M2). Framing of B is closed subject to the cross-workstream review with A and C. No implementation is launched.

## Side finding

#476 (merged) contradicts `RG-ST04-5.2` item 5 in [ST-04 specs](../../../stories/ST-04/02_specs.md) l.199–205. Amend the rule or restore the check; outside B's scope.
