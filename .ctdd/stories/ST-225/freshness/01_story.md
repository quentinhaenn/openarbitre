# ST-225: a stored summary says whether it is still current

Light cycle. Signed rows: `docs/contract/ST-118.md`, "Amendment, ST-225: freshness of a stored summary" (pilot, 2026-12-22).

## Need

A summary is stored by head only. It outlives a change of merge base or of the code extractor, and the page showed it as current.

## Acceptance criteria

- AC-1 A stored summary names its analysis, `1+extractor-<n>`, from `analyzers::indexed_version`. A body without the key still decodes.
- AC-2 `diff.summary` always answers `freshness`: `current`, `stale` or `unknown`; `stale_because` lists `base`, then `analysis`, when `stale`. A difference that is known wins over one that is not: `stale`, not `unknown`.
- AC-3 The age is computed at each read and never stored. A summary computed for the read is `current`.
- AC-4 No clone, no head, no default branch, a clone the guards refuse, or a summary without its analysis: `unknown`, unless something is known to differ. The read itself never fails for it.
- AC-5 `decisions` in `prs.list` comes only from a summary of the current analysis. The list does not check the merge base: the count is as last computed.
- AC-6 The page says it when a summary is not current, with the button that computes it again. The rules and verdict rows never show a clean state from such a summary; a violation or a refusal it holds stays shown.

## Tasks

- T-15 `summary.rs`: the key, read, written and in the schema; `summarize_with` sets it.
- T-16 `wiring/diff.rs`: `summary` adds the age, `decision_count` keeps the current analysis only; the two descriptors. Helpers: `clone_of`, `comparison::guards`, `checkout::default_base`, `repo::merge_base_at`.
- T-17 `gateReads.ts`, `GateReads.tsx`, `Review.tsx`: the words, the rows, the callout and the button, as for `base_refused`; `render/review-live.mjs`.
