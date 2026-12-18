# B · Framing 3 — Requirements

[Gaps](02-gaps.md) · Each requirement is testable; the column says how. "Report" is the versioned output of one analysis of one PR head.

## RB-R · Report

| Id | Requirement | Checked by |
|---|---|---|
| RB-R1 | A report pins its inputs: repository, PR (if any), requested base ref and its oid, head oid, resolved merge base, contract version, and the version and status of each analyzer. | Schema test; #476 replay shows all fields |
| RB-R2 | Status is one of `complete`, `partial`, `unavailable`. `complete` only when every analyzer finished `ok`. A partial report lists each limit with its analyzer and reason. | Red test: one failed analyzer → `partial`, never `complete` |
| RB-R3 | Zero decisions and no analysis are distinct: `unavailable` carries no decision list; `complete` with zero decisions still carries the block inventory and residuals. | Two fixtures, two different payloads |
| RB-R4 | One unreadable file degrades only what depends on it: its blocks become residuals with reason `unreadable`; the rest is analysed. | Red test on a fixture with one binary/unreadable file |
| RB-R5 | The comparison base defaults to the PR's base oid when the PR is known, else the default branch; the resolved merge base is recorded. | Test with a PR whose base is not `main` |
| RB-R6 | A report for a head that is no longer the PR's current head is shown as superseded; its late completion never replaces the current one. | Test: finish H1 after H2 → current stays H2 |
| RB-R7 | The deterministic layer (blocks, observations, residuals) runs without the AI port and fits the pre-push hook. Interpretation runs on demand and reuses carried-over decisions (RB-V3). | Hook test with no AI configured: report `partial`, limit `interpretation: pending` |

## RB-B · Changed blocks and residuals

| Id | Requirement | Checked by |
|---|---|---|
| RB-B1 | Every changed hunk between resolved base and head is a block: path (and old path on rename), old range, new range, hash of old and new text. Language-agnostic. | #476 → exactly 8 blocks |
| RB-B2 | A Rust block is mapped to its enclosing symbol(s) on each side when the index resolves it. | `subsets` block → `support::conformance::subsets` |
| RB-B3 | Each block is counted once in coverage totals: `linked` (cited by ≥ 1 decision), `mechanical` (with a reason from a closed list), or `unexplained`. Totals add up to the block count. | Property test over fixtures |
| RB-B4 | Mechanical reasons are closed and deterministic: whitespace-only, comment-only, lockfile, generated file, pure rename. Any other block is never mechanical by interpretation alone. | Red test: AI claims "cosmetic" on a logic block → stays unexplained |
| RB-B5 | Unexplained blocks stay visible whatever the review state of the decisions. | Test: all decisions accepted, one unexplained block → still listed |

## RB-E · Evidence and excerpts

| Id | Requirement | Checked by |
|---|---|---|
| RB-E1 | An evidence item has: kind (`changed`, `context`, `spec`, `test`, `law`, `rationale`), immutable reference (blob oid or commit oid), path, side (`old`/`new`), inclusive line range, symbol if known, role (`supports`, `contradicts`, `context`) and the claim it bears on. | Schema test |
| RB-E2 | Every evidence reference is verified against the pinned Git objects before publication; an unverifiable item is dropped and recorded as a limit. | Red test: AI cites a range past end of file → dropped, limit listed |
| RB-E3 | Excerpts include unchanged context needed to check a claim (caller, condition, spec text), not only changed lines. Deleted lines are shown on the old side. | #476: caller `conformance.rs:192` and spec line cited |
| RB-E4 | From any decision, the full file at both revisions and the raw PR diff stay reachable. | Contract carries the refs; C shows them |

## RB-D · Decisions and interpretation

| Id | Requirement | Checked by |
|---|---|---|
| RB-D1 | A decision has: id, evidence revision, category (product, business, authorization, data, architecture, algorithm, concurrency, reliability, performance, operational, test), behaviour before and after, importance (`high`, `normal`, `low`), affected symbols and users if known, rationale, alternatives if documented, risks, open questions, cited blocks, evidence. | Schema test |
| RB-D2 | Every statement is tagged `observed` (deterministic), `recorded` (quoted from a rationale source with its reference) or `inferred` (interpretation). Rationale is `unknown` when no source records it. | #476: rationale `recorded` from the code comment; speed-up `unknown` |
| RB-D3 | Without interpretation, each structural observation becomes a decision (dependency, public API, module → architecture; migration → data; config → operational) and every other non-mechanical block is unexplained. | Test with AI unavailable |
| RB-D4 | Importance is never lower than the zone risk of its blocks (`Full` → high). Interpretation may raise it, not lower it. | Red test: Full-zone block, AI says low → high |
| RB-D5 | Interpretation never states a measured effect it has no evidence for (speed, contention, safety); it asks instead. | Mutex→RwLock fixture: no performance claim, one question |
| RB-D6 | Rationale sources: commit messages of the range, PR body, comments in changed blocks, `.ctdd` sheets touched, memory notes anchored on the touched files (joined by the wiring). | #476 replay cites the comment |

## RB-G · Guarantees

| Id | Requirement | Checked by |
|---|---|---|
| RB-G1 | A guarantee names the law or test, the revision, the result (`passed`, `failed`, `not_run`, `none`) and its scope. `none` (no guarantee found) and `not_run` are never shown as success. | Fixtures for each result |
| RB-G2 | Rule references (`RG-*`, law ids, `is_law_id`) present in the old text of a block and absent from the new text are reported, with the spec line that still states the rule, as `contradicts` evidence. | #476: `RG-ST04-5.2` → `ST-04/02_specs.md:204` |
| RB-G3 | Tests whose body or existence changes in the PR are observations of their own (removed test, removed or weakened assertion count). | Fixture: test deleted → observation |

## RB-V · Evidence revision and review binding

| Id | Requirement | Checked by |
|---|---|---|
| RB-V1 | The evidence revision of a decision is a hash over the text of every cited evidence item (changed and context) and its guarantees' results, never over line numbers or generated prose. | Unit: shift lines → same; change one char in a cited range → different |
| RB-V2 | A verdict applies only while the decision's evidence revision equals the reviewed one. Otherwise the decision is `stale` and shows what changed: blocks added or removed, evidence text changed. | The B case: `n <= 6` → `n < 6` invalidates; added import elsewhere does not |
| RB-V3 | On a new head, a decision whose blocks are all unchanged (same text hashes) is carried over with its id; its evidence is relocated by content. Relocation failure changes the revision. | Test with a line shift and with a context edit |
| RB-V4 | When correspondence is ambiguous (blocks split or merged across decisions), the new decisions get new ids and previous verdicts are listed as `stale: ambiguous`, never silently applied. | Red test |

## RB-L · Review log and lifecycle (contract with A and C)

| Id | Requirement | Checked by |
|---|---|---|
| RB-L1 | A review is append-only: actor, PR, decision id, evidence revision, head, verdict (`accepted`, `rejected`, `clarification_requested`), reason or question, time. | Store test: two verdicts → two records |
| RB-L2 | The effective state of a decision is computed from the latest review and the current revision: `to_review`, `accepted`, `rejected`, `clarification_requested`, `stale`. | Pure function, table test |
| RB-L3 | A clarification request reaches the agent session of the PR's work item through A's mechanism, and its answer (text or new head) returns to the decision. | Integration test across wiring (A5) |
| RB-L4 | A rejection carries a reason that A can hand to the agent as rework. | Integration test (A5) |
| RB-L5 | Review is refused when the head or revision submitted differs from the current one (`review_stale`, extended to the revision). | Red test |

## RB-M · Measurement

| Id | Requirement | Checked by |
|---|---|---|
| RB-M1 | A small labelled corpus, labelled before any prediction is seen, covers: body-only compromise, business boundary, architecture change, test removal, cross-file concurrency change, cosmetic control, and #476. Held-out cases stay outside the repository. | Corpus manifest; label dates before first run |
| RB-M2 | Scoring reports, with denominators: important decisions found/expected, review-worthy/all candidates, inaccurate explanations, blocks wrongly mechanical, residuals omitted, excerpt sufficiency (judged). Thresholds frozen before scoring. | Scorer output |
| RB-M3 | Review events carry timestamps so C can measure reviewer time and excerpts opened. | Event schema |

## Out of the MVP

- Transcript evidence (AR-3). A general semantic oracle. Symbol mapping for non-Rust languages (AR-6). Scenarios ("behaviour exploration") beyond the before/after text. Annotated rendering library choice (C).
