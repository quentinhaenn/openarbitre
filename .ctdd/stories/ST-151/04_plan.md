# ST-151: plan

Full cycle: specs and architecture are the rules above (one page); devil's advocate on this plan (zone Full). Tests first, then one fresh coder. Checks: `npm test`, `npm run build`, `arbitre diff summarize`.

## T-1 Version as decimal string
- Rules: RG-151-1, INV-151-1. Files: `card.ts`, `card.test.ts`. Reuse: `str`, `pilotCall`.
- Red tests (`card.test.ts`, card built by the existing test helper with `objects:[{kind:'pr',locator:'l',seen_version:V}]`):
  - `a_huge_version_is_kept_exactly`: V `"18446744073709551615"` gives `pilotCall(c,{t:'done'}).body.seen.version === "18446744073709551615"` (a string).
  - `a_small_version_stays_a_string`: V `"7"` gives `"7"`.
  - `a_non_numeric_version_is_dropped`: V `"abc"` gives `seen` equal to `{fingerprint:'f1'}` (no `version` key).
  - `no_number_applied_to_versions`: `mainVersion` of the huge card has `typeof === 'string'`.

## T-2 No gesture without a fingerprint
- Rules: RG-151-2. Files: `card.ts`, `card.test.ts`, `store.tsx` (the one caller maps `null` to the message), `screens/Panel.tsx` if it calls `pilotCall`.
- Red tests:
  - `go_with_fingerprint_sends_seen`: fingerprint `"f1"`, id `"c1"`: `pilotCall(c,{t:'go'})` equals `{name:'agents.gesture.grant', body:{input:{id:'c1',fingerprint:'f1'}, seen:{fingerprint:'f1'}}}`.
  - `a_card_without_fingerprint_sends_nothing`: fingerprint `''`: `pilotCall(c,{t:'done'})` is `null`, also for `{t:'choose',key:'a',label:'A'}` and `{t:'go'}`.
  - `refusal_sentence_is_stable`: `noVersionSentence` equals `'This request has no version to confirm: reload.'`.

## T-3 Validate survives, panel unlocks
- Rules: RG-151-3. Files: `setup.ts`, `setup.test.ts`, `screens/SetupPanel.tsx` (try/finally, one line, no test).
- Red tests:
  - `a_throwing_write_is_a_failed_outcome`: `validate('p', repo, [{id:'i1',action:'a',input:{}}], async () => { throw new Error('x') }, markOk)` resolves to `[{id:'i1', ok:false, why:'nothing was sent'}]`.
  - `a_throwing_mark_keeps_the_writes_and_says_so`: write ok, mark throws: resolves to `[{id:'i1', ok:true, why:'written, but not marked'}]`.
  - `a_failed_write_does_not_stop_the_others`: two calls, first write returns `{ok:false,id:'e',message:'m'}`: outcomes `[{ok:false, why:'e: m'}, {ok:true}]` and `mark` was called once with `applied:['i2']`.

## T-4 Style adoption
- Rules: RG-151-4. Files: `xtermCsp.ts`, `xtermCsp.test.ts` (new, fake `document` with `createElement`, `adoptedStyleSheets`, a `CSSStyleSheet` stub).
- Red tests:
  - `install_twice_patches_once`: after two `adoptStyles()` calls, creating one `style` element adds exactly 1 sheet.
  - `a_style_element_feeds_a_sheet`: setting `textContent = 'a{}'` calls `replaceSync('a{}')`; reading it gives `''`.
  - `remove_drops_the_sheet`: after `el.remove()`, `adoptedStyleSheets.length === 0`.
  - `restore_puts_the_original_back`: after `restoreStyles()`, `document.createElement === original` and the sheets are gone.
  - `dispose_without_remove_is_documented`: a style element never removed leaves its sheet (length 1): the test pins today's truth, with a comment pointing to ST-157, whose terminal change removes the element on dispose if xterm does not.

## T-5 Google connection resumes
- Rules: RG-151-5. Files: `environments.ts`, `environments.test.ts`, `screens/Environments.tsx`. Reuse: `toGoogle`.
- Red tests:
  - `a_running_connection_resumes_its_environment`: `resumeEnv({state:'running', environment:'employer'})` equals `'employer'`.
  - `done_failed_and_none_do_not_resume`: `resumeEnv({state:'done',environment:'employer'})`, `{state:'failed',...}` and `null` all give `null`.
  - `a_result_is_reported_once`: `shouldReport({state:'done', at:1796761335583}, 1796000000000)` is `true`; `shouldReport({state:'done', at:1796761335583}, 1796761335583)` is `false`; a `running` state is `false`.
  - `no_timestamp_is_reported_only_on_the_poll_path`: `shouldReport({state:'done'}, undefined, false)` is `false`, and `true` with `onPoll=true`.

Closing: the coder reads `card.ts`, `setup.ts`, `xtermCsp.ts`, `environments.ts` and the tests; touches no test.

Wrong case: make `pilotCall` return the body for an empty fingerprint; `a_card_without_fingerprint_sends_nothing` must fail.
