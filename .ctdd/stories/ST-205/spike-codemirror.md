# ST-205 spike: CodeMirror 6 for the law editor (C.4 T-0)

Measures only. No product code. Scratch project `crates/web/ui/.spike-cm/` (deleted after the run). Date: 2026-12-20. Machine: macOS, Node 26.15.0, headless Google Chrome (`--headless=new`, driven over the DevTools protocol, no dependency).

## Verdict

**Go, with one CSP decision.** CodeMirror 6 fits C-AR-5a:

- Size: 124.6 kB gzip (104.7 kB brotli) for the full lazy chunk, 133.1 kB gzip with the three-way merge view. Inside the 120-150 kB estimate. The main UI bundle today is 250.0 kB gzip, so the law route costs about +50 % when first opened, and nothing elsewhere.
- CSP: **the current policy blocks CodeMirror's styles** (it injects a `<style>` element). Without a fix the editor renders unstyled. No policy change is needed if the editor is mounted in a **shadow root** (zero violation, tested). `style-src 'unsafe-inline'` is not needed.
- One instance, read-only and editable switched by a `Compartment`: same view, same DOM nodes, same document, selection and scroll (tested).
- Accessibility: structure is correct (`role=textbox`, `aria-multiline`, `aria-label`), 5,000 lines render 36 DOM lines. The unrendered lines are not readable by a screen reader or by the browser's find-in-page: this is the open risk, and only the pilot can judge it with VoiceOver (checklist below).
- Licences: all 14 runtime packages (15 with merge) are MIT.

## Versions (exact, installed 2026-12-20, all latest at that date)

| Package | Version | Released |
|---|---|---|
| @codemirror/state | 6.7.6 | 2026-09-22 |
| @codemirror/view | 6.44.3 | 2026-12-10 |
| @codemirror/commands | 6.11.2 | 2026-11-25 |
| @codemirror/language | 6.13.1 | 2026-10-07 |
| @codemirror/lint | 6.9.8 | 2026-11-13 |
| @codemirror/search | 6.7.3 | 2026-11-25 |
| @codemirror/merge (optional) | 6.13.0 | 2026-11-25 |
| @lezer/highlight | 1.2.5 | 2026-09-28 |

Transitive (installed by the above): @codemirror/streamparser 6.0.0 (StreamLanguage lives there now), @lezer/common 1.5.7, @lezer/lr 1.4.14 (2026-12-14), style-mod 4.1.5, w3c-keyname 2.2.8 (2023-06-07), crelt 1.0.7, @marijn/find-cluster-break 1.0.4. Vite 8.4.1 (same as the UI) was the only build tool.

## Commands

```
cd crates/web/ui && mkdir .spike-cm && cd .spike-cm   # package.json: {"name":"spike","private":true,"type":"module"}
npm i --save-exact vite@8.4.1 @codemirror/state @codemirror/view @codemirror/commands \
  @codemirror/language @codemirror/lint @codemirror/search @lezer/highlight
npm i --save-exact @codemirror/merge
node build.mjs            # 7 cumulative variants, vite lib build, minify: true, define V=0..6, gzip -9, brotli default
node vite.page.mjs        # page build (dynamic import() of the editor chunk), full variant
node serve.mjs            # node static server sending the exact current CSP header
node cdp.mjs ./t-*.mjs    # headless Chrome over DevTools protocol, evaluates the test scripts
(cd crates/web/ui && npm ci && npx vite build --outDir .spike-cm/uidist)   # main UI bundle for scale
```

The `.law` mode is a `StreamLanguage` (about 20 lines): `%` comment lines, `\keyword` (the 45 keywords copied from `crates/ctdd/src/lex.rs` `KEYWORDS`), `"titles"`, rule ids (`INV-12`, capitalised word + `-digits`), numbers with unit or `%`, lowercase terms, unknown `\word` marked invalid. No Lezer grammar (`@lezer/lr` comes only as a dependency of `@codemirror/language`; no parser generator is needed). RC-L1 requires the keyword list to be compared with the compiler's: the spike copied it by script; T-2 of C.4 owns the equality test.

## 1. Bundle size (lazy chunk, tree-shaken, minified, Vite 8.4.1)

Cumulative variants. "Delta" is against the previous row (gzip).

| # | Adds | Raw B | gzip B | brotli B | Delta gzip |
|---|---|---|---|---|---|
| 0 | `EditorState` + `EditorView` + aria attributes (floor) | 308,048 | 85,882 | 73,342 | |
| 1 | line numbers + base theme | 318,056 | 88,445 | 75,320 | +2,563 |
| 2 | `.law` StreamLanguage + highlight style | 329,155 | 91,652 | 78,076 | +3,207 |
| 3 | history, `defaultKeymap`, `historyKeymap`, `drawSelection`, active line | 379,478 | 105,363 | 89,333 | +13,711 |
| 4 | read-only/editable Compartment (`readOnly` + `editable`) | 379,532 | 105,372 | 89,480 | +9 |
| 5 | `@codemirror/lint`: diagnostics on ranges, lint gutter, `lintKeymap` | 421,488 | 117,044 | 98,572 | +11,672 |
| 6 | `@codemirror/search` (panel, `searchKeymap`, match highlight) | 449,599 | 124,619 | 104,572 | +7,575 |
| 6+ | `@codemirror/merge` `MergeView` (three-way/conflict view, RC-L6) | 479,898 | 133,088 | 111,330 | +8,456 |

Reading: the view core is 86 kB gzip by itself, so the estimate holds only because the rest is small. Search (7.6 kB) is optional; go to definition and hover (RC-L3) are our own code over `law.status` facts, not a package, so they add only our lines. The Compartment switch is free. Without search and merge the chunk is 117.0 kB gzip.

For scale, the main UI today (`vite build`, same config): `assets/index.js` 901,029 B raw, 250,010 B gzip, 209,041 B brotli; `index.css` 47,022 B raw, 9,722 B gzip. The editor chunk loads only on the law route.

Excerpts (`highlightTree` in React spans, C-AR-5a) share the same `@lezer/highlight` and the same `.law` tag set; not measured separately (a few hundred bytes of our code).

## 2. CSP

Current header (`crates/cli/src/serve/expose.rs:83`): `default-src 'self'; img-src 'self' data:; frame-ancestors 'none'`. No `style-src`, so `default-src 'self'` applies: inline `<style>` elements and `style=""` attributes (via `setAttribute`) are refused; CSSOM (`el.style.x = ...`) and adopted stylesheets are allowed. `img-src data:` is already there (lint underlines are SVG data URIs, fine). No script, worker or connect need: CodeMirror uses no `eval`, no worker, no blob.

What CodeMirror does: `style-mod` 4.1.5 mounts its styles as one `<style>` element in `document.head` when the editor root is the document, and as an **adopted stylesheet** when the root is a shadow root (`if (!root.head && root.adoptedStyleSheets ...)`). It supports a nonce (`EditorView.cspNonce`), which would need a per-response nonce in the served HTML and `style-src 'nonce-...'`; the server serves static files, so that is a larger change.

Tested (headless Chrome, page served by node with the exact header above, real Vite build, dynamic import):

| Setup | Violations | Result |
|---|---|---|
| Editor mounted in the page, no change | `style-src-elem inline` (the `<style>`) | **Unstyled**: gutter 969 px wide, no colours |
| Same, with the existing `adoptStyles()` of `src/xtermCsp.ts` installed first | 1 `style-src-elem` (the empty `<style>` being inserted) | Styled (gutter 50.7 px, colours), but the console shows one violation; a global `document.createElement` patch shared with xterm |
| **Editor in a shadow root** (`new EditorView({parent, root: shadowRoot})`) | **0** | Styled, line numbers, highlighting, lint underline, lint gutter, lint tooltip on hover, search panel all work; `document.adoptedStyleSheets` untouched |

**Minimal change: none to the CSP header.** The law editor is mounted inside an open shadow root created by the React wrapper (about 5 extra lines). Consequences to design for: page CSS (Tailwind tokens, fonts) does not reach inside, so the colours and the font are set through `EditorView.theme` using CSS custom properties (custom properties do cross the shadow boundary); the font must be a family already loaded by the page (fonts are the pilot's amendment topic, not CodeMirror's: no new font file is needed, `font-family` is inherited or set by token).

Fallback if the shadow root causes trouble (for example a11y tooling): reuse `adoptStyles()` (works, one console violation) or add `style-src 'self' 'nonce-<per-response>'`. `style-src 'unsafe-inline'` is the option to refuse (weakens the policy for the whole app).

One more observation: with a range selection that spans lines (replaced by typing), Chrome's native editing tried to set a `style` attribute (`style-src-attr`, blocked). The document updated correctly and CodeMirror re-rendered from state; typing over a single position, scrolling, toggling modes, selection, tooltips and the search panel produced none. Harmless, but a `report-uri` (none today) would receive it. Cause attributed to the browser's contenteditable code (not reproduced in a plain contenteditable div, so not proven).

## 3. One instance, read-only and editable

Test (`t-one.mjs`, 5,000-line document, editor in shadow root): focus, selection 1200..1260, `scrollTop = 30000`, then toggle with `compartment.reconfigure([EditorState.readOnly.of(x), EditorView.editable.of(!x)])`, comparing before and after.

| Check | Read-only | After switch to editable |
|---|---|---|
| `view` identity, `contentDOM` node, `scrollDOM` node | same | same (`===`) |
| document text | same | same |
| selection | same | same |
| `scrollTop`, viewport range | 30000, 65070..68268 | 30000, 65070..68268 |
| `contenteditable` | `false` | `true` |
| user typing (`Input.insertText`) | ignored (doc unchanged) | applied |
| number of editors in the page | 1 | 1 |

Switching back to read-only keeps the edited text (the document is the instance's, no reload). The first two comparisons were taken before any typing; a third snapshot taken after the typing and Tab tests differs in document, selection and scroll, as it must (those edits). RC-L11 is met at the mechanism level; "the rule in focus is kept" is our code on top of the selection.

## 4. Accessibility on a long file

5,000 lines (201,944 characters) and 50,000 lines tested.

Checked programmatically:

- `.cm-content`: `role="textbox"`, `aria-multiline="true"`, `aria-readonly="true"` observed while read-only, `aria-label="Law source"` through `EditorView.contentAttributes`, `spellcheck="false"`.
- Virtualisation: 5,000 lines and 50,000 lines both render **36** `.cm-line` elements (visible plus margin), 1,413 of 201,944 characters in the DOM. A text from line 4,991 is not in the DOM at load.
- Consequence: a screen reader reading by line from the top reads only rendered lines as the caret moves (CodeMirror scrolls as the cursor moves, so arrow reading works); "read all" and browser find-in-page do not see unrendered text. CodeMirror's own search panel (`@codemirror/search`) covers the find need, and the lint list / go-to-definition are our own panel. This is the point to judge with VoiceOver.
- Keyboard: with `defaultKeymap` alone, Tab leaves the editor (no trap): verified focus moves to the next control. With `indentWithTab` added (only if editing needs indentation, `.law` does not require it), Tab inserts and traps; **Escape then Tab** releases the focus (verified). `Shift-Alt-m` (macOS, `Ctrl-m` elsewhere, `toggleTabFocusMode` in `defaultKeymap`) also releases it. Recommendation: no `indentWithTab`, so no trap at all.
- Focus visibility: CodeMirror's source sets `outline: 1px dotted #212121` on a focused editor and `outline: none` inside; the computed outline was not captured while focused (the editor was not focused at that step, the class `cm-focused` was absent), so this is source-read, not measured. We set a visible focus ring in the theme and the pilot checks it (item 8).
- Forced colors (`forced-colors: active` emulated): text and cursor take system colours (`rgb(255,255,255)` on transparent), lint underline is an SVG `background-image`, which survives in forced-colors mode in Chrome. The syntax colours are lost (expected), so the hallmark meaning must not rely on colour alone (gutter marks and text labels already planned in RC-L4).
- Reduced motion: CodeMirror ships no `prefers-reduced-motion` rule; the cursor blinks (`cm-blink`, 1.2 s). The emulated run did not isolate the blink (the animation is on the cursor layer, not measured); not verified. Set `cursorBlinkRate: 0` in `drawSelection` when `matchMedia('(prefers-reduced-motion: reduce)')`.

Initial render and memory (headless Chrome, localhost, cold import of the lazy chunk):

| Document | import() of the chunk | mount + first render | JS heap delta | scroll |
|---|---|---|---|---|
| 5,000 lines | 9 to 20 ms | 13 to 19 ms | +2.7 MB | 16.6 ms per frame (vsync-bound, no jank) |
| 50,000 lines | 21 ms | 21 ms | +7.4 MB | 16.4 ms per frame |

These are rough (one machine, localhost, no CPU throttling).

Pilot must check by hand (VoiceOver, macOS, Safari and Chrome; a 5,000-line `.law` fixture open in the law route):

1. Focus the editor with Tab. VoiceOver says a text area (editable) or a read-only text area; the label "Law source" (or the file name) is announced. Is the read-only state announced?
2. Read-only mode: VO+Right/Left through the first lines, then VO+A ("read all") from the top: does it read past the rendered viewport, or stop? Note where it stops.
3. Arrow Down through 100 lines, then Page Down several times: is each new line announced, and does the viewport follow?
4. Jump with Cmd+End / Cmd+Home: is the new line announced?
5. Editable mode: type a character, delete it, undo (Cmd+Z): are changes announced? Tab leaves the editor; if a Tab trap is ever added, Esc then Tab must release.
6. Diagnostics: is a diagnostic on a range reachable by keyboard (lint panel, next-diagnostic key `F8`) and is its message read? Is the lint gutter marker read?
7. Cmd+F in the browser during read-only: confirm it does not find text far below (known), and CodeMirror's search panel (Cmd+F inside the editor, if we bind it) does and is read by VO.
8. Increase text size and contrast in System Settings (Increase contrast, Reduce motion): is the cursor visible, is the focus ring visible, does the cursor stop blinking?
9. 390 px wide window: editing still works (RC-L11).

## Licences and supply chain

All MIT (`license` field of each `package.json`, checked with `npm ls --all --parseable`):

| Package | Licence |
|---|---|
| @codemirror/state, view, commands, language, lint, search, merge, streamparser | MIT |
| @lezer/common, highlight, lr | MIT |
| style-mod, w3c-keyname, crelt, @marijn/find-cluster-break | MIT |

Runtime tree for the set: **14 packages** without `@codemirror/merge` (6 `@codemirror/*` + streamparser, 3 `@lezer/*`, style-mod, w3c-keyname, crelt, find-cluster-break), 15 with it, no native module, no install script known (npm printed an install-scripts notice during `npm i`; its source was not isolated: run `npm install-scripts ls` at T-1). All maintained by one author (Marijn Haverbeke) plus the Lezer project, so the bus factor is one; release cadence is high (view released 2026-12-10, lr 2026-12-14, most packages within the last 2 months; w3c-keyname is stable since 2023).

## Risks

1. **VoiceOver on a long file** (unrendered lines), not testable by an agent: see checklist. Fallback: for read-only reading mode only, render the full text in a plain `<pre>` (3-5 k lines is fine) and use CodeMirror only for editing; this breaks "one instance" (RC-L11) so it is the last resort.
2. **CSP**: depends on the shadow root; theme and font tokens must be passed in through custom properties. If someone later mounts without a shadow root, the editor is silently unstyled (add a unit test that the wrapper passes `root`).
3. Bundle: 125 to 133 kB gzip lazy, doubling the first law route load; the floor (view core) is 86 kB and cannot be trimmed.
4. Bus factor and API churn: pin exact versions (as for xterm); six `@codemirror/*` packages must stay in the compatible range (duplicate `@codemirror/state` breaks extensions: keep one copy, `npm ls @codemirror/state` check).
5. `StreamLanguage` is regex-based and per-line state: enough for highlighting `.law` (the compiler stays the authority for names, RC-L3). No folding or structure.
6. The `style-src-attr` noise when typing over a multi-line selection (see CSP).

## Recommendation

Adopt CodeMirror 6 for the law editor (C-AR-5a) on these terms: exact pins as above, `@codemirror/search` and `@codemirror/merge` optional (add only when RC-L6 conflict view and in-editor find are built), no `indentWithTab`, lazy `import()` on the law route only, mounted in a shadow root so the CSP header does not change, theme via custom properties, `cursorBlinkRate` off under reduced motion, a visible focus ring set in the theme. Run the VoiceOver checklist before C.4 T-3; if reading unrendered lines fails it, switch the read-only reading mode to a plain preformatted block (risk 1). Draft amendment: `amendment-draft.md`.
