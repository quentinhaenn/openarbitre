# ST-203 — Specs (phase 2): C.1 Foundations and the G shell

Input: [`01_story.md`](01_story.md) (not changed here). Sources: `03-requirements.md` (RC-F1 to F7, RC-V1 to V5), `05-design-system.md`, `04-information-architecture.md`, `07-breakdown.md` C.1, `08-contracts.md`, scenarios S1 to S5, the prototype kit (`06-prototypes/kit.css`, `g-forge-folio.html`) and the UI as it stands (`crates/web/ui/src`). This file states **what must be true**; it decides no scope, navigation or contract change (see "Flags for the pilot").

## Amendments (before PR 2 tests)

- **D-13** R-60: the Tab sequence is asserted as an ordered subsequence (F-ARCH-9).
- **D-19 (a)** R-46, R-47: a shell-level `Agent` button in the status line opens the agent panel anchored to `main`; hook `[data-agent-panel]`.
- DOM contract: the hooks added for the PR 2 render rules are listed in the last bullet of "Conventions".

## Conventions

- **Test layers.** `[U]` pure `node --test` on a `.ts` module, no DOM. `[F]` `node --test` that reads files (CSS, sources, font folder), no browser. `[R]` render check: scripted headless Chrome over DevTools (C-AR-17, no npm dependency, Chrome found at `/Applications/Google Chrome.app`, or at `CHROME_BIN`/`CHROME` when set), asserting text and state in the DOM. Viewports: **desktop 1440x900**, **mobile 390x844**, device scale factor 1. The runner waits for `document.fonts.ready` and for no pending navigation before asserting.
- **Literal values.** Expected values are written out. Hex values are the P-5 values. Contrast ratios were computed with the WCAG 2.x formula (relative luminance with the 0.03928 / 12.92 and 2.4 constants, ratio `(L1 + 0.05) / (L2 + 0.05)`), by a script run for this phase (the function in `theme.test.ts` is the same). Ratios are rounded to two decimals; a test compares the unrounded value to the threshold, never the rounded one.
- **Rule ids** `R-nn` are unique; each rule carries its layer, its RC id and its scenario step in the trace table at the end. "Boundary" lines are part of the rule: each is a case the test must contain.
- **The runner and the app.** Render checks run against the built UI (`dist`) served by the runner itself with the headers of `crates/cli/src/serve` (CSP, `nosniff`, the `content_type()` table; DA O-5), without the engine: the store connection reads `down`, and the shell and the fixture must work in that state (R-60).
- **DOM contract for render checks** (the only hooks tests rely on; names are fixed here so the skeleton and the tests agree): landmarks by role and label (`nav[aria-label="Places"]`, `nav[aria-label="Depth"]`, `main`, `[role=status]`), plus `data-place`, `data-layer`, `data-register`, `data-hallmark`, `data-moment`, `data-still`, `data-frame` (the frame container), `data-sel` (on a list row, value = selection id), `data-scroll` (an element allowed to scroll sideways: code and diagrams), `data-gutter` (code gutters). Added with the PR 2 render rules (the hooks R-45 to R-64 rely on): `data-status-line` (the status line), `data-agent-panel`, `data-list` (the list column), `data-frame-header` (the sticky header), `data-frame-body` (the frame's vertical scroll container), `data-inspect` (the Inspect panel), `data-hl` (a highlighted source line), `data-context` (an unchanged context line), `nav[aria-label="Work"]` (the Work tab strip), `[aria-label="Fixture controls"]` (the labelled fixture panel), and on the `More` button `aria-expanded` and `aria-controls` naming its menu.

## A. Registers (AC-1, RC-F3)

`registers.ts`, pure. `registerOf(basis: unknown) -> { register, word, rune }`.

**R-01 [U] Table.** Exact, case-sensitive match on B's basis strings:

| basis | register | word | rune id |
|---|---|---|---|
| `observed` | `fact` | `observed` | `struck-block` |
| `executed` | `fact` | `ran` | `struck-block` |
| `declared` | `intent` | `declared` | `ansuz` |
| `confirmed` | `intent` | `confirmed` | `ansuz` |
| `inferred` | `reading` | `Anvil reads` | `kenaz` |
| `unknown` | `unknown` | `unknown` | `perthro` |

**R-02 [U] Fail-safe.** Any other input returns `{ register: 'unknown', word: 'unknown', rune: 'perthro' }`, never `fact`. Boundary cases, each its own assertion: `''`, `' observed'`, `'OBSERVED'`, `'Observed'`, `'resolved'` (a qualification of an excerpt, never a basis; IA: "never a fact mark"), `'observed '`, `null`, `undefined`, `0`, `{}`, and the keys `'constructor'`, `'toString'`, `'__proto__'`, `'hasOwnProperty'` (a plain-object lookup would return a function or the prototype: the lookup must be an own-key lookup).

**R-03 [U] Word and glyph always together.** For every row of R-01 and for every R-02 case, `word` is a non-empty string and `rune` is a non-empty string. The four registers have four distinct `rune` ids and four distinct `word`s ("fact", "intent", "reading", "unknown" are the register ids; the shown words are those of R-01).

**R-04 [U] Partition.** The six bases of R-01 cover all four registers (each register has at least one basis). The only input that yields `register: 'unknown'` as a table row is the string `unknown`; every other `unknown` result is the R-02 fallback. The test asserts the six rows and the fallback separately.

**R-05 [R] The statement component** (RC-F3). On the fixture at layer 1, each statement renders an element with `data-register="<register>"` containing the rune (an `svg` with `aria-hidden="true"`) **and** the word of R-01 as text. For the four fixture statements the test asserts the pairs `(intent, "declared")`, `(reading, "Anvil reads")`, `(unknown, "unknown")` and `(fact, "observed")` (the fact statement sits at layer 3, R-56). Register is never carried by colour or italics alone: with all `color`, `font-style` and `font-family` neutralised by injected CSS (`* { color: inherit !important; font-style: normal !important }`), the word and the rune are still present and the text of each statement is unchanged.

## B. Hallmarks (AC-2, RC-F3, RC-V2, RC-L4)

`hallmark.ts`, pure. `hallmarkOf(kind, result: unknown) -> { shape, word, rim, struck }`. `kind` is the engine letter: `L` law, `T` test, `I` invariant, `P` proof; it is echoed back (`kind`) and never changes the shape.

**R-06 [U] Table.** Exact, case-sensitive on `result`:

| result | shape | word | rim | struck |
|---|---|---|---|---|
| `pass` | `struck` | `pass` | `bronze` | true |
| `passed` | `struck` | `passed` | `bronze` | true |
| `fail` | `broken` | `fail` | `error` | false |
| `failed` | `broken` | `failed` | `error` | false |
| `violated` | `broken` | `violated` | `error` | false |
| `vacuous` | `unstruck` | `vacuous` | `ink` | false |
| `none` | `unstruck` | `none` | `ink` | false |
| `not_run` | `unstruck` | `not run` | `ink` | false |
| `missing` | `unstruck` | `missing` | `ink` | false |
| `unknown` | `unstruck` | `unknown` | `ink` | false |
| `stale` | `tarnished` | `stale` | `ink` | false |
| `drift` | `tarnished` | `drift` | `ink` | false |

`struck` is true for exactly `pass` and `passed`. (`missing` and `drift` come from RC-L4 and are not in AC-2's list; their rows are the spec's reading of "never look like success", flagged F-02.)

**R-07 [U] Nothing reads as success when it is not.** For every `result` that is not `pass` or `passed`: `shape !== 'struck'`, `struck === false`, and `word` (lower-cased) contains none of `pass`, `ok`, `success`, `verified`, `safe`, `holds`, `green`. The test iterates the closed list of R-06 and the R-08 inputs and crosses it with the four kinds `L T I P`.

**R-08 [U] Fail-safe.** Any other input returns `{ shape: 'unstruck', word: 'unknown', rim: 'ink', struck: false }`. Boundary cases: `''`, `'PASS'`, `'Pass'`, `' pass'`, `'pass '`, `'passes'`, `'not_pass'`, `'pass_with_warnings'`, `'ok'`, `'success'`, `'holds'`, `'true'`, `null`, `undefined`, `1`, `true`, `{}`, `'constructor'`, `'__proto__'`. A kind outside `L T I P` (`'X'`, `''`, `undefined`) does not throw and does not change `shape`.

**R-09 [U] Broken is only for failures.** `shape === 'broken'` exactly for `fail`, `failed`, `violated`; each has `rim: 'error'`. No other input yields `broken`.

**R-10 [R] The hallmark component.** On the fixture at layer 3 the four shapes are on screen, each as an element with `data-hallmark="struck|unstruck|broken|tarnished"` that contains the kind letter, a drawn rim (inline `svg`, no raster) and its word as text beside it: struck `L · pass`, unstruck `T · not run`, broken `I · fail`, tarnished `L · stale`. Shape differs by silhouette, not colour: with the colour neutralised as in R-05, the four `svg` markups are pairwise different (compared as serialised path data). A hallmark is never an interactive control (`button`, `a` and `tabindex` absent on it).

## C. Route and place (AC-3, RC-F2)

`route.ts`. The existing hash syntax is kept and extended. Canonical form:

`#/<page>[/<project>][?<params>]`, params in this order when present: `g`, `m`, `sel`, `l`, `at`. All values `encodeURIComponent`-encoded.

`Route = { page; project?; g?; m?; sel?; layer?: 1|2|3|4; at?: { start: number; end: number } }`.

**R-11 [U] Pages and places.** `PAGES` is, in this order: `cockpit, agenda, review, roadmap, knowledge, laws, inbox, projects, terminals, agents, settings, project, new-project, scenarios`. `PLACES = ['needs','work','laws','knowledge','more']` with the words `Needs you`, `Work`, `Laws`, `Knowledge`, `More`. `placeOf(page)`:

| page | place |
|---|---|
| `cockpit` | `needs` |
| `agents`, `review`, `roadmap` | `work` |
| `laws` | `laws` |
| `knowledge` | `knowledge` |
| `settings`, `inbox`, `scenarios`, `agenda`, `projects`, `terminals`, `project`, `new-project` | `more` |

(Q-2's mapping as recommended; the URL word of Needs you stays `cockpit`, F-05.) Every page of `PAGES` has exactly one place; a test fails if a page is added without one. The existing test that pins the page list is rewritten to this list (an old test is not an authority, `AGENTS.md`).

**R-12 [U] Round trip, identity.** For every route `r` in the product of `page` in {`cockpit`, `review`, `laws`, `knowledge`, `scenarios`} x `project` in {undefined, `p`, `a b`, `x/y`, `é&=?#`} x `layer` in {undefined, 1, 2, 3, 4} x `sel` in {undefined, `fx-d1`, `a b`, `x/y`, `é&=?#`, a 200-character string} (restricted to routes where `layer` is defined only with `sel`, R-14): `parseRoute(hashOf(r))` deep-equals `r`. Pages outside the project menu drop `project` (existing rule; `settings`, `inbox`, `scenarios`, `laws` do not carry one, and the round-trip product uses the dropped form for them).

**R-13 [U] Literals.** `hashOf({page:'scenarios', sel:'fx-d1', layer:3})` is `#/scenarios?sel=fx-d1&l=3`; `hashOf({page:'review', project:'p', sel:'a b', layer:1})` is `#/review/p?sel=a%20b&l=1`; `hashOf({page:'laws', sel:'REF-01', layer:4, at:{start:14,end:19}})` is `#/laws?sel=REF-01&l=4&at=14-19`; `parseRoute('#/cockpit/p?g=g1&m=m2&sel=s&l=2')` is `{page:'cockpit', project:'p', g:'g1', m:'m2', sel:'s', layer:2, at:undefined}`.

**R-14 [U] Layer rules.** `l` is read only when `sel` is present; `layer` without `sel` is dropped by `hashOf` and ignored by `parseRoute`. When `sel` is present and `l` is absent, `layer` is `undefined` (the frame then uses its layer memory, R-19, else 1). Fallback to layer 1 for an unknown layer: `l=0`, `l=5`, `l=-1`, `l=9`, `l=1.5`, `l=abc`, `l=`, `l=2x`, `l=%32` (decodes to `2`, valid: layer 2), `l=02` (invalid: layer 1), `l=1&l=3` (first wins: 1) give `1`, except the valid ones noted. Never `NaN`, never `undefined` when `l` is present.

**R-15 [U] Selection and range.** `sel=` (empty) parses as `sel: undefined`. `at` parses only as `<int>=1>-<int>=start>`: `at=14-19` gives `{start:14,end:19}`; `at=14`, `at=19-14`, `at=0-3`, `at=a-b`, `at=14-` give `undefined`. `at` is read only when `l` is 4.

**R-16 [U] Old hashes.** Every key of the existing `LEGACY` map still resolves (`#/overview`, `#/needs`, `#/today`, `#/prs`, `#/progress`, `#/sessions` give `cockpit, cockpit, agenda, review, roadmap, agents`), keeping project and `g`, as today (`#/needs/p?g=g1` gives `{page:'cockpit', project:'p', g:'g1'}`). `#/cockpit`, `#/review`, `#/agenda`, `#/roadmap`, `#/knowledge`, `#/inbox`, `#/projects`, `#/terminals`, `#/agents`, `#/settings`, `#/project/p`, `#/new-project` parse to the same page as before. An empty or unknown hash opens `cockpit`. An old hash never yields `sel` or `layer`.

**R-17 [U] History entries.** `go(route)` sets `location.hash`, so one layer change is one history entry (browser behaviour; the unit test is on `hashOf` being a pure function of the route). The scroll of the entry being left is stored in the **history state** of that entry (R-29), never in the URL.

## D. Frame logic (AC-6, AC-7, RC-F2, RC-F4 to F7)

`frame.ts`, pure.

**R-18 [U] Layers.** `LAYERS` is `[{n:1,id:'gist',label:'Gist'},{n:2,id:'behaviour',label:'Behaviour'},{n:3,id:'grounds',label:'Grounds'},{n:4,id:'source',label:'Source'}]`, in that order. `layerOf(x)` returns `x` for the integers 1 to 4 and `1` for everything else (`0`, `5`, `1.5`, `'2'` as string, `NaN`, `null`, `undefined`). `route.ts` uses `layerOf`, no second copy of the rule (DRY).

**R-19 [U] Layer memory.** `rememberLayer(mem, id, layer) -> mem'` (pure: `mem` is not mutated) and `openLayer(mem, id, routeLayer) -> 1|2|3|4`: `routeLayer` when defined, else the remembered layer of `id`, else `1`. Cases: empty memory gives 1; remembered 3 for `fx-d1` and `routeLayer` undefined gives 3; `routeLayer` 2 wins over remembered 3; a layer remembered for `fx-d1` does not apply to `fx-d2`; `rememberLayer(mem, id, 9)` stores `1` (through `layerOf`); `id` of `''` or `undefined` stores nothing.

**R-20 [U] Show in source.** `showInSource(cur: {layer, scroll}, range: {start,end}) -> { layer: 4, at: range, back: { layer, scroll } } | undefined`. For `cur = {layer:1, scroll:300}` and `range = {start:14,end:19}` it returns `{layer:4, at:{start:14,end:19}, back:{layer:1, scroll:300}}`. From layer 3 with scroll 0, `back` is `{layer:3, scroll:0}`. Invalid range (`start < 1`, `end < start`, non-integer, missing) returns `undefined` and the control is not offered (R-58). Boundary: `start === end` is valid (one line).

**R-21 [U] Return.** `backFromSource(state) -> { layer, scroll }` equals `state.back`. Calling `showInSource` while `cur.layer === 4` returns the state with its existing `back` unchanged (a second hop from source never overwrites the way back with layer 4).

**R-22 [U] Age words.** `motion.ts` (PR 1) reuses `ageWords` from `orchestrator.ts` (no copy) and adds `age(secs) = ageWords(secs) ?? 'just now'`; `frame.ts` only re-exports it (`frame.test.ts` asserts the identity `frame.age === motion.age`, no second copy of the cases). The literals below are tested in `motion.test.ts`, PR 1. Literals: `age(0)` and `age(119)` are `just now`; `age(120)` `2 min ago`; `age(3599)` `59 min ago`; `age(3600)` `1 h ago`; `age(86399)` `23 h ago`; `age(86400)` `1 d ago`; `age(-5)` `just now` (a clock in the future never shows a negative age).

**R-23 [U] Output info (RC-F6).** `outputInfo({ rev, ageSecs, currentRev?, superseded? }) -> { revision, age, stale, words, action? }`:

| input | result |
|---|---|
| `{rev:'f52a19c', ageSecs:120, currentRev:'f52a19c'}` | `revision:'f52a19c'`, `age:'2 min ago'`, `stale:false`, `words:'rev f52a19c · 2 min ago'`, no `action` |
| `{rev:'f52a19c', ageSecs:7200, currentRev:'9e41b02'}` | `stale:true`, `words:'stale · rev f52a19c · 2 h ago · current is 9e41b02'`, `action:{id:'refresh', label:'Refresh'}` |
| `{rev:'f52a19c', ageSecs:60, superseded:true}` | `stale:true`, `words:'superseded · rev f52a19c · just now'`, `action:{id:'refresh', label:'Refresh'}` |
| `{rev:'', ageSecs:60}` or `rev` undefined | `revision:'unknown'`, `words` contains `revision unknown`, `stale:false`, no `action` |
| `{rev:'f52a19c', ageSecs:60}` (no `currentRev`) | `stale:false` (staleness is only claimed when the engine says so) |

Every result has non-empty `revision` and `age`. A stale or superseded result always has the word `stale` or `superseded` first in `words`, and always has the refresh `action`; a fresh result has neither. Revisions compare as exact strings (`f52a19c` is not `f52a19`).

**R-24 [U] Provenance (RC-F7).** `provenanceOf({ raised?, result? }) -> { raisedBy?: string, resultFrom?: string }`: two separate fields, never one merged string.

| input | `raisedBy` | `resultFrom` |
|---|---|---|
| `raised:{by:'B report', rev:'r3'}` | `Raised by B report · r3` | (absent) |
| `raised:{by:'A condition', id:'blocked_by_pilot'}` | `Raised by A condition · blocked_by_pilot` | (absent) |
| `raised:{by:'CI', rev:'run 481'}` | `Raised by CI · run 481` | (absent) |
| `result:{kind:'verdict', rev:'r2', head:'9f8e7d6'}` | (absent) | `Result from verdict · r2 on head 9f8e7d6` |
| `result:{kind:'merge_verdict', head:'9f8e7d6'}` | (absent) | `Result from merge verdict · head 9f8e7d6` |
| both | both lines, in that order | |
| neither | both absent (nothing is drawn, no "none") | |

Invariants: `raisedBy` always starts with `Raised by `, `resultFrom` with `Result from `; the two strings never share a revision unless the input gives it to both; a raised revision never appears in `resultFrom` and the reverse.

## E. Tokens, treatments and contrast (AC-8, RC-V1, C-AR-1, 2, 12, 18)

### E.1 Treatments as themes

**R-25 [U] Theme ids.** `THEMES` ids, in order: `g3` ("Lamp-lit desk", default), `g1` ("Night forge"), `g2` ("Day ledger"), `light`, `tokyo`, `dracula`, `solarized`. `pref(undefined, 'theme')` is `g3`; `applyPrefs` with nothing stored sets `data-theme=g3`; a stored `forge`, `parchment` or `neon` is not valid and gives `g3` (no migration: nothing to save yet, memory "rien à sauver"). `setPref('theme','g1')` sets `data-theme=g1` and persists it; an unknown id changes nothing (existing tests, ids updated).

**R-26 [F] Token layer.** In `index.css`, each of `html[data-theme=g1]`, `html[data-theme=g2]`, `html[data-theme=g3]`, `light`, `tokyo`, `dracula`, `solarized` defines every role of this list as a value: `bg, surface, sidebar, hover, border, card-edge, text, text-secondary, action, action-hover, on-action, focus-ring, nav-active-bg, attention, error, success, on-status, rule, rule-engraved, hallmark, diff-old, diff-new, bronze, bronze-ink, gold, inlay, stone, stone-deep, lintel, term-ground` (`stone-deep` is the second stone). `verdigris` is defined in g1, g2, g3 only. Hex values:

| role | g1 (dark) | g2 (light) | g3 chrome (= g1 values + iron) | g3 leaf |
|---|---|---|---|---|
| `bg` | `#0D1B2A` | `#FAF8F4` | `#0D1B2A` | `#ECE5D9` |
| `surface` | `#15263A` | `#FFFFFF` | `#15263A` | `#F4EFE6` (inset) |
| `border` / `rule` | `#2A3D55` | `#E2DBD2` | `#2A3D55` | `#D5CDC0` |
| `text` | `#F4F1EA` | `#1A222A` | `#F4F1EA` | `#1A222A` |
| `text-secondary` | `#BAC5D2` | `#524C45` | `#BAC5D2` | `#524C45` |
| `action` | `#97BBE3` | `#24476C` | `#97BBE3` | `#24476C` |
| `attention` | `#F0CC85` | `#8F5A06` | `#F0CC85` | `#8F5A06` |
| `error` | `#F2ABAE` | `#A8121B` | `#F2ABAE` | `#A8121B` |
| `success` | `#B8DBA6` | `#2C6410` | `#B8DBA6` | `#2C6410` |
| `hallmark` / `card-edge` | `#D4AF6A` | `#8C6D3F` | `#D4AF6A` | `#8C6D3F` |
| `bronze-ink` | `#D4AF6A` | `#6D4F20` | `#D4AF6A` | `#524C45` |
| `stone` / `stone-deep` | `#102032` / `#0A1622` | `#ECE5D9` / `#DDD3C3` | `#102032` / `#0A1622` | `#ECE5D9` / `#DDD3C3` |
| `verdigris` (material only) | `#4A7068` | `#4A7068` | `#4A7068` | `#4A7068` |
| `term-ground` | `#08121D` | `#08121D` | `#08121D` | n/a |
| plate bronzes (`lintel` source) | `#5B4426`, `#3A2B17`, `#2C2112` | same | same | n/a |

The other values of the frozen palette (`on-action`, `on-status`, `nav-active-bg`, `focus-ring`, `hover`, `sidebar`, `disabled-*`, shadows) are those of `palette.css` for the dark and light variants (g1 = forge values, g2 = parchment values); g3 chrome takes g1's, and the leaf takes g2's, as in the prototype. `diff-old` and `diff-new` are `error` and `success` at 14 % (g1, g3 chrome) and 8 % (g2, g3 leaf) over `surface`. The leaf is the selector `html[data-theme=g3] .leaf`; the leaf's rule colour is `#D5CDC0`, its inset `#F4EFE6`, its ground `#ECE5D9`. Where the plan records a different selector literal, the test and the CSS use that one.

**R-27 [F] Drift.** Each value that `docs/brand/palette.css` defines for `forge` (resp. `parchment`) equals the value `index.css` defines for `g1` (resp. `g2`) under the same name, after the palette amendment; the amendment adds exactly these keys and no other: in the shared block the P-5 values of R-26 (`verdigris`, `plate-1..3`, `term-ground`, `leaf-ground`, `leaf-inset`, `leaf-rule`); in each of `forge` and `parchment` the kit-sourced roles `bronze`, `gold`, `inlay`, `rule-engraved`, `lintel` (D-2, F-ARCH-2). The test pins that key list literally, so a key outside it fails. Until the amendment (T-9) this rule is the only expected red of PR 1. `palette.md` carries C-AR-1's rule: "full edge" for frames (the open object, dialogs, the editor), hairlines for lists, bands and side panels.

**R-28 [R] Treatments on screen.** Two variants. **PR 1 (body):** for `data-theme` in `g1`, `g2`, `g3` on `#/settings` at 1440 (a page that needs no engine): computed `background-color` of `body` is `rgb(10, 22, 34)` (`#0A1622`) in g1 and g3 and `rgb(236, 229, 217)` (`#ECE5D9`) in g2; nothing about `.leaf` is asserted in PR 1 (the contrast tests R-29..R-34 already pin the leaf role values from `index.css`). **PR 2 (leaf):** for the three treatments on `#/scenarios?sel=fx-d1&l=1` at 1440: computed `background-color` of `body` is `rgb(10, 22, 34)` (`#0A1622`) in g1 and g3, `rgb(236, 229, 217)` (`#ECE5D9`) in g2 (the stone band); the frame's leaf (`.leaf`) computed background is `rgb(236, 229, 217)` in g3 and `rgb(21, 38, 58)` (`#15263A`) in g1 and `rgb(255, 255, 255)` in g2; in g3 the leaf's text colour is `rgb(26, 34, 42)` and its measured width is at most 860 px; the inset (`code`, fields) in g3 is `rgb(244, 239, 230)`. Boundary: at 1440 the g3 leaf is not wider than 860 px, at 390 it is the viewport width minus the page padding (no 860 px minimum).

### E.2 Contrast, computed

Thresholds: **4.5:1** for text, **3:1** for hallmark rims and focus indicators (WCAG 1.4.3, 1.4.11, 2.4.13 reasoning). The focus indicator is the existing `:focus-visible { outline: 2px solid var(--action); outline-offset: 2px }` (R-46); the `--focus-ring` token (a soft halo colour) is not the indicator and is not tested as one (F-07). Hairline rules, the leaf rule `#D5CDC0` (1.26:1 on the leaf) and the inset (1.09:1 on the leaf) are decorative and carry no information, so they have no threshold; a test asserts the list of decorative roles by name, so a role cannot slip out of the test by being called decorative.

**R-29 [U] Text pairs, 4.5:1.** The test (`theme.test.ts`, extended: same `lum`/`ratio`, same `vars()` helper reading `index.css`) asserts every pair below, for the treatment named, and that each named role is defined. Computed ratios:

G1 and G3 chrome (same values; `iron` = `#0A1622`, `stone` = `#102032`):

| text | on bg `#0D1B2A` | on surface `#15263A` | on iron `#0A1622` | on stone `#102032` |
|---|---|---|---|---|
| `text` `#F4F1EA` | 15.42 | 13.59 | 16.18 | 14.60 |
| `text-secondary` `#BAC5D2` | 9.94 | 8.76 | 10.43 | 9.42 |
| `action` `#97BBE3` | 8.72 | 7.69 | 9.15 | 8.26 |
| `attention` `#F0CC85` | 11.33 | 9.98 | 11.89 | not tested |
| `error` `#F2ABAE` | 9.29 | 8.18 | 9.74 | not tested |
| `success` `#B8DBA6` | 11.37 | 10.01 | 11.92 | not tested |
| `bronze-ink` `#D4AF6A` | 8.40 | 7.40 | 8.81 | 7.95 |

Also: `text` on `hover` `#22344A` 11.23, `text-secondary` on `hover` 7.24, `text` on `sidebar` `#0D1B2A` 15.42, `text` on `nav-active-bg` `#7A5E2E` 5.37, `on-action` `#0D1B2A` on `action` 8.72, `on-status` `#0D1B2A` on `attention` 11.33, on `error` 9.29, on `success` 11.37.

G2 (`iron` = stone band `#ECE5D9`):

| text | on bg `#FAF8F4` | on surface `#FFFFFF` | on stone band `#ECE5D9` |
|---|---|---|---|
| `text` `#1A222A` | 15.16 | 16.08 | 12.84 |
| `text-secondary` `#524C45` | 7.99 | 8.47 | 6.77 |
| `action` `#24476C` | 9.03 | 9.58 | 7.65 |
| `attention` `#8F5A06` | 5.45 | 5.78 | **4.62** |
| `error` `#A8121B` | 7.15 | 7.59 | 6.06 |
| `success` `#2C6410` | 6.74 | 7.15 | 5.71 |
| `bronze-ink` `#6D4F20` | 7.10 | 7.53 | 6.01 |

Also: `text` on `hover`/`sidebar` `#F2ECE3` 13.69, `text-secondary` on it 7.22, `text` on `nav-active-bg` `#DCE9F9` 13.07, `on-action` `#FAF7F0` on `action` 8.95, `on-status` `#FFFFFF` on `attention` 5.78, `error` 7.59, `success` 7.15.

G3 leaf (ground `#ECE5D9`, inset `#F4EFE6`, hover `#F2ECE3`):

| text | on leaf `#ECE5D9` | on inset `#F4EFE6` |
|---|---|---|
| `text` `#1A222A` | 12.84 | 14.04 |
| `text-secondary` `#524C45` | 6.77 | 7.40 |
| `action` `#24476C` | 7.65 | 8.36 |
| `attention` `#8F5A06` | **4.62** | 5.05 |
| `error` `#A8121B` | 6.06 | 6.63 |
| `success` `#2C6410` | 5.71 | 6.24 |
| `bronze-ink` `#524C45` (leaf maps it to `text-secondary`) | 6.77 | 7.40 |

Also: `text` on leaf `hover` `#F2ECE3` 13.69, `text-secondary` on it 7.22, `text` on `nav-active-bg` `#DCE9F9` 13.07, `on-action`/`action` 8.95, `on-status` on the three statuses 5.78, 7.59, 7.15.

Two pairs have thin margins (4.62 against 4.5): `attention` on the stone band (g2) and on the leaf (g3). A change to either value fails the test; that is intended.

**R-30 [U] Rim pairs, 3:1.**

| role | g1 / g3 chrome: bg, surface, iron, stone | g2: bg, surface, stone band | g3 leaf: leaf, inset |
|---|---|---|---|
| `hallmark` (`#D4AF6A` / `#8C6D3F`) | 8.40, 7.40, 8.81, 7.95 | 4.53, 4.80, 3.84 | 3.84, 4.19 |
| `action` as focus indicator | 8.72, 7.69, 9.15, 8.26 | 9.03, 9.58, 7.65 | 7.65, 8.36 |

**R-31 [U] Diff tints.** Text on a removed or added line keeps 4.5:1 (`text` and `text-secondary`, the latter as `--context-ink`): g1 old 10.21 / 6.59, new 9.69 / 6.25; g2 old 13.95 / 7.35, new 14.26 / 7.51; g3 leaf (on inset) old 12.23 / 6.45, new 12.51 / 6.59, (on leaf) old 11.23 / 5.92, new 11.49 / 6.05. The tint is the role colour at the stated alpha over the surface; the test composites it. The sign `−` or `+` carries the meaning, not the tint (R-56).

**R-32 [U] Terminal and plates.** On `term-ground` `#08121D`: terminal text `#D8DEE6` 13.92, output `#98A3AF` 7.35, error `#F2ABAE` 10.06, need `#F0CC85` 12.27, good `#B8DBA6` 12.31, agent `#8FB9AF` 8.73. A plate (`lintel`) carries text at 4.5:1 for whichever pair the plan picks from: `#F4F1EA` on `#5B4426` 8.10, `#F4F1EA` on `#3A2B17` 12.11, `#D4AF6A` on `#3A2B17` 6.59, `#D4AF6A` on `#2C2112` 7.60, `#F4F1EA` on `#2C2112` 13.96. The test reads the pair the CSS actually uses.

**R-33 [U] Verdigris is never text.** No pair in the test uses `verdigris`; a file guard (R-62) asserts no rule sets `color:` to a `--verdigris*` variable. For the record, verdigris `#4A7068` is 3.15:1 on `#0D1B2A` (material: fine as an edge, below 4.5 as text), 4.40:1 on the leaf. (The prototype kit sets `.l-clause` in `--verdigris-ink`, which would be text; F-03.)

**R-34 [U] Generic themes (C-AR-2).** `light`, `tokyo`, `dracula`, `solarized` keep their existing 4.5:1 pairs, now through the same extended test, and map the new roles. `hallmark` must be at least 3:1 against `bg` and `surface`. Their `card-edge` fails that (1.27 light, 1.16 tokyo, 1.21 dracula, 1.35 solarized, on `surface`), so `hallmark` is **not** mapped from `card-edge` there; mapped from `text-secondary` it passes (light 7.41 on bg and 7.73 on surface; tokyo 9.93 and 9.04; dracula 9.42 and 8.50; solarized 7.43 and 8.43). The test asserts the 3:1 result, not the mapping. `diff-old`/`diff-new` for them follow R-31's rule (4.5:1 for `text` over the composited tint), tested without literal ratios here (computed by the test).

**R-35 [U] Order of work.** The contrast test (R-29 to R-34) is committed red against the unchanged `index.css` before the `palette.css` amendment and the new tokens (story AC-8: the amendment lands only when green). The red state is visible as "role undefined" failures, not as thrown errors.

## F. Fonts and type (AC-14, C-AR-4)

**R-36 [F] Font files.** `crates/web/ui/public/fonts/` holds exactly these files, byte sizes literal: `cinzel-latin-500-normal.woff2` 15040, `alegreya-latin-400-normal.woff2` 22884, `alegreya-latin-400-italic.woff2` 23156, `alegreya-latin-500-normal.woff2` 24200, `alegreya-sans-latin-400-normal.woff2` 23708, `alegreya-sans-latin-400-italic.woff2` 24380, `alegreya-sans-latin-500-normal.woff2` 23928, `alegreya-sans-sc-latin-500-normal.woff2` 23372, `jetbrains-mono-latin-400-normal.woff2` 21168, `jetbrains-mono-latin-400-italic.woff2` 22228, plus `OFL.txt` (7510). Ten woff2: 224,064 bytes; with `OFL.txt` 231,574 bytes (the framing's "232 KB"). The test reads the folder: file set equal, each starts with the woff2 magic `wOF2`, `OFL.txt` non-empty and containing `SIL OPEN FONT LICENSE`.

**R-37 [F] `@font-face`.** `index.css` declares 10 `@font-face` blocks, one per file, each with `font-display: swap`, a `src` that resolves to a file of R-36 (the test resolves the URL against `public/`), and the family/weight/style of the file name: `Cinzel` 500; `Alegreya` 400, 400 italic, 500; `Alegreya Sans` 400, 400 italic, 500; `Alegreya Sans SC` 500; `JetBrains Mono` 400, 400 italic. No `@import` of a remote font, no `url(http`. No weight of 600 or 700 is declared and no rule sets `font-weight` above 500 (palette rule: text is not bold; extends the existing `font-bold` guard to CSS).

**R-38 [F] Roles and scale.** Font roles are CSS variables: `--font-display` (Cinzel first), `--font-read` (Alegreya), `--font-ui` (Alegreya Sans), `--font-code` (JetBrains Mono), each with a generic fallback. Classes `.t-hero 30px`, `.t-title 21px`, `.t-lead 17px`, body `15px`, `.t-meta 13.5px`, `.t-fine 13px`. Every `font-size` declared in `index.css` is at least 13 px, except rules whose selector contains `gutter` (12 px). (`.t-fine` is 13, not the 12.5 of `05-design-system.md`: the floor wins, F-06.) Cinzel is used only at 11.5 px or more in capitals (`.runhead`; the 13 px floor applies there too, so the head is 13 px: F-06). The existing `FONTS` picker and `data-font` rules are handled per F-01 (the spec below assumes the recommended removal; tests for `FONTS` are deleted with it).

**R-39 [R] Type on screen.** **PR 1, fonts really loaded and served as the product serves them (DA O-5):** on `#/settings`, each of the ten `FontFace` entries of `document.fonts` reaches `status === 'loaded'` after `load()` (`document.fonts.ready` and `check()` are not evidence: they pass when a face is blocked), and no `securitypolicyviolation` event fires. **PR 2:** on the shell and the fixture frame at 1440 and 390, over every element that directly contains a non-empty text node: computed `font-size` is at least 13 px, except inside `[data-gutter]` where it is at least 12 px. Computed `font-family` of the frame title (`.t-title`) starts with `Alegreya`, of a running head (`.runhead`) with `Cinzel`, of a code excerpt (`pre, code`) with `JetBrains Mono`, of a list row label with `Alegreya Sans`. Fonts are really loaded: `document.fonts.check('500 13px Cinzel')`, `'400 15px Alegreya'`, `'400 15px "Alegreya Sans"'`, `'400 13px "JetBrains Mono"'` are all true after `document.fonts.ready`. The scope is the shell and the new components; old screens keep their sizes until C.2 to C.6 (F-08).

## G. Glyphs

**R-40 [U/F] Glyph set.** The glyph module exports the runes below as inline SVG on a 16 px grid (`viewBox` height 16; states and registers 12 wide x 16 high), 1.5 px stroke (`stroke-width="1.5"`), `fill="none"` or `currentColor` only (no hex: R-62), `aria-hidden="true"`, and a `<title>`-less markup (the word is beside it, never inside). Ids: registers `struck-block`, `ansuz`, `kenaz`, `perthro`; states `naudiz` (needs you), `thurisaz` (blocked), `ehwaz` (waiting on another), `raido` (running), `isa` (idle, skipped, suspended), `open-frame` (draft), `ingwaz` (open), `hourglass` (queued, pending), `uruz` (merged), `capped-stave` (closed), `dagaz` (pass, holds), `cross` (fail, conflict), `bent-stave` (stale), `mannaz` (a human); hallmark rims `struck`, `unstruck`, `broken`, `tarnished`; place constellations `needs`, `work`, `laws`, `knowledge`, `more`. Excluded runes (Othala, Algiz, Sowilo, Tiwaz, Hagal) do not appear: no glyph id of those names. Each glyph's serialised path data is unique (no two ids share one markup), so no two states share a silhouette. A state rune is only ever rendered next to its word: the render check (R-05, R-10, R-44, R-45) asserts each rune has a text sibling in the same row. Lucide stays for generic UI (chevrons, close, search).

## H. Motion (AC-9, RC-V2)

**R-41 [U] Catalogue.** A pure table `MOMENTS` (location: the plan's choice; the story lists no module for it, F-09) of exactly seven entries, with the motion, its length and the still equivalent as a function of the event data:

| id | event | motion (class) | max ms | still equivalent (literal, built from data) |
|---|---|---|---|---|
| `revision` | new revision of a decision or rule | quench: tag glows `--hallmark` then cools to ink | 600 | `new · 2 min ago` (`new · ` + `age`) |
| `strike` | verification finished, pass | hallmark scales 1.15 to 1 | 400 | `verified 12:04 at f52a…` (time `HH:MM` 24 h, first four characters of the revision, ellipsis) |
| `broken` | verification finished, fail | none | 0 | `failed 12:04 at f52a…`, broken hallmark visible at once |
| `unblocked` | dependency unblocked | the joining line draws once | 400 | `unblocked by AT-11 (12:03)` |
| `new-ask` | new ask in Yours | row slides in 150 ms, 1 px bronze underline fades | 400 | the word `new` while `ageSecs < 600`, absent from 600 |
| `agent-active` | agent active | none, ever | 0 | working rune + `working · last event 3 min ago`, text refreshed once a minute |
| `phase` | phase transition | crossfade of the phase name | 400 | `Phase: code · since 11:40` |

Boundaries: `strike` still with a revision shorter than four characters shows the revision in full without ellipsis; `new-ask` still at `ageSecs` 599 is `new`, at 600 absent; `revision` still at `ageSecs` 0 is `new · just now`. Every entry has a non-empty still equivalent when it has data; a moment with missing data produces no still and no motion rather than a placeholder. (Design-system text says "under 400 ms" for all and gives quench 600 ms; the table keeps the tabled 600 ms for quench and caps the others, F-10.)

**R-42 [F] Nothing loops.** In `src/**` (CSS and TSX, tests excluded): no `infinite`, no `animation-iteration-count` other than `1`, no Tailwind `animate-spin`, `animate-pulse`, `animate-ping`, `animate-bounce`; every `animation` and `transition` duration literal is at most 600 ms. The existing `Loading` skeleton (`animate-pulse` in `ui.tsx`) is replaced by a static skeleton with the text `Loading…` (the phased wording of `loading.ts` where it exists). The two guards stay: the `@media (prefers-reduced-motion: reduce)` block and `html.no-anim`, both setting `animation: none` and `transition: none`.

**R-43 [R] Motion on, then off.** The fixture page has a labelled panel `Fixture controls` with seven buttons `Simulate: <moment id>` (R-56). With no emulation, after clicking each: `strike`, `revision`, `unblocked`, `new-ask`, `phase` produce at least one running animation on a `[data-moment=<id>]` element (`getAnimations().length >= 1` within `ANIM_START_MS`, polled, not a fixed sleep) and zero after 700 ms (nothing loops; `getComputedStyle().animationIterationCount` is `1` or `0` everywhere); `broken` and `agent-active` produce zero animations at both instants. Compiled CSS: scanning every `CSSStyleRule` in `document.styleSheets`, none has `animation-iteration-count: infinite`.

**R-44 [R] Motion off.** Under `Emulation.setEmulatedMedia` `prefers-reduced-motion: reduce`, and separately with `document.documentElement.classList.add('no-anim')`: after each of the seven clicks, `document.getAnimations().length === 0` and every `[data-moment]` element has computed `animation-name: none` and `transition-duration: 0s`. In all four modes (motion on, reduced, `no-anim`, both) the still equivalent of each clicked moment is on screen: an element `[data-still=<id>]` whose text is the literal of R-41 for the fixture data (`revision`: `new · 2 min ago`; `strike`: `verified 12:04 at f52a…`; `broken`: `failed 12:04 at f52a…`; `unblocked`: `unblocked by AT-11 (12:03)`; `new-ask`: `new`; `agent-active`: `working · last event 3 min ago`; `phase`: `Phase: code · since 11:40`). The information never exists only in motion.

## I. Shell (AC-13, AC-11, RC-V4, C-AR-6)

**R-45 [R] Places at 1440.** `nav[aria-label="Places"]` exists once and contains, in order, links with text `Needs you`, `Work`, `Laws`, `Knowledge` and a button `More`; each has its place rune beside the word (R-40); the entry of the current place has `aria-current="page"` and nothing else in the nav has. Clicking `Needs you` gives hash `#/cockpit`; `Work` gives `#/review` (the entry tab of Work, F-05); `Laws` gives `#/laws`; `Knowledge` gives `#/knowledge`. `More` opens a menu with exactly: `Settings`, `Inbox`, `Scenarios`, `Agenda`, `Projects`, `Terminals`, each a link to its page (`#/settings`, `#/inbox`, `#/scenarios`, `#/agenda`, `#/projects`, and `Terminals` opens the dock as today). Esc closes the menu and returns focus to `More`.

**R-46 [R] Layout at 1440.** On `#/scenarios` the shell has, left to right: the places rail, the list column, the frame (leaf), and the Inspect panel when a frame is open; below, the status line (`[role=status]` is separate, R-52). The status line (`[data-status-line]`) shows four things only (F-11, D-19; the usage since ST-230): `Local service: answering` or `Local service: not answering` (from `s.conn`), `Fixture data` when the open frame is the fixture, the usage windows or `Usage unavailable`, and the button `Agent` (R-47). No bell-and-count: counts belong to C.2.

**R-47 [R] No floating bubble, panel anchored.** (Amended by pilot decision D-19 (a), before T-11.) No element matches `[aria-label="Agent chat"]` and, at 1440 with no dialog or side panel open, no `position: fixed` element sits in the bottom-right corner (the bubble's old position, within 80 px of both edges; the 390 Places bar and dialogs are out of scope). The agent panel carries the hook `[data-agent-panel]`. **Two entries, one panel.** (1) In a frame, the action row has a button `Talk to the agent`; activating it mounts the panel as a descendant of `[data-frame]` (`frame.contains(panel)`), not `position: fixed`; at 390 px it is full width under the frame header. (2) Outside a frame (and in one), the status line has a button `Agent` (`aria-expanded`); activating it mounts the panel as a descendant of `main`, anchored to it (not `position: fixed`, `main.contains(panel)`). At most one `[data-agent-panel]` exists at any time. Esc closes the panel and returns focus to the button that opened it (`Talk to the agent` or `Agent`). `agentPanel.ts` and the panel's sending logic are untouched.

**R-48 [R] No duplicate navigation.** Collecting every `a[href^="#/"]` inside `nav` landmarks and the More menu: no two have the same `href`; no project sub-tree under the project list (the entries `Cockpit, Roadmap, Agenda, Agents, Review, Knowledge` nested under a project are gone); there is one `nav[aria-label="Places"]` in the DOM at 1440 and at 390 (the same element, laid out as rail or as bottom bar); the Work tabs (R-49) are the only other navigation inside the main area and each tab's `href` is unique among them. The project is chosen with a single scope selector (`select` labelled `Project`) that sets the route's `project`; its existing behaviour (`scope.ts`) is kept.

**R-49 [R] Old screens stay reachable.** For each page of R-11, loading `#/<page>` (project pages with a project) mounts that page's screen with no uncaught error in the console and the correct place has `aria-current`; and the page is reachable by clicks from the shell in at most two clicks: `cockpit` (Needs you); `review`, `agents`, `roadmap` (Work, then the tab strip named `Review`, `Agents`, `Roadmap`); `laws` (Laws, hosting the existing Laws screen); `knowledge`; `settings`, `inbox`, `scenarios`, `agenda`, `projects`, `terminals` (More); `project` and `new-project` (Projects). The test lists the page, the click path and the heading text expected (`Cockpit`, `Review`, …: the existing `TITLE` map).

**R-50 [R] Honest "not yet".** A place or tab with no content of its own says so in words (`NotYet`/`Placeholder`): the text contains `not yet`, names what is coming, and never an empty area. (Applies if the planner leaves a tab empty; Laws, Knowledge, Work and Needs you host existing screens, so the case is the fallback.)

**R-51 [R] Scenarios place and fixture.** `#/scenarios` lists the fixtures with the heading `Scenarios` and the banner text `Fixture data: nothing here is real`. The list has one row for the decision, text `Grace period after a share link expires` (id `fx-d1`, row `data-sel="fx-d1"`), a kind word `decide`, status `Proposed`, age `2 min ago`. Activating the row opens the frame and sets `#/scenarios?sel=fx-d1`. The frame header (title, status, actions, layer bar) always shows the word `Fixture` as a labelled mark (so a screenshot cannot pass for real data). Fixture module: `frameFixture.ts`, deleted when C.3 lands (Q-4); not imported by anything outside the scenarios place (file guard: `grep -r frameFixture src` lists only `screens/Frame.tsx` hosts and tests).

**R-52 [R] Live region.** Exactly one `[data-live-region]` element exists in the shell, with `role=status` and `aria-live=polite`, never removed between navigations. The existing toast (`App.tsx` `s.say`) keeps showing but is `aria-hidden` and has no `role`; its text is routed through the same `useAnnounce()` so confirmations and errors are still announced (no RC-V3 regression). Other `role=status` elements of old screens are out of scope. `Simulate: new-ask` makes its text `New ask: Grace period after a share link expires` within 500 ms; `Simulate: strike` makes it `Verification finished: REF-01 pass`; `Simulate: broken` makes it `Verification finished: REF-01 fail`. `document.activeElement` is the same element before and after (an announcement never takes the focus), and the page scroll position does not change. Activating a fixture action (`Accept this decision`, `Refuse this decision`, `Ask for an explanation`) writes `Fixture: nothing was sent` to the same region; it sends no network request (the test counts requests: zero besides the initial load).

## J. Frame (AC-4 to AC-7, RC-F1 to F7)

**R-53 [R] Frame header.** Opening `fx-d1` shows in `[data-frame]`, in this order: a title element (`h1.t-hero`) with `Grace period after a share link expires`; the status text `Proposed` with its rune and word; the actions as buttons `Accept this decision`, `Refuse this decision`, `Ask for an explanation`, `Talk to the agent`; the layer bar `nav[aria-label="Depth"]` with four entries `Gist`, `Behaviour`, `Grounds`, `Source` (links, `href` of each is the route hash of R-13 with `l=1..4`), the current one with `aria-current="true"`. A layer change never removes the title, status or actions (they stay in the DOM and visible, also when scrolled: the header is `position: sticky` at the top of the frame body, asserted by its bounding box after scrolling 600 px).

**R-54 [R] Layers in the URL.** Clicking each of `Gist`, `Behaviour`, `Grounds`, `Source` in turn gives `location.hash` `#/scenarios?sel=fx-d1&l=1`, `…&l=2`, `…&l=3`, `…&l=4`, and the matching `data-layer` on `[data-frame]`. Loading `#/scenarios?sel=fx-d1&l=3` directly opens layer 3 (deep link). `#/scenarios?sel=fx-d1&l=9` opens layer 1. `#/scenarios?sel=fx-d1` (no `l`) opens layer 1 on first visit and the last-used layer for `fx-d1` on a later visit within the session (R-19). `#/scenarios?sel=nope` shows `This object was not found` with a link back to the list, never a blank frame. Reload on any of them gives the same layer and selection.

**R-55 [R] Back and scroll.** The fixture content at each layer is taller than the frame (at least 1,800 px at layer 1 and at layer 3). Scenario: open layer 1; scroll the frame body to 300 px (`scrollTop`); click `Grounds`; scroll it to 500; click `Source`; `history.back()` gives layer 3 and `scrollTop` within 2 px of 500; `history.back()` again gives layer 1 and `scrollTop` within 2 px of 300; `history.forward()` returns to layer 3. The scroll of an entry is written to its history state before leaving it (R-17). With no `history.state` (a page loaded by pasting the URL), the layer opens at scroll 0.

**R-56 [R] Layer content of the fixture** (literal, so AC-5 and AC-6 are assertions):

- Layer 1, Gist: statement S1, register `intent` word `declared`, text `A reader who opened a shared document before noon keeps reading until 12:15.`, attribution `declared by spec-writer, 18 Dec`, with a `Show in source` control (range 14 to 19 of `sharing.law`); statement S2, `reading`, `Anvil reads: pages opened after 12:15 are refused.`; unknown U1, `unknown`, `Unknown: the measured effect on download time. No run is attached.`; open question Q1, `Open question: should a page streamed across 12:15 be cut?`.
- Layer 2, Behaviour: two rows, `11:58 open, 12:01 next page` and `12:14 open, 12:16 next page`, each with columns `now`, `proposed` and a provenance word `declared`.
- Layer 3, Grounds: `Contradicts` group first with `Spec line RG-1.2 requires refusal after 12:00`; `Supports` group with the four hallmarks of R-10; a fact statement S3, register `fact`, word `observed`, text `link.expires_at is read in 3 places`; the output line `Verification output` with `outputInfo` of R-23's two cases side by side: fresh (`rev f52a19c · 2 min ago`) and stale (`stale · rev f52a19c · 2 h ago · current is 9e41b02`) with a `Refresh` button on the stale one only.
- Layer 4, Source: `sharing.law`, lines 14 to 19 in JetBrains Mono, gutter numbers `14` to `19` in `[data-gutter]`, the range lines carrying a 3 px inset bar in `--bronze` (`#8C6D3F`, computed `rgb(140, 109, 63)`, same in all three treatments), a removed line with `−` in the gutter and an added line with `+` (the sign is text, R-31), unchanged context in `--context-ink` (computed colour equals `text-secondary`).
- Inspect panel (desktop only, R-62: not rendered at 390): `Raised by B report · r3` and `Result from verdict · r2 on head 9f8e7d6` as two separate lines with those labels, then the output info of the stale output.

**R-57 [R] Unknowns at layer 1 (AC-5, RC-F4).** At `l=1`, U1 and Q1 are visible without scrolling more than the frame body's first 900 px, appear before any `Grounds` content, and U1 has `data-register="unknown"` with the word `unknown`. At layers 2, 3 and 4 the header still shows the status; the unknown list is not repeated (context never repeated across columns).

**R-58 [R] Show in source (AC-6, RC-F5).** At layer 1 scrolled to 300 px, activating `Show in source` on S1 gives `#/scenarios?sel=fx-d1&l=4&at=14-19`, layer 4, lines 14 to 19 highlighted (R-56) and scrolled into view inside the frame body; `history.back()` returns to `l=1` at `scrollTop` within 2 px of 300 (R-20, R-21). From layer 3 the same works with that layer's scroll. A statement with no source range (`S2`, `U1`) renders no `Show in source` control and the word `no source` in its meta line (F-12).

**R-59 [R] Outputs carry age and revision (RC-F6, RC-F7).** In the frame every line that shows an engine output has the `outputInfo` words next to it (R-23): the fixture has two such lines, the fresh and the stale one, and a test fails if either shows no age or no revision. The stale line has the word `stale`, a `Refresh` button, and activating it writes `Fixture: nothing was refreshed` to the live region. The Inspect panel's `Raised by` and `Result from` are two elements, in that order, never one.

## K. Keyboard and focus (AC-10, RC-V3)

**R-60 [R] Reachable by keyboard.** Starting from `document.body` on `#/scenarios`, pressing Tab (CDP `Input.dispatchKeyEvent`) visits in DOM order: the places (`Needs you`, `Work`, `Laws`, `Knowledge`, `More`), the project selector, the list rows, then once a frame is open its actions (`Accept this decision`, `Refuse this decision`, `Ask for an explanation`, `Talk to the agent`), the four layer-bar entries, then the frame content controls (`Show in source` at layer 1, `Refresh` at layer 3). The test records `document.activeElement`'s accessible name at each step and asserts this sequence **as an ordered subsequence** of the recorded stops (amendment D-13, F-ARCH-9): the header's other controls (environment pills, usage chips, presence chip, capture, bell, avatar) sit between the project selector and the list in DOM order and may appear between any two named stops; the named stops must each appear, once, in the order given, and no named control may be skipped. Nothing before the first place may be a named stop. Enter on a row opens its frame; Enter on a layer-bar entry changes the layer and keeps the focus on that entry; Enter on `Show in source` moves the focus to the frame heading of layer 4 (`h2` with `tabindex=-1`) and Back (alt-left) returns it to the `Show in source` control. When a frame opens from a row, focus moves to the frame title (`h1`, `tabindex=-1`); when the frame is closed (390 px `Back to list`, or Back) focus returns to the row `[data-sel]` that opened it. `Shift+Tab` reverses the sequence. No focus trap outside dialogs and the More menu (Esc leaves both). No keyboard shortcut is introduced by C.1 (letters, digits): so no shortcut setting is needed here (F-13).

**R-61 [R] Focus is visible.** At every stop of R-60, the focused element's computed `outline-style` is not `none` and `outline-width` is at least `2px`, and `outline-color` equals the computed `--action` of the treatment (`rgb(151, 187, 227)` in g1 and g3 chrome, `rgb(36, 71, 108)` in g2; in the g3 leaf `rgb(36, 71, 108)`), checked in g1, g2, g3. Combined with R-30 this gives 3:1 or better against every adjacent ground. No `:focus` rule removes the outline (`[F]`: no `outline: none` or `outline: 0` outside `:where(…):focus:not(:focus-visible)` in the CSS).

## L. 390 px (AC-11, RC-V4)

**R-62 [R] One column and a bar of five.** At 390x844: `document.documentElement.scrollWidth <= 390`; no element outside `[data-scroll]` and `pre`, `code` has `scrollWidth > clientWidth + 1`; `nav[aria-label="Places"]` is `position: fixed` at the bottom edge (its bottom within 1 px of the viewport bottom), spans the width, and has exactly five entries in the order `Needs you`, `Work`, `Laws`, `Knowledge`, `More`, each at least 44 px high and at least 72 px wide, each with its rune and its word visible (type 13 px or more); the Inspect panel is not rendered and the places rail is not a separate element (R-48). The breakpoint between rail and bar is the plan's choice; the tests assert 390 (bar) and 1440 (rail) only (F-14). The main area's bottom padding is at least the bar's height, so the last control of a screen is never under the bar (scroll to the end and assert the last interactive element's bottom is at most the bar's top).

**R-63 [R] List or frame.** At 390: `#/scenarios` shows the list only (no `[data-frame]` in layout); `#/scenarios?sel=fx-d1&l=2` shows the frame only (list not visible), with a `Back to list` button as the first control after the places that sets `#/scenarios` (and the layer is dropped). The frame is one column: title, status, actions (wrapping, never clipped: each action's bounding box lies within the viewport), layer bar (four entries visible without horizontal scroll), content. The agent panel opens full width under the header (R-47). All four layers are readable: the stale output and its `Refresh`, the unknown U1 and the source lines 14 to 19 are present, visible after scrolling, and within the viewport width; the code block scrolls inside itself (`[data-scroll]`) only.

**R-64 [R] No crowding of the frame header at 390.** The sticky header (R-53) is at most 160 px high at 390 (so a decision stays readable under it); asserted by `getBoundingClientRect().height`.

## M. Guards (AC-12, RC-V5, boy-scout)

**R-65 [F] No palette names and no hex in components.** Extends the existing test of `theme.test.ts`: over `*.ts` and `*.tsx` in `crates/web/ui/src`, tests excluded, the existing banned names (`zinc`, `gray`, …, with a numeric step) stay banned, and so does `stone-\d+`, `verdigris-\d+`, `bronze-\d+`. New: every `Gen` entry of `zones.toml` that is a non-test `*.ts`/`*.tsx` under `src/`, minus an explicit allowlist (`theme.ts`, a data table, F-15; the old screens that `zones.toml` does not list) (so a new file is covered by default: `marks.tsx`, `shell.tsx`, `motion.ts`, `screens/Scenarios.tsx` included), contain no `#[0-9a-fA-F]{3,8}`, no `rgb(`, `rgba(`, `hsl(`, and no Tailwind arbitrary colour `[#` ; colours come from role utilities and `currentColor`. Hex values live in `index.css` (token layer) and `docs/brand/palette.css` only. `theme.ts` is excluded as a data table (the swatch hexes of `THEMES`, existing; F-15). No rule in `index.css` sets `color:` to `var(--verdigris*)` (R-33).

**R-66 [F] Guard can fail.** The test file includes one negative fixture per guard (a string containing `bg-zinc-100`, one containing `#fff`, one containing `animate-pulse`, one containing `infinite`) run through the same function, and asserts it is caught. (A guard that is never shown to catch is rejected by `AGENTS.md`.)

## N. Render evidence (AC-14)

**R-67 [R] Screenshots.** **PR 1:** the runner writes the same six PNGs (3 treatments x 2 widths) of `#/settings` (populated without the engine), plus Cockpit as the before/after witness of the `Badge` 13 px and the iron ground (it shows `Loading…` with the engine down; Settings is the evidence page). **PR 2 (AC-14):** the runner writes PNGs, 1440x900 and 390x844 for each of `g3`, `g1`, `g2`, of two screens: the shell with the frame open on `fx-d1` at layer 1, and the same at layer 3 (twelve images; the frame screens are the PR 2 evidence); it asserts that each image is not blank (more than 5 distinct colours among the sampled pixels, so a failed render cannot pass) and that its name carries treatment, width and layer. The PR lists the fonts section (licence `SIL OFL 1.1`, ten files, 224,064 bytes, folder path). Evidence goes in the PR body; the images are not committed.

**R-68 [R] Runner.** The runner has no npm dependency and is split in two files: `render/rules.mjs` (the rules and every threshold, tolerance and deadline as named constants, written by the story session) and `render/check.mjs` (plumbing: build output server, Chrome, CDP, cleanup; no assertion literal). It takes a `--url`, exits non-zero on the first failed assertion with the rule id and a one-line reason, prints a one-line summary per rule, and cleans up the Chrome process it started (by its pid). Whether `make ui` runs it or it stays a manual script is Q-3 (flagged).

## Wrong cases to try (for the implementer's "wrong case tried")

Invert `struck` for `vacuous` (R-07 fails); look up `registerOf('constructor')` through a plain object (R-02 fails); drop the `sel` guard on `l` (R-14); set `layer` default to 0 instead of 1 (R-14, R-18); overwrite `back` on a second `showInSource` (R-21); mark a stale output `stale:false` when `currentRev` differs (R-23); change `attention` in g2 by one hex step (R-29's 4.62 pair fails); leave `animate-pulse` in `Loading` (R-42); make the bar six entries (R-62).

## Trace table

| Rules | RC | Scenario step |
|---|---|---|
| R-01 to R-05 | RC-F3 | S3 step 4 (registers fact, intent, reading, unknown as glyph and word) |
| R-06 to R-10 | RC-F3, RC-V2 (RC-L4 words) | S1 step 2 (hallmark `pass 14 of 10`); S1 step 7 (verdicts read stale); S3 acceptance (test `not_run`) |
| R-11, R-16, R-45, R-48, R-49 | RC-F1, RC-F2 | S1 step 1 (opens Needs you); all scenarios start from a place; old routes of the current UI |
| R-12 to R-17 | RC-F2 | S1 steps 1 to 2 (one step from a list to the object, Back returns); S5 step 5 (source layer by URL) |
| R-18 to R-21, R-54 to R-58 | RC-F1, RC-F2, RC-F4, RC-F5 | S1 step 2; S3 step 4 (unknown on the gist); S5 step 5 (source layer at a range, `repo.file`) |
| R-22, R-23, R-59 | RC-F6 | S1 steps 13 and 14 (receipt: heads and revisions); S2-V8 (stale decision) |
| R-24, R-56 (Inspect), R-59 | RC-F7 | S1 step 14 (two acts, two records); S2 alert and verdict kept apart |
| R-25 to R-35 | RC-V1, RC-V5 (C-AR-1, 2, 12, 18) | all (theme under every step); exit: contrast green on three treatments |
| R-36 to R-39 | RC-V1 (C-AR-4); type floor | all |
| R-40 | RC-F3, RC-V5 | S3 step 4; S4 session states (words with runes) |
| R-41 to R-44 | RC-V2 | S1 step 6 (new ask announced), S4 session lifecycle (agent active static) |
| R-45 to R-51 | RC-F1, shell (C-AR-6) | S1 step 1; S5 step 1 (Knowledge) |
| R-47 | shell (agent panel anchored) | S2 (`Ask for an explanation` routed from the object); S1 step 5 |
| R-52 | RC-V3 | S1 step 6 ("sheet resubmitted" arrives in Needs you); S4 interruption |
| R-53 to R-55 | RC-F1, RC-F2 | S1 step 2; exit "fixture decision opens at each layer and survives Back" |
| R-60, R-61 | RC-V3 | all (keyboard only journey, C7) |
| R-62 to R-64 | RC-V4 | S2-V10 (decision at 390 px, one column); S5-V5 (390 px) |
| R-65, R-66 | RC-V5 | exit |
| R-67, R-68 | exit (screenshots), C-AR-17 | AC-14 |

## Flags for the pilot

Decisions or confirmations this phase did not take. Each is a place where the specs assume the story's recommendation and a different answer changes a rule.

- **F-01 Font picker (Q-1).** Specs assume removal of `FONTS`, `data-font` and the Settings picker. If kept, R-38 and R-25's sibling tests change (picker overrides only `--font-ui`).
- **F-02 Hallmark vocabulary.** AC-2 lists `vacuous, none, not_run, unknown, stale` (not success) and `fail, violated, failed` (broken). RC-L4 adds `missing` and `drift`; this spec maps them to unstruck and tarnished, and adds `pass`/`passed` as the only struck words. The closed list of verdict words A's `law.status` and B's guarantees actually serve (RA-G3, RA-G10; RC-L10's four guarantee words) is not enumerated in the files read; it must be confirmed against A before the skeleton. Unknown words stay unstruck, so the failure is safe.
- **F-03 Verdigris as text (Q-5).** The story and `05-design-system.md` say verdigris is never text, but the prototype kit colours `.l-clause` with `--verdigris-ink` (a text colour) and `--bronze-ink` is text. The spec bans text in verdigris (R-33) and keeps `bronze-ink` as text; if the pilot wants verdigris-ink text, add its pairs (8.06 on g1 bg, 6.65 on g2 bg, 5.64 on the leaf, all above 4.5).
- **F-04 Agent chat with no frame.** With the bubble removed (story), screens without a frame (Needs you, Work lists, Laws, Knowledge, More) have no entry to the agent panel until C.2 to C.6 give them frames. The spec offers the panel only from a frame. Alternatives: a shell-level `Agent` button, or accept the gap during the transition. Not decided here.
- **F-05 Navigation words.** Q-2's mapping is spec'd as recommended. Two consequences to confirm: the URL word of Needs you stays `cockpit` (old hashes and `LEGACY` keep working; `#/needs` already means Cockpit), and the `Work` entry opens `review` (the default tab of Work). A page `laws` is new (today Laws is a tab of Roadmap); the `scenarios` page hosts the fixture (More › Scenarios, from the IA map). The project sub-tree of the sidebar is removed in favour of a scope selector (from `04-information-architecture.md`); that is a navigation change, confirm with the shell task.
- **F-06 Doc inconsistencies resolved toward the floor.** `.t-fine` is 12.5 px in `05-design-system.md` and 13 in the prototype; the type floor is 13: spec says 13. Cinzel at 11.5 px (`.runhead`) is below the floor: spec says 13 (the floor wins). If the pilot prefers 11.5 for Cinzel capitals as an exception, R-38 and R-39 need that exception.
- **F-07 Focus ring token.** `--focus-ring` (`#97BBE3` on parchment 1.88:1, `#315D8C` on forge 2.55:1 against bg) is below 3:1 but is not what draws focus (the `outline` uses `--action`). Spec tests the outline, not the token. If the token is meant to be the indicator, it must change.
- **F-08 Type floor scope.** Old screens use 11 and 12 px (`text-[11px]`, `text-xs`: 241 occurrences). The floor is asserted on the shell, the fixture and the new components only; old screens are fixed as C.2 to C.6 replace them.
- **F-09 Module for the motion table.** The story lists `registers.ts`, `hallmark.ts`, `frame.ts` but no module for the seven moments and their stills; R-41 needs a pure home (`motion.ts` proposed, or inside `frame.ts`).
- **F-10 Motion length.** `05-design-system.md` says every moment is under 400 ms, yet its quench is 600 ms. Spec keeps 600 ms for quench only.
- **F-11 Status line content.** The story names a status line but no content; counts are C.2's (RC-W6). Spec: connection state and the `Fixture data` mark only.
- **F-12 Statement without a range.** RC-F5 says "from any statement"; a statement with no source range gets no control and the words `no source`, rather than a dead link.
- **F-13 Single-key shortcuts.** RC-V3 asks for a setting that turns them off. C.1 adds none, so no setting is spec'd; it comes with the first shortcut (C.2: `j/k`).
- **F-14 Breakpoint and sizes.** Rail-to-bar breakpoint (suggested 768 px) and the 44 px touch size are the spec's choices, not the sources'.
- **F-15 Hex in `theme.ts`.** `THEMES` carries swatch hex values for the Settings picker; the no-hex guard excludes this data table. If the guard should cover it, swatches move to CSS variables.
- **F-16 Fixture controls.** AC-9 and AC-10 need a way to fire the seven moments without an engine. The spec adds a labelled `Fixture controls` panel (R-43), part of the fixture, deleted with it. Confirm it is within "A labelled UI fixture" (scope item 9).
- **F-17 Theme ids and the frozen palette.** `docs/brand/palette.css` selects `forge` and `parchment`; the story wants `g1`, `g2`, `g3` as `data-theme`. R-27 ties `forge`/`parchment` values to `g1`/`g2`; the pilot confirms the amendment keeps the two frozen selectors and does not rename them. (Story errors found: none blocking; AC-2's list is incomplete against RC-L4, F-02; the story's "`stone`" token has two values per treatment, spec'd as `stone` and `stone-deep`.)
- **F-18 Render runner scope (Q-3) and `Loading`.** The runner and the Chrome requirement are new tooling. Separately, R-42 forces a visible change outside the frame: `Loading` in `ui.tsx` loses its pulse (AC-9 forbids any `infinite`); confirm the static skeleton is acceptable.
