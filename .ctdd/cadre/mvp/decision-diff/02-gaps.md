# B · Framing 2 — Gaps and contradictions

[Audit](01-audit.md) · Each item: what is missing or contradictory, then where it is resolved (requirement `RB-*` in [03](03-requirements.md), or arbitration `AR-*` in [05](05-breakdown.md)).

## Gaps between the brief and the code

| # | Gap | Evidence | Resolution |
|---|---|---|---|
| G-1 | Most of the brief's categories are unreachable. Product, business, authorization, algorithm, concurrency and reliability decisions live in bodies and conditions; the extractor sees signatures, manifests and paths. | `case_12`, #476 replay | Changed-block inventory so nothing escapes (RB-B), interpretation to group blocks into decisions (RB-D, AR-1) |
| G-2 | An approval is bound to a digest that ignores content. A changed condition keeps the approval; a reworded summary drops it. | `digest` summary.rs l.59, `applies` verdict.rs l.160 | Evidence revision over cited content (RB-V) |
| G-3 | Locations are a single line, without side, end or symbol; the UI drops them. A reviewer cannot reach an excerpt. | `locations (file, line)`, review.ts l.90 | Evidence ranges (RB-E) |
| G-4 | No residual accounting: a change that no decision covers is invisible. "Zero decisions" reads as "nothing happened". | Template note not stored | Residuals (RB-B) |
| G-5 | All-or-nothing analysis: one unreadable file erases every decision; no per-analyzer status. | lib.rs l.196 | Analyzer status and partial reports (RB-R) |
| G-6 | Wrong comparison base: local `origin/main`, possibly stale, never the PR's base; the requested ref is not recorded. | `default_base`, pulls.rs l.243 | Pinned inputs (RB-R) |
| G-7 | Reviews have no actor and no history; a new verdict overwrites the previous one. "What changed since my judgment" cannot be answered. | verdict.rs l.36 | Review log (RB-L) |
| G-8 | No clarification or rework bound to a decision. The brief and cycle.md l.34 require "clarification requested". | grep empty | Review events shared with A (RB-L, contract in [04](04-architecture.md)) |
| G-9 | The gate lets `to_review` decisions through; only `rejected` blocks. | gate.rs l.385 | AR-2 |
| G-10 | Recorded intent is not collected: commit messages, PR body, code comments, specs, memory notes. Memory is joined UI-side only. | review.ts l.153 | Rationale sources (RB-D), joined in wiring (crate rule) |
| G-11 | Guarantees are not tied to decisions: `untested_rules` sits in the check report; tests touching a symbol come from the graph without a run result. "No evidence" and "passed" are not told apart. | summary.rs, radius.rs | RB-G |
| G-12 | Removed rule references go unnoticed: #476 drops `RG-ST04-5.2 item 5` while the spec still requires it. | [Audit](01-audit.md#replaying-the-worked-case-476-87f4fefe2ee6b939) | Deterministic rule-reference analyzer (RB-G) |
| G-13 | The eval set measures something else: 0/40 labelled, granularity `(category, file)`, structural categories, no body-only, concurrency or test-removal case. ST-26 waits on labels that would not serve B. | ST-25, ST-26 state | New small corpus (RB-M), AR-4, AR-5 |
| G-14 | Non-Rust changes (TypeScript UI, TOML, Markdown, `.law`) have no symbol mapping. | one reader | Blocks are language-agnostic; symbols for Rust only (AR-6) |

## Contradictions inside the brief or between briefs

| # | Contradiction | Resolution |
|---|---|---|
| C-1 | "A general-purpose semantic oracle is outside the MVP" vs. finding business, authorization and concurrency decisions. | Interpretation proposes, never certifies: every cited reference is verified mechanically against the Git object, inferences are labelled, residuals are computed deterministically, and the report stays usable without it (RB-D, AR-1). |
| C-2 | "Stable identity" vs. a regrouping interpretation that can change from one run to the next. | Identity is carried by block content: decisions whose blocks are unchanged are carried over without re-interpretation; ambiguous correspondence asks for re-review (RB-V, [04](04-architecture.md#identity-across-heads)). |
| C-3 | "Incidental line movement keeps traceability" vs. "meaningful evidence changes invalidate approval": the current digest delivers the first only by ignoring everything. | Fingerprint the cited text, relocate by content. A line shift keeps the text; a changed condition changes it (RB-V). |
| C-4 | The pre-push hook runs `summarize` on every push; an interpretation call per push is slow and costly. | Two layers: the hook stores the deterministic report; interpretation runs on demand (review opened, triage) and only on new blocks (RB-R7). |
| C-5 | "Transcript references must respect project permissions" with no permission model for transcripts in the store. | Out of the MVP (AR-3). Recorded intent comes from Git, specs, comments and memory notes. |
| C-6 | Exit measures include reviewer time and lines reopened, which B cannot observe; the UI can. | B emits review events with timestamps; C instruments opened excerpts (RB-M3). |
| C-7 | cycle.md l.34 names the states (proposed, accepted, rejected, clarification requested, stale) and gives A the transitions; the brief gives B "meaningful changes". | B computes the evidence revision and staleness; A owns transitions and the agent side of clarification; C owns the screen. Shared event list in [04](04-architecture.md#review-events-shared-with-a). |
| C-8 | "Agree on thresholds before scoring" but none are proposed. | Proposal in AR-5, frozen before the first scored run. |
| C-9 | The ST-25 set excludes PRs touching `crates/diff`, yet the worked case #476 and future B PRs are this repository's own. | The B corpus is separate from ST-25; dogfooding on B's own PRs is a rehearsal, not a scored case. |

## Not a gap

- Head check at merge (gate.rs `read_summary`) and the `review_stale` refusal stay; they are extended, not replaced.
- Zones-based risk and invariant coverage stay as deterministic inputs to importance.
- Nothing to migrate: stored summaries and reviews are discarded when the report contract replaces them (no users yet).
