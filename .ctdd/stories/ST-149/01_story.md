# ST-149: the pilot's review of each decision is recorded, and a rejection stops the merge

Chantier 5, epic E5-D. Hard dependency: chantier 2 ST-118 (decisions in `diff.summary`). After ST-142 (same file `serve/gate.rs`). Crates: `arbitre-diff`, `arbitre-cli`. The review screen is chantier 6.

## Need
`crates/diff/src/verdict.rs` holds the whole model of a pilot's judgement of one decision (`Review`, `State` accepted, rejected, to_review, `resolve`, `key`, record layout), and nothing calls it: no action writes a review, no summary reads one. Chantier 2 ST-118 puts the decisions in `diff.summary`; without this story the pilot cannot say "accepted" or "rejected", and `prs.merge` cannot know.

## Verdicts
| Question | Verdict | Evidence |
|---|---|---|
| is `verdict.rs` wired | no, dead | `Review`, `resolve`, `key`, `prefix`, `parse_key` have no caller outside their own tests; `wiring/diff.rs` lists `diff.check`, `diff.summarize`, `diff.summary`, `diff.hook.install` only (`:337-401`) |
| does `prs.merge` read `decisions` | no | the gate's `decision_input` reads the summary's `verdict` and `rules` and sends `decision_state`/`decision_rules` (`gate.rs:270-334`); `prs.merge` reads those two (`wiring/prs.rs:113-119,:513-518`) |
| a decision needs a stable digest | missing | `resolve` takes `(id, digest, summary)`; ST-118's decision has `id, category, summary, files, risk, coverage` and no digest |

## Acceptance criteria
- AC-1 Each decision of `diff.summary` carries a `digest` (first 16 hex of sha256 over `category`, `summary`, sorted `files`, newline-joined), stable across rebases that keep the decision, changed when it changes.
- AC-2 `diff.review` (pilot only, mutating) stores a review `{state, reason?, head, digest, summary, at}` under `verdict::key(pr, decision)`; refuses a decision or digest that the stored summary of `head` does not contain (`review_stale`), a reason longer than 200 characters or with a control character (`review_reason_invalid`), a `to_review` with a reason.
- AC-3 `diff.summary` returns each decision with `review` (`accepted`, `rejected`, `to_review`), `reason`, `reviewed_head`, and `stale_reviews` for reviews that apply to none, via `verdict::resolve`.
- AC-4 The gate's `decision_input` makes `decision_state` `fail` when a decision of the head is `rejected`, naming it in `decision_rules` as `decision <id>: <reason>`; `to_review` and `accepted` do not fail (question 3).

## Contract change (thawed until v2)
New action `diff.review`; `diff.summary` and `diff.summarize` decisions gain `digest`, `review`, `reason`, `reviewed_head`; output gains `stale_reviews`; gate adds the rejected-decision failure. Reviews are records `diff/review/<pr>/<decision>`, field `body` (existing `Review::to_body`).

## Tasks
Note (2026-12-09): ST-118 (chantier 2, T-5) now owns the `prs.merge` side: recompute the summary, read `decisions` and `impact`, fail the merge on a rejected decision. This story keeps the recording of a review (`diff.review`) and the digest; any gate overlap here is dropped in favour of ST-118.
T-1 digest, T-2 `diff.review`, T-3 `diff.summary` resolves, T-4 gate fails on a rejection. See `04_plan.md`.

## Out of scope
`Prs.tsx` (chantier 6); a review tied to a symbol; reviewing from the CLI (the action is pilot-only).
