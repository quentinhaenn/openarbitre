# Implementation plan — ST-203 (MVP C.1): foundations and the G shell

Inputs: `01_story.md`, `02_specs.md` (R-01..R-68, F-01..F-18), `03_archi.md` (module map, sections 4 to 11, F-ARCH-1..12), `zones.toml` (all `Gen`), `.ctdd/cadre/mvp/workshop/07-breakdown.md` C.1, `.ctdd/cadre/mvp/execution.md` (mandatory stops, delegation). Language: English. No Rust, no `docs/contract/`, no new dependency, no `scripts/` or `.github/` change (the judge stays green, no `ci-change` label).

Defaults assumed until the pilot answers ("Decisions needed" below): every recommendation of the story's Q-1..Q-5 and of F-ARCH-1..12.

## Two PRs, strictly serial

| PR | Branch | Unit | Pilot stops before merge |
|---|---|---|---|
| 1 | `story/st-203-g-tokens` | C.1a tokens, fonts, glyphs, runner | fonts (vendored files), `palette.css` amendment |
| 2 | `story/st-203-g-shell` | C.1b shell, frame, marks | navigation (places, bubble removed, Roadmap Laws tab) |

PR 2 branches from `main` after PR 1 merges (no stacking). `state.json` phases close in PR 2. Both PRs open as drafts, ready when their local checks pass.

## Test-first split (AGENTS.md, `docs/decisions/tests-first-coder.md`)

- **Story session** (Sonnet) writes, per PR: the red tests (`*.test.ts`, extensions of `theme.test.ts`, `gantt.test.ts`, `guards.test.ts`) and the skeleton (signatures, tables with fail-safe fallbacks, empty CSS role names, stub components that throw or render nothing), and the render rules and their thresholds in `render/rules.mjs` (named constants; runner plumbing lives apart in `render/check.mjs`).
- **Fresh coder** (Haiku for mechanical tasks; Sonnet for T-8, T-9, T-13, T-14, T-16 which carry layout judgment) makes them green **without touching a test file**; a test it finds wrong is reported, not edited. Brief per task below; the coder reads only what the brief points to.
- **Guard on return:** the dispatching session runs `git diff --name-only <start>..HEAD` and rejects any diff by the coder in a `*.test.ts` file or in `render/rules.mjs` (rules and every threshold); plumbing changes go in `render/check.mjs` only. `[R]` rules are run by the lead (Chrome needed); a coder greens `[U]`/`[F]` and `tsc` and gets `[R]` failures back from the lead.
- **Wrong case tried** (AGENTS.md): per task, one deliberate break (inverted condition, wrong literal, dropped role), watched red, noted in the PR body.
- `.test.ts` only: `node --test` strips types but cannot load `.tsx`, so logic stays in pure `.ts`; components only look a value up.

## Tasks

Status is mirrored in `state.json` `tasks` (`todo|in_progress|done|blocked`, `note`, `at`, `started`, `pr`). All start `todo`.

### PR 1 (C.1a)

**T-1 Red tests, PR 1** — `pr: 1`, status `todo`, owner story session. Depends: none.
- Rules: R-01..04, R-06..09, R-22 (literals, in `motion.test.ts`), R-25..R-27, R-29..R-35, R-36..R-38, R-40, R-41, R-42, R-65, R-66. R-36 is a file rule (`public/fonts/`) so it stays red until T-5; R-27 stays red until T-9 (the two expected reds of PR 1). R-65's file list derives from `zones.toml` (no list to maintain).
- Files: `src/registers.test.ts`, `hallmark.test.ts`, `glyphs.test.ts`, `motion.test.ts`, `theme.test.ts` (extended), `gantt.test.ts` (ids `g1`, `g2`, `g3`), `guards.test.ts` (new).
- Reuse: `lum`/`ratio`/`vars` in `theme.test.ts` (extended per archi 4.3: full selector, 8-digit hex, `:root` merge); `ageWords` from `orchestrator.ts`; add a small alpha-over-surface compositing helper in `theme.test.ts` (R-31 composites tints; none exists). Literal expected values copied from the specs; one invalid or boundary case each (`constructor`, `__proto__`, `l=02` style inputs belong to PR 2).
- Commit order (R-35): red contrast tests first, before any token.

**T-2 Skeleton, PR 1** — `pr: 1`, `todo`, story session. Depends: T-1.
- Files: `src/registers.ts`, `hallmark.ts`, `glyphs.ts`, `motion.ts` (typed tables, fallback rows, `// TODO` bodies where logic is needed), `theme.ts` type shape. (`marks.tsx` skeleton moved to T-12.)
- Reuse: archi 3 fail-safe pattern (`Object.hasOwn` on a frozen table, three lines, no helper).

**T-3 Registers, hallmark, motion logic green** — `pr: 1`, `todo`, fresh coder. Depends: T-2.
- Rules: R-01..04, R-06..09, R-22, R-41. Files: `registers.ts`, `hallmark.ts`, `motion.ts`. Reuse: `ageWords` (`orchestrator.ts`); `age(secs) = ageWords(secs) ?? 'just now'`.
- Open item before the table is final: F-ARCH-12 (`respected`), confirm with A's vocabulary.

**T-4 Glyph data green** — `pr: 1`, `todo`, fresh coder. Depends: T-2.
- Rules: R-40. File: `glyphs.ts` (path strings, `viewBox`, 16 px grid, no hex, no JSX). Source of shapes: `.ctdd/cadre/mvp/workshop/06-prototypes/` (kit); read, not imported.

**T-5 Vendor fonts and `@font-face`** — `pr: 1`, `todo`, fresh coder. Depends: T-1; **PILOT STOP 1 (fonts) answered first**.
- Rules: R-36, R-37, R-38 (roles, scale, floor, no weight above 500).
- Files: `crates/web/ui/public/fonts/*.woff2` + `OFL.txt` (byte copy from `.ctdd/cadre/mvp/workshop/06-prototypes/fonts/`, then `cmp` each), `src/index.css` (10 `@font-face`, `@theme` font roles, `.t-*`, `.runhead`). Delete: Inter feature settings, `data-font` rules.
- Not touched: Rust (`woff2` MIME, F-ARCH-7 follow-up).

**T-6a Tokens, treatments, theme ids** — `pr: 1`, `todo`, fresh coder (Sonnet). Depends: T-1 (no fonts needed: fonts stop does not block it).
- Rules: R-25..R-35, R-28 (CSS side), R-65. Files: `src/index.css` (roles, `html[data-theme=g1|g2|g3]`, `html[data-theme=g3] .leaf` role values, which R-29..R-34 read, `:root` material defaults, hue blocks renamed, motion keyframes, `.banner` rule; no `.leaf` element yet), `src/theme.ts` (`THEMES` order `g3, g1, g2, light, tokyo, dracula, solarized`; `FONTS` removed, `Key` narrowed), `src/screens/Settings.tsx` (font picker removed).
- Value source: the R-26 table in `02_specs.md` and archi section 4 (the new hexes, verdigris, stones, plate bronzes, leaf, are **not** in `palette.css` until T-9; `kit.css` for `bronze`, `gold`, `inlay`, `rule-engraved`, `lintel`). Existing `forge`/`parchment` blocks are renamed, not rewritten; `pref()` default-is-first rule.
- Exit: all tests green **except R-27** (palette drift), which stays red until T-9 and is the only expected red. The amendment is not yet applied.

**T-6b Type roles and scale** — `pr: 1`, `todo`, fresh coder (Sonnet). Depends: T-5 (fonts stop answered), T-6a.
- Rules: R-37, R-38 (CSS side). Files: `src/index.css` (`@font-face` blocks live in T-5; here the `--font-*` roles, `.t-*` scale, `.runhead`, 13 px floor, Inter feature settings and `data-font` rules deleted).
- Exit: all tests green except R-27.

**T-7 Reduced `Card`, `Badge`, static `Loading`** — `pr: 1`, `todo`, fresh coder. Depends: T-1.
- Rules: R-42, R-65, R-66. File: `src/ui.tsx` (`Card` hairline, `Badge` 13 px, `Loading` skeleton text `Loading…`). The marks (`marks.tsx`) moved to PR 2 as T-7b (DA O-2): they had no PR 1 test and no consumer.

**T-8 Render runner and PR 1 rules** — `pr: 1`, `todo`, runner plumbing: Sonnet coder; rules: story session. Depends: T-5, T-6a, T-6b.
- Rules: R-28 (body variant on `#/settings`), R-39 (fonts variant: ten faces `status === 'loaded'`, no `securitypolicyviolation`), R-42's CSS scan of `document.styleSheets` (not R-43, which needs the PR 2 fixture), R-67 (PR 1 variant: `#/settings` in g3/g1/g2 at 1440 and 390, plus Cockpit as before/after witness), R-68 (cleanup).
- Files: `crates/web/ui/render/rules.mjs` (rules, **all thresholds as named constants**, written red by the story session; a coder never edits it) and `render/check.mjs` (plumbing: serves `dist` itself with `node:http`, adding the product CSP and `nosniff` and the `content_type()` table of `crates/cli/src/serve/routes.rs`, `/api/*` 404; Chrome via `CHROME_BIN`/`CHROME`/macOS path; CDP; poll-to-deadline helper; cleanup), `crates/web/ui/package.json` (`render` script), `Makefile` (`ui-render`, optional). No dependency. Reuse: Node global `WebSocket`/`fetch`; check `scripts/tools.env` Node major first.
- Who runs `[R]`: the lead, on a machine with Chrome. The coder of this task makes the runner start and the plumbing work; for rules, it reports a failure it cannot explain.

**T-9 Palette amendment (last commit of PR 1)** — `pr: 1`, `todo`, story session. Depends: T-6a and T-6b green except R-27; **PILOT STOP 2 (palette amendment)**.
- Rules: R-27. Files: `docs/brand/palette.css`, `docs/brand/palette.md`. Exactly the keys listed in D-2 and C-AR-1's edge rule (R-27 pins the list); `forge`/`parchment` selectors kept (F-17).

**T-10 PR 1 checks and evidence** — `pr: 1`, `todo`, lead. Depends: T-1..T-9 (T-7b is PR 2).
- Run section "Local checks". PR body: results, fonts section, wrong cases tried, before/after screenshots of Cockpit, Review, Settings (Badge 13 px, archi risk 3; the evidence page is Settings, populated without the engine), the CSP and font MIME are covered by R-39, no manual check. `state.json`: T-1..T-10 `done` inside this PR.

### PR 2 (C.1b) — starts after PR 1 is merged

**T-11 Red tests, PR 2** — `pr: 2`, `todo`, story session. Depends: PR 1 merged.
- Rules: R-11..R-21, R-23, R-24 (R-22 literals are in `motion.test.ts`, PR 1; here only the `frame.age === motion.age` identity); render rules R-05, R-10, R-39, R-43/44 (fixture), R-45..R-64. Files: `src/route.test.ts` (rewritten; the old page-list test is not an authority), `src/frame.test.ts`, `src/guards.test.ts` (R-65 derives its list from `zones.toml`, so no list to extend; R-51 importer, R-61 no `outline:none`), `render/rules.mjs` rules (thresholds as constants). The amended text of R-60 (D-13) exists before these tests are written.

**T-12 Skeleton, PR 2** — `pr: 2`, `todo`, story session. Depends: T-11.
- Files: `src/frame.ts` (signatures), `src/route.ts` (types `Place`, `PLACE_OF: Record<Page,Place>`), `src/frameFixture.ts` (typed data shell), `src/shell.tsx`, `src/screens/Frame.tsx`, `Scenarios.tsx` (stubs), `src/marks.tsx` (component signatures, moved from PR 1). Plus a **probe**: load each old page of R-49 with the engine down and list uncaught errors, before T-14, so a first red run is not blamed on the shell.

**T-7b Marks** — `pr: 2`, `todo`, fresh coder. Depends: T-12, T-4, T-3.
- Rules: R-05, R-10 (their render rules are red from T-11), R-65. File: `src/marks.tsx` (`Rune`, `Glyph`, `Statement`, `Hallmark`, `Moment`, `useMinute`). Reuse: `glyphs.ts`, `registerOf`, `hallmarkOf`, `stillOf`, `loadPhase`. First consumer: `Frame.tsx` (T-15).

**T-13 Pure logic green: route and frame** — `pr: 2`, `todo`, fresh coder (Sonnet). Depends: T-12.
- Rules: R-11..R-24. Files: `src/route.ts` (grammar `?g&m&sel&l&at`, `layerOf` fallback, `LEGACY` and `WITH_PROJECT` untouched, `PLACE_ENTRY`, `WORK_TABS` derived), `src/frame.ts` (`LAYERS`, `layerOf`, `rememberLayer`, `openLayer`, `showInSource`, `backFromSource`, `outputInfo`, `provenanceOf`, re-export `age`). Reuse: `hashOf`/`href`/`useRoute`, `age` from `motion.ts`. `hashOf` stays the only hash builder.

**T-14 Shell composition** — `pr: 2`, `todo`, fresh coder (Sonnet). Depends: T-13; **PILOT STOP 3 (navigation)** and **D-19 (agent entry outside a frame)** answered.
- Rules: R-45..R-52, R-60, R-61. Files: `src/shell.tsx` (`Places`, More menu, `WorkTabs`, `StatusLine`, `LiveRegion`, `useAnnounce`, `useNarrow`), `src/App.tsx` (composition; `Sidebar`, `NavItem`, `TITLE` removed; `SCREENS` gains `laws`, `scenarios`; toast text routed through `useAnnounce()` and the toast `div` loses its `role`, kept as visual only (DA O-6, archi 7); single `[data-live-region]`), `src/screens/Roadmap.tsx` (drop `laws` tab, F-ARCH-4), `src/screens/AgentPanel.tsx` (bubble removed, slot placement only; `agentPanel.ts` untouched).
- Reuse: `LevelCount`, `ReviewBadge`, `NotYet`/`Placeholder`, `TerminalDock`, `useScope`, `useSelection`, `Modal`, `Button`.

**T-15 Frame, Scenarios, fixture** — `pr: 2`, `todo`, fresh coder (Sonnet). Depends: T-13, T-7b.
- Rules: R-05, R-10, R-39, R-43/44, R-53..R-59, R-64. Files: `src/screens/Frame.tsx` (header, layer bar as `<a href>` links, history-state scroll and focus, Inspect and agent slots), `src/screens/Scenarios.tsx` (list, four layers, `Fixture controls`, labelled fixture), `src/frameFixture.ts` (decision, S1..S3, U1, Q1, two outputs, provenance; no network). Reuse: `Statement`, `Hallmark`, `Moment`, `frame.ts`.

**T-16 Shell CSS and 390 px** — `pr: 2`, `todo`, fresh coder (Sonnet). Depends: T-14, T-15.
- Rules: R-62..R-64, R-61 (focus ring), R-28 (leaf part). File: `src/index.css`, one delimited section `/* Shell (C.1b) */` (rail/bar, list/frame grid, frame, Depth bar, Inspect, status line). No inline style, no `<style>`.

**T-17 Render rules green and screenshots** — `pr: 2`, `todo`, lead. Depends: T-14..T-16.
- Rules: R-45..R-64, R-67. File: `render/rules.mjs` and `render/check.mjs` (rules already written red in T-11; the lead fixes plumbing in `check.mjs` only and never loosens a constant in `rules.mjs`: that needs a spec change). Six or more screenshots of the frame (g3/g1/g2 x 1440/390) with the `Fixture data` banner visible.

**T-18 PR 2 checks, review, evidence** — `pr: 2`, `todo`, lead. Depends: T-17.
- Section "Local checks"; phase 8 review (reviewer and ponytail-review, `07_review.md`); `state.json` phases closed; hand route changes rule (archi 13) recorded for C.2..C.6.

## Dependencies and order

```
PR 1: T-1 -> T-2 -> {T-3, T-4}
      T-1 -> T-6a ; T-1 -> T-7
      T-1 -> [fonts stop] -> T-5 -> T-6b ; T-6a -> T-6b
      T-5 + T-6a + T-6b -> T-8
      T-6a/T-6b green except R-27 -> [palette stop] -> T-9 -> T-10 -> merge PR 1
PR 2: T-11 -> T-12 -> {T-13, T-7b}; T-13 -> [navigation stop, D-19] -> T-14 -> T-16
                     T-13 + T-7b -> T-15 -> T-16 -> T-17 -> T-18 -> merge PR 2
```
T-3 and T-4 run in parallel (disjoint files); T-14 and T-15 can run in parallel only if they do not both edit `index.css` (they do not: CSS is T-16).
Merge order: PR 1, then PR 2. Merge commit, never squash; `main` merged into the branch first; `anvil diff summarize` before push; the orchestrator merges. Downstream: C.2..C.6 start from PR 2's merge; C.4's CodeMirror spike (ST-205) is independent.

## Pilot stops

All three are asked in one batch up front, with the decisions below, so none is a mid-story wait; each answer is needed only before the task it gates.

1. **Fonts**: 10 vendored woff2 + `OFL.txt` (execution.md stop 2). Asked before T-5. Text at the end of this file.
2. **Palette amendment** to `docs/brand/palette.css`/`palette.md`: asked before T-9 (applied only after green contrast tests, R-35).
3. **Navigation** (PR 2): four places, More menu, floating bubble removed, Roadmap Laws tab removed. Asked before T-14.
4. **New dependency**: none expected (`package-lock.json` unchanged; the render runner uses Node globals). Any need that appears is a stop.
5. Any Rust, `scripts/`, `.github/` or contract change is out of this story; a need for one is a stop (e.g. F-ARCH-7).

## Local checks (CI is off; `docs/decisions/engine-first-refonte.md`)

Cargo is not touched, so no `cargo fmt/clippy/nextest`. Per PR, from `crates/web/ui`:
- `npm test` (`node --test src/`), quiet tail only.
- `npm run build` (`tsc --noEmit && vite build`: type check and build in one; no separate `tsc` script). `scripts/build-ui.sh` only once, knowingly, at the end: it runs `npm ci` (network, reinstalls `node_modules`) and, when `target/release/anvil` exists, overwrites the served UI with the draft's. `dist` not committed.
- `npm run render` (R-rules of the PR; screenshots to a `mkdtemp` directory). Requires Chrome; on a machine without it, the pilot's machine produces the evidence.
- Not run: `make graph` (no `Cargo.toml` change), `scripts/ci.sh`.
- Before push: `anvil diff summarize`; `git diff --name-only <start>..HEAD` for test files after each coder return.
PR body lists the results, the trade-offs and where to find them, "wrong case tried", the screenshot listing.

## Effort and delivery (human estimate divided by 3, memory `feedback_estimations_agents`)

- Human estimate for L (07-breakdown): about 6 to 8 working days. Agents: about 2 to 3 working days of wall clock.
- In agent-sessions: PR 1 about 6 (T-1/T-2 one story session, T-3+T-4 one coder, T-6a+T-7 one coder, T-5+T-6b one, T-8 one, T-9/T-10 one lead); PR 2 about 8 (T-11/T-12 one, T-7b one, T-13 one, T-14 one, T-15 one, T-16 one, T-17/T-18 one lead, plus review). Total about 14 sessions, about 1 day for PR 1 and 1.5 days for PR 2 if nothing blocks.
- **Bottleneck**: the pilot (three stops, plus reviewing screenshots in three treatments), then the render runner (first time through DevTools, Chrome flakiness), then contrast margins (attention 4.62, risk 7). Code volume is not the limit.
- Delivery: PR 1 merge after stops 1 and 2; PR 2 after stop 3; C.2..C.6 unblocked by PR 2 only.

## Risks watched (from archi 12)

Focus order vs R-60 (F-ARCH-9); counters on place entries (F-ARCH-3); `Badge` 13 px shifts old screens; CSP and font MIME now exercised by the runner itself (it serves `dist` with the product's CSP and MIME table; R-39 PR 1); `App.tsx`/`route.ts` merge hazard for C.2..C.6 (integrator rule in archi 13); `.leaf` redefines roles (R-65 guard).

## Decisions needed (pilot)

Each answer unblocks the task named. Recommendation first.

| # | Decision | Recommendation | Blocks |
|---|---|---|---|
| D-1 | **Fonts** vendored assets (section "Fonts amendment") | Accept: 10 woff2, SIL OFL, `public/fonts/` | T-5 |
| D-2 | **Palette amendment** to the frozen `palette.css`/`palette.md`; confirm it is not a "contract row" change. Exact keys (R-27 pins them): shared block `verdigris`, `plate-1..3`, `term-ground`, `leaf-ground`, `leaf-inset`, `leaf-rule` (P-5); in `forge` and `parchment` the kit-sourced `bronze #8C6D3F`, `gold #D4AF6A`, `inlay #A18153/#B79667`, `rule-engraved`, `lintel` (F-ARCH-2) | Accept; applied last, after green tests | T-9 |
| D-3 | **Q-1 / F-01** Drop the font picker (`FONTS`, `data-font`, Settings control) | Drop; G's roles are the identity, trivially restorable | T-6 |
| D-4 | **Q-2 / F-05 / navigation**: old page to place mapping (Needs you = Cockpit; Work = Review, Agents, Roadmap tabs; Laws; Knowledge; More = Settings, Inbox, Agenda, Projects, Terminals) | Accept as stated | T-14 |
| D-5 | **Q-3 / F-ARCH-5** runner in `crates/web/ui/render/` with `npm run render` (serves `dist` itself with the product's CSP and MIME table, no `vite preview`), optional `make ui-render`, not in `make all` (alternative: separate `ci-change` PR for `scripts/`, delays PR 1) | UI folder, optional target | T-8 |
| D-6 | **Q-4 / F-ARCH-6** fixture in `frameFixture.ts` plus extra `screens/Scenarios.tsx` (deleted by C.3), not shared with A/B fixtures | Accept | T-11, T-15 |
| D-7 | **Q-5 / F-03** verdigris is a material only, never a text colour | Accept (no verdigris contrast pair) | T-1 |
| D-8 | **F-ARCH-1 / F-ARCH-2** `:root` defaults for material roles; new `--iron` role | Accept | T-1, T-6 |
| D-9 | **F-ARCH-3** counters stay on place entries (Cockpit count on Needs you, review badge on Work, inbox count in More), project counts dropped | Accept | T-14 |
| D-10 | **F-ARCH-4** remove the Laws tab of Roadmap (one line) | Remove | T-14 |
| D-11 | **F-ARCH-7** `woff2` served as `application/octet-stream` (one Rust line, zone `Full`, out of C.1); the runner reproduces this and asserts the faces still load | Ship without it; open a one-line follow-up PR | none |
| D-12 | **F-ARCH-8** two branch names instead of the story's one | `story/st-203-g-tokens`, `story/st-203-g-shell` | start |
| D-13 | **F-ARCH-9** R-60 Tab order asserted as an ordered subsequence; specifier amends the spec text | Accept | T-11 |
| D-14 | **F-ARCH-10** leaf width 860 px in all treatments (visual) | Accept | T-6a, T-16 |
| D-15 | **F-ARCH-12** vocabulary word `respected` (prototype maps it to struck; R-06 does not list it) | Confirm with A before T-2; unknown stays unstruck | T-2 |
| D-16 | **F-06** Cinzel capitals at 13 px (floor wins over the prototype's 11.5 px) | Floor wins | T-5 |
| D-17 | **F-14** 768 px breakpoint | Accept | T-14 |
| D-18 | Split into two PRs under one story id (no second id) | As in the story | start |
| D-19 | **Agent entry outside a frame (DA O-1)**: with the bubble removed, Needs you, Work, Laws, Knowledge and More have no way to reach the agent until C.2..C.6 give them frames (F-04). Options: (a) a shell-level `Agent` button in the status line opening the panel anchored to `main`; (b) accept the gap, dated to C.6. If (a), R-47/AC-13 are amended before T-11 | (a): removing the only entry is a capability regression, not a navigation detail | T-11, T-14 |
| D-20 | **F-ARCH-11** remove `Settings` from the avatar menu (keep Touch ID close); split from the old D-14 | Accept | T-14 |
| D-21 | **Project sub-tree** removed from the navigation (counts dropped, F-ARCH-3 is D-9); split from the old D-4 | Accept | T-14 |
| D-22 | **F-05** `Work` opens `Review` by default; was inside D-4 | Accept | T-14 |
| D-23 | **F-13** no single-key shortcuts until the setting exists; split from the old D-17 | Accept | T-14 |
| D-24 | **F-16** labelled `Fixture controls` panel in the fixture (within scope item 9?); split from the old D-17 | Accept | T-15 |
| D-25 | **F-18** `Loading` loses its pulse and becomes a static skeleton on every old screen (visible change); split from the old D-17 | Accept | T-7 |

All rows are one batch: the pilot can answer them in one pass, and a row can be refused without refusing its neighbours. Stops 1 to 3 below are asked in this same batch, not mid-story.

---

## Fonts amendment (standalone text for the pilot)

**Request.** Vendor ten woff2 font files and their licence text into the repository (foundation amendment, execution.md stop 2). Lands in PR 1 (C.1a), task T-5.

**Files** (`crates/web/ui/public/fonts/`, byte copy of `.ctdd/cadre/mvp/workshop/06-prototypes/fonts/`, latin subset):

| File | Bytes |
|---|---|
| `cinzel-latin-500-normal.woff2` | 15,040 |
| `alegreya-latin-400-normal.woff2` | 22,884 |
| `alegreya-latin-400-italic.woff2` | 23,156 |
| `alegreya-latin-500-normal.woff2` | 24,200 |
| `alegreya-sans-latin-400-normal.woff2` | 23,708 |
| `alegreya-sans-latin-400-italic.woff2` | 24,380 |
| `alegreya-sans-latin-500-normal.woff2` | 23,928 |
| `alegreya-sans-sc-latin-500-normal.woff2` | 23,372 |
| `jetbrains-mono-latin-400-normal.woff2` | 21,168 |
| `jetbrains-mono-latin-400-italic.woff2` | 22,228 |
| `OFL.txt` (licence, not a font) | 7,510 |

Total: 224,064 bytes of woff2; 231,574 bytes with `OFL.txt` (the "232 KB" of the framing includes the licence). Vocabulary everywhere: ten woff2 files plus `OFL.txt`. No weight above 500 is shipped (palette rule).

**Licences.** All four families are under the SIL Open Font License 1.1: embedding, redistribution and bundling with software are allowed, selling the fonts alone and reusing the reserved names for modified versions are not. Copyright holders and sources, as written in the prototype's `OFL.txt`:
- Cinzel: Copyright 2020 The Cinzel Project Authors, https://github.com/NDISCOVER/Cinzel
- Alegreya: Copyright 2011 The Alegreya Project Authors, https://github.com/huertatipografica/Alegreya
- Alegreya Sans and Alegreya Sans SC: Copyright 2013 The Alegreya Sans Project Authors, https://github.com/huertatipografica/Alegreya-Sans
- JetBrains Mono: Copyright 2020 The JetBrains Mono Project Authors, https://github.com/JetBrains/JetBrainsMono

**Where and how.** Vendored in `crates/web/ui/public/fonts/`; one `OFL.txt` next to the files concatenates the five licence notices (the OFL requires the copyright and licence text to travel with the files). `dist` copies `public/` as is, so the licence ships in the served bundle and in `anvil serve install --web`. The PR body lists licence, files and sizes (AC-14). `guards.test.ts` pins the file set with each file's byte size, the `wOF2` magic and `SIL OPEN FONT LICENSE` in `OFL.txt` (R-36; no total ceiling, the per-file sizes make it redundant). The runner asserts each face reaches `status === 'loaded'` under the product's CSP (R-39).

**Effect on the binary and bundle.** About 232 KB added to the web bundle, loaded lazily per used face (`font-display: swap`, no preload). No Rust change and no dependency: if the web tree is embedded in the binary by a later step, the binary grows by the same 232 KB. Served with MIME `application/octet-stream` until F-ARCH-7 is done; browsers load it anyway. Same-origin, so the existing CSP (`default-src 'self'`) holds.

**Alternative: system fonts.** Zero bytes and no licence. We would lose: the identity itself (C-AR-4, RC-V1: Cinzel running heads, Alegreya reading text, Alegreya Sans interface, JetBrains Mono code are what makes direction G readable as G); R-36 (file set), R-37 (`@font-face`) and R-39 (computed `font-family` per role) would be rewritten to "a stack"; the contrast and 13 px floor tests would be measured on whatever the machine has, so screenshots (AC-14) would differ per machine and the render runner could not pin them; metrics differ, so the 860 px leaf and 390 px header budget (R-64) become unreliable. The hand-off to a new machine would also alter the look of every treatment.

**Recommendation.** Vendor the ten files (accept D-1). The size is small, the licence is permissive and bundled, and it is the only way the identity and its tests are reproducible.

---

## `plan` object for `state.json`

```json
{
  "plan": {
    "effort": "L; about 14 agent-sessions over 2 to 3 working days (human estimate 6 to 8 days divided by 3); PR 1 about 6 sessions, PR 2 about 8",
    "delivery": "Two serial PRs: C.1a story/st-203-g-tokens (stops: fonts, palette amendment), then C.1b story/st-203-g-shell from main (stop: navigation). Local checks only: npm test, tsc, scripts/build-ui.sh, npm run render. C.2 to C.6 start after PR 2 merges.",
    "watch": "Pilot stops (3) and the render runner (new tooling, Chrome) are the bottleneck; contrast margins are thin (attention 4.62); App.tsx/route.ts merge hazard for C.2..C.6; test-file and `render/rules.mjs` guard on each coder return; D-19 (agent entry) unanswered blocks T-11/T-14; woff2 MIME follow-up (F-ARCH-7)"
  }
}
```

## Task map for `state.json` (all `todo`)

`T-1..T-5`, `T-6a`, `T-6b`, `T-7`, `T-8..T-10` with `pr: 1`; `T-7b`, `T-11..T-18` with `pr: 2`. Each PR flips its own tasks to `done` inside that PR.
