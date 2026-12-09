# ST-155: plan

Light, zone Std. Tests first, one fresh coder. Checks: `npm test`, `npm run build`. Shapes from `docs/contract/ST-124.md` to `ST-126.md` (chantier 3).

## T-1 Sides
- Rules: RG-155-1. Files: `questions.ts`, `questions.test.ts`.
- Red tests: `show = {sides:[{id:'a',kind:'knowledge',scope:{project:'bulq',environment:'employer'},statements:['x']},{id:'b',kind:'knowledge',scope:{project:null,environment:'employer'},statements:['y','z']}]}`:
  - `both_sides_labelled`: `sidesOf({motif:'implicit',...}, show)` equals `['bulq: x','global employer: y (+1 more)']`.
  - `no_sides_is_null`: `sidesOf(q, {})` is `null`.
  - `explicit_motif_still_works`: same result for `motif:'explicit'`.

## T-2 Cross links
- Rules: RG-155-2. Files: `graphLinks.ts` (new).
- Red tests (neighbour `{id:'g1',hops:1,via:'applies',direction:'out',scope:'global:employer',statement:'s'}`):
  - `out_edge_line`: `linkLine(n)` is `'applies → global:employer'`.
  - `in_edge_line`: `{via:'overrides_locally',direction:'in',scope:'project:bulq'}` gives `'overrides_locally ← project:bulq'`.
  - `grouping`: `groupLinks([projectNeighbour, globalNeighbour])` equals `{project:[projectNeighbour], global:[globalNeighbour]}`.
  - `read_input_has_hops`: `readInput('n1')` equals `{id:'n1', hops:1}`.

## T-3 Promotion
- Rules: RG-155-3. Files: `graphLinks.ts`.
- Red tests:
  - `promote_input`: `promoteInput('bulq','n1')` equals `{project:'bulq', id:'n1'}`.
  - `global_note_cannot_be_promoted`: `canPromote({scope:'global:employer',withdrawn:false})` is `false`; a withdrawn project note `false`; an active project note `true`.
  - `promotion_line`: `promotionLine({kind:'note_promotion',key:'n1',statement:'S',scope:'project:bulq'})` is `'Promote to global employer: "S"'`.

## T-4 Wire
- Files: `Knowledge.tsx` (links panel and "Promote to global" in the note card), `Questions.tsx` (sides from `question.show`), `Panel.tsx` (links read). No test (JSX); `npm run build`.

Wrong case: make `canPromote` ignore the scope; `global_note_cannot_be_promoted` must fail.

Coder brief: see `refonte-6-epics.md`, E6-C.
