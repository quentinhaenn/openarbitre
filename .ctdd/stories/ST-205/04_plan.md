# Implementation plan — ST-205 (MVP C.4): Laws, reader, editor and Bench

Inputs: `01_story.md`, `02_specs.md` (LW-01..LW-94), `03_archi.md`, `zones.toml` (all `Gen`), `spike-codemirror.md`, `amendment-draft.md`, `.ctdd/cadre/mvp/workshop/07-breakdown.md` C.4, `.ctdd/cadre/mvp/execution.md` (stops, delegation, border reviews). Language: English. No Rust, no `docs/contract/`, no `scripts/` or `.github/` change (no `ci-change` label). One dependency: the validated CodeMirror amendment, applied in T-1.

Defaults assumed until the pilot answers the arbitrations of `05_da_review.md`: every recommendation (L-1 to L-22). Folded from the independent pass (disposition table at the end of `05_da_review.md`): the early frame PR F, the F-ATLAS fixture, the single chunk loader, the install-scripts check with `--all`, the request bounds, honest sizes. Open questions for A (Q-7, Q-8, Q-9) are asked now; none blocks PR F, PR 1 to PR 4 (the port hides each).

## Six PRs and an early seventh: frame fix (F), model and amendment, editor, read side, edit side (wave 2), then two wirings (wave 3)

Sizes use the plan's own scale (S about 1 agent-session, M about 2, L about 3) and are summed per PR; the first plan under-counted (about 21 against about 39 by its own scale, I-16).

| PR | Branch | Wave | Unit | Starts after | Waits for (engine unit) | Sessions |
|---|---|---|---|---|---|---|
| F | `story/st-205-frame-focus` | 2 | `Frame.tsx` focus key, `restorePlan`, settle gate, focuser registry; pure tests, no editor | plan batch validated | nothing | about 4 |
| 1 | `story/st-205-amend-model` | 2 | Amendment and pins, the pure model, the fixture data (F-ATLAS) and port | plan batch validated; C.1 merged; **L-5, L-6, L-19, L-21 answered before T-2** | nothing | about 11 |
| 2 | `story/st-205-editor` | 2 | `src/lawEditor/` (editor, conflict view, loader, hosts), the byte budget test | PR 1 merged | nothing | about 8 |
| 3 | `story/st-205-laws-read` | 2 | The place, the frame, Reading, Bench, Proof (T-12 to T-14 start after PR 1 and **ST-210 PR 1**, beside PR 2); read-only editor in layer 4 and editor render rules (T-15, T-16 after PR 2); Compile and Verify kept | PR 1 merged; ST-210 PR 1 merged (`clean.ts`, `FIXTURES` map); PR 2 merged for T-15; **L-8, L-11 answered before T-12** | nothing (labelled fixtures) | about 9 |
| 4 | `story/st-205-laws-edit` | 2 | Edit mode, check line, diagnostics panel, discard, leave, persistence, save region and conflict view on the fixture port, Host hold and focuser wiring, rail mark | PR 3 merged; PR F merged | nothing (labelled fixtures) | about 11 |
| 5 | `story/st-205-wire-check` | 3 | `law.status` v2 facts, `law.check` | PR 4 merged | **S-A5 PR 1** (T-23) | about 1 |
| 6 | `story/st-205-wire-save` | 3 | `law.save`, the S1 demonstration, close-out | PR 4 merged; PR 5 merged | **S-A5 PR 2** (T-24); both engine units for T-25 | about 2 |

About **46 agent-sessions** in all (4 + 11 + 8 + 9 + 11 + 1 + 2), with PR F, PR 1 and the first half of PR 3 able to run in parallel. PR 1 to PR 4 and PR F need nothing from A or B. Each PR flips its own tasks to `done` in `state.json` inside that PR; the phases 6 to 8 close in PR 6. If S-A5 is late the story closes PR F and PR 1 to PR 4 and reports (stop 5): Check reads `unavailable`, Save reads "saving arrives with A's S-A5 PR 2" (RC-L12, the breakdown's cut line).

## Test-first split (AGENTS.md, `docs/decisions/tests-first-coder.md`)

- **Story session** (Sonnet) writes, per PR: the red tests (`*.test.ts`), the skeleton (signatures, frozen tables with their fail-safe rows, stubs that throw or render nothing), the fixture data (`lawFixture.ts` is data), and the render rules with their named thresholds in `render/rules.mjs`.
- **Fresh coder** (Sonnet for T-4, T-5, T-9, T-10, T-14, T-15, T-19, T-20, T-21, T-21b, T-23, T-24: placement, reducers, layout, focus and protocol are judgment, and T-4's code-point conversion is the class of error I-2 shows; Haiku only for a closed, mechanical brief) makes them green **without touching a test file, `rules.mjs` or `inputs.cases.ts`**; a test it finds wrong is reported, not edited.
- **Guard on return:** the dispatching session runs `git diff --name-only <start>..HEAD` and rejects any coder diff in `*.test.ts`, `render/rules.mjs`, `inputs.cases.ts`, or in a file outside the task's list.
- **Wrong case tried:** per task, one deliberate break watched red and noted in the PR body. Named ones: LW-03 add a keyword to the fixture copy; LW-10 count columns in UTF-16 units (and the LW-11 literal fails the wrong placer); LW-17 change one character of the fixture literal; LW-16 draw an old result by position; LW-30 accept an answer for any `seq`; LW-34 map `moved` and `unchanged` to the same words; LW-36 add an overwrite move; LW-40 strike a stale `pass`; LW-41 bind by index; LW-51 render a stray value; LW-63 import `@codemirror/search`; LW-75 restore by index.
- Logic stays in pure `.ts` (`node --test` strips types but cannot load `.tsx`); components look a value up. `[R]` rules are run by the lead (Chrome needed); a coder greens `[U]`/`[F]` and `tsc`.
- **TypeScript tests cannot be locked** (`verify_task_bounds` covers Rust): the git guard above is the only guard here, and it is stated as such.

## Tasks

`state.json` mirrors status (`todo|in_progress|done|blocked`, `note`, `at`, `started`, `pr`). All start `todo` (T-0 is done). **Waits** names the engine unit a task needs merged; **Start after** names plan or task prerequisites. Sizes: S about 1 session, M about 2.

### PR F: the `Frame.tsx` fix, early (wave 2, about 4 sessions)

ST-204 (KN-79, KN-80) waits on this fix, which needs no editor, so it is its own small PR that lands beside PR 1 (I-15). Its `[R]` consumer is LW-75 (PR 4) or ST-204's KN-79; here it is proven by pure tests and by ST-203's render rules staying green.

**T-26 Red tests, PR F** — `pr: F`, wave 2, size S, story session. Start after: plan batch validated. Waits: none.
- Rules: LW-75's `[U]` part (`restorePlan`: a saved key present, a saved key absent gives the heading and never another control, a legacy numeric focus only when no key was saved, a scroll beyond the settled height clamped, `touched: true` makes a second plan a no-op), the settle counter (`hold`/`release` reach zero once; a release without a hold is ignored; a hold released on failure counts the same), the focuser registry (a registered key is focused through its function).
- Files: `src/frame.test.ts`.
- Reuse: the existing `frame.test.ts` literals and the `SCROLL_TOL_PX` convention.

**T-21 `Frame.tsx` focus key, settle gate, focuser registry** — `pr: F`, wave 2, size M, fresh coder (Sonnet: focus and timing judgment). Start after: T-26 (skeleton stubs for `restorePlan` and the counter are written by T-26's session).
- Rules: LW-75 (`[U]`), archi section 7.
- Files: `src/frame.ts`, `screens/Frame.tsx`.
- Reuse: `composedPath()` for a shadow host, `data-focus-key`, the existing layout effect (keep the first application, add the second once settled).
- Brief: additive; the saved index is still honoured for a control without a key; ST-211 edits `toList` in the same file (one line): do not touch it; no editor and no `Host` here.

**T-27 PR F checks and review** — `pr: F`, wave 2, size S, lead. Start after: T-21.
- `npm test`, `npx tsc --noEmit`, `npm run build`, `npm run render` (ST-203's rules unchanged and green); phase 8 review (`07_review.md` "PR F"); the PR body tells ST-204 and ST-210 that `restorePlan` and the settle gate are on `main` (ST-210's `returnPlan` can reuse `restorePlan`).

### PR 1: amendment and model (wave 2, M)

**T-1 Amendment, exact pins, supply-chain check** — `pr: 1`, wave 2, size S, owner lead (not delegated: a stop-2 item). Start after: plan batch validated. Waits: none.
- Rules: the validated amendment; LW-06 (one copy of `@codemirror/state`).
- Brief: in `crates/web/ui`, `npm install --save-exact @codemirror/state@6.7.6 @codemirror/view@6.44.3 @codemirror/commands@6.11.2 @codemirror/language@6.13.1 @codemirror/lint@6.9.8 @codemirror/merge@6.13.0 @lezer/highlight@1.2.5` into `dependencies` (`.npmrc` has `save-exact` and `ignore-scripts`); **not** `@codemirror/search` (L-1). Then `npm install-scripts ls --all --json` (without `--all` npm 11 lists direct dependencies only, so the transitive style-mod, crelt, w3c-keyname, `@lezer/*` and find-cluster-break would go unchecked): **stop and report only if a package that is new in the lockfile diff lists a script** (a package already in the lockfile before is out of scope). Assert the lockfile diff adds exactly the packages `npm ls --all` lists for the seven pins and changes no existing entry; the spike's count for this set is 14 (6 `@codemirror/*`, `@codemirror/streamparser`, 3 `@lezer/*`, style-mod, w3c-keyname, crelt, `@marijn/find-cluster-break`; the spike's 15 included `@codemirror/search`, which is not installed), and any other number is reported. Confirm that `StreamLanguage` imports from `@codemirror/language` (verified in 6.13.1's `index.d.ts`; otherwise stop 2: a new direct package). Then `npm ls @codemirror/state` (one copy), the `license` field of each package (all MIT, spike), `npm ci --ignore-scripts && npm test` still green. Add the amendment paragraph to `CONTRIBUTING.md` "Dependencies" from `amendment-draft.md`, dated, marked granted by the pilot on 2026-12-20, with the size budget (135 000 bytes gzip, measured on the built chunk), the loading rule, the CSP statement, the exact pins, and the sentence that `@codemirror/search` stays authorised-optional and is not installed by C.4.
- Files: `crates/web/ui/package.json`, `package-lock.json`, `CONTRIBUTING.md`, `.ctdd/stories/ST-205/state.json`.
- Reuse: the ST-51 amendment paragraph as the form. Not touched: `vite.config.ts` (the lazy chunk needs no config; its name is checked in T-9).

**T-2 Red tests, PR 1 (pure)** — `pr: 1`, wave 2, size M, story session. Start after: T-1 (the lockfile guard reads it).
- Rules: LW-01..LW-04, LW-06 (`[F]` guards), LW-10..LW-17, LW-20..LW-27, LW-30..LW-39, LW-40..LW-45, LW-50..LW-53, LW-24/LW-38 store cases, LW-90's v1 reading (`toFacts` on today's documents), LW-14. Every column and offset literal is recomputed by a script (I-2), and LW-10/LW-21/LW-37 read F-ATLAS, not an invented law (I-1).
- Files: `src/lawMode.test.ts`, `src/lawKeywords.test.ts` (with `keywordsOf` and its failing fixtures), `src/lawPlace.test.ts`, `src/draft.test.ts`, `src/lawChecks.test.ts`, `src/lawVerdicts.test.ts`, `src/bench.test.ts`, `src/lawStore.test.ts`, `src/lawFacts.test.ts`, `src/lawFixture.test.ts` (LW-17: the sync with `fixtures/mvp/atlas/**`), `src/guards.test.ts` (this story's id subset pinned, importer and loader guard, lockfile guard, no `api.ts` import under `lawEditor/` and `Law*.tsx`, `lawEnginePort.ts` exempt).
- Reuse: `hallmark.test.ts` and `theme.test.ts` literal and `Storage`-fake style; `laws.test.ts`'s v1 document as the `toFacts` v1 case; the R-66 pattern ("each guard shown to catch a bad fixture"); `inbox.test.ts` key-event literals are not needed.
- Hostile and boundary cases are the ones written in the specs (LW-04, LW-11, LW-13, LW-14, LW-24, LW-33, LW-34, LW-41). The wording sets of LW-32 are enumerated by the test from the module's own tables, so a new sentence is checked without editing the test.

**T-3 Skeleton, PR 1** — `pr: 1`, wave 2, size M, story session (the fixture data, with the `ledger` domain and the two F-ATLAS literals, is the larger half). Start after: T-2.
- Files: `src/lawMode.ts`, `lawPlace.ts`, `draft.ts`, `lawChecks.ts`, `lawVerdicts.ts`, `lawFacts.ts`, `bench.ts`, `lawStore.ts` (types, frozen tables with fail-safe rows, throwing bodies), `lawPort.ts` (types), `lawFixture.ts` (the data of `F-LAW` and the fixture port, complete), `.ctdd/stories/ST-205/state.json`.
- Reuse: archi section 5 types verbatim; the own-key lookup pattern of `registers.ts` (`Object.hasOwn` on a frozen table).

**T-4 Green A: dialect, placement, Bench** — `pr: 1`, wave 2, size M, fresh coder (Sonnet, I-24). Start after: T-3.
- Rules: LW-01..LW-04, LW-10..LW-14, LW-15 (`mapDiagnostics`), LW-16, LW-50..LW-53.
- Files: `src/lawMode.ts`, `src/lawPlace.ts`, `src/bench.ts`.
- Reuse: `hallmark.ts` is not needed here; the lexer mirrors `crates/ctdd/src/lex.rs` (read it for the word rules).
- Do not: read the clock, storage or the network; use a backtracking regex on a whole line (LW-04's timing cases).

**T-5 Green B: draft, checks, verdicts, store, facts** — `pr: 1`, wave 2, size L, fresh coder (Sonnet: reducers and outcomes need judgment; six check kinds, request bounds, names at the cursor, the copy source of `reconcile`). Start after: T-3 (can run beside T-4; disjoint files).
- Rules: LW-20..LW-27, LW-30..LW-39, LW-40..LW-45, LW-24, LW-38, LW-90 (v1 and fixture).
- Files: `src/draft.ts`, `src/lawChecks.ts`, `src/lawVerdicts.ts`, `src/lawStore.ts`, `src/lawFacts.ts`.
- Reuse: `hallmarkOf` (never a new result table), `outputInfo` and `age` (`frame.ts`), `list`, `str`, `num` (`api.ts`), `clean()` of `clean.ts` (ST-210 PR 1: this task starts after it), `Storage`-injected pattern of `theme.ts`.
- Not touched: `laws.ts` (RulesCard and the story page still use it), `hallmark.ts`, `registers.ts`.

**T-6 PR 1 checks, review, evidence** — `pr: 1`, wave 2, size S, lead. Start after: T-4, T-5.
- Local checks (below); the PR body records the `npm install-scripts ls --all --json` output and the lockfile-diff package count, `npm ls @codemirror/state`, the licence line, the pins, and the wrong cases tried; phase 8 review (reviewer and ponytail-review, `07_review.md` "PR 1"). `state.json` flipped.

### PR 2: the editor and its byte budget (wave 2, M)

**T-7 Red tests, PR 2** — `pr: 2`, wave 2, size M, story session. Start after: PR 1 merged (T-6). Waits: none.
- Rules: LW-05, LW-15 (lint glue: our placed diagnostics reach the state), LW-61's `canMount` (`[U]`), LW-63, LW-64 (`[F]` guard: no hex or palette name under `src/lawEditor/`), LW-68.
- Files: `src/lawEditor/lawLanguage.test.ts`, `lawLint.test.ts`, `lawSnapshot.test.ts`, `host.test.ts` (`canMount`), `budget/bundleBudget.test.ts` (LW-63: `CHUNK_GZIP_MAX = 135_000`, a `CHUNK_MEASURED` placeholder the lead sets in T-11, and the "no chunk but `index.js` and `lawEditor.js`" assertion), `package.json` (the `budget` script line only), `Makefile` (`make ui` runs `npm run budget`), `src/guards.test.ts` (R-65 reads `zones.toml`, which lists `src/lawEditor/**`).
- Reuse: `highlightTree` from `@codemirror/language` in Node (no DOM); `EditorState` without a view; `vite`'s JS `build()` into `os.tmpdir()` for the budget test (the committed `dist` is not touched); the `gzipSync(buf, {level: 9})` of `node:zlib`.

**T-8 Skeleton, PR 2** — `pr: 2`, wave 2, size S, story session. Start after: T-7.
- Files: `src/lawEditor/lawLanguage.ts`, `lawTheme.ts`, `lawLint.ts`, `lawSnapshot.ts`, `lawMerge.ts`, `load.ts` (`loadLawEditor`), `lawEditor.ts` (typed stubs; `mountEditor` and `mountConflict` throw), `Host.tsx` and `ConflictHost.tsx` (render the unavailable sentence only), `canMount`.

**T-9 Green: language, theme, lint glue, snapshot, editor entry, Host** — `pr: 2`, wave 2, size M, fresh coder (Sonnet). Start after: T-8.
- Rules: LW-05, LW-15, LW-61 (`canMount`), LW-64, LW-68, and the mount contract of archi section 4.
- Files: `src/lawEditor/lawLanguage.ts`, `lawTheme.ts`, `lawLint.ts`, `lawSnapshot.ts`, `load.ts`, `lawEditor.ts`, `Host.tsx`.
- Reuse: `lexLine` (never a second tokenizer), the pure placement of PR 1, `FOCUS_MIN_PX`'s role token for the ring, `--font-mono`; the spike's mounting snippet (`new EditorView({parent, root: shadow, state})`, the `Compartment` pair, `contentAttributes`).
- Brief: the only `import()` of `lawEditor.ts` is in `load.ts` (LW-06); `Host` releases the frame's hold when the import lands **or fails** and shows the failure sentence (LW-69); the editor box is a fixed-height role class, no number from the document (I-12); the theme overrides every package hex value and the lint underline (I-27); no `style=` and no `<style` in any file (guard); `textContent` for every tooltip and label; `drawSelection({cursorBlinkRate: 0})`; no `indentWithTab`, no search, no `@codemirror/autocomplete`. **Last step:** run `npm run budget` and put the measured gzip size in the task note; **above 135 000 bytes: stop** (stop 2).

**T-10 Conflict view** — `pr: 2`, wave 2, size M, fresh coder (Sonnet). Start after: T-9.
- Rules: LW-73 (mount part; the render side is PR 4), LW-62 (one chunk for both consumers).
- Files: `src/lawEditor/lawMerge.ts`, `lawEditor.ts` (exports `mountConflict`), `ConflictHost.tsx`.
- Reuse: `@codemirror/merge` `MergeView` (a: theirs read-only, b: mine editable), the same language and theme extensions; a read-only base instance through `mountEditor`. Measure again.

**T-11 PR 2 checks, measure, review** — `pr: 2`, wave 2, size S, lead. Start after: T-10.
- `npm test`, `npm run budget` (the build), `npx tsc --noEmit`, `npm run build`; the PR body quotes the measured chunk size, sets `CHUNK_MEASURED` in `bundleBudget.test.ts` (story-session commit, visible), lists the wrong case tried (import search); phase 8 review (`07_review.md` "PR 2").

### PR 3: the read side (wave 2, M)

**T-12 Red render rules and guards, PR 3** — `pr: 3`, wave 2, size M, story session, two commits. Start after: PR 1 merged and ST-210 PR 1 merged (`clean.ts`, the `FIXTURES` map) for the place rules (LW-70, LW-71, LW-81); the editor rules wait for PR 2 merged (T-11). Waits: none.
- Rules: LW-70, LW-71, LW-81, then LW-60, LW-61 (`[R]`), LW-62, LW-64..LW-67 (`[R]`), LW-69, LW-82, plus `route.test.ts` cases (`laws: 'law'` is one `FIXTURES` entry: honoured on `laws` only, dropped elsewhere; `sel` with a rule id round-trips).
- Files: `render/rules.mjs` (new rules, named constants, `HELPERS` that read the shadow root: `cm()`, `cmText()`, `cmActive()`), `render/check.mjs` (`serveDist(dist, {delay, status})`, `page.type(text)`, on top of ST-210 PR 1's hardening, keeping its three checks and its test), `src/route.test.ts`, `src/guards.test.ts` (the `RulesCard` export guard, the violation recorder constant).
- Reuse: the R-39 `securitypolicyviolation` recorder, `page.press`, the R-61 focus helpers, `FIXTURE`-style constants (`LAWS = '#/laws?fx=law'`), `getAnimations()` as R-43 does.

**T-13 Skeleton, PR 3** — `pr: 3`, wave 2, size S, story session. Start after: T-12.
- Files: `src/route.ts` (the one `FIXTURES` entry `laws: 'law'` and nothing else; integrator rule), `src/lawSource.tsx`, `screens/Laws.tsx` (`Laws()` stub; **`RulesCard` untouched**), `screens/LawFrame.tsx`, `screens/LawLayers.tsx`, `screens/LawSource.tsx` (stubs that render nothing), probe: every old page still loads with the stubs (the ST-203 T-12 probe).

**T-14 Place, list, frame, layers 1 to 3** — `pr: 3`, wave 2, size M, fresh coder (Sonnet: layout judgment). Start after: T-13.
- Rules: LW-70, LW-71 (layers 1 to 3), LW-40..LW-44 and LW-50..LW-53 as drawn, LW-43, LW-81 (the shipped `Actions` stay in the repository heading, one boy-scout sentence).
- Files: `screens/Laws.tsx`, `screens/LawFrame.tsx`, `screens/LawLayers.tsx`, `src/lawSource.tsx` (reads, fixture mount), `src/index.css` (a `/* laws */` section).
- Reuse: `Frame` and its props, `Statement`, `Rune`, `Hallmark`, `Moment` (`marks.tsx`), `outputInfo`, `Empty`, `Loading`, `useScope`, `inScope`, `useProjects`, `useRead`; the existing `lockLine` words of `laws.ts`.
- Brief: components look values up in the pure modules; nothing in a component decides a verdict, a band or a word; no `post`, `pilot`, `read` import in `Law*.tsx` (LW-80 guard; the existing `Actions` keep their `run` call sites unchanged); text nodes only.

**T-15 Layer 4, read-only editor in the frame, show in source** — `pr: 3`, wave 2, size M, fresh coder (Sonnet). Start after: T-14 and PR 2 merged (T-11).
- Rules: LW-60, LW-61, LW-62, LW-65..LW-67, LW-69, LW-71 (layer 4, Show in source, return), LW-82 (rule marks, names region).
- Files: `screens/LawSource.tsx` (read mode only: editor host, mode word, the diagnostics list read-only, `goTo`), `screens/LawLayers.tsx` (`Show in source` wiring through `useShowInSource`), `src/index.css`.
- Reuse: `Host` (PR 2), `useShowInSource` (`Frame.tsx`), `useAnnounce`, `ruleAt` and `namesAt` (`lawPlace.ts`, `lawVerdicts.ts`).

**T-16 PR 3 render green, evidence, review** — `pr: 3`, wave 2, size M, lead. Start after: T-15.
- Run `npm run budget` and `npm run render` (all LW rules of this PR and ST-203's); screenshots at 1440 and 390 in g3, g1, g2 (place; each layer; editor read mode); the network log showing the chunk loaded on layer 4 only; phase 8 review (`07_review.md` "PR 3"); hand-off note for ST-204 (the rule link target) and ST-211.

### PR 4: the edit side (wave 2, L)

**T-17 Red render rules and frame tests, PR 4** — `pr: 4`, wave 2, size M, story session. Start after: PR 3 merged (T-16). Waits: none.
- Rules: LW-72..LW-80 (`[R]`), LW-75's `[R]` side (the `[U]` `restorePlan` is PR F's T-26), LW-23's `beforeunload` registration.
- Files: `render/rules.mjs` (new rules; `RESTORE_DEADLINE_MS`; the four-run matrix of LW-75 as one parameterised rule), `src/draft.test.ts` (the `leaveAsk` and `beforeunload` cases not covered in PR 1), `src/guards.test.ts`.
- Reuse: the R-55 scroll helpers, `SCROLL_TOL_PX`, `TOUCH_H_PX`, `FOCUS_MIN_PX`, `page.type`, `serveDist` delay (PR 3), `history.back()` through `evaluate`.

**T-18 Skeleton, PR 4** — `pr: 4`, wave 2, size S, story session. Start after: T-17.
- Files: `screens/LawSource.tsx` (toolbar and regions as stubs), `src/lawSource.tsx` (`useDraft` signature), probe.

**T-19 Edit mode, toolbar, check, diagnostics panel, discard, leave, persistence** — `pr: 4`, wave 2, size M, fresh coder (Sonnet). Start after: T-18.
- Rules: LW-20..LW-27 as drawn, LW-30..LW-33, LW-60 (the edit half), LW-72, LW-74, LW-77, LW-78, LW-79 (check and mode announcements), LW-26 banner.
- Files: `screens/LawSource.tsx`, `src/lawSource.tsx` (`useDraft`: store-backed reducer, `saveDrafts` on change, `beforeunload`, the port context), `src/index.css`.
- Reuse: `draftReduce`, `checkReduce`, `checkView`, `placeResult` (PR 1), the fixture port, `Button`, `useAnnounce`; the diagnostics panel is ours, not `lintPanel`.
- Brief: the port call is made once per entry into `running` (a ref keyed on `seq`); the component never calls `check` on a keystroke; the leave ask is an inline region with three buttons, `Keep as draft` focused; the editor is read-only while `saving` (LW-34).

**T-20 Save region, receipt, stale list, conflict view** — `pr: 4`, wave 2, size M, fresh coder (Sonnet). Start after: T-19.
- Rules: LW-33..LW-38 as drawn, LW-73, LW-79 (receipt), LW-80.
- Files: `screens/LawSource.tsx` (save region), `screens/LawConflict.tsx` (new; reaches the conflict view only through `ConflictHost`), `src/lawSource.tsx`, `src/index.css`.
- Reuse: `saveSentence`, `canSave`, `saveOutcome`, `staleAfterSave`, `lastSaved`, `ConflictHost` (PR 2), the fixture port's scripted answers, `runInWindow`'s `null` convention (the fixture wrapper returns `null` when its window is closed, when it is busy and after a lost response: LW-34, LW-80).
- Brief: no `fetch`, `post`, `pilot`, `read`; the worktree pick list has no default and never `main`; a conflict view has no overwrite control; after any outcome nothing is sent again.

**T-21b Host hold and focuser, seen-at on leave, rail mark** — `pr: 4`, wave 2, size M, fresh coder (Sonnet: focus and timing judgment). Start after: T-19 and PR F merged (T-20 may run beside it; disjoint files).
- Rules: LW-75 (`[R]`), LW-76, LW-78 (rail mark), LW-68 (snapshot before destroy, focuser), LW-69 (hold released on failure).
- Files: `src/lawEditor/Host.tsx` (`hold`/`release`, `registerFocuser`, snapshot callback), `src/shell.tsx` (`laws` entry of the `count` map), `src/lawSource.tsx` (`seenAt` on leave, `sinceLeft` on return), `src/index.css`.
- Reuse: PR F's `useFrameSettle` and focuser registry, `data-focus-key`.
- Brief: additive; do not touch `screens/Frame.tsx` or `frame.ts` (PR F's); ST-211 edits `toList` in `Frame.tsx` (one line).

**T-22 PR 4 render green, evidence, review** — `pr: 4`, wave 2, size M, lead. Start after: T-20, T-21b.
- `npm run budget`, `npm run render` (every LW rule and ST-203's), the four-run round trip at both widths with screenshots before and after, the diagnostic on `link.grace_ends` (zoomed), the conflict view, the receipt, the three treatments; phase 8 review (`07_review.md` "PR 4"); the independent read of the pilot-write surface by a reviewer who reads RC-L5, RC-L6, RC-L13, RA-G12 and S1-V2, V3, V13 (not the summary); hand-off to ST-211 (`lastSaved`).

### PR 5: wiring check (wave 3, S)

**T-23 Bind `law.status` v2 and `law.check`** — `pr: 5`, wave 3, size S, fresh coder (Sonnet). **Waits: S-A5 PR 1.** Start after: PR 4 merged; S-A5 PR 1 merged and its golden sample captured from its own tests.
- Rules: LW-90, LW-91, LW-93 (check), LW-10 re-run on the S1 sample, LW-12.
- Files: `src/lawFacts.ts` (v2 names checked against the sample), `src/lawEnginePort.ts` (new; `check` through `read`, availability through `useStore().can`), `src/lawSource.tsx` (engine port chosen when the action is in the catalogue, fixture only on `fx`), `src/inputs.cases.ts` (`checkInput`; the story session writes it), `ui-inputs.json` (regenerated), the sample as a literal in `lawFacts.test.ts`.
- Reuse: `useRead`, `list`, `str`, `num`, `can`.
- **First step:** diff the sample against `cycle/03-requirements.md` RA-G7, RA-G10, RA-G11 and `08-contracts.md`; any difference is reported to the orchestrator (stop 3), not fixed. In particular: is `end` present and inclusive on the `unresolved link.grace_ends` diagnostic (line 12, columns 55 to 69, F-ATLAS `expected.json`), what is a `resolves[].ids` item, does a row carry the worktree, does `law.status` or a read take the copy (Q-7), does a `law.check` answer carry `explored` and the draft's facts (Q-4), and **measure** the largest `law.check` URL the real server and a browser accept, then replace `CHECK_URL_MAX` of LW-39 by it (Q-9: or A serves a POST). **Independent review at the border:** the reviewer reads the contract row and S1 step 3.

### PR 6: wiring save and close-out (wave 3, S)

**T-24 Bind `law.save`** — `pr: 6`, wave 3, size S, fresh coder (Sonnet). **Waits: S-A5 PR 2.** Start after: PR 5 merged; S-A5 PR 2 merged with its golden samples (`moved`, `unchanged`, `conflict`, `copy_busy` for each state, `save_to_main`, `path_invalid`, `law_save_unbound`).
- Rules: LW-92, LW-93 (save), LW-34 and LW-36 re-run on the samples, LW-80 (call only through the window).
- Files: `src/lawEnginePort.ts` (`save` through `runInWindow` with the `why` string `Open the Touch ID window to save this law`), `src/inputs.cases.ts` (`saveInput`), `ui-inputs.json`, the samples in `lawChecks.test.ts`, the worktree source in `src/lawSource.tsx` (from the work items, per Q-1).
- Reuse: `store.runInWindow` and its presence flow (`presence.ts` untouched), `isPresenceLost`, `lawChecks.saveOutcome`.
- **First step:** diff the samples against `08-contracts.md` A-C5b and RA-G12, RA-G13 (field names, the `conflict` and `copy_busy` shapes, `next_base`, where the `law_save_unbound` fact sits, whether `hash` is the saved file's, which file `base` is compared with: the named copy's); a difference is a stop 3. Handle `null` from `runInWindow` as LW-34 says (or as the pilot decided at L-19). Not touched: `Panel.tsx`'s `Bar`, `api.ts`, `presence.ts`, any Rust. **Independent review** (`execution.md` names `law.save`): the reviewer reads RA-G12, RA-G13 and S1-V2, V3, V13, V14.

**T-25 S1 demonstration and close-out** — `pr: 6`, wave 3, size S, lead with the pilot. **Waits: S-A5 PR 1 and PR 2 merged, PR 5 merged.** Start after: T-23, T-24.
- Rules: LW-94.
- The pilot runs S1 steps 3 and 7 and V2, V3, V13 on a scratch repository with the real engines (the C part of the integrated rehearsal): the report records what they understood and what they had to reopen. `state.json` phases 6 to 8 closed; hand-off notes (`lastSaved` for C.5, the rule link target for C.6); the known-limits section stays in `01_story.md` for #506.

## Dependencies and order

```
PR F: T-26 -> T-21 -> T-27 -> merge                       (beside PR 1, nothing else needed; ST-204 waits for it)
PR 1: T-1 -> T-2 -> T-3 -> (T-4 || T-5) -> T-6 -> merge   (L-5, L-6, L-19, L-21 answered before T-2)
PR 2: [PR 1 merged] T-7 -> T-8 -> T-9 -> T-10 -> T-11 -> merge
PR 3: [PR 1 merged] + [ST-210 PR 1] T-12 (place rules) -> T-13 -> T-14 ; [PR 2 merged] T-12 (editor rules) -> T-15 -> T-16 -> merge
PR 4: [PR 3 merged] + [PR F merged] T-17 -> T-18 -> T-19 -> (T-20 || T-21b) -> T-22 -> merge
PR 5: [PR 4] + [S-A5 PR 1] T-23 -> merge
PR 6: [PR 5] + [S-A5 PR 2] T-24 -> merge ; [both] T-25
```

T-7 may start while PR 1 is in review (it needs only PR 1's pure signatures); it cannot merge before it. T-12 to T-14 (place, frame, layers 1 to 3) need no editor and run beside PR 2. T-1 is the only task that touches the lockfile.

## Local checks (each PR, on `crates/web/ui`)

`npm test`, `npm run budget` (from PR 2 on: the full build is not in `npm test`, I-26), `npx tsc --noEmit`, `npm run build`, `npm run render` (Chrome via `CHROME_BIN` or the macOS path), `make ui` and `make ui-render`. No Rust crate is touched, so no `cargo` run, except that PR 5 and PR 6 run `cargo nextest run -p anvil --all-features ui_inputs` (the existing `ui_inputs_tests.rs`, which validates `ui-inputs.json` against the catalog). `git diff --name-only origin/main..HEAD` is checked against `zones.toml` before each push (no Full-zone file, no `.rs`, no `scripts/`). `anvil diff summarize` before every push.

## Pilot stops

Mandatory stops that can fire: **stop 1, edge case** (I-3, arbitration L-19): `store.tsx` (the presence wrapper) is not in `zones.toml`; making a lost response distinguishable from "nothing was sent" needs a change there, which this story does **not** make without the pilot's go; until then every `null` from `law.save` is `Not confirmed`. **Stop 2** at T-1 (a new package lists an install script, or the lockfile diff differs from the pins, or `StreamLanguage` is not exported by `@codemirror/language`) and at T-9 (chunk over 135 000 bytes). **Stop 3** at T-23 and T-24 (a contract difference) and if an arbitration is answered differently from the recommendation after tasks that assumed it.

Answers needed **before T-2** (they fix PR 1's types and red tests): **L-5** (locked skeleton: open for reading, editable with a warning), **L-6** (no default worktree, the pick list), **L-19** (lost response), **L-21** (Save waits for an edit after "Use their version as the base"). Before **T-12**: **L-8**, **L-11** (they shape the frame, not PR 1's modules), with L-1, L-2, L-3 and **L-22**. Defaults assumed without waiting, a veto allowed: L-4, L-9, L-12, L-15, L-16, L-17, L-18, L-20. L-13 is done (the independent pass), L-14 is housekeeping, L-10 goes to ST-211's batch, L-7 and Q-7, Q-8, Q-9 go to A now. If a wiring task finds a contract mismatch it stops (stop 3) and asks.

## Effort and delivery (for `state.json` `plan`)

About **46 agent-sessions** by the plan's own scale (S 1, M 2, L 3): PR F 4, PR 1 11 (T-1 1, T-2 2, T-3 2, T-4 2, T-5 3, T-6 1), PR 2 8, PR 3 9, PR 4 11, PR 5 1, PR 6 2 (plus the demonstration with the pilot). The first plan said about 21; the independent pass counted about 39 on the old sizing, and folding its findings adds PR F, the conflict host and loader, the F-ATLAS sync, the request bounds and the rule marks. Sessions are not sequential: PR F, PR 1 and T-12 to T-14 run in parallel, so the critical path to PR 4 merged is about 30 sessions. Human estimate 7 to 9 days divided by 3 (`feedback_estimations_agents`): **about 3 to 4 working days for PR F and PR 1 to PR 4**, counting two Chrome render rounds per PR (T-16, T-22), then the time S-A5 takes to land; recalibrate on PR 1's measured duration. **Bottleneck:** the arbitrations before T-2 (L-5, L-6, L-19, L-21) and before T-12 (L-8, L-11), then the wave 3 dependencies (S-A5 PR 1 and PR 2 on the critical path), then the render rules (Chrome) and the byte budget; code volume is not the limit.

## Hand-offs and alignments with the sibling plans (their leads apply what concerns them)

1. **ST-204** (KN-79, KN-80 wait "for ST-205 PR 4 / T-21"): they now wait for **PR F** (`story/st-205-frame-focus`: `restorePlan`, `useFrameSettle` and the focuser registry in `frame.ts` and `screens/Frame.tsx`), which needs no editor and lands beside PR 1. The first `[R]` consumer is ST-204's KN-79 or this story's LW-75.
2. **ST-210.** (a) This story starts its place rules after **ST-210 PR 1** (`clean.ts`, the generic `FIXTURES` map), adds `laws: 'law'` as one map entry plus its own `route.test.ts` case, and relies on ST-210 T-16 deleting only the `cockpit` entry. (b) ST-210's `returnPlan` can call PR F's `restorePlan` for the key and scroll part (two copies today; a third would call for the shared helper). (c) `ServedVerb`, `sendVerb` and `pilotWrites.ts` are ST-210's: this story neither defines nor uses a verb type; `law.save` goes through `store.runInWindow` in `lawEnginePort.ts`. (d) The colour guard reads every story's `zones.toml`: this one lists `src/lawEditor/**`, `LawConflict.tsx` and the `budget/` test. (e) `serveDist(dist, {delay, status})` is added after ST-210 PR 1's hardening and keeps its three checks and its test.
3. **ST-211.** The `/* laws */` block of `index.css` is created at the marked anchor ST-211 asks for; this story pins only its own `LW-` id subset in `guards.test.ts`; `lastSaved` is still published for C.5; the `toList` line of `Frame.tsx` stays disjoint from PR F's edit.
4. **A** (asked now, none blocks PR F, PR 1 to PR 4): L-7 (always serve `end`), Q-7 (a `law.status` or read that takes the copy), Q-8 (where the proposed text of S1 step 3 comes from), Q-9 (does `law.check` take a POST, or what URL size does the read route guarantee). **The pilot:** L-19 (`store.tsx`, stop 1).
