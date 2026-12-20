# Devil's advocate review of the plan: ST-203 (MVP C.1)

Phase 4. Inputs read: `AGENTS.md`, `CONTRIBUTING.md`, `01_story.md`, `02_specs.md`, `03_archi.md`, `04_plan.md`, `zones.toml`, `07-breakdown.md` (C.1), `execution.md`, the UI as it stands (`crates/web/ui`), `routes.rs`, `expose.rs`. The attack is on the plan, not on its authors. Facts below were checked in the repo.

## Facts checked (no objection)

- The ten woff2 sizes of the plan equal the files of `.ctdd/cadre/mvp/workshop/06-prototypes/fonts/` byte for byte (`stat`): 224,064 B; `OFL.txt` 7,510 B; total 231,574 B. It holds five notices (Alegreya Sans appears for Sans and SC). The "11 vs 10": `03_archi.md` section 1 says "the 11 vendored files" (10 woff2 + `OFL.txt`), the plan says "10 woff2 + `OFL.txt`", `execution.md` says "10 font files, 232 KB". Same set, three wordings (see O-12).
- Line counts of the story (`App.tsx` 428, `ui.tsx` 301, `index.css` 98, `AgentPanel.tsx` 235) are exact. `theme.ts` is 56 lines, `route.ts` 34.
- `ageWords`, `lum`/`ratio`/`vars`, `useScope`, `NotYet`/`Placeholder`, `Modal`, `LevelCount`, `ReviewBadge`: exist. `hashOf`, `href`, `useRoute` exist. `Object.hasOwn` pattern: new, fine.
- `ST-196/04_plan.md` does not exist: `.ctdd/stories/ST-196/` holds only `01_story.md`, `05_da_review.md`, `state.json`, `zones.toml`. No file of ST-203 cites it; `cycle/04-architecture.md` only says ST-196 "finishes by hand on `state.json`". If any brief cites that plan, the reference is dangling.
- `package.json` has no type-check script: `build` is `tsc --noEmit && vite build`.
- `routes.rs:613` `content_type()` has no `woff2` arm; `expose.rs:84` CSP is `default-src 'self'; img-src 'self' data:; frame-ancestors 'none'`.

## Objections

### O-1 (major) The agent becomes unreachable from every place but a frame, and the plan never asks the pilot

Evidence: `02_specs.md` F-04 ("screens without a frame ... have no entry to the agent panel"), carried in `03_archi.md` line 257, absent from `04_plan.md` "Decisions needed". D-4 says only "floating bubble removed". T-14 removes the bubble (`AgentPanel.tsx:25`, `aria-label="Agent chat"`) and R-47 forbids any fixed replacement. Until C.2 to C.6 land, Needs you, Work, Laws, Knowledge and More (i.e. every real screen) have no agent entry. That is a capability regression hidden inside a "navigation" stop.
Fix: add D-19 to the batch with the options (shell-level `Agent` button in the status line that opens the panel anchored to `main`; or accept the gap, dated). Add the chosen option to R-47/AC-13 before T-11, or the pilot approves a regression without knowing it.

### O-2 (major) PR 1 ships components that no test can fail on and no code uses

Evidence: T-7 (`marks.tsx`: `Rune`, `Glyph`, `Statement`, `Hallmark`, `Moment`, `useMinute`; `Card`/`Badge`/`Loading`) lists R-42, R-65, R-66 only; R-05 and R-10 (the only rules that exercise `Statement` and `Hallmark`) are render rules in PR 2 (T-11). `.tsx` cannot be loaded by `node --test` (plan, "Test-first split"). So in PR 1 the coder of T-7 works with no red test: the "tests first, coder cannot bend a test" split is empty for that task, and a "wrong case" (AGENTS.md) cannot be defined. Also nothing imports `marks.tsx` until T-15 (PR 2): dead code on `main` between the merges (YAGNI).
Same for `age`: T-3 implements it in `motion.ts` in PR 1, but its literal cases (R-22: `age(119)`, `age(120)`, `age(-5)`...) are in T-11 (`frame.test.ts`, PR 2); T-1's rule list names R-41 only. `age` merges untested.
Fix: move `marks.tsx` to PR 2 (the first consumer and its R-05/R-10 render rules), or keep it and add an [F] guard in PR 1 (every glyph id exported is used by a component and each component file imports from `glyphs.ts`). Move R-22's literals into `motion.test.ts` in T-1 (frame re-exports, so one definition, one test).

### O-3 (major) R-28 and R-67 cannot run in PR 1 as written; the plan rewrites them silently

Evidence: R-28 [R] and R-67 are defined on `#/scenarios?sel=fx-d1&l=1` and on `.leaf`, which exist only in PR 2 (T-15). T-8 assigns "R-28 (body), R-67 (screenshots of Cockpit)" to PR 1 and T-16 the "leaf part". No spec amendment says so. Consequences: (a) the `html[data-theme=g3] .leaf` CSS written in T-6 has no consumer and no test until PR 2; (b) AC-14's "six screenshots of the shell and the frame" is met only by PR 2, but PR 1 is the one that changes every screen (fonts, `Badge` 13 px, iron ground, static `Loading`), and its evidence is three Cockpit screenshots of a page that, with the engine down (the runner's condition), shows `Loading…`; (c) R-67 says twelve images, six required; the plan says "six or more".
Fix: the specifier amends R-28/R-67 into PR 1 and PR 2 variants (what is asserted on which page) before T-1; move the `.leaf` CSS to PR 2 with its test, or give PR 1 a `data-theme` probe page. State that PR 1's screenshots use a populated page (Settings, which needs no engine), not Cockpit.

### O-4 (major) The guard "no test or rule change by the coder" has a hole exactly where the risk is: the render runner

Evidence: guard is `git diff --name-only` for `*.test.ts` and "`render/check.mjs` rule change". T-8 gives `check.mjs` plumbing to "story session or Sonnet coder"; T-17 lets the lead "fix only runner plumbing". Plumbing and rules live in one file; a name-only diff cannot tell them apart. About 20 render rules carry timing and tolerance literals (`getAnimations().length >= 1 within 50 ms`, live region "within 500 ms", scroll "within 2 px", "within 1 px"), and a headless-Chrome 50 ms window is the likeliest flake in the whole story. The cheapest way to green a flaky rule is to loosen the literal. Also: the Chrome path is hard-coded (`/Applications/Google Chrome.app`, R-spec conventions), so a Haiku/Sonnet coder in another environment cannot run any [R] rule at all (plan risk 6), yet T-14/T-15/T-16 coders are told to make [R] rules green.
Fix: put every threshold in one `const RULES = {...}` block or a separate `render/rules.mjs`, written by the story session, and extend the guard to "any diff in that file by a coder is rejected"; runner plumbing in a second file. Poll to a deadline instead of fixed 50 ms. Accept `CHROME_BIN`. Say who runs the [R] rules for T-14..T-16 (only the lead on a machine with Chrome).

### O-5 (major) The two real deployment risks (CSP, font MIME) are outside every automated check

Evidence: plan risk list and archi risk 5: `vite preview` serves no CSP, so a CSP breakage "would not show in the runner"; mitigation is "one manual check ... noted in the PR". `routes.rs` serves woff2 as `application/octet-stream` under `nosniff`; D-11 ships knowingly with that. `document.fonts.ready` resolves even when a face failed to load, and `document.fonts.check()` returns true for a family it has no face for, so R-39's "fonts are really loaded" can pass with every font blocked unless it asserts `FontFace.status === 'loaded'` after `load()`. So the identity (the point of C.1) can silently fall back to system fonts on `anvil serve` while all rules are green. A manual note cannot fail.
Fix: let `check.mjs` serve `dist` itself with `node:http` (stdlib, no dependency) adding `Content-Security-Policy: default-src 'self'; img-src 'self' data:` and the `routes.rs` MIME table (`octet-stream` for woff2, `nosniff`), and assert each of the ten faces reaches `status === 'loaded'` plus zero CSP violation events (`securitypolicyviolation`). This removes the manual check and de-risks D-11. Or pull the one-line Rust MIME arm into the pilot's decision list as "do it first", since the plan otherwise ships a known-wrong header.

### O-6 (major) Toast made `aria-hidden` removes the only announcement of every existing toast; and R-52's "one `[role=status]`" is false in this codebase

Evidence: `App.tsx:101` the toast is `role="status" aria-live="polite"`; plan T-14 sets it `aria-hidden`. Old screens call it for confirmations and errors. Silencing it is a regression (RC-V3) not covered by any decision or test. R-52 asserts "One `[role=status][aria-live=polite]` exists in the shell": `[role=status][aria-live=polite]` still matches an `aria-hidden` toast, and 30+ other `role="status"` elements exist in old screens (`Agenda.tsx`, `Story.tsx`, `Laws.tsx`, `AgentPanel.tsx:140,230`, ...), which R-49 keeps mounted. The rule as worded fails or is vacuous.
Fix: route the toast text through `useAnnounce()` and delete the toast's own role (single region, which is the intent); scope R-52 to `[data-live-region]` (a hook added to the DOM contract) and to the shell landmark, not to the page.

### O-7 (major) R-65's file list leaves the new files out of the no-hex guard

Evidence: R-65 lists `screens/Frame.tsx`, `frameFixture.ts`, the glyph module, `registers.ts`, `hallmark.ts`, `frame.ts`, `route.ts`, `App.tsx`, `ui.tsx`, `screens/AgentPanel.tsx`. Missing: `marks.tsx` (renders every colour decision of the glyphs), `shell.tsx`, `screens/Scenarios.tsx`, `motion.ts`. T-11 says the list is extended in PR 2 only for the R-51 importer and R-61. The guard (AC-12) therefore does not cover the files most likely to hard-code a role.
Fix: derive the list from `zones.toml` `Gen` entries minus an explicit allowlist (`theme.ts`, old screens), so a new file is covered by default.

### O-8 (major) T-6 is two tasks and the fonts stop blocks work that does not depend on fonts

Evidence: T-6 (one Sonnet coder) carries: roles and values for 7 themes, g3 leaf selector, `:root` material defaults, hue-block renames, `.banner` rename, motion keyframes, `theme.ts` (new id order, `FONTS` removed, `Key` narrowed), `Settings.tsx`, and it must turn about 60 contrast pairs green with margins of 0.12 (attention 4.62). T-6 `Depends: T-1, T-5` although tokens do not need fonts; `T-5` waits on pilot stop 1, so the contrast-green milestone (the AC-8 gate for the palette amendment) is delayed by a pilot answer that is unrelated. Also T-6 "Reuse ... `palette.css` as the value source": the new hexes (verdigris, stones, plate bronzes, leaf) are not in `palette.css` until T-9, so the coder must take them from the specs; the plan does not say so.
Fix: split T-6 into T-6a (themes/roles/`theme.ts`/`Settings.tsx`, depends on T-1 only) and T-6b (type roles, `.t-*`, `.runhead`, after T-5). Value source of T-6a: the R-26 table in the specs, stated in the brief.

### O-9 (major) R-27 (palette drift) contradicts the plan on what the amendment contains and is red through T-6

Evidence: R-27: the amendment "adds exactly the P-5 values ... and no other". D-2/F-ARCH-2/T-9: `bronze #8C6D3F`, `gold #D4AF6A`, `inlay #A18153/#B79667` and `rule-engraved`, `lintel`, are taken from the kit and part of the amendment. `inlay` and `rule-engraved` are not in P-5; adding them to `palette.css` fails R-27, leaving them out contradicts D-2. Also, R-27 stays red from T-1 until T-9, so T-6's exit "contrast tests green" has to say "all tests green except R-27" or the coder cannot tell done from not done. Two copies of every value (`index.css` g1/g2 and `palette.css` forge/parchment) is kept on purpose (F-17) with only R-27 as the glue; the test compares "each value `palette.css` defines", so a role added only to `index.css` never drifts.
Fix: the specifier lists the exact keys of the amendment (and says where `inlay`, `rule-engraved` live); T-6 exit names R-27 as the only expected red.

### O-10 (minor) Wrong rule ids in the plan and the specs

- T-8: "R-43 (CSS scan)": the CSS scan is R-42 [F] (already in T-1); R-43 is the [R] motion-on rule on the fixture (PR 2). Reading the plan literally, T-8 asks a coder to build a PR 1 render rule that needs the PR 2 fixture.
- `02_specs.md` R-14: "layer memory, R-28" should be R-19.
- Plan T-1 lists R-36..R-38 as "(CSS side)" but R-36 is a file rule (`public/fonts/`), unreachable before T-5, so T-1's tests for R-36 are red until after the fonts stop, which is fine but should say so.

### O-11 (minor) Hidden decisions bundled into "Accept both"

D-14 bundles leaf width 860 px in all three treatments (visual) with removing `Settings` from the avatar menu (navigation). D-4 bundles the old-page mapping, the bubble, the project sub-tree and the counters (F-ARCH-3 is a separate D-9). Each answer unblocks a different task; a pilot accepting a bundle cannot refuse half. Also not in the decisions list although in the specs: `Work` opens `review` (F-05), single-key shortcuts setting deferred (F-13, in D-17 but hidden inside it), `Fixture controls` panel (F-16, hidden in D-17), static `Loading` (F-18, in D-17: a visible change on every old screen). Fix: one line per decision, bundles split; the batch is one batch, not one answer.

### O-12 (minor) Checks section: wrong tool, side effect, ceiling that cannot fail

- "`npx tsc --noEmit` (the existing type check script...)": no such script; `npm run build` already runs `tsc --noEmit && vite build`. Running both is redundant; say `npm run build`.
- `scripts/build-ui.sh` runs `npm ci --ignore-scripts` (wipes and reinstalls `node_modules`, needs the network) and, when `target/release/anvil` exists, **overwrites the served copy** with the draft PR's UI. On the pilot's machine this changes the UI he uses. Use `npm run build` per task and `build-ui.sh` once, knowingly.
- R-36 pins both each file's byte size (literal) and a total ceiling of 232,000. The per-file pins make the ceiling redundant (DRY); and if it counts `OFL.txt` the headroom is 426 B (231,574), if not it is 7,936 B, so it either breaks on a licence edit or never fails. Drop it.
- Vocabulary: "10 woff2 + `OFL.txt`" (plan), "the 11 vendored files" (archi section 1), "10 font files" (execution). Use one sentence everywhere; the PR body must state 224,064 B of fonts and 231,574 B with the licence (the "232 KB" figure includes the licence).

### O-13 (minor) Thin or ambiguous render rules

- R-47 forbids any `position: fixed` element within 80 px of the bottom-right corner; at 390 px the Places bar (R-62) is fixed, full width, at the bottom: it touches that corner. Scope R-47 to 1440 and "no dialog open" (`ui.tsx:128` side panel and the modals are fixed too).
- R-60/R-61 rely on one 3-treatment x Tab-sequence run; fine once the order is "ordered subsequence" (F-ARCH-9), but the plan has the specifier amend the spec after T-11 starts ("D-13 blocks T-11"): make sure the amended text exists before the red tests are written, or the test is written against the exact-sequence text.
- R-49 asserts every old screen mounts with no console error with the engine down. Not verified anywhere that old screens survive `conn=down` without throwing; add a probe task at T-12, before T-14, or the first red run will blame the shell.
- Contrast: R-31 asks the test to composite an alpha tint over `surface`; `theme.test.ts` has no compositing helper (plan "Reuse" lists `lum`/`ratio`/`vars` only). A small helper is needed in T-1: say so.

### O-14 (minor) Order and delivery

- T-10 depends on T-9, T-9 on "pilot stop 2", so PR 1 cannot be marked ready before two pilot answers; PR 2 waits on PR 1's merge and a third. Fine, but the plan's effort ("12 sessions, 2 to 3 days") treats the stops as free. Give the pilot the three stops in one batch now (they are answerable together), so no stop is a mid-story wait.
- `state.json` phases close only in PR 2: between the merges `main` shows ST-203 in progress with PR 1's tasks done. State `tasks` per PR in each PR (the plan says so partly): make T-1..T-10 `done` inside PR 1.
- Zones: `Makefile` and `crates/web/ui/package.json` are listed `Gen`; neither is on `scripts/full-paths.toml`, so fine. `render/**` is not under `scripts/`, so the judge stays green: checked, holds.

## Missing against RC-F/RC-V and S1-S5

- RC-V3 asks "a setting that turns single-key shortcuts off"; C.1 adds none (F-13) and the exit is carried to C.2. Acceptable only if C.2's story says so; record it in the PR 2 hand-off list (plan T-18) so it is not lost.
- S1 step 6 (a new ask arrives, announced) is covered only through `Fixture controls` buttons; the real announce path (`useAnnounce` from the store) is not exercised or even wired in C.1. State that C.2 owns it, in the same hand-off list.
- No rule covers `prefers-reduced-motion` for the `Loading` skeleton swap (R-42 says static; fine) nor the existing two media guards after the CSS rewrite (R-42 "the two guards stay" is a [F] check: confirm it is in T-1).

## Verdict

**Go with amendments.** Nothing is a blocker: the plan is coherent, the facts check out, scope is flagged honestly. But O-1 (agent reachability) must reach the pilot's batch, and O-2, O-3, O-4, O-5, O-6, O-7, O-8, O-9 must be amended in the plan or specs before T-1 starts, because each lets a green result mean less than it claims (components with no test, render rules that cannot run in PR 1, a runner whose thresholds a coder can loosen, CSP/MIME/fonts untested, a silenced toast, a guard that skips the new files). O-10 to O-14 are to be fixed in passing.

## Disposition

Each objection was re-checked against the repo (`routes.rs:613` `content_type()` has no `woff2` arm; `expose.rs:84` CSP; `App.tsx:101` toast; `package.json` has no `tsc` script; `ST-196/04_plan.md` absent and uncited). Folded by the phase-4 fold; scope, navigation, contract rows, direction G, dependencies and vendored assets stay flags.

- **O-1 accepted as a flag.** Not decided: new row **D-19** in `04_plan.md` "Decisions needed" (recommendation: a shell-level `Agent` button), gates T-11/T-14; F-04 pointer added in `03_archi.md`; R-47 notes that D-19 may amend it before T-11.
- **O-2 accepted.** `marks.tsx` moves to PR 2 (new T-7b, skeleton in T-12; archi module and rule tables updated). R-22 literals move to `motion.test.ts` in T-1/T-3 (spec R-22 reworded; `frame.test.ts` checks only the re-export identity). T-7 keeps `ui.tsx` only.
- **O-3 accepted, one part rejected.** R-28 and R-67 are now written as PR 1 and PR 2 variants (PR 1: body background and screenshots of `#/settings`, with Cockpit as before/after witness; PR 2: leaf and frame screenshots, six required). Ownership: PR 1 owns the body and the screenshots of populated Settings, PR 2 owns the `.leaf` element and its render check. Rejected: moving the `html[data-theme=g3] .leaf` CSS to PR 2, because R-29..R-34 `[U]` tests read those role values from `index.css` in PR 1, so it has a consumer and a test there.
- **O-4 accepted.** Thresholds and rules in `render/rules.mjs` (named constants), plumbing in `render/check.mjs`; guard rejects any coder diff in `*.test.ts` or `rules.mjs`; polled deadlines (`ANIM_START_MS`); `CHROME_BIN`/`CHROME`; the lead runs `[R]` (specs R-43, R-68, conventions; archi 3 and 9; plan test-first split, T-8, T-17).
- **O-5 accepted (runner fix, no Rust).** The runner serves `dist` with `node:http`, the product CSP, `nosniff` and the `content_type()` table; R-39 PR 1 asserts each of the ten faces `status === 'loaded'` and no `securitypolicyviolation`; manual CSP check removed (archi risk 5, section 9; D-5 and D-11 rows).
- **O-6 accepted.** R-52 is scoped to one `[data-live-region]`; the toast text goes through `useAnnounce()` and the toast loses its role (archi 7 already said so; T-14 and R-52 now agree). Old screens' own `role=status` are out of scope.
- **O-7 accepted.** R-65 derives its file list from `zones.toml` `Gen` entries minus an explicit allowlist; no list to extend in PR 2.
- **O-8 accepted.** T-6 split: T-6a (themes, roles, `theme.ts`, `Settings.tsx`; depends on T-1 only; value source stated) and T-6b (type roles; after the fonts stop). Fonts stop gates T-5/T-6b/T-8 only.
- **O-9 accepted.** R-27 lists the exact amendment keys (shared P-5 set plus the kit-sourced `bronze`, `gold`, `inlay`, `rule-engraved`, `lintel` per treatment); D-2 row states them; T-6a exit names R-27 as the only expected red.
- **O-10 accepted.** T-8 cites R-42 (CSS scan), not R-43; R-14 points to R-19; T-1 says R-36 stays red until T-5.
- **O-11 accepted as a flag.** Bundles split into separate rows with recommendations, none decided: D-14 (leaf width), D-20 (Settings out of the avatar menu), D-21 (project sub-tree), D-22 (Work opens Review), D-23 (shortcuts), D-24 (`Fixture controls`), D-25 (static `Loading`); D-17 keeps the 768 px breakpoint; one batch.
- **O-12 accepted.** Checks use `npm run build`; `build-ui.sh` once, knowingly, with its `npm ci` and served-copy side effects noted; R-36 total ceiling dropped; one vocabulary (ten woff2 files plus `OFL.txt`; 224,064 B, 231,574 B with the licence).
- **O-13 accepted.** R-47 scoped to 1440 with no dialog open; R-60 amended text must exist before T-11 writes tests; probe of old pages with the engine down added to T-12; alpha-compositing helper added to T-1.
- **O-14 accepted.** The three pilot stops are asked in one batch up front; each PR flips its own tasks to `done` inside that PR. Effort in the `plan` block raised to about 14 sessions (PR 1 about 6, PR 2 about 8).
