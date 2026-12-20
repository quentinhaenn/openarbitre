# ST-203 review

## PR 1 (C.1a)

Reviewed: `git diff $(git merge-base HEAD origin/main)..HEAD -- crates docs/brand Makefile` at a6e04d5c (branch `story/st-203-g-tokens`). Skills run: reviewer, ponytail-review.

**Verdict: ready** (no blocker, no major; four minors and the ponytail notes below).

### Checks run

| Check | Result |
|---|---|
| `npm test` (crates/web/ui) | 663 tests, 663 pass, 0 fail |
| `npx tsc --noEmit` | clean |
| `npm run build` | ok (500 kB chunk warning only, pre-existing) |
| `npm run render` | PASS R-28, R-28b, R-39, R-42, R-67; exit 0 |
| Leftovers after render | no `anvil-render` / headless Chrome process; profile dir removed; screenshot dir kept on purpose (printed) |
| `package-lock.json` / dependencies | unchanged; `package.json` gains only the `render` script; Makefile gains `ui-render` |
| Fonts | exactly 10 woff2 + `OFL.txt` (7510 B, "SIL OPEN FONT LICENSE"); sizes and `wOF2` magic pinned by the R-36 test (224,064 B total) |
| Wrong case tried | not re-run by this review (test files are out of bounds); the guards carry their own negative fixtures (R-66 test) and the R-68 test pins every `rules.mjs` threshold, so loosening one fails `npm test` |

### Conformity

- **Palette amendment (D-2 / R-27 / pilot approval):** `docs/brand/palette.css` adds verdigris #4A7068, plates #5B4426 #3A2B17 #2C2112, term-ground #08121D, leaf-ground #ECE5D9, leaf-inset #F4EFE6, leaf-rule #D5CDC0 at `:root`, and per theme bronze, gold, inlay, rule-engraved, lintel, rule-under (parchment: inlay #B79667, rule-under #FFFFFF; forge: inlay #A18153, rule-under #08121D). Additions only; no existing key changed (diff is +20 lines, 0 removed). `palette.md` states the edge rule, verdigris as material only, and parchment=g2 / forge=g1. Test R-27 compares palette.css and index.css tokens.
- **Leaf `--rule-engraved` (T-9):** redeclared on `html[data-theme=g3] .leaf` so the leaf's `--rule` / `--rule-under` resolve locally (a custom property holding `var()` is resolved on the element that declares it). Proven in the browser by render R-28b (leaf value `0 0 0 1px #D5CDC0, 0 1px 0 1px #FFFFFF`, differs from `<html>`), and in `theme.test.ts` (R-27 leaf test). The last commit normalises Chrome's short hex in R-28b; fine.
- **Tokens R-25..R-38:** theme ids g3/g1/g2 first, old ids not migrated; every role defined per treatment; text/rim/diff/terminal/plate contrast tests use literal spec ratios with a 0.006 rounding tolerance and a floor (4.5 text, 3 rim); a negative case (g2 attention) is asserted to throw. Verdigris tested as below 4.5:1 as text (3.15 on g1) and guarded against `color: var(--verdigris*)` in CSS. Type scale, font roles with generic fallbacks, no weight above 500, no size under 13 px (12 for gutters), `font-display: swap`, no remote font: all asserted with literals.
- **R-65:** guard file list derived from `zones.toml` Gen entries (minus `theme.ts`, the data table). No hex or palette name found in any `.tsx` by grep either. Settings still reads `t.bg` / `t.accent` from `theme.ts` (data table, allowed).
- **Decisions:** font picker removed cleanly (`FONTS`, `data-font`, `"cv11"` gone, asserted by F-01 test; `Key` narrowed to `'theme'`); Settings keeps the Theme field with `flex-wrap`; `Card` is hairline (`border-rule`, no shadow) per C-AR-1; old screens compile (tsc) and Settings and Cockpit render non-blank in all treatments (R-67).
- **Render runner:** plumbing in `check.mjs`, every threshold in `rules.mjs` (named constants, pinned by R-68). CSP string `default-src 'self'; img-src 'self' data:; frame-ancestors 'none'` and `X-Content-Type-Options: nosniff` match `crates/cli/src/serve/expose.rs:84-86`; the type table matches `routes.rs content_type()` entry for entry (including the missing `woff2` arm, so fonts are served as `application/octet-stream` exactly as in the product; Chrome accepts it, R-39 passes under that CSP). Chrome launched with `spawn(path, argv[])`, no shell, so no command injection; `--chrome` / `--url` are local operator arguments. Cleanup kills only the pid it started (SIGTERM then SIGKILL after 3 s), removes the mkdtemp profile, closes the server with `closeAllConnections`; handlers on SIGINT/SIGTERM/uncaughtException.
- **Comments:** one-line style respected in the TS/CSS; the longer header of `rules.mjs` documents the page API (acceptable, it is the contract the runner implements).

### Findings

- **[MINOR] M-1 static server path check** (`render/check.mjs`, `serveDist`): `file.startsWith(normalize(distDir))` has no trailing separator, so a sibling such as `dist-x/` would pass the prefix test; `decodeURIComponent` on a malformed `%` escape throws inside the request handler (hits `uncaughtException`, aborting the run); a directory path passes `existsSync` and then `readFileSync` throws EISDIR. Traversal out of `dist` itself is not possible (`normalize` collapses `..` and the prefix holds) and the server binds 127.0.0.1 on an ephemeral port, serving only during a run, so this is a dev tool robustness point, not a vulnerability. Fix when next touched: compare with `normalize(distDir) + sep`, wrap decode in try/catch to 404, and test `statSync(file).isFile()`. Not changed here (file is the story session's; no blocker).
- **[MINOR] M-2 `--rule-under` on the four non-story themes** (`index.css` `:root`): `light`, `tokyo`, `dracula`, `solarized` inherit the g1 default `--rule-under: #08121D`, so on `light` and `solarized` an engraved rule would draw a dark lower line. No component uses `--rule-engraved` yet (grep: none outside `index.css`), so nothing renders wrong today. Before PR 2 uses it, either give those themes a `--rule-under` (the ground colour of the theme) or confirm the engraved rule is g1/g2/g3 only.
- **[MINOR] M-3 render screenshots accumulate** in `$TMPDIR/anvil-render-shots-*` (printed, deliberately kept, never removed). Acceptable; mention in the PR body.
- **[MINOR] M-4 no direct test of `check.mjs` helpers** (`serveDist` headers, `findChrome` order, `cleanup`). The CSP/MIME mirroring is verified only by R-39 passing and by this review; nothing fails if `CSP` drifts from `expose.rs`. Consider one `node --test` that spawns `serveDist` and asserts the three headers and a `.wasm` type (PR 2, or follow-up).

### Ponytail findings

- `theme.ts:L36 setPref`: shrink: `CHOICES[key]?.some(...)` — the `?.` is dead now that `Key` is only `'theme'`; drop it (and `CHOICES`/`Key` generality: `THEMES` can be used directly), -3 lines.
- `motion.ts`, `glyphs.ts`, `hallmark.ts`, `registers.ts`: yagni by the letter: four new modules with no importer in PR 1 (only their tests). They are plan tasks consumed by PR 2 screens (04_plan), so kept; check PR 2 actually imports each, otherwise delete.
- `index.css` `:root` carries the g1 values as "material defaults" and `html[data-theme=g1], html[data-theme=g3]` repeats the dark set: the `.leaf` block restates 20 literals. Acceptable (spec R-26 wants literal roles, tests read them), no change.
- `check.mjs`: lean for what it does; 148 lines, no dependency, global `WebSocket`. Nothing to cut.

net: -3 lines possible.

### Specs coverage (PR 1 rules)

R-25..R-38, R-36/R-37 (fonts), R-39, R-42, R-65..R-68 are each covered by a test or render rule that fails on a wrong value (literal hex and ratios, byte sizes, face count, negative fixtures). Rules R-01..R-09 and R-22/R-41 modules (registers, hallmark, glyphs, motion) have their own tests (63 tests in those files within the 663). PR 2 rules (R-43, R-52, R-56, R-62, leaf and frame renders) are out of scope here.

## PR 2 (C.1b)

Reviewed: `git diff $(git merge-base HEAD origin/main)..HEAD -- crates docs/brand Makefile` at 7ec6be53 (branch `story/st-203-g-shell`), against 01_story, 02_specs (with Amendments), 03_archi, 04_plan, 05_da_review. Skills run: reviewer, ponytail-review.

**Verdict: ready, after the two blocker fixes below (made in this review's commit; no blocker left).** Two majors and four minors remain for the lead to triage.

### Checks run

| Check | Result |
|---|---|
| `npm test` | 727 tests, 727 pass (before and after the fixes) |
| `npx tsc --noEmit` | clean (before and after) |
| `vite build` then `npm run render` | PASS R-05, 10, 28c, 39b, 42, 43..64, 67, 67b (all 29 rules), also re-run after the fixes |
| `package.json` / lock | no change in PR 2 (the `render` script is PR 1's); no new dependency |
| Leftovers | screenshot temp dirs deleted; no Chrome of this run left. One headless Chrome (pid 46337, up 1 d 19 h, profile `cdp-*`) is not from this run and was left alone |
| Wrong case tried | not re-run (test files out of bounds); the two fixes below were checked by `parseRoute('#/cockpit/%E0%A4%A')`, which threw `URI malformed` before and returns the raw segment now |

### Blockers (fixed here, non-test files only)

- **[BLOCKER, fixed] B-1 malformed percent escape crashes the app** (`route.ts` `parseRoute`): `decodeURIComponent(project)` throws `URIError` for `#/cockpit/%E0%A4%A`; `useRoute` runs in render, there is no error boundary, so the page goes blank. Pre-existing, but R-12 and the route-grammar review ask for hostile strings. Fix: a `decode` helper falling back to the raw segment.
- **[BLOCKER, fixed] B-2 hostile `sel` crashes the list focus effect** (`screens/Scenarios.tsx`): `querySelector('[data-sel="' + prev + '"]')` with `prev` the previous `sel`; a `sel` holding `"` or `]` (e.g. `#/scenarios?sel=%22%5D%5B`), then "Back to the list", throws `SyntaxError` in an effect and unmounts the app. Fix: `CSS.escape(prev.current)`.
- The tests have no hostile case for either (route.test covers `#/constructor`, `#/__proto__` only). Suggest one test each in the next touch of `route.test.ts` (not added: tests out of bounds).

### Findings

- **[MAJOR] M-1 `useMinute` is dead** (`marks.tsx:59`): exported, no importer, not tested; the `agent-active` still is static in the fixture. Delete it (-8 lines), or wire it when C.2 shows a live agent. Same for `Glyph = Rune` alias (below).
- **[MAJOR] M-2 R-52 "actions send nothing" has known gaps (judged; the late edit is sound but weaker than the spec's wording).** It now counts (a) non-GET `fetch` calls via a wrapper installed after load and (b) resource entries whose URL does not match `/api/|/favicon`. Meaningful because every engine read and write in `api.ts` is `POST /api/<path>`, so a fixture action that called the engine is caught by (a). Gaps: (1) a `GET /api/...` is invisible, so a fixture action that fired `/api/changes?since=` or any future GET read passes; (2) only `window.fetch` is wrapped: `XMLHttpRequest`, `sendBeacon`, WebSocket and EventSource are not seen (resource timing sees XHR, but not under `/api/`); (3) the wrapper is installed after the first load, so a request made during load is outside the window (correct on purpose); (4) the failure message lists `after.slice(before)`, which is wrong if the two sets reorder (cosmetic). Suggest: also record GET `/api/` calls made between the action click and the settle (wrapper log, not resource timing), dropping only the known `/api/changes` poll by exact path.
- **[MAJOR] M-3 R-46 depends on the engine being down** (`rules.mjs`): the new wait is for the text `not answering`. That holds only because the runner serves `dist` with no `/api`; against a live engine (`--url` is a supported flag, R-68) the rule would time out with the misleading message "settles on not answering". It is a sound fix for the race (store goes loading, briefly live, then down) and the rest of the runner already assumes no engine, but the constraint should be stated in the rule's comment or the `--url` doc; otherwise accept `answering|not answering` after `loading` ends.
- **[MINOR] m-1 `role="menu"` without arrow-key handling** (`shell.tsx` More): the roles promise menu keyboard behaviour; only Tab and Esc work. Use plain list semantics (drop `role=menu`/`menuitem`) or add Arrow/Home/End. R-45 only asks for Esc and focus return, so not a spec failure.
- **[MINOR] m-2 Work tabs are 32 px high** (`WorkTabs`, `py-1.5` on 14 px text); the 44 px floor (R-62) is asserted for the places bar only, so this passes, but they are the main navigation of Work at 390. Add `min-h-11` on narrow.
- **[MINOR] m-3 single-key shortcuts**: C.1 adds none (checked: the new files have no `keydown` outside Esc in the More menu). The F capture key (`isCaptureKey`, App.tsx) and the Inbox `j/k/x/s/b/d` triage are pre-existing and remain; D-23/F-13 says the "off" setting arrives with C.2. Keep it in the hand-off list (plan T-18).
- **[MINOR] m-4 integrator surface for C.2..C.6** (archi 13): `App.tsx` keeps a page switch plus the `agent` state; new pages must add a `PAGES` entry, a `PLACE_OF` entry (typed `Record<Page, Place>`, so tsc forces it), a `PAGE_TITLE` entry and a `screen` map row; the five lists are all in `route.ts` plus one map in `App.tsx`. `hashOf` only keeps `project` for pages in `WITH_PROJECT`; a new place entry that needs the project must be added there. The `AgentSlot` context is the one owner of "which panel is open"; any new opener must go through `useAgent()` (and refocus its own button on close, as StatusLine and Frame do). State this in the PR body.

### Conformity

- **Navigation mapping, exactly and nothing more:** Needs you = Cockpit; Work = Review (entry), tabs Review / Agents / Roadmap (`WORK_TABS`); Laws and Knowledge host the old screens; More = Settings, Inbox, Scenarios, Agenda, Projects, Terminals (a button that toggles the dock); the project sub-tree is replaced by a `select aria-label="Project"` in `ScopeFilter` (sets scope and route through `followRoute`); counters kept (Needs you `LevelCount`, Work `ReviewBadge`, Inbox in More); Roadmap's Laws tab removed (guard + Roadmap.tsx); Settings out of the avatar menu (guard on the `Avatar` slice); bubble removed (`AgentBubble`/`Agent chat` absent everywhere); status-line `Agent` button; two panel openers exclude each other through one `AgentSlot` state (a second opener replaces the first; Frame's unmount clears only its own slot). No new page or setting beyond `laws` and `scenarios` in `PAGES`.
- **Old pages and hashes (R-49, R-11):** render R-49 loads every page and checks place and heading; `LEGACY` (`overview, needs, today, prs, progress, sessions`) still resolves, now through `Object.hasOwn` so `constructor`/`__proto__` fall to `cockpit` (verified).
- **Route grammar safety:** `PAGES.find` plus `hasOwn` for legacy; `sel` is any string but is only compared by equality (`r.sel === f.id`), used as a `Map` key (`rememberLayer`), and written through `encodeURIComponent` in `hashOf`; `l` accepts `^[1-4]$` only; `at` accepts `^[1-9]\d*-[1-9]\d*$` and only at layer 4; `href`/`hashOf` output is always `#/...`. Two crash paths found and fixed (B-1, B-2). `history.state` use: `replaceState({...state, scroll, focus})` with no URL (keeps the hash), read back with `typeof` checks, so a foreign state is ignored.
- **A11y basics:** one `[data-live-region]` (`role=status`, `aria-live=polite`, `sr-only`) in `shell.tsx`, the toast is `aria-hidden` and announces through `useAnnounce` (guard test); focus ring is the global `:where(button, a, [tabindex], ...):focus-visible` (2 px, `--action`; R-61 PASS in g1/g2/g3); keyboard path R-60 PASS; places entries `min-h-11`, `min-w-[72px]`, 13 px (R-62 PASS); `prefers-reduced-motion` and `no-anim` still gate every animation (R-44 PASS); the 13 px floor is asserted by R-28c/R-62 (`FONT_FLOOR_PX`).
- **Guards:** no `style=` / `<style>` in the new components (guard + grep), no hex/`rgb(`/palette names in `.tsx` (grep clean; R-65 test covers `PR2_FILES` through `zones.toml`).
- **Rules R-05, R-10..R-24, R-39b, R-43..R-64, R-67b:** each has a unit test (R-05, R-10 marks/registers; R-12..R-24 in `route.test`/`frame.test`) or a render rule that asserts literal text, counts or geometry and fails when the DOM is wrong; the runner id list is pinned by the guards test, so a dropped rule fails `npm test`. R-67b renders 12 images and checks they are not blank. No rule in the list lacks a check.
- **PR 1 modules each imported (04_plan, PR 1 review):** `registers` (marks, Scenarios), `hallmark` (marks), `glyphs` (marks), `motion` (marks, frame, Scenarios, fixture); pinned by a guard test. `frameFixture.ts` has exactly one importer (`Scenarios.tsx`).
- **M-2 of PR 1 (generic themes declare `--rule-under`):** done for light, tokyo, dracula, solarized, each equal to its own `--bg`.
- **`backwards` fill-mode on the moment animations:** correct and an improvement over `both`. All five end states equal the element's natural style (quench ends on ink, `strike`/`draw` end at `scale(1)`, `ask-in` ends on a transparent shadow, `fade` on opacity 1), so nothing needs to persist; `both` would have left a `transform` (stacking context) and a shadow on the element after the animation. The still text carries the information in every mode. R-43 and R-44 PASS.
- **Zones:** new files are `Gen` entries in `zones.toml`; no frozen-contract file touched.

### Ponytail findings

- `marks.tsx:L59-66 useMinute`: delete: dead, no importer. Nothing replaces it (-8 lines).
- `marks.tsx:L17 export const Glyph = Rune`: shrink: two names for one function, used by Scenarios (`Glyph`) and shell (`Rune`). Use one name (-1 line, one fewer concept).
- `shell.tsx` `ENTRY` and `index.css` `nav[aria-label="Places"] a, ... button`: shrink: padding and colour are set in both Tailwind classes and the CSS block; keep one (the CSS block already covers rail and bar).
- `route.ts`: `PLACE_ENTRY` and `PLACE_OF` and `WORK_TABS` and `PAGE_TITLE` are four tables over the same page list; acceptable (typed `Record<Page, ...>` forces completeness), no cut.
- `shell.tsx` `More` `role=menu`: yagni, see m-1.
- `frameFixture.ts`: 89 lines of invented data, deleted by C.3 by design (R-51); keep.
- `Frame.tsx`: `FOCUSABLE` index-based focus memory is the heaviest piece (about 20 lines) but needed for R-60 on back; no cut.

net: -10 lines possible.
