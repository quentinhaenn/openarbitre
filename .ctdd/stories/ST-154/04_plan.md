# ST-154: plan

Light, zone Std. Tests first, one fresh coder. Checks: `npm test`, `npm run build`. Contract shapes (`ctdd.compile`, `agents.settings.tier`, session `source`/`tier`) are read from `docs/contract/ST-133.md` and `ST-138.md`; a mismatch with a literal below goes back to the owner.

## T-1 Markdown blocks
- Rules: RG-154-1. Files: `md.ts` (new), `Progress.tsx` (`pre` replaced by a `Blocks` component).
- Red tests (`md.test.ts`):
  - `heading_and_paragraph`: `renderMd('# T\n\ntext')` equals `[{t:'h',level:1,text:'T'},{t:'p',text:'text'}]`.
  - `bullet_list`: `renderMd('- a\n- b')` equals `[{t:'ul',items:['a','b']}]`; `'1. a\n2. b'` gives `[{t:'ol',items:['a','b']}]`.
  - `table`: `renderMd('|a|b|\n|-|-|\n|1|2|')` equals `[{t:'table',head:['a','b'],rows:[['1','2']]}]`.
  - `fenced_code`: a fenced block of language `rs` holding `fn x(){}` gives `[{t:'code',lang:'rs',text:'fn x(){}'}]`.
  - `html_stays_text`: `renderMd('<script>x</script>')` equals `[{t:'p',text:'<script>x</script>'}]`.
  - `inline_marks`: `inline('a **b** `c`')` equals `[{t:'text',s:'a '},{t:'b',s:'b'},{t:'text',s:' '},{t:'code',s:'c'}]`.
  - `only_http_links`: `inline('[x](https://a.b)')` equals `[{t:'a',s:'x',href:'https://a.b'}]`; `inline('[x](javascript:alert(1))')` equals `[{t:'text',s:'[x](javascript:alert(1))'}]`.

## T-2 Compiler status
- Rules: RG-154-2. Files: `ctddStatus.ts` (new), `Progress.tsx`.
- Red tests:
  - `compiled_without_gap_and_sealed`: `ctddLine({rules:['RG-1','RG-2'],gaps:[]},{sealed:3,broken:[]})` is `'Compiled: 2 rules, no gap. Skeleton sealed: 3 tests.'`.
  - `gap_and_unsealed`: `ctddLine({rules:['RG-1','RG-2'],gaps:['INV-1']}, null)` is `'Compiled: 2 rules, 1 gap (INV-1). Skeleton not sealed.'`.
  - `broken_seal`: locks `{sealed:3, broken:['p::t']}` give a line ending `' Seal broken: p::t.'`.

## T-3 Tiers
- Rules: RG-154-3. Files: `agentSettings.ts`, `agentSettings.test.ts`, `Settings.tsx` (tier section above the role rows), `Sessions.tsx` (line under the role).
- Red tests:
  - `defaults_when_unset`: `tierRows({})` equals `[{tier:1,model:'haiku',effort:'low'},{tier:2,model:'sonnet',effort:'medium'},{tier:3,model:'opus',effort:'medium'}]`.
  - `stored_tier_replaces_default`: `tierRows({tier3:{model:'opus',effort:'high'}})[2]` equals `{tier:3,model:'opus',effort:'high'}`.
  - `tier_input`: `tierInput({tier:2,model:'sonnet',effort:'medium'})` equals `{tier:2, model:'sonnet', effort:'medium'}`.
  - `session_line_router`: `sessionTierLine({model:'opus',effort:'medium',source:'router',tier:3})` is `'Tier 3 · opus/medium · chosen by the router'`; `source:'role'` gives `'opus/medium · pinned by the role declaration'`.

## T-4 Contrast
- Rules: RG-154-4. Files: `theme.ts` (`contrastRatio`, `OVERDUE`, `EVENT` per theme), `index.css` (reads the same values), `Progress.tsx`, `Today.tsx`.
- Red tests (`theme.test.ts`):
  - `ratio_extremes`: `contrastRatio('#ffffff','#000000')` is `21`; `contrastRatio('#ffffff','#ffffff')` is `1`.
  - `known_grey_fails`: `contrastRatio('#777777','#ffffff')` is below `4.5` (about 4.48).
  - `overdue_readable_in_every_theme`: for each theme in `THEMES`, `contrastRatio(OVERDUE[t.id], t.bg) >= 4.5` (tokyo bg `#1a1b26`).
  - `calendar_events_readable_in_every_theme`: same for `EVENT[t.id]`.
- No test for the single scrollbar: removed by dropping the nested `overflow-auto` once documents are blocks; verified in the ST-159 journey.

Wrong case: let `inline` accept any scheme; `only_http_links` must fail.

Coder brief: see `refonte-6-epics.md`, E6-C.
