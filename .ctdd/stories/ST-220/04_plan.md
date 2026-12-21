# ST-220 plan: review by decision on fixtures (C.3, visual first)

Framing validated (07-breakdown C.3, G3 prototype). Gaps only.

- T-1 red tests on B's fixtures (`renderDecision.test.ts`, `reportWords.test.ts`, `excerpt.test.ts`): done.
- T-2 pure model (`renderDecision.ts`, `reportWords.ts`, `excerpt.ts`): done.
- T-3 G3 screen on fixtures (`screens/ReviewG3.tsx`, `g3.css`), route `#/review?sel=<fixture>`: first cut.
- T-4 fidelity pass against the G3 captures at 1440x900 and 390x844; side-by-side in `captures/`.
- T-5 wiring (second PR): `diff.excerpt`, `allowed_actions`, review fields, merge verdict. Not here.

What the fixtures cannot show: PR title and gist (not in the report), checks, merge verdict, `allowed_actions` (verdict controls drawn inert), review fields (marker `review_fields_unavailable`), excerpt text of synthetic repos and of #33 (`example/atlas`), #33 decision and test guarantee (B.2, analyzers).
Excerpt text of #476 is read from git objects of the pins by `fixtures-gen/excerpts.mjs` (real text, never invented).
