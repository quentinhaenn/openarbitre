# ST-203 — Architecture (phase 3): C.1 Foundations and the G shell

Inputs: `01_story.md`, `02_specs.md` (R-01 to R-68, F-01 to F-18), `05-design-system.md`, `04-information-architecture.md`, `07-breakdown.md` C.1, the UI as it stands (`crates/web/ui/src`), `docs/brand/palette.{css,md}`, the prototype kit. This file decides **how**, never **what**: anything that is a scope, navigation, contract, direction, dependency or vendored-asset decision is in "Flags for the pilot" and the design assumes the story's/specs' recommendation until answered.

No Rust, no new npm dependency, no `docs/contract/`, no authorization/presence/executor code. Everything is `Gen` (see `zones.toml`).

## 1. Module map

Legend: **A** created, **M** modified, **D** deleted. P = pure (no DOM, `node --test` imports it; `.ts` only, since `node --test` strips types of `.ts` and cannot load `.tsx`). I = impure (React or DOM). PR = which PR owns it (section 11).

### Pure modules (P), all under `crates/web/ui/src/`

| File | | PR | Content |
|---|---|---|---|
| `registers.ts` | A | 1 | `registerOf(basis)`: own-key lookup (`Object.hasOwn` on a frozen table, never `table[basis]`), fail-safe `unknown` (R-01 to R-04). |
| `hallmark.ts` | A | 1 | `hallmarkOf(kind, result)`: same own-key pattern, fail-safe `unstruck` (R-06 to R-09). |
| `glyphs.ts` | A | 1 | Data only: path strings per rune, state, hallmark rim and place constellation, plus `viewBox` sizes (R-40). No JSX. |
| `motion.ts` | A | 1 | `MOMENTS` (seven entries), `stillOf(id, data)` and `age(secs) = ageWords(secs) ?? 'just now'` (reuses `ageWords` from `orchestrator.ts`). `age` is defined here because PR 1 needs it and `frame.ts` is PR 2; `frame.ts` re-exports it (R-22 holds, one definition). |
| `frame.ts` | A | 2 | `LAYERS`, `layerOf`, `rememberLayer`, `openLayer`, `showInSource`, `backFromSource`, `outputInfo`, `provenanceOf`, re-export of `age` (R-18 to R-24). |
| `route.ts` | M | 2 | Grammar of section 6; `PLACES`, `placeOf`, `PLACE_ENTRY`, `PAGE_TITLE` (moved from `App.tsx`'s `TITLE`). Imports `layerOf` from `frame.ts`. |
| `theme.ts` | M | 1 | `THEMES` ids `g3, g1, g2, light, tokyo, dracula, solarized`; `FONTS` and the `font` pref removed (F-01); `Key` is `'theme'` only. The swatch hexes stay (F-15). |

### Impure modules (I)

| File | | PR | Content |
|---|---|---|---|
| `marks.tsx` | A | 2 | `Rune`, `Glyph` (reads `glyphs.ts`), `Statement` (register mark + text + source link), `Hallmark` (seal), `Moment` (wrapper with `data-moment` and the always-present `data-still` text), `useMinute()` for the `agent-active` still. One file, not four: all are 5 to 25 lines and share the glyph reader. |
| `ui.tsx` | M | 1 | Reduced `Card` (hairline `rule`, no shadow, no full edge: frames own the edge), `Badge` at 13 px, `Loading` becomes a static skeleton with the text `Loading…` (R-42, F-18). Nothing else moves. |
| `shell.tsx` | A | 2 | `Places` (the one `nav[aria-label="Places"]`, rail or bar by CSS), `MoreMenu`-style menu for `More`, `WorkTabs`, `StatusLine`, `LiveRegion` and the `useAnnounce()` context, `useNarrow()` (matchMedia, used only to not render the Inspect panel). Extracted from `App.tsx` so the integrator-owned file stays a composition root and C.2 to C.6 do not edit navigation code. |
| `screens/Frame.tsx` | A | 2 | Generic object frame: sticky header (title `h1.t-hero`, status, actions, `Depth` layer bar), scroll body, Inspect slot, agent panel slot, `Fixture` mark when asked. Owns layer links, history-state scroll save and restore, focus moves (R-53 to R-55, R-60, R-64). Knows nothing about decisions. |
| `screens/Scenarios.tsx` | A | 2 | The `scenarios` place: list column, the four fixture layers' content, `Fixture controls`, Inspect content. The only importer of `frameFixture.ts` (R-51). Deleted with the fixture when C.3 lands, leaving `Frame.tsx` intact. (Deviation from the story's "a new `screens/Frame.tsx` and a fixture module": one extra file so deleting the fixture is a file deletion, not a surgery on `Frame.tsx`. See F-ARCH-6 only if the pilot objects; trivially merged back.) |
| `frameFixture.ts` | A | 2 | Data (P in practice): the decision, S1 to S3, U1, Q1, the two outputs, provenance. Typed so C.3's real decisions can replace it. |
| `screens/AgentPanel.tsx` | M | 2 | `AgentBubble` removed; `AgentPanel` exported and anchored: wrapper classes change from `fixed right-5 bottom-20 …` to a slot (absolute right column inside `[data-frame]` at >= 768 px, full width static at < 768 px). `agentPanel.ts` and the sending logic untouched. |
| `App.tsx` | M | 2 | `Shell` composition (grid: `Places`, header, `main`, status line); `Sidebar`, `NavItem`, `ReviewBadge`, `TITLE` removed (badges move into `shell.tsx` per F-ARCH-3); `ScopeFilter` gains the `Project` select; `SCREENS` map gains `laws` and `scenarios`; the toast loses `role=status` and feeds the live region. |
| `screens/Settings.tsx` | M | 1 | Font picker removed (F-01); theme picker unchanged (reads `THEMES`). |
| `screens/Roadmap.tsx` | M | 2 | `laws` tab removed (Laws is a place now; avoids a second path to the same screen, R-48). One line in `TABS`. See F-ARCH-4. |

### Styles, assets, docs

| File | | PR | Content |
|---|---|---|---|
| `crates/web/ui/public/fonts/*.woff2`, `OFL.txt` | A | 1 | The ten woff2 files and `OFL.txt` (section 5). |
| `src/index.css` | M | 1 then 2 | PR 1: `@font-face`, `@theme` roles, treatments, leaf, type scale, motion keyframes, hue blocks renamed, `data-font` rules and Inter feature settings deleted. PR 2 appends one delimited section `/* Shell (C.1b) */` (rail/bar, list/frame grid, frame, layer bar, Inspect, status line). |
| `docs/brand/palette.css`, `palette.md` | M | 1 (last commit) | The amendment (section 4.4). |
| `crates/web/ui/render/check.mjs` | A | 1, extended in 2 | Runner plumbing only (section 9): server of `dist`, Chrome, CDP, cleanup, no assertion literal. |
| `crates/web/ui/render/rules.mjs` | A | 1, extended in 2 | Every `[R]` rule and every threshold, tolerance and deadline as a named constant. Written by the story session; a coder never edits it (guard). |
| `crates/web/ui/package.json` | M | 1 | One script `"render"`. No dependency, `package-lock.json` unchanged. |
| `Makefile` | M | 1 | Optional `ui-render` target (F-ARCH-5). |

### Tests (`node --test src/`)

| File | | PR | Rules |
|---|---|---|---|
| `registers.test.ts`, `hallmark.test.ts`, `glyphs.test.ts`, `motion.test.ts` | A | 1 | R-01..04, R-06..09, R-22 (literals), R-40, R-41 |
| `theme.test.ts` | M | 1 | R-25, R-29..R-35 (contrast, drift R-27 included), existing pairs kept for all 7 ids |
| `guards.test.ts` | A | 1, list extended in 2 | R-36, R-37, R-38 (CSS side), R-42, R-61 (no `outline:none`), R-65, R-66, R-33 file guard |
| `gantt.test.ts` | M | 1 | theme ids `parchment`/`forge` become `g2`/`g1`; `g3` added (same hue block as `g1`, own selector) |
| `route.test.ts` | M | 2 | R-11..R-17 (rewritten, the page-list test is not an authority) |
| `frame.test.ts` | A | 2 | R-18..R-21, R-23, R-24; `age` re-export identity |
| `crates/web/ui/render/check.mjs` rules | | 1/2 | every `[R]` rule (R-05, R-10, R-28, R-39, R-43..R-64, R-67) |

Nothing is deleted as a file. Deleted code: `Sidebar`, `NavItem`, `ReviewBadge`, `TITLE`, `AgentBubble` (App.tsx, AgentPanel.tsx), `FONTS` and `data-font` (theme.ts, index.css, Settings.tsx), `animate-pulse` (ui.tsx), the Inter `font-feature-settings`.

Reused, not rewritten: `ageWords` (`orchestrator.ts`), `useScope`/`followRoute` (`scope.ts`), `useSelection` (`selection.ts`, for the agent target), `Modal`, `Button`, `Mark`, `NotYet`/`Placeholder`, `Loading`'s `loadPhase`, lucide icons for generic controls, the `LevelCount` and `ReviewBadge` counters, `TerminalDock`.

## 2. Data flow

```
location.hash ──parseRoute──> Route{page,project,g,m,sel,layer,at}      (route.ts, P)
      │                              │
      │                       placeOf(page) ──> Places nav aria-current   (shell.tsx)
      │                              │
      ▼                              ▼
   App Shell ──SCREENS[page]──> screen         scenarios page ──> Scenarios.tsx
                                                   │  list rows <a href=hashOf({page:'scenarios',sel})>
                                                   │  sel present ──> <Frame> (generic)
                                                   │        layer = openLayer(mem, sel, route.layer)   (frame.ts, P)
                                                   │        header, Depth bar (4 <a href=hashOf(..,layer:n)>)
                                                   │        body: layer n content from frameFixture.ts
                                                   │        content leaf components: Statement/Hallmark/Moment (marks.tsx)
                                                   │             ├ registerOf, hallmarkOf, stillOf (P)
                                                   │             └ glyphs.ts paths (P)
                                                   └ Inspect: provenanceOf + outputInfo (P)
```

- **State lives in the URL and in `history.state`.** The URL holds place (via page), project, selection, layer, range (R-13). The scroll of the entry being left, and the focus target, go in `history.state` of that entry (`history.replaceState({ scroll, focus }, '')` before the hash changes). Layer memory is a module-level `Map` inside `Frame.tsx` (session only, never persisted: "nothing to save", memory "rien à sauver"), updated by pure `rememberLayer`.
- **One writer for announcements.** `useAnnounce()` (context from `shell.tsx`) writes the single `[role=status][aria-live=polite]`. Sources: fixture controls, fixture actions, and the store toast (`s.say`, re-routed, the toast `div` becomes `aria-hidden` visual only, so there is exactly one live region, R-52).
- **Fixture controls** (`Scenarios.tsx`): seven buttons set `{ id, nonce }` in local state; each `Moment` is remounted with `key={nonce}`, which replays its CSS animation once. The still equivalent is rendered unconditionally while data exists (never gated on the motion), so motion on or off shows the same words (R-44).
- **The agent panel** is rendered by `Frame.tsx` into its slot when the `Talk to the agent` action is activated; `Frame` owns the trigger ref and refocuses it on `onClose`. `AgentPanel` keeps reading `useRoute`, `useScope`, `useSelection`, the store, as today.
- **No network** from any new module. The fixture actions announce `Fixture: nothing was sent` and call nothing (R-52).

## 3. Pure/impure split and what each test touches

Every spec'd decision is a pure function with literal tests: register, hallmark, route grammar, layer fallback, layer memory, show-in-source, age words, output info, provenance, still equivalents, glyph table. The components only look a value up and draw it; they hold no rule. Consequence: the `[R]` tests (browser) check wiring and layout, not logic, so a missed `[R]` run cannot hide a wrong rule.

Fail-safe pattern shared by `registers.ts` and `hallmark.ts` (DRY: three lines, no helper): `const row = typeof x === 'string' && Object.hasOwn(TABLE, x) ? TABLE[x] : FALLBACK`. `Object.hasOwn` excludes `constructor`, `toString`, `__proto__`, `hasOwnProperty` (R-02, R-08).

## 4. Token architecture (`index.css`, `theme.ts`, `docs/brand`)

### 4.1 Layers

1. **Palette values** (hex) live only in `index.css` theme blocks and `docs/brand/palette.css` (R-65).
2. **Roles** are CSS custom properties on `html[data-theme=…]`: the existing ones plus `rule, rule-engraved, hallmark, diff-old, diff-new, bronze, bronze-ink, gold, inlay, stone, stone-deep, lintel, term-ground, verdigris, iron` (R-26's list plus `--iron`, the page ground behind frames: `#0A1622` in g1/g3, `#ECE5D9` in g2; R-28 needs it because `stone` is a different colour per treatment; F-ARCH-2).
3. **Tailwind names** in `@theme inline { --color-iron: var(--iron); --color-stone: var(--stone); --color-rule: var(--rule); --color-hallmark: …; --color-bronze: …; --color-diff-old …; --color-term-ground …}`. Components use `bg-iron`, `border-rule`, `text-bronze-ink`, never a hex. The old terminal hexes in `@theme inline` (`--color-term*`) stay (terminal stays dark in every theme; index.css is the token layer).
4. **Composite roles** `--rule-engraved` (double hairline: `border` + `1px` offset `rule-under`) and `--lintel` (plate gradient from the three plate bronzes, theme-aware) are not single hex values. They are written as `box-shadow` and `background` values, defined per treatment, and the test checks they are defined (`--name:` present), not parsed as hex.

### 4.2 Treatments as themes

- `html[data-theme=g1]` = the frozen **forge** values + new roles. `html[data-theme=g2]` = the frozen **parchment** values + new roles. These are the old `forge` and `parchment` blocks renamed; `palette.css` keeps its `forge`/`parchment` selectors (F-17) and R-27 ties value to value.
- `html[data-theme=g3]` = g1 values for chrome (rail, list, header, status line). The **leaf** is `html[data-theme=g3] .leaf { … }` redefining `--bg, --surface, --hover, --border, --rule, --text, --text-secondary, --action, --attention, --error, --success, --hallmark, --card-edge, --bronze-ink, --nav-active-bg, --on-action, --on-status, --diff-*` to the g2 values with the leaf grounds (`bg #ECE5D9`, `surface` = inset `#F4EFE6`, `rule #D5CDC0`, `bronze-ink #524C45`). Because roles are custom properties, every component inside `.leaf` (Tailwind `text-ink`, `bg-surface`) picks the vellum values with no per-component code. `.leaf` is the only place a treatment differs structurally. In g1 and g2 `.leaf` only sets `max-width: 860px`, margin and `background: var(--surface)`.
- Leaf selector literal recorded for the tests (R-26 last sentence): **`html[data-theme=g3] .leaf`**.
- Generic themes `light, tokyo, dracula, solarized`: gain only the roles that carry contrast or differ: `rule` (= `border`), `hallmark` (= their `text-secondary` hex, R-34, since `card-edge` fails 3:1), `bronze-ink` (= `text-secondary`), `diff-old/new` (their `error`/`success` at 14 % or 8 %), `iron` (= `bg`). The purely material roles (`bronze, gold, inlay, stone, stone-deep, lintel, term-ground, verdigris`) get **defaults in a `:root` block** (the g1 values) so seven blocks do not repeat eight hexes; the test's `vars()` helper merges `:root` under the theme block. This reads R-26's "each theme defines every role" as "resolves to a value" (F-ARCH-1).
- `.banner` rule: `html:is([data-theme=g1],[data-theme=g3],[data-theme=tokyo],[data-theme=dracula]) .banner` takes the dark banner.
- Gantt hues: the blocks keyed `parchment` and `forge` are renamed `g2` and `g1`; `g3` gets a copy of g1's (its own selector so `gantt.test.ts`'s `block(sel)` finds it).
- `theme.ts`: `THEMES` order `g3` (first = default), `g1`, `g2`, then the four generics; labels `Lamp-lit desk`, `Night forge`, `Day ledger`. `pref()`'s "first choice is the default" rule already gives `g3`, so no new code. A stored `forge` or `parchment` is invalid and falls back to `g3` (no migration).

### 4.3 Contrast tests (R-29 to R-35)

`theme.test.ts` keeps its `lum`/`ratio` and extends `vars(selector)` to (a) take a full selector (`html[data-theme=g3] .leaf`), (b) accept 8-digit hex (the alpha tints), (c) merge `:root`. New tables are literal and copied from R-29 to R-32. Diff tints are composited in the test (`alpha over surface`, standard source-over) and compared unrounded (spec convention). The decorative-role list is a named array asserted equal to `['rule', 'rule-engraved', 'leaf-rule', 'inset']`. R-35 order inside PR 1: commit 1 tests (red, "role undefined"), commit 2 tokens in `index.css`, commit 3 `palette.css`/`palette.md` amendment, only after commit 2 is green.

### 4.4 `palette.css` amendment (applied last, PR 1)

- Into the `forge` block and the `parchment` block: the new roles with their treatment value (`rule, hallmark, bronze, bronze-ink, gold, inlay, stone, stone-deep, verdigris, diff-old, diff-new`, composite `rule-engraved`, `lintel`).
- Into `:root`: the values that are not per treatment: `--verdigris: #4A7068; --plate-1: #5B4426; --plate-2: #3A2B17; --plate-3: #2C2112; --term-ground: #08121D; --leaf-ground: #ECE5D9; --leaf-inset: #F4EFE6; --leaf-rule: #D5CDC0`. Exactly the P-5 set (R-27), nothing else.
- `palette.md`: C-AR-1's rule (full edge on frames, hairlines on lists/bands/side panels), the rename note `forge` = g1, `parchment` = g2, and a pointer to the leaf. `index.css` copies values (as today, no `@import` of `palette.css`: it lives in `docs/`, outside the Vite root); the drift test R-27 is the single guard against divergence.

## 5. Font loading

- **Location:** `crates/web/ui/public/fonts/` (10 woff2 + `OFL.txt`), copied from `.ctdd/cadre/mvp/workshop/06-prototypes/fonts/` byte for byte after the pilot's fonts stop. Byte sizes are R-36's literals; the test pins file set, `wOF2` magic, total ≤ 232,000.
- **`@font-face`:** ten blocks at the top of `index.css`, `src: url(/fonts/<file>.woff2) format('woff2')`, `font-display: swap`. Absolute `/fonts/…` URLs: Vite leaves `public/` URLs untouched and the app is served from `/` (the existing `url(/anvil-banner.jpg)` already relies on it). No `@import`, no `url(http`.
- **Build copy:** none to write. Vite copies `public/` into `../dist` as is (`emptyOutDir: true`, unhashed names; `anvil serve install --web` already copies the tree recursively, `assets/` proves nested dirs work). `dist` is not committed (ST-89).
- **CSP:** `expose.rs` serves `default-src 'self'`, so same-origin font files are allowed, `data:` fonts would not be (none used). Glyph SVG is inline markup built by React (no `style=` attribute strings, no `<style>` in SVG).
- **MIME:** `routes.rs` `content_type()` has no `woff2` arm: fonts are served `application/octet-stream` under `nosniff`. Browsers load fonts regardless of that header, but it is wrong. The correct fix is a one-line Rust change (zone `Full` by omission, out of C.1's "no Rust"): **F-ARCH-7**, decided by the pilot; the design works without it.
- **Budget:** 224,064 B of woff2 + 7,510 B licence = 231,574 B in `dist`, loaded lazily per used face (`swap`, no preload: YAGNI; `ponytail:` a `<link rel=preload>` for Alegreya Sans 400 if the swap flash shows in the screenshots).
- **Roles:** `@theme { --font-display: Cinzel…; --font-read: Alegreya…; --font-ui: 'Alegreya Sans'…; --font-code: 'JetBrains Mono'…; --font-sans: var(--font-ui); --font-mono: var(--font-code) }`. Tailwind's `font-sans` and `font-mono` therefore re-skin every old screen with no TSX edit; `font-display`, `font-read` become utilities. Body 15 px. `.t-hero 30 / .t-title 21 / .t-lead 17 / .t-meta 13.5 / .t-fine 13` plain classes in `index.css`; `.runhead` Cinzel capitals at 13 px (F-06). Weight stays ≤ 500 (R-37).

## 6. Route grammar and old hashes

`#/<page>[/<project>][?g=…&m=…&sel=…&l=…&at=…]`, params in that order, values `encodeURIComponent` (R-13). Parse and build:

- `parseRoute`: unchanged splitting. `page = PAGES.find(p) ?? LEGACY[p] ?? 'cockpit'`. `sel` = `q.get('sel') || undefined`. `layer`: only if `sel`; `l = q.get('l')`; absent gives `undefined`; present gives `layerOf(/^[1-4]$/.test(l) ? Number(l) : NaN)`, so `l=`, `abc`, `02`, `1.5`, `5` fall back to `1` (R-14). `at`: only if `layer === 4` and matches `/^(\d+)-(\d+)$/` with `1 <= start <= end` (R-15). `URLSearchParams.get` returns the first of repeated keys (R-14 `l=1&l=3`).
- `hashOf`: appends `sel`, `l` (only when `sel` and `layer` set), `at` (only when layer 4 and valid). `go`, `href`, `useRoute` unchanged.
- **Old hashes:** `LEGACY` map untouched, `WITH_PROJECT` untouched (laws/scenarios carry no project, like `settings`), `parseRoute` never invents `sel`/`layer` for a hash without them (R-16). `PAGES` gains `laws`, `scenarios` at the end (R-11 order).
- **Places:** `PLACE_OF: Record<Page, Place>` (a `Record` keyed by `Page`, so adding a page without a place is a `tsc` error, plus the R-11 test); `PLACE_ENTRY = { needs: 'cockpit', work: 'review', laws: 'laws', knowledge: 'knowledge' }`; `More` has no entry page (a menu). `WORK_TABS = ['review','agents','roadmap']` is derived by filtering `PLACE_OF`, so the tab strip and the table cannot disagree.
- **Back behaviour:** a layer click is a normal `<a href>` (one history entry per layer, R-17). A capture-phase handler on the frame stores `{ scroll, focus }` into `history.state` of the *current* entry before the browser navigates. On `hashchange`/`popstate`, `Frame` restores from `history.state` in a layout effect keyed on `(sel, layer)`; no state means scroll 0 (R-55 last sentence).
- **Pitfall for integrators:** `hashOf` is the only place a hash is built; never concatenate. Project-less pages drop `project` silently (R-12 note).

## 7. 390 px strategy

- **One element, two layouts.** `nav[aria-label="Places"]` is a flex column rail at `md` (>= 768 px, F-14) and `position: fixed; inset-inline: 0; bottom: 0` flex row bar below; five equal entries, `min-h-11` (44 px), `min-w-[72px]`, rune above word, 13 px. CSS only (R-48: no second nav in the DOM).
- **List or frame.** `Scenarios.tsx` renders `[data-list]` and `[data-frame]` siblings; a `data-has-sel` attribute on the container drives `max-md:hidden` on the list when a selection exists and on the frame when none. Both stay in the DOM at 1440. At 390, `Back to list` (first control in the frame after the places) sets `hashOf({ page:'scenarios' })`.
- **Inspect** is not rendered at < 768 px: `useNarrow()` (`matchMedia('(max-width: 767px)')` through `useSyncExternalStore`) gates it in JS because the spec says "not rendered", not "hidden".
- **Scrolling.** Page never scrolls sideways: shell `min-w-0`, `[overflow-wrap:anywhere]` kept. Only `[data-scroll]` (the code block at layer 4) and `pre`/`code` scroll horizontally. The frame body is the vertical scroll container (`overflow-y: auto; height: calc(100dvh - header - bar)`), with `padding-bottom` at least the bar height so the last control is clear of the bar (R-62). The existing `main` `pb-24` stays for old screens.
- **Header budget.** Sticky header (title, status, wrapped actions, layer bar) must stay ≤ 160 px at 390 (R-64): title `t-title` size at narrow, actions `flex-wrap`, layer bar four equal cells.
- **Agent panel** at 390: static, `w-full`, under the sticky header inside `[data-frame]`; at 1440 an absolute right column inside the same container.

## 8. Motion and reduced motion

- **Catalogue:** `MOMENTS` in `motion.ts` is data (id, event, class name, max ms) plus `stillOf`. CSS: five `@keyframes` (`quench`, `strike`, `draw`, `ask-in`, `fade`) on `[data-moment=<id>]`, each `animation-iteration-count: 1; animation-fill-mode: both`, durations literal in the CSS (≤ 600 ms; `quench` 600, others ≤ 400). `broken` and `agent-active` have no rule at all, so no animation can ever appear for them.
- **Off switches:** the two existing guards stay and are the only mechanism: `@media (prefers-reduced-motion: reduce)` and `html.no-anim`, both `animation: none !important; transition: none !important`. `no-anim` is a class on `<html>` the render runner (and a future setting) sets; no new code path.
- **Stills never depend on motion:** `Moment` always renders its `data-still` text when data exists; motion is a decoration layered by CSS.
- **No loops anywhere:** `Loading` stops pulsing (static skeleton), and `guards.test.ts` scans CSS and TSX for `infinite`, `animate-spin|pulse|ping|bounce` and durations > 600 ms. Existing `transition-colors` on `Button` is a one-shot and stays (duration default 150 ms).
- **Live data:** `agent-active`'s text refreshes via `useMinute()` (one `setInterval(60_000)` cleaned on unmount); a timer, not an animation.

## 9. Headless render runner

- **Location:** `crates/web/ui/render/check.mjs`, run by `npm run render` (`vite build && node render/check.mjs`). **Not** under `scripts/`: the judge returns `red` for any PR touching `scripts/` and such a PR must be a dedicated `ci-change` PR touching nothing under `crates/` (CONTRIBUTING, "The judge"), which C.1 cannot be. The story's "no npm dependency, new script" holds; only the folder differs (F-ARCH-5). `render/` is outside `src/`, so `node --test src/` and `tsc` (`include: src`) ignore it.
- **Dependencies:** none. Node's global `WebSocket` and `fetch` (Node 26 here; the pinned major in `scripts/tools.env` is read at implementation: if below 22, use a 40-line RFC 6455 client over `node:net`, same file) for CDP; Chrome at `/Applications/Google Chrome.app/Contents/MacOS/Google Chrome` (or `--chrome <path>`, or `CHROME` env).
- **Start of the UI (DA O-5):** `--url` given: use it. Else `npm run render` has just built `dist`; the runner serves it itself with `node:http` (stdlib) on a free port (`net.listen(0)`): same headers as `crates/cli/src/serve/expose.rs` (`Content-Security-Policy: default-src 'self'; img-src 'self' data:; frame-ancestors 'none'`, `X-Content-Type-Options: nosniff`) and the `content_type()` table of `crates/cli/src/serve/routes.rs` (no `woff2` arm: `application/octet-stream`, until F-ARCH-7), `/api/*` answered 404 so the store reads `conn: 'down'`, the state R-60 requires the shell to work in. The runner is therefore a faithful stand-in for `anvil serve`, with no `vite preview`. A change to either Rust file is not mirrored automatically: noted as a known drift in the runner header (one line).
- **Chrome:** `--headless=new --remote-debugging-port=0 --user-data-dir=<mkdtemp> --no-first-run`, read `DevToolsActivePort` from the profile dir for port and browser WS path, one target per viewport (`Emulation.setDeviceMetricsOverride` 1440x900 and 390x844, scale 1, `mobile` false). Helpers: `evaluate`, `waitFor(predicate)`, `key` (`Input.dispatchKeyEvent`), `shot` (`Page.captureScreenshot`), `media` (`Emulation.setEmulatedMedia`), request counter (`Network.requestWillBeSent`) for R-52. Every wait ends on `document.fonts.ready` and no pending navigation (spec convention).
- **Rules:** a table `RULES = [['R-05', fn], …]`. Each rule runs in a fresh page load; first failure prints `R-nn: <one-line reason>` and sets exit code 1 after cleanup; passes print `ok R-nn`. Screenshots (R-67) are written to a `mkdtemp` directory printed at the end (not committed, not a fixed `/tmp` name), named `<treatment>-<width>-<layer>.png`, with a blank check (> 5 distinct sampled colours).
- **Cleanup (R-68):** pids of the Chrome and `vite preview` children are recorded; `finally` plus `SIGINT`/`SIGTERM`/`uncaughtException` handlers `process.kill(pid)` those two only and remove the profile directory.
- **Where it runs, CI being off:** locally by the implementing agent and again by the lead before marking a PR ready; the PR body lists the `npm test` and `npm run render` results and the screenshot directory listing (AGENTS: CI-off merge on local checks). `make ui` stays `npm test` (fast, no Chrome); `make ui-render` is the optional target. Whether `make all` gains the render is the pilot's call (Q-3, F-ARCH-5). One run takes about a minute (three treatments x two widths of mostly static pages); the runner has `--rule R-xx` and `--only unit-free` filters for the implementer's loop.
- **PR 1** ships the harness and the rules that need no shell: R-28 body variant (on `#/settings`), R-39 fonts variant (ten faces `status === 'loaded'`, no CSP violation), R-43's CSS scan of `document.styleSheets`, R-67 PR 1 variant (screenshots of `#/settings` in g3/g1/g2 at both widths, plus Cockpit as before/after witness). **PR 2** appends R-05, R-10, R-28 leaf variant, R-39 type variant, R-43/44 on the fixture, R-45..R-64, R-67 frame screenshots. The `.leaf` CSS (role values) is written in PR 1 (the contrast tests R-29..R-34 read it); the `.leaf` element and its render check are PR 2. Who runs `[R]`: the lead, on a machine with Chrome (`CHROME_BIN`/`CHROME`); coders of tasks that carry `[R]` rules make the `[U]`/`[F]` tests and `tsc` green and the lead returns `[R]` failures to them. Thresholds and deadlines are named constants in `rules.mjs`; waits poll to a deadline.

## 10. Spec rule to module to test

| Rules | Module(s) | Test | PR |
|---|---|---|---|
| R-01..R-04 | `registers.ts` | `registers.test.ts` | 1 |
| R-05, R-10 | `marks.tsx` (`Statement`, `Hallmark`; PR 2 with its first consumer and its only tests, DA O-2), `glyphs.ts` | render (PR 2, on the fixture) | 2 |
| R-06..R-09 | `hallmark.ts` | `hallmark.test.ts` | 1 |
| R-11..R-17 | `route.ts` | `route.test.ts` | 2 |
| R-18..R-21, R-23, R-24 | `frame.ts` | `frame.test.ts` | 2 |
| R-22 | `motion.ts` (`age`); `frame.ts` re-exports | `motion.test.ts` (literals), `frame.test.ts` (identity) | 1 |
| R-25 | `theme.ts` | `theme.test.ts` | 1 |
| R-26, R-27 | `index.css`, `docs/brand/palette.css` | `theme.test.ts` | 1 |
| R-28 | `index.css`, `.leaf` | render (body part PR 1, leaf part PR 2) | 1, 2 |
| R-29..R-35 | `index.css` | `theme.test.ts` | 1 |
| R-36, R-37, R-38 (CSS) | `public/fonts`, `index.css` | `guards.test.ts` | 1 |
| R-39 | fonts, `Frame.tsx` | render | 1 (fonts loaded, no CSP violation), 2 (type on screen) |
| R-40 | `glyphs.ts` | `glyphs.test.ts` (uniqueness, no hex, ids, excluded runes) | 1 |
| R-41 | `motion.ts` | `motion.test.ts` | 1 |
| R-42 | `index.css`, `ui.tsx`, all TSX | `guards.test.ts` | 1 |
| R-43, R-44 | CSS keyframes, `Moment`, `Scenarios.tsx` controls | render | 2 |
| R-45..R-49 | `shell.tsx`, `App.tsx`, `route.ts` | render | 2 |
| R-50 | `Placeholder`/`NotYet` fallback in `shell.tsx` | render | 2 |
| R-51 | `Scenarios.tsx`, `frameFixture.ts` | render + `guards.test.ts` (importer list) | 2 |
| R-52 | `shell.tsx` (`LiveRegion`), `Scenarios.tsx` | render | 2 |
| R-53..R-59 | `Frame.tsx`, `Scenarios.tsx`, `frame.ts` | render (logic in `frame.test.ts`) | 2 |
| R-60, R-61 | DOM order in `App.tsx`/`shell.tsx`; `index.css` focus rule | render; `guards.test.ts` (no `outline:none`) | 2 |
| R-62..R-64 | `index.css` shell section, `shell.tsx`, `Frame.tsx` | render at 390 | 2 |
| R-65, R-66 | all new files | `guards.test.ts` (explicit file list, negative fixtures) | 1, list grows in 2 |
| R-67, R-68 | `render/check.mjs` | the run itself | 1, 2 |

AC mapping: AC-1 R-01..05, AC-2 R-06..10, AC-3 R-12..17, AC-4..6 R-53..58, AC-7 R-22..24, AC-8 R-29..35, AC-9 R-41..44, AC-10 R-52, R-60..61, AC-11 R-62..64, AC-12 R-65..66, AC-13 R-45..49, AC-14 R-67.

## 11. Two PRs: ownership and order

Strictly serial (both edit `index.css`, `theme.ts`, `ui.tsx`; PR 2 needs PR 1's roles, runes and components). **PR 2 branches from `main` after PR 1 merges** (no stacking, no retargeting). Two branches: `story/st-203-g-tokens` (PR 1) and `story/st-203-g-shell` (PR 2); the story's single branch name `story/st-203-g-foundations-shell` is split in two (F-ARCH-8, naming only). Each PR is a draft until its local checks pass; `state.json` phases close in the PR that merges the story (PR 2).

**PR 1, C.1a, "tokens, fonts, glyphs, components"** (pilot stops: fonts, palette amendment, `ci`-less merge):
`public/fonts/**`; `src/index.css`; `src/theme.ts`; `src/theme.test.ts`; `src/gantt.test.ts`; `src/registers.ts` + test; `src/hallmark.ts` + test; `src/glyphs.ts` + test; `src/motion.ts` + test; `src/marks.tsx`; `src/ui.tsx`; `src/guards.test.ts`; `src/screens/Settings.tsx` (font picker); `render/check.mjs`; `package.json` (`render` script); `Makefile`; `docs/brand/palette.css`, `palette.md`. Commit order inside: red contrast tests, red unit tests + skeleton, tokens and fonts, components, palette amendment (last, after green). Evidence in body: `npm test`, `npm run build`, `npm run render` (R-28 body parts, R-43 scan, R-67 on Cockpit), fonts section (licence SIL OFL 1.1, ten files, 224,064 bytes, folder), wrong cases tried.

**PR 2, C.1b, "shell and frame"** (pilot stop: navigation):
`src/route.ts`, `src/route.test.ts`, `src/frame.ts`, `src/frame.test.ts`, `src/frameFixture.ts`, `src/shell.tsx`, `src/screens/Frame.tsx`, `src/screens/Scenarios.tsx`, `src/screens/AgentPanel.tsx`, `src/screens/Roadmap.tsx` (laws tab), `src/App.tsx`, `src/index.css` (appended section), `src/guards.test.ts` (file list), `render/check.mjs` (rules appended). Evidence: all of the above plus the six-plus screenshots listing (AC-14) and the `Fixture data` banner visible in each.

Neither PR touches `scripts/`, `.github/`, `.anvil/`, `crates/**/*.rs`: the judge stays green and no `ci-change` label is needed.

## 12. Risks

1. **Focus order vs R-60.** R-60 lists the Tab sequence as `places, project selector, list rows, …` but the header also holds environment pills, usage chips, presence chip, capture, bell and avatar. In natural DOM order they sit between the project selector and the list. Plan: assert the named controls as an ordered subsequence, not the exact sequence; the alternative (those controls after `main` in the DOM, placed on top by grid areas) breaks reading order. **F-ARCH-9.**
2. **Counters and badges.** `Sidebar` carries `LevelCount` (Cockpit), `ReviewBadge`, the inbox count and project counts. R-46 forbids counts only in the status line. Plan keeps the three existing counters on the matching place entry (Needs you, Work) and the inbox count inside the `More` menu item, reusing the existing components with no new logic; project counts are dropped with the project sub-tree. **F-ARCH-3.**
3. **`Badge` at 13 px** changes every old screen using it (11 px today): small layout shifts, no logic change. Mitigation: screenshot of Cockpit, Review, Settings before and after in PR 1.
4. **Tailwind v4 and `@theme inline`**: renaming theme ids touches the hue blocks and `.banner`; `gantt.test.ts` and `theme.test.ts` read `index.css` by regex, so a selector typo fails loudly (intended).
5. **CSP and font MIME** (DA O-5): covered. The runner serves `dist` with the product's CSP and MIME table, and R-39 (PR 1) fails if a face does not reach `loaded` or a `securitypolicyviolation` fires. No manual check against `anvil serve` is needed; the PR may note one optional smoke test.
6. **Chrome absent** on another machine: the runner prints a one-line install hint and exits non-zero; the PR evidence is then produced on the pilot's machine.
7. **Thin contrast margins** (attention 4.62 on stone band and leaf): any later hue tweak fails; intended (R-29).
8. **App.tsx merge hazard:** C.2 to C.6 add pages. Rule for them below.
9. **`.leaf` redefines roles:** any component that hard-codes a role from `:root` (instead of the inherited var) would escape the leaf; guarded by "no hex, roles only" (R-65).

## 13. What an `App.tsx` / `route.ts` integrator must know

- Adding a page: (1) `PAGES` (end of the list), (2) a row in `PLACE_OF` (compile error otherwise), (3) `PAGE_TITLE`, (4) an entry in `SCREENS` in `App.tsx`, (5) tests in `route.test.ts` (round trip row, place row). A screen with a frame uses `<Frame>`; it does not touch `shell.tsx`.
- Never build a hash by hand: `hashOf`/`href`. Never read `location.hash` outside `useRoute`.
- `sel` is an opaque id owned by the screen; `layer` and `at` belong to `Frame`. A screen puts its own params in `g`/`m` or asks for a new param here (one writer for the grammar).
- `Frame` contract (for C.2 to C.6): `{ id, title, status: ReactNode, actions: ReactNode, fixture?: boolean, layers: Record<1|2|3|4, ReactNode>, inspect?: ReactNode }`; it supplies the header, layer bar, scroll memory, focus handling and agent slot. C.3 replaces `Scenarios.tsx`'s layer content with real data; C.4 puts the editor in layer 4.
- `useAnnounce()` is the only way to speak to the live region; do not add another `role=status`.
- The Work tabs are a stopgap that C.5 replaces; `Needs you` hosts `Cockpit` until C.2 deletes it.
- Do not introduce single-key shortcuts without the setting (F-13). `AgentPanel`'s logic file `agentPanel.ts` is shared with A's streams: PR 2 touches only the `.tsx` placement.
- A's S-A1 `rev` change to `Story.tsx`/`progress.ts` reaches C through the stream C lead and lands after PR 2 (no overlap: neither PR edits those files).

## Flags for the pilot

Not decided here. The design assumes the recommendation in brackets.

- **F-ARCH-1 Role definitions in generic themes.** R-26 says each of the seven themes defines every role. To avoid repeating eight material hexes four times, material-only roles get `:root` defaults and the test merges `:root`. [Accept; otherwise 32 more declarations.]
- **F-ARCH-2 `--iron` role.** Added to R-26's list: the page ground differs per treatment (`#0A1622` g1/g3, `#ECE5D9` g2) and is not `stone` in g2. [Accept.] Also: R-26 gives no hex for `rule-engraved`, `bronze`, `gold`, `inlay`, `lintel`; they are taken from `kit.css` and `05-design-system.md` (bronze `#8C6D3F`, gold `#D4AF6A`, inlay `#A18153` forge / `#B79667` parchment, plates as P-5). Confirm as part of the palette amendment stop.
- **F-ARCH-3 Counters on place entries** (risk 2). [Keep Cockpit's `LevelCount` on Needs you, `ReviewBadge` on Work, inbox count in More; drop project counts.]
- **F-ARCH-4 Roadmap's Laws tab.** Removing it avoids two paths to Laws; it edits `Roadmap.tsx` (one line) and changes where an existing tab lives. [Remove.]
- **F-ARCH-5 Runner location and gate (Q-3).** `scripts/` is judge-red and needs a dedicated `ci-change` PR without `crates/` changes, so the runner lives in `crates/web/ui/render/` with `npm run render`. Alternative: a separate `ci-change` PR for `scripts/render-check.mjs` first (label set by Quentin alone), delaying PR 1. And: manual evidence only, or also in `make all`? [`render/` in the UI folder, `make ui-render` optional, not in `make all`.]
- **F-ARCH-6 Extra file `screens/Scenarios.tsx`.** The story names `Frame.tsx` and "a fixture module". [Keep the split so C.3 deletes a file.]
- **F-ARCH-7 `woff2` MIME.** `content_type()` serves fonts as `application/octet-stream`. One Rust line (`Some("woff2") => "font/woff2"`) fixes it but is out of C.1 (Rust, zone `Full` by omission, needs a test). [Ship without it, open a one-line follow-up.]
- **F-ARCH-8 Branch names.** Two branches instead of the story's one. [`story/st-203-g-tokens`, `story/st-203-g-shell`.]
- **F-ARCH-9 R-60 sequence** (risk 1). [Ordered-subsequence assertion; spec text amended by the specifier, not by the implementer.]
- **F-ARCH-10 Leaf width in all treatments.** The story gives 860 px for G3 only; `.leaf` has the same max-width in g1 and g2 for consistency. [Same width everywhere.]
- **F-ARCH-11 Avatar menu Settings link.** `Settings` would exist in More and in the avatar menu (a link duplicate, R-48 only inspects `nav` landmarks and More). [Remove it from the avatar menu, keep the Touch ID close action.]
- **F-ARCH-12 Prototype hallmark word `respected`.** `kit.js` maps `respected` to struck; R-06 does not list it. Unknown words stay unstruck (safe), but if B's/A's vocabulary serves `respected`, the table needs a row (F-02 confirmation with A before the skeleton).
- Carried from the specs and unchanged: F-01 (font picker removal), F-02, F-03 (verdigris never text), F-04 (no agent entry outside a frame; plan decision D-19: a capability regression until C.2..C.6), F-05 (navigation words, project sub-tree removal), F-06, F-07, F-08, F-09 (`motion.ts` chosen), F-10, F-11, F-12, F-13, F-14 (768 px), F-15, F-16 (Fixture controls), F-17 (`forge`/`parchment` selectors kept in `palette.css`), F-18 (static `Loading`).
