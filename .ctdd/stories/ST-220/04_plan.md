# ST-220 plan: review by decision on fixtures (C.3, visual first)

Framing validated (07-breakdown C.3, G3 prototype). Gaps only.

- T-1 red tests on B's fixtures (`renderDecision.test.ts`, `reportWords.test.ts`, `excerpt.test.ts`): done.
- T-2 pure model (`renderDecision.ts`, `reportWords.ts`, `excerpt.ts`): done.
- T-3 G3 screen on fixtures (`screens/ReviewG3.tsx`, `g3.css`), route `#/review?sel=<fixture>`: first cut.
- T-4 fidelity pass against the G3 captures at 1440x900 and 390x844; side-by-side in `captures/`.
- T-5 wiring (second PR): `diff.excerpt`, `allowed_actions`, review fields, merge verdict. Not here.

What the fixtures cannot show: PR title and gist (not in the report), checks, merge verdict, `allowed_actions` (verdict controls drawn inert), review fields (marker `review_fields_unavailable`), excerpt text of synthetic repos and of #33 (`example/atlas`), #33 decision and test guarantee (B.2, analyzers).
Excerpt text of #476 is read from git objects of the pins by `fixtures-gen/excerpts.mjs` (real text, never invented).

## T-5a: wiring what the engine serves today (2026-12-22, orchestrator mandate)

T-5 waits for B.3 (`allowed_actions`, review revision, requests, `merge_verdict`). The engine already serves, and the merge gate already reads: `diff.summary` (declared rules, decisions with their digest and recorded review), `diff.review` (accepted, rejected, to_review), `prs.list` (checks, blocker). This part wires those. No engine, gate or contract change.

Rules of this part:
- **W-1 One record.** A verdict is `diff.review` on a decision of the stored summary, the record `prs.merge` checks. The screen names that record. It is not a verdict on a review revision (B.3).
- **W-2 Link.** A report decision carries the control only when exactly one summary decision says the same text on the same file against the same base (and the reverse); a report decision without a source is matched on text and base alone (amended after the phase 8 review: most line-1 decisions carry no source). Every other summary decision is listed apart, under "Other decisions the merge gate reads". Ids are never parsed.
- **W-3 Head.** A source counts as opened once its text was shown or could not be read, never while it is still read. A verdict's digest covers the decision's sentence and file paths, not their content: a verdict given at an earlier head is said as such. Verdicts go to the head the report was read at, and are off when the list shows another head or no longer lists the pull request. A refused act is shown, never retried.
- **W-4 Nothing positive without evidence.** No declared rule reads "nothing was evaluated". A success rollup reads "none failing" (T-13: with the count of what succeeded, was skipped or is neutral). Merge never reads as a pass before the merge. A decision without a source is never marked done. "Every changed line is cited" needs the accounting to say so.
- **W-5 Not available yet**, said in plain words: Ask, Acknowledge, requests on lines, the merge verdict rows, what changed since a verdict.
- The merge gesture stayed in the old list for T-5a; T-14 brings it to the page.

| Task | What | Files |
|---|---|---|
| T-8 | red tests and skeleton | `gateReads.test.ts`, `reportWords.test.ts`, `proofs.test.ts`, `prs.test.ts`, `review.test.ts`, `live.test.ts` |
| T-9 | pure model to green | `gateReads.ts`, `reportWords.ts`, `proofs.ts`, `prs.ts`, `review.ts`, `renderDecision.ts` |
| T-10 | screen: ledger, verdict well, other decisions, head not local | `screens/GateReads.tsx`, `screens/ReviewG3.tsx`, `screens/Review.tsx`, `g3.css` |
| T-11 | browser journey on a stubbed service | `render/review-live.mjs` |
| T-12 | phase 8 review, checks, PR | `07_review.md` |

## T-5b: honest checks, then the merge gesture (2026-12-22, orchestrator mandate)

- **C-1 A check says what it said.** Each item of `prs.list` keeps `skipped` and `neutral` apart from `success` (`ItemState`, a type of its own). The rollup `checks` stays GitHub's word: the merge guard (`crates/prs/src/rules.rs`, Full) reads it and is not changed. New values of an open string field; `success` on an item now means less than before. No record migrated: a stored list shows the old values until its next refresh (opening a review page asks for one after two minutes).
- **C-2 In the interface**, a rollup is never summed up as a success on its own: the counts are shown, and a head where nothing succeeded reads "None of the checks listed succeeded".
- **G-1 One merge gesture.** The page and the old list share one component calling `prs.merge` through the same presence window; the server's gate decides. The page adds one condition: the head listed is the head read. It never waits for more than the gate does, and says so when verdicts are missing.

**Proposed contract row, to be signed by the pilot** (would become `docs/contract/ST-220.md`; not written there before the signature):

> `prs.list`: `items[].state` may be `skipped` or `neutral`. Such a check was served as `success` before. The rollup `checks`, the blockers and `prs.merge` are unchanged. Migration: none; a stored list keeps the former values until its next refresh.

| Task | What | Files |
|---|---|---|
| T-13 | check items: engine and interface | `crates/prs/src/{model,lib}.rs`, `crates/cli/src/wiring/{pulls,prs}.rs`, `prs.ts`, `review.ts`, `gateReads.ts`, `screens/Review.tsx` |
| T-14 | merge from the review page | `screens/MergeBox.tsx`, `screens/Review.tsx`, `screens/ReviewG3.tsx`, `gateReads.ts`, `render/review-live.mjs` |
