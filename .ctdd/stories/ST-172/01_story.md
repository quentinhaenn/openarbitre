# ST-172: Review, Decision-Diff (chantier 6, light cycle)

Need: for the selected PR, the pilot reads the impact and one card per decision, accepts or rejects each, and merges only when no decision is rejected.

Acceptance criteria
- AC-1: impact (`untouched_callers`, `tests`) and decision cards: risk high/medium/low/unrated, coverage respects/violates/uncovered, digest 8 hex, files, review state and reason.
- AC-2: a banner lists `stale_reviews` (reviews that apply to no decision any more).
- AC-3: Accept / Reject call `diff.review {pr, head, decision, digest, state, reason?}`; a reason is one line, at most 200 characters, no control character, only with accepted or rejected.
- AC-4: Merge is blocked live with the lines `decision <id>: <reason>` computed as the server does; otherwise `prs.merge`.
- AC-5: the story's rule coverage is counted from the `coverage` fields.
- AC-6: memory notes on the touched files come from `arbitre.kg.context-for` (`file:<repo>:<path>` seeds); an unavailable action hides the section.

Tasks: T-1 decision model and rules in `review.ts`; T-2 `screens/Review.tsx` right side.
