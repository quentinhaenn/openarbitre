# ST-149: specs

- RG-149-1 `digest(decision) = hex16(sha256(category "\n" summary "\n" files.sorted().join("\n")))`; computed in `arbitre-diff` beside the decision type.
- RG-149-2 `diff.review` input `{pr, head, decision, digest, state, reason?}`; `pr` is `owner/repo#n`, `head` 40 lowercase hex, `state` one of `accepted|rejected|to_review`.
- RG-149-3 The summary stored for `head` must hold a decision `(decision, digest)`; else `review_stale`.
- RG-149-4 The record id is `verdict::key(pr, decision)`; `diff.review` overwrites the previous review of the same decision (last one wins); `at` is the clock.
- RG-149-5 `diff.summary` runs `verdict::resolve` on the head's decisions and the PR's reviews (records with prefix `verdict::prefix(pr)`); a review whose digest differs is stale, not applied.
- RG-149-6 Gate: for the summary of the head the pilot saw, any decision with `review == "rejected"` makes `decision_state` `fail`; the rule line is `decision <id>: <reason>` (reason empty: `decision <id>`).
- INV-149-1 A review never applies to a decision whose digest changed.
- INV-149-2 The gate drops any client-sent `decision_state` as today.
- CASE-149-1 decision `d1` digest `A`, review rejected with digest `A`: applies, gate fails. CASE-149-2 same review, decision now digest `B`: stale, gate passes. CASE-149-3 review `to_review` with reason: refused. CASE-149-4 reason of 201 characters: refused.
