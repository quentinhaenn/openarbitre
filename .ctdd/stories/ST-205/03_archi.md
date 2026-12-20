# ST-205 — Architecture (phase 3): C.4 Laws, reader, editor and Bench

Inputs: `01_story.md`, `02_specs.md` (LW-01 to LW-94), `spike-codemirror.md`, `amendment-draft.md`, `03-requirements.md` RC-L and RC-B, `04-information-architecture.md` "The law reader and editor", `08-contracts.md` (A-C4, A-C5a, A-C5b), `cycle/03-requirements.md` RA-G7 to RA-G13, the UI as it stands on `main` after ST-203 (`crates/web/ui/src`, `render/`), the engine side that exists (`crates/cli/src/wiring/law.rs`, `crates/ctdd/src/lex.rs`). This file decides **how**, never **what**: a scope, navigation, contract or dependency decision is an arbitration in `05_da_review.md`, and the design assumes its recommendation until answered.

No Rust, no `docs/contract/`, no authorization, presence or executor code. The only dependency is the validated CodeMirror amendment. Everything is `Gen` (`zones.toml`).

## 1. Reality check (what exists today, verified in the code)

- **Laws today.** `PLACE_OF.laws = 'laws'`, `PLACE_ENTRY.laws = 'laws'`, `App.tsx` renders `<Laws />` for the page. `screens/Laws.tsx` (154 lines) holds `RulesCard` (imported by `Story.tsx` and `Project.tsx`: it must keep its export), `RepoLaws`, `DomainCard`, `LawText` (a `<pre>` with each line's diagnostics beneath), `Actions` (Compile and Verify behind `run`, so the presence window). `laws.ts` reads `law.status` into `Domain {domain, law, spec, diagnostics: {line, col, code, kind, message}[], locked, lockedBy, verdicts: {id, verdict, detail, at, head}[]}`.
- **What the engine serves today** (`wiring/law.rs`, `status`): per domain the law text, the spec text, typed diagnostics with **line and column only** (`kind` `resolve`, `model_check`, lexical kinds), `skeleton_lock`, `locked_by`, and verdicts from the last `law verify` with one `head` and one `at` for all of them. No `law_hash`, no `spec_hash`, no range end, no per-rule facts, no `stale`, no `law.check`, no `law.save`. The compiler counts columns in characters (`chars()` index, 1-based, `lex.rs`), a comment is a line starting with `%`, a keyword is `\` plus alphabetic or `_` letters from a table of 45 (`KEYWORDS`), ids are capitals-dash-digits.
- **What S-A5 will serve** (`contracts.md`, unmerged, so **assumed until merged**): PR 1: `law.status` v2 (per domain `law_hash`, `spec_hash`, `locked_by`; per rule `{id, hash, range, resolves, checks, examples}`; verdict records `{head, clean, law_hash, spec_hash, stale}`; diagnostics `{file, range: {start: {line, col}, end?}, code, severity, source, message}`, `range: null` for a whole file; `explored` or `not_explored`), and `law.check {domain, text, worktree?}` (read-only, no presence; refusals `domain_unknown`, `worktree_unknown`). PR 2: `law.save {repo, worktree, path, base, text}` (pilot-only, presence; refusals in order `save_to_main`, `path_invalid`, `conflict {theirs: {hash, text}}`, `copy_busy {session, state}`; result `{hash, commit, next_base, rev}`; the fact `law_save_unbound {commit}`). **Not pinned anywhere:** the shape of `resolves[].ids` (what a Rust item id is, whether it carries a path and line), whether `end` is always present and whether it is inclusive (S1 says inclusive, pinned in F-ATLAS `expected.json`), where C learns the registered worktrees of a repository and which one a work item uses. These are open questions Q-1 to Q-4 (`05_da_review.md`); the design isolates each behind the port or the adapter.
- **The frame.** `screens/Frame.tsx` renders one layer at a time (`layers[layer]`), restores the saved scroll and then focus in a layout effect keyed on `[id, layer]`, and records focus **by index** among `a[href], button:not([disabled])` of the frame root (`querySelectorAll(FOCUSABLE)[st.focus]`). Consequences for C.4: a control inside a shadow root is not in that list and a click inside the editor retargets to the host (`closest(FOCUSABLE)` finds nothing), so the editor focus is never saved; content that appears after the first render (the lazy chunk, a list that loads) moves every later index and shorter content clamps the restored `scrollTop`; switching layers unmounts the editor.
- **The shell.** `route.ts` has `fx` only after ST-210 PR 2 (not on `main` yet); `m` means module on `settings`; `sel`, `l`, `at` carry the frame object, layer and line range (ST-203 R-11..R-17). `shell.tsx` `Places` draws a count per place from a small map (`needs`, `work`). `index.css` holds the role-based layer; `guards.test.ts` forbids hex values, palette names, `style=` and `<style`, `infinite` animations and outline removal in non-test sources. The runner `render/check.mjs` serves `dist` with the product CSP and `nosniff`, with `page.press` but no `page.type`, and no way to delay a file.
- **The input guard.** `inputs.test.ts` scans sources for literal action names in `read('x.y'`, `useRead('x.y'`, `run(`, `runInWindow(` calls and demands a case in `inputs.cases.ts` or a ledger line; `ui-inputs.json` is validated against the real catalog by the Rust test `crates/cli/src/ui_inputs_tests.rs`. An action absent from the catalog cannot be written as a literal call before its engine unit merges (Am-7).
- **Helpers to reuse, not re-implement:** `hallmarkOf` (`hallmark.ts`, own-key lookup, only `pass` and `passed` are struck), `registerOf`, `Statement`, `Rune`, `Hallmark`, `Moment` (`marks.tsx`), `outputInfo`, `age`, `layerOf`, `showInSource`, `backFromSource` (`frame.ts`), `useAnnounce` and the one live region (`shell.tsx`), `useRead`, `useStore().can`, `runInWindow` (`store.tsx`), `inScope`, `useScope` (`scope.ts`), `Empty`, `Loading`, `Button`, `Card` (`ui.tsx`), `list`, `str`, `num` (`api.ts`), the `Storage`-injected preference pattern of `theme.ts` and the planned `snooze.ts` (ST-210), `FOCUS_MIN_PX`, `TOUCH_H_PX`, `SCROLL_TOL_PX` and the other named thresholds of `rules.mjs`, the R-39 violation recorder. The only reused value from a sibling story is ST-210's `clean()` (control and bidirectional characters removed from engine text); if it has not merged when T-5 starts, T-5 writes a local `cleanText` of four lines and lists it for the boy-scout dedupe.

## 2. Module map

Legend: **A** created, **M** modified, **D** deleted. P = pure (`.ts`, no DOM, no CodeMirror; `node --test` imports it; `.tsx` cannot be loaded by `node --test`). E = editor side (`src/lawEditor/`, may import CodeMirror, still testable in Node when it needs no DOM). I = impure. PR = which PR owns it (section 10).

### Pure modules (P), `crates/web/ui/src/`

| File | | PR | Content |
|---|---|---|---|
| `lawMode.ts` | A | 1 | `KEYWORDS` (45), `lexLine(line)`, token classes, `isKeyword`. The only place that knows the dialect. LW-01 to LW-04. |
| `lawPlace.ts` | A | 1 | `placeDiagnostic(text, d)`, `mapDiagnostics(placed, edits)`, `placeResult(result, held)`, `loadText`/`saveText`, `lineStarts`, code-point to UTF-16 conversion. LW-10 to LW-16. |
| `draft.ts` | A | 1 | Types `Draft`, `DraftState`; `openDraft`, `unsavedRules`, `draftReduce`, `leaveAsk`, `editability`, `reconcile`, `sinceLeft`. LW-20 to LW-27, LW-36. |
| `lawChecks.ts` | A | 1 | `checkReduce`, `checkView`, `canSave`, `saveSentence`, `saveOutcome`, `staleAfterSave`, `lastSaved` reducers and the sentence table; the forbidden-word set for the test. LW-30 to LW-35, LW-37, LW-38. |
| `lawVerdicts.ts` | A | 1 | `ruleMark`, `bindVerdicts`, `guaranteesOf`, `specView`, `verdictReading`. LW-40 to LW-44. |
| `lawFacts.ts` | A | 1 (v1 and fixture), 5 (v2) | `toFacts(raw)`: `law.status` into `{domains: [{key, domain, law, spec, lawHash, specHash, lockedBy, rules, verdicts, diagnostics, explored}]}`, reading v1 and v2; tolerant (own-key reads, wrong types dropped, never throws). LW-90. |
| `bench.ts` | A | 1 | `benchRows`, `uncovered`, `addEntered`. LW-50 to LW-53. |
| `lawStore.ts` | A | 1 | Draft store over an injected `Storage` and an in-memory map: `loadDrafts`, `saveDrafts`, `lastSaved`, `seenAt` records. LW-24, LW-27, LW-38. |
| `lawPort.ts` | A | 1 | Types only: `LawPort {check, save, reread}` and its answers. No logic. |
| `lawFixture.ts` | A | 1 | `F-LAW` data and the fixture port (scripted answers, a call log). Data, written by the story session with the tests; kept after wiring as test data (the render runner has no engine). |
| `frame.ts` | M | 4 | `restorePlan(saved, present)` (LW-75), `FocusKey` type. Additive. |
| `route.ts` | M | 3 | `fx` widened to `'needs' \| 'law'` honoured only on `laws`; `sel` accepts a rule id (resolved by Laws). Integrator-owned (section 9). |
| `inputs.cases.ts` | M | 5, 6 | `checkInput`, `saveInput` cases (owner-written; a coder never edits it). LW-93. |

### Editor side (E), `crates/web/ui/src/lawEditor/` (the only importers of `@codemirror/*` and `@lezer/*`)

| File | | PR | Content |
|---|---|---|---|
| `lawLanguage.ts` | A | 2 | `StreamLanguage` over `lexLine` (per-line tokens), class to `@lezer/highlight` tag table (total), `HighlightStyle` mapped to CSS classes. LW-05. |
| `lawTheme.ts` | A | 2 | `EditorView.theme` and base theme with `var(--…)` only; gutter, active line, selection, focus ring, lint markers, tooltip, panel. LW-64. |
| `lawLint.ts` | A | 2 | The diagnostics extension: our pure `placeDiagnostic`/`mapDiagnostics` results are given to `setDiagnostics` on every transaction (CodeMirror's own mapping is overwritten so the panel and the marks always agree); gutter marker, hover tooltip built with `textContent`. LW-15, LW-61. |
| `lawSnapshot.ts` | A | 2 | `snapshotOf`, `restoreState` (Am-3). LW-68. |
| `lawMerge.ts` | A | 2 | `mountConflict(host, {base, theirs, mine})` over `MergeView` (theirs on the left, mine editable on the right) plus the read-only base. LW-73. |
| `lawEditor.ts` | A | 2 | The lazy entry (chunk name `lawEditor`): `mountEditor(host, opts) → handle {setMode, setText, setDiagnostics, goTo, focus, snapshot, destroy, onChange, onSelection}`; builds the extensions, the `Compartment`s (mode, wrap), `drawSelection({cursorBlinkRate: 0})`, `lineWrapping`, `history`, `defaultKeymap`, `historyKeymap`, line numbers, `EditorState.readOnly` and `EditorView.editable` together, `EditorState.lineSeparator`, `contentAttributes` (`aria-label`, `aria-multiline`, `spellcheck=false`). |
| `Host.tsx` | A | 2 | The React wrapper (about 40 lines): creates the host div and its open shadow root (`mode: 'open'`, `delegatesFocus: true`), `import('./lawEditor.ts')` on mount, reserves the final height before the chunk lands, registers with the frame's settle gate, forwards props, destroys on unmount. `canMount(env)` (pure, tested) refuses without constructable stylesheets. |

### Impure modules (I)

| File | | PR | Content |
|---|---|---|---|
| `lawSource.tsx` | A | 3, 4 | `useLaws(repo)` (reads `law.status` through the existing `useRead`, `toFacts`), `useDraft(key)` (store-backed reducer, persistence, `beforeunload`), the port context (`LawPortCtx`, fixture or engine). |
| `lawEnginePort.ts` | A | 5, 6 | The engine implementation of `LawPort`: `check` through `read`, `save` through `store.runInWindow`, `reread`. The only file that writes the action ids and builders (Am-7). |
| `screens/Laws.tsx` | M | 3 | The place: list of repositories, domains, rules and draft marks; opens `LawFrame`; **keeps `RulesCard` and its signature**. |
| `screens/LawFrame.tsx` | A | 3, 4 | The frame composition: header (revision line, banner of LW-26/LW-27), the four layers, the toolbar slot. |
| `screens/LawLayers.tsx` | A | 3 | Reading, Bench and Proof layer bodies (look values up; hold no rule). |
| `screens/LawSource.tsx` | A | 3, 4 | Layer 4: editor host, toolbar, check line, diagnostics panel, save region, receipt, conflict view, leave ask. |
| `screens/Frame.tsx` | M | 4 | `data-focus-key` save and restore, the settle gate (`useFrameSettle`). Shared (section 9). |
| `shell.tsx` | M | 4 | One mark on the Laws place in `Places` (`[data-unsaved-mark]`). Shared. |
| `index.css` | M | 3, 4 | A few role-based rules for the list, the toolbar and the three panes; no hex, no palette name. |
| `render/rules.mjs`, `render/check.mjs` | M | 2, 3, 4 | The LW render rules (story session only); `serveDist(dist, {delay})`, `page.type(text)`, helpers to read the shadow root. |
| `package.json`, `package-lock.json`, `CONTRIBUTING.md` | M | 1 | The amendment and the exact pins. |

## 3. The dialect and the editor language

`lawMode.ts` is a pure line lexer that mirrors `lex.rs` (same classes, same word rules). The editor language is a thin `StreamLanguage`: its `token(stream, state)` asks `lexLine` once per line (`stream.sol()`), keeps the line's tokens in the state and consumes them one by one, so **no tokenizing logic lives in CodeMirror code** and the pure tests cover it (LW-05 asserts equality through `highlightTree`). The only translation is a total class to tag table (`@lezer/highlight`: keyword, invalid, title, id, value, builtin, term, literal, operator, comment). The colours are the IA's "highlighting v2": declarations in bronze, clauses in text-secondary, everything by role token; the theme maps each tag class to a CSS class whose colour is `var(--…)` in the theme, so the same classes can colour an excerpt in React spans later (C.3) without CodeMirror.

## 4. The editor component

- **Mounting.** `Host.tsx` creates `div[data-law-editor][data-focus-key="law-editor"]`, attaches an **open** shadow root with `delegatesFocus: true` (so `host.focus()` focuses the contenteditable), and calls `new EditorView({parent: shadow, root: shadow, state})`. CodeMirror then adopts its stylesheets into the shadow root, which the product CSP allows (`style-mod` uses `adoptedStyleSheets` for a shadow root); no `<style>` element, no change to the server header (spike section 2). Page tokens (colours, `--font-mono`) reach the editor as inherited custom properties; the `@font-face` rules of `index.css` are document-level and apply inside the shadow tree (R rule LW-61 asserts the computed family). `canMount(env)` is false when `ShadowRoot.prototype.adoptedStyleSheets` is missing: the host shows the unavailable sentence and mounts nothing (no fallback reading mode).
- **One instance, two modes.** A `Compartment` holds `[EditorState.readOnly.of(ro), EditorView.editable.of(!ro)]`; `setMode` reconfigures it. The view, the DOM nodes, the document, the selection and the scroll are the same (spike section 3). The rule in focus is derived from the selection head and the rule ranges (pure `ruleAt(rules, head)` in `lawPlace.ts`).
- **The document is the draft's.** The text the editor shows is `lawStore`'s draft text; the editor reports changes upward (`onChange(edits, text)`), the draft reducer owns `text`; `setText` is used only for discard and "take theirs", as one transaction (undoable). Line endings: `EditorState.lineSeparator` is set from the loaded text when it is pure CRLF, so `doc.toString()` is byte-identical to what was loaded (LW-14).
- **Diagnostics.** The model places diagnostics (`lawPlace.ts`); the extension passes them to `@codemirror/lint`'s `setDiagnostics` after every transaction, recomputed from `mapDiagnostics`. Stale marks use a distinct class (a dashed underline and a gutter glyph, plus the word in the panel). The panel is **ours** (React, section 6), not `lintPanel`, so it can hold `outside` and `removed` entries and be complete for a screen reader (known limit 4). The hover tooltip uses `textContent`.
- **A test accessor, fixture route only.** When `route.fx === 'law'`, `Host.tsx` sets `host.__law = {text(), selection(), scrollTop()}` (read-only getters over the editor handle) so the render rules read the real document, selection and scroll, not the 36 rendered lines (O-27). It is absent on every other route; a guard asserts the identifier appears only in `Host.tsx` and `render/rules.mjs`.
- **No search, no `indentWithTab`, no folding, no autocompletion.** Line wrapping on (390 px). `drawSelection({cursorBlinkRate: 0})`.
- **Snapshot across layers.** `Frame` mounts one layer at a time, so the editor is destroyed when the pilot goes to Gist. `LawSource` calls `handle.snapshot()` in its cleanup and stores `{selection, scrollTop, history}` in `lawStore` (memory only; the text is persisted separately); on mount it passes the snapshot to `mountEditor`, which restores through `restoreState` (history via `historyField.toJSON`/`fromJSON`). A snapshot that no longer fits is clamped to the end, silently.
- **Conflict view.** `lawMerge.ts` mounts `MergeView` (a: theirs read-only, b: mine editable, `highlightChanges`, `gutter`), in its own shadow root, and a read-only base instance above it labelled `Base`. It is a second mounting, not the law editor, so RC-L11's "one component" is about reading and editing the law, which stays one instance. Its edits to `mine` flow to the same draft text.

## 5. The model

```
Facts      = { domains: Domain[] }                       // lawFacts.ts, from law.status v1 or v2
Domain     = { key, repo, domain, path, law, spec, lawHash?, specHash?, lockedBy[], rules: Rule[],
               verdicts: Record[], diagnostics: Diag[], explored? }
Rule       = { id, hash?, range?: {from, to}, kind, title, resolves[], checks[], examples[] }
Diag       = { range: Range | null | undefined, code, severity, source, message }   // v1 rows become point ranges
Draft      = { key, base: {hash, text}, text, worktree?, workItem?, mode: 'read'|'edit', state: DraftState,
               check: CheckState, locked?: string[] }
DraftState = 'editing' | 'confirming-discard' | 'saving' | 'conflict' | 'outcome-unknown' | 'saved'
CheckState = { kind: 'unavailable'|'never'|'running'|'answered', seq, forText?, at?, diagnostics?, worktree?, reason? }
Port       = { check(req): Promise<Answer>, save(req): Promise<Answer|null>, reread(key): Promise<Served> }
```

- `draftReduce(draft, action)` is the whole lifecycle in one pure function: actions `edit`, `setMode`, `chooseWorktree`, `requestDiscard`, `confirmDiscard`, `cancel`, `checkStart/Answer/Reset`, `saveStart`, `saveAnswer`, `conflictMove`, `served` (a re-read arrived: reconcile). **No action returns an effect**; the component runs the port call when the state enters `saving` or `running`, once per entry (a ref keyed on `seq`), and dispatches the answer. This is why "nothing is retried" is a property of the reducer (LW-35).
- **Base is the served hash.** `openDraft` takes `served.lawHash` verbatim; C never hashes text. For v1 (no hash served) `base.hash` is absent: `canSave` refuses with `The server does not serve the file's hash yet` and the draft is read-only for saving (editing and check stay possible); this is the pre-PR-5 state and the pre-S-A5 state of the real server.
- **Verdict binding** (`bindVerdicts`) takes the rules of the **current text's facts** and the records; it never receives a line number. It cannot attach by position because it has none.
- **The check answer** is `{diagnostics, facts}` for the checked text; the model keeps `forText` (the exact string) so equality, not a hash, decides `stale`.
- **Ports.** `LawPort` has two implementations: the fixture (PR 3, PR 4; scripted, logs every call) and the engine (PR 5, PR 6). The screen never knows which. This is not a single-implementation trait: the fixture is the test double the render runner needs because the engine is down in it.

## 6. The screen

- **Place.** `Laws()` reads `projects` (as today) for repositories in scope, `useLaws(repo)` per repository, and renders `nav[aria-label="Laws"]`: repository headings, domain links (`sel`), the rule count, the draft mark. A `sel` that is a rule id (matches `^[A-Z]+-\d+$` and exists in the facts in scope) resolves to its domain and focuses the rule; if several repositories hold it the first in scope order opens and the page says `also in <repo>`. With `fx=law` the data and the port are the fixture's.
- **Frame.** `LawFrame` builds `FrameProps`: `id` = the domain key (so the frame's layer memory is per domain), title the domain, status the revision line `law L0 · spec S0 · head B0` (`outputInfo` words) and the lock word, actions `Talk to the agent` only (the law actions live in the Source layer's toolbar, where the text is), `layers` as in LW-71, `inspect` the diagnostics summary at 1440 px.
- **Layer 1 Reading** (`LawLayers.tsx`): rules as sentences with their hallmark and `Statement` marks; unknowns first. **Layer 2 Behaviour:** `bench.ts` rows. **Layer 3 Grounds:** `lawVerdicts.ts` rows (four guarantees, compile line, lock, the generated spec in a numbered `<pre>` labelled generated; a long spec is a plain `<pre>`, not CodeMirror). **Layer 4 Source** (`LawSource.tsx`): the toolbar (`role=toolbar`, wrapping, 44 px targets), the mode word, the editor host (min height reserved from the line count), the check line, the diagnostics panel, the save region (worktree pick list, the sentence of LW-33, the button, the receipt), the conflict view, the leave ask (an inline `role=alertdialog`-free region with three buttons, not a modal: the shell has no modal pattern outside `Panel`).
- **Leaving.** The frame's own `Back to list`, a domain link inside Laws and the layer links go through `leaveAsk` (an `onClickCapture` on the Laws place, the way `Frame` already captures); a place change is not interceptable in a hash router and keeps the draft (`lawStore`), the rail mark and `beforeunload` cover it (arbitration L-2).
- **Save region.** The pick list shows the worktrees the port serves (fixture: two; engine: from the work items, Q-1) with the work item next to each; there is no default and no `main`. The button label is `Save: commit to <worktree>`; the sentence of LW-33 sits above it. Pressing it enters `saving`; the component calls `port.save` once; the answer goes through `saveOutcome`. Receipt, stale list and live-region sentences come from `lawChecks.ts`.
- **Announcements.** One polite live region (`useAnnounce`): mode change, check result, save result and refusal.

## 7. The frame fix (Am-2, check (b))

`Frame.tsx` today stores `focus: index`. The change, additive and about thirty lines:

1. Any control may carry `data-focus-key`; `save` stores `focus: key` when the clicked or active control (or the shadow host containing the event target, through `composedPath()`) has one, else the index as today. The editor host has `data-focus-key="law-editor"`.
2. Pure `restorePlan(saved, present)` (in `frame.ts`): given the saved `{scroll, focus}` and the list of keys now present, returns `{scroll, focusKey | focusIndex | 'heading'}`: a key present gives that key, a key absent gives the heading (never another control), a number is used only when no key was saved.
3. A **settle gate**: a context `FrameSettle` with `hold()` returning `release()`. `Host.tsx` holds while its chunk loads and while its content has no final height; the frame applies the restore plan in its layout effect as today **and again once** when the held count reaches zero, unless the pilot has touched anything in between (`pointerdown`, `keydown`, `wheel`, `touchstart` on the frame set `touched`). The first application is kept (it is right for every layer without late content); the second is a no-op for them.
4. The editor host reserves its final height before the chunk lands (`lineCount * lineHeight`, from the draft text, in a CSS custom property set by a role class, no inline style) so a restored `scrollTop` is not clamped.

ST-211 edits `toList` in the same file (one line, `listRoute`); the two edits are disjoint and whoever merges second rebases. ST-204 does not edit `Frame.tsx`.

## 8. The bundle and the CSP

- **Chunking.** The only `import()` of `lawEditor/lawEditor.ts` is in `Host.tsx`. With the product's unhashed chunk names the lazy chunk is `assets/lawEditor.js` (named by the module file name; T-1 confirms the name on a build and the test asserts it). No other module imports `@codemirror/*`: the importer guard LW-06 and the entry-chunk string check LW-63 enforce it.
- **Budget.** Measured in the spike with a 20-line language: 117.0 kB gzip without search and merge, 125.6 kB with merge, 133.1 kB with search too. C.4 installs **merge but not search**: floor 125.6 kB plus our code (language, theme, lint glue, snapshot, wrapper: estimated 3 to 7 kB gzip). **Cap 135 000 bytes, gzip level 9 of the built chunk** (LW-63), with a tripwire at `CHUNK_MEASURED + 4 000`. The first real measure is the last step of T-9 and goes in the PR 2 body; if the chunk is above the cap the unit stops (stop 2: a new amendment) and the cheapest cuts are listed in the DA (merge view replaced by two read-only panes; history keymap). The figure is reproducible: Node's major is pinned by `scripts/tools.env`, the lockfile pins every package, the cap uses `zlib` level 9 on the bytes Vite wrote.
- **CSP.** Unchanged. The shadow root is the whole mechanism; `style-src 'unsafe-inline'` is refused. The runner already serves the product header and records `securitypolicyviolation`.
- **Supply chain.** Exact pins (`--save-exact`, `.npmrc` already has it), `ignore-scripts=true` already in `.npmrc`, `npm install-scripts ls` in T-1 (stop on any script), `npm ls @codemirror/state` shows one copy (and the lockfile guard of LW-06), licences MIT (spike). The amendment text and the measures: `amendment-draft.md`, `spike-codemirror.md`.

## 9. Shared integrator files (listed precisely)

| File | Owner | What C.4 changes | Rule | Conflict hazard |
|---|---|---|---|---|
| `crates/web/ui/src/route.ts` (+ `route.test.ts`) | stream C lead (README, "Integrators") | PR 3: widens `fx` to `'needs' \| 'law'` honoured on `laws` only (one line in the type, one entry in the per-page table ST-210 adds); no new key | `fx` is dropped on every other page and never written by a place link (ST-210 N-63 rule, extended by one literal case); `sel` carries a domain key or a rule id | ST-210 PR 2 adds `fx` first; if it has not merged at T-13, the lead lands the one-line widening; ST-211 edits `listRoute`, ST-204 adds a Knowledge entry: all append-only |
| `crates/web/ui/src/shell.tsx` | stream C lead | PR 4: in `Places`, the `count` map gains `laws: <UnsavedMark/>` (reads `lawStore`'s unsaved count; renders nothing at zero) | LW-78 | ST-210 adds `needs: <NeedsBadge/>` in the same map: adjacent lines, rebase |
| `crates/web/ui/src/App.tsx` | stream C lead | none expected (`laws: <Laws />` is already the page); if the provider for drafts needs a mount point it is `LawStoreProvider` inside `Shell`, one line, PR 3 | LW-70 | ST-210 mounts `NeedsProvider`: adjacent |
| `crates/web/ui/src/index.css` | C.1 first, then each story appends | PR 3, PR 4: a section `/* laws */` of role-based rules (list, toolbar, three panes, receipt, banner); no hex, no palette name, no inline style | guards R-65 | append-only block; each story adds its own section |
| `crates/web/ui/render/rules.mjs` | story session only | PR 2, 3, 4: new rules LW-60..LW-80 appended, thresholds as named constants (`RESTORE_DEADLINE_MS`, `LEX_MAX_MS`, `CHUNK_*` live in the unit test), `PAGE_CASES.laws` unchanged | a coder never edits it (guard on return) | append-only; ST-210, ST-211, ST-204 append too: rebase |
| `crates/web/ui/render/check.mjs` | story session | PR 2: `serveDist(dist, {delay})` (a map from path to milliseconds), `page.type(text)` (`Input.insertText`), nothing else | LW-75 needs the delay, LW-60 the typing | ST-210 PR 1 hardens `serveDist` (prefix check, decode guard): the delay option is a third argument added after it; rebase |
| `crates/web/ui/src/screens/Laws.tsx` | C.4 | PR 3: the `Laws()` place rewritten; `RulesCard` unchanged (export, props, markup tone mapping) | LW-70 (export guard) | `Story.tsx` (ST-211 edits it) and `Project.tsx` import `RulesCard`; they are not edited here |
| `crates/web/ui/src/screens/Frame.tsx` | C.1 first | PR 4: focus key, `restorePlan`, the settle gate | LW-75, `frame.test.ts` | ST-211 edits `toList`: disjoint lines |
| `crates/web/ui/src/guards.test.ts` | append-only | PR 1: the LW ids pinned, the importer guard, the lockfile guard, the no-`api.ts`-import guard for `lawEditor/` and `Law*.tsx`; R-65's file list picks `src/lawEditor/` | LW-06, LW-64, LW-80 | append-only |
| `crates/web/ui/src/inputs.cases.ts`, `ui-inputs.json` | owner session | PR 5, PR 6: two cases | LW-93 | only these PRs |
| `crates/web/ui/package.json`, `package-lock.json`, `CONTRIBUTING.md` | the amendment | PR 1 only | the validated amendment | the lockfile diff is large and mechanical: PR 1 is the only PR that touches it |

## 10. PRs and why six

1. **PR 1, `st-205-amend-model` (wave 2):** the amendment and install; the pure model and its tests; the fixture data and port. No UI, no editor: reviewable as logic, and the one PR that touches the lockfile.
2. **PR 2, `st-205-editor` (wave 2):** `src/lawEditor/`, the Host, the budget test, the runner additions, the editor render rules. The riskiest measure (bytes, CSP, shadow root, one instance) is proven alone, early, before any screen depends on it.
3. **PR 3, `st-205-laws-read` (wave 2):** the place, the frame, Reading, Behaviour and Grounds, the read-only editor in layer 4, the route widening. The read side is shippable alone (a better Laws page).
4. **PR 4, `st-205-laws-edit` (wave 2):** edit mode, toolbar, check line and panel, discard and leave, persistence, the save region and receipt and the conflict view **on the fixture port**, the `Frame.tsx` fix, the rail mark. The pilot-write surface is complete and proven before the engine exists.
5. **PR 5, `st-205-wire-check` (wave 3, waits S-A5 PR 1):** `law.status` v2, `law.check`, input case.
6. **PR 6, `st-205-wire-save` (wave 3, waits S-A5 PR 2):** `law.save`, input case, the S1 demonstration, close-out.

Merge order: PR 1, PR 2, PR 3, PR 4 serially (each starts after the previous merges; T-7's red tests may start while PR 1 is in review), then PR 5 and PR 6 in the order their engine units land. Merge commit, never squash; `main` merged into the branch first; `anvil diff summarize` before push; the orchestrator merges.

## 11. Risks

1. **The byte budget** is thin (cap 135 000, floor 125 600 before our code). Measured at T-9, tripwire, no search; the cuts are named in the DA; an overrun is a stop, not a quiet bump.
2. **Shadow DOM breaks things that assume the light DOM:** `Frame`'s focus capture (fixed by the key), `document.activeElement` (it is the host; the render rules read `shadowRoot.activeElement`), browser find-in-page (known limit), screen readers (known limits), page-level shortcuts (none are bound), CSS from the page (tokens only).
3. **A wire contract that differs** (range end absent or exclusive, `resolves.ids` shape, the worktree source, `copy_busy` fields): isolated behind `toFacts` and the port; first step of each wiring task is a diff against the contract and a stop 3.
4. **A pilot write with an unsaved draft is the data-loss surface:** drafts are kept in two places, nothing is retried, an unknown outcome is not a failure, and the save sentence names the copy; the independent border review reads the contract row and the scenario.
5. **The render runner runs with the engine down:** every `[R]` rule runs on the fixture and its port; the engine ports are exercised by `[U]` adapter tests on literal documents and by the S1 demonstration.
6. **Integrator files shared with ST-210, ST-211, ST-204** (section 9): this story edits them late and small, after C.2's PR 2.
