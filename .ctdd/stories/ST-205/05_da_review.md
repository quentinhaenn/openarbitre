# ST-205 — Devil's advocate (phase 5): C.4 Laws, reader, editor and Bench

Read after phase 4: `01_story.md`, `02_specs.md` (LW-01..LW-94), `03_archi.md`, `04_plan.md`, `zones.toml`, checked against `crates/web/ui/src` (`screens/Laws.tsx`, `laws.ts`, `screens/Frame.tsx`, `frame.ts`, `route.ts`, `shell.tsx`, `hallmark.ts`, `store.tsx`, `inputs.ts`, `inputs.test.ts`, `guards.test.ts`), `render/{check,rules}.mjs`, `vite.config.ts`, `.npmrc`, `crates/cli/src/wiring/law.rs`, `crates/ctdd/src/lex.rs`, `crates/cli/src/serve/expose.rs`, and the sources (`03-requirements.md` RC-L and RC-B, `04-information-architecture.md`, `08-contracts.md`, `cycle/03-requirements.md` RA-G3 to RA-G13, scenarios S1 and S5, `spike-codemirror.md`, `amendment-draft.md`, ST-203's `07_review.md` and the sibling plans ST-204, ST-210, ST-211).

**Independence caveat (arbitration L-13).** This pass was run by the planning session, not by a fresh agent. `execution.md` asks for an Opus-medium pass only on a Full zone or the merge gate, and this story has no Full-zone file; but it is the riskiest story of stream C (a new dependency, a pilot write, a shadow-DOM editor, a byte budget, two engine units not yet written). The findings were looked for against the code, not the documents.

Severity: **major** = a green result would mean less than it claims, or a pilot-visible lie, or a stop in waiting; **minor** = a cost or a wording.

## Findings

| Id | Sev | Finding | Evidence |
|---|---|---|---|
| O-1 | major | The 135 kB cap is thin. The spike measured 125.6 kB gzip with merge and no search, with a 20-line language and no theme. Our language, theme, lint glue, snapshot and wrapper come on top, and nothing measures it until late. | `spike-codemirror.md` section 1: 117.0 / 125.6 / 133.1 kB. |
| O-2 | major | `Frame.tsx` cannot see into a shadow root: a click inside the editor retargets to the host, which is not `FOCUSABLE`, so the editor focus is never saved; the restore is by index, so late content moves the target. The pilot's check (b) fails by construction. | `Frame.tsx` `save` (`closest(FOCUSABLE)`), layout effect `querySelectorAll(FOCUSABLE)[st.focus]`. |
| O-3 | major | `Frame` renders one layer, so leaving Source destroys the editor: selection, scroll and undo are lost on a layer switch, contradicting "same text, level, scroll and focus" and RC-L11's "position kept". | `Frame.tsx` `{layers[layer]}`. |
| O-4 | major | `RulesCard` is exported from `screens/Laws.tsx` and imported by `Story.tsx` (ST-211 edits it) and `Project.tsx`. Rewriting `Laws.tsx` carelessly breaks the story page. | grep of imports. |
| O-5 | major | The compiler counts columns in code points; JavaScript offsets are UTF-16 units. A placer that adds `col - 1` marks the wrong characters after any emoji, and the "exactly `link.grace_ends`" requirement then fails on a line the pilot wrote with an accent or an emoji in a title. | `lex.rs`: `cs: Vec<char>`, `col = i as u32 + 1`. |
| O-6 | major | `@codemirror/lint` maps a diagnostic through every edit, which is the "carry a result by position" the pilot's check (d) forbids, whenever the result is not from this document's history (a result of another revision). | CodeMirror lint field semantics; check (d). |
| O-7 | major | A `law.save` whose response is lost (connection drop after send) is an unknown outcome. Reporting it as a failure invites a retry that conflicts with the pilot's own commit (`conflict` with `theirs` equal to `mine`) and reads as "your save failed" when it did not. | RA-G12 atomic write and commit; `store.tsx` `run` returns `unreachable`. |
| O-8 | major | The `base` of `law.save` is the sha256 of the file the draft was opened from. Recomputing it in C from the editor text would break on CRLF, a BOM, a missing final newline or NUL: the hash would differ from the file's and every save would conflict, or worse, a normalised text would silently rewrite line endings. | RA-G12; CodeMirror normalises line breaks unless `lineSeparator` is set. |
| O-9 | major | The S1 acceptance ("exact span of `link.grace_ends`, 15 characters") depends on A serving `end`, inclusive, for the `resolve` diagnostic. RA-G7 says `end?` is optional. If A serves `start` only the acceptance cannot pass and C must not guess a span. | `03-requirements.md` RA-G7: `range: {start, end?}`; S1 acceptance 2. |
| O-10 | major | No contract says where C learns the registered worktrees of a repository or which one a work item uses; `law.save` needs a named worktree and the pilot's rule is "never silent apply to main". Without a source the Save control has nothing to offer. | `08-contracts.md` A-C5a/b; grep of `agents_chantier.rs` finds no list. |
| O-11 | major | Check answers can arrive out of order after a discard or a worktree change: a late answer for an old text would overwrite a newer result and paint diagnostics of the wrong text. | async port; no sequence in the first draft. |
| O-12 | minor | An auto-check on every keystroke would call `law.check`, which resolves names against the Rust items of a worktree (potentially heavy). RC-L12 says Check is an action. | RA-G11. |
| O-13 | major | LW-03 parses the compiler's Rust source: AGENTS.md rejects tests that assert on source text. | `AGENTS.md` "Rejected". |
| O-14 | major | `inputs.test.ts` fails on any literal `law.check` or `law.save` call without an `inputs.cases.ts` case; the Rust test validates `ui-inputs.json` against the catalog, which has no such action before S-A5. Writing the literals in PR 3 or PR 4 would turn CI red for an action that does not exist. | `inputs.ts` `scanActions`, `ui_inputs_tests.rs`. |
| O-15 | major | The spike saw one CSP violation (`style-src-attr`) when typing over a multi-line selection. A rule that asserts "zero violations" through typing would flake; a rule that tolerates all violations proves nothing. | `spike-codemirror.md` section 2, last paragraph. |
| O-16 | minor | `@font-face` is declared in `index.css` at document level. Fonts declared in the light DOM apply inside a shadow tree, but nothing proves it for JetBrains Mono here. | the ten faces of ST-203 R-39. |
| O-17 | major | The risk the spike names ("duplicate `@codemirror/state` breaks extensions") has no guard. | `spike-codemirror.md` risk 4. |
| O-18 | major | The lazy chunk's name and loading are assumptions: Vite names a dynamic chunk after its module, unhashed names are configured, and a `modulepreload` could pull it into the first load. The budget test, the "only on Laws" claim and the entry-chunk check all depend on the name. | `vite.config.ts` `chunkFileNames: 'assets/[name].js'`. |
| O-19 | major | The first draft had five PRs; PR 3 held the place, the frame, the draft lifecycle UI, the save region, the conflict view, the focus fix and the rail mark: not reviewable as a pilot-write surface. | the plan's first draft. |
| O-20 | minor | `fx` for the render runner (the engine is down in it) comes from ST-210 PR 2. If it has not merged, C.4's render rules have no page. | ST-210 plan, `fx` key. |
| O-21 | major | RC-L5 says "leaving with unsaved changes asks"; check (b) says a round trip returns to the same text. A hash router cannot veto a place change, so "asks" cannot mean a blocking prompt on every route change; and a draft that is discarded on leaving makes (b) impossible. | `route.ts` `go` sets `location.hash`; no `beforeNavigate`. |
| O-22 | major | A verdict bound by rule id is still bound by position in disguise when a rule id is used twice in a draft (hostile or accidental): both rules would show one verdict. | `law.status` verdicts keyed by id. |
| O-23 | major | `law.save` is named in `execution.md` "Independent reviews at the borders"; a plan without it would skip a mandated review. | `execution.md` section 2. |
| O-24 | minor | A locked skeleton (`locked_by`) is read-only in RC-L8's wording; RA-G12 says the lock refuses the *holder's* submit, not the pilot's save. A hard block would stop the pilot from fixing a law the agent cannot. | RC-L8, RA-G12 last sentences. |
| O-25 | minor | The caret blink is an infinite animation shipped by the package; ST-203's rule is "nothing loops" and R-43 and its guard assume it. | spike section 4; ST-203 AC-9. |
| O-26 | major | The shadow-root mechanism needs `adoptedStyleSheets` on shadow roots. Where missing, CodeMirror falls back to a `<style>` element, which the CSP refuses: an unstyled editor with no word saying why. | spike section 2; `style-mod`. |
| O-27 | minor | The 5 000-line fixture and the 50 000-line case render 36 lines only; render rules that read the text through the DOM would read part of it. | spike section 4. |
| O-28 | minor | `dist` is not committed (AGENTS.md); the budget test must not depend on a stale `../dist` and must not overwrite it. | `vite.config.ts` `outDir: '../dist'`, `emptyOutDir: true`. |
| O-29 | major | A restored scroll is clamped when the editor has not reserved its final height: the second pass of the focus and scroll restore finds a short body. | `Frame.tsx` sets `scrollTop` before late content exists. |
| O-30 | minor | `%` starts a comment only at column 1 (`lex.rs` skips a line starting with `%`); a mid-line `%` is a percent unit after a digit or a bad character. A highlighter that colours any `%` as a comment lies about what the compiler accepts. | `lex.rs`. |
| O-31 | major | The Bench is in C.4's scope (RC-B1..B4) but nothing in the first draft said what happens with a stray `value` in a row, an absent `uncovered` field, or an entered situation. "Not evaluable" could slip into "none" or an empty section. | RC-B2, RC-B3; S1 acceptance 2. |
| O-32 | minor | A rule id as `sel` (the C.6 link target) can match two repositories. | `contracts.md` "Documents and knowledge", rule links. |

## Disposition

Each finding was re-checked against the repository. Accepted amendments are numbered **Am-n** and live in `02_specs.md` "Amendments", which wins over the text below it; plan and architecture were edited to match. Scope, navigation, contract rows and the cycle stay with the pilot.

- **O-1 accepted.** Am-1: search is not installed (L-1); the budget test measures the built chunk (LW-63) with a tripwire at the measured size plus 4 000; T-9's last step measures and the unit stops above 135 000 bytes; the cheapest cuts, in order, if it ever comes to that: the conflict view as two read-only panes instead of `MergeView` (about 8 kB), then `historyKeymap` only where the default keymap has undo. A new amendment is the pilot's.
- **O-2 accepted.** Am-2 and L-3: keyed focus (`data-focus-key`, `composedPath()` for the shadow host), `restorePlan`, the settle gate; the editor host is `delegatesFocus` so `host.focus()` reaches the contenteditable; LW-75 runs warm and cold, reordered and not.
- **O-3 accepted.** Am-3: text in `lawStore`, selection, scroll and history snapshotted on unmount (LW-68); the history is two lines through `historyField`.
- **O-4 accepted.** `RulesCard` keeps its export; a guard on the export list (LW-70); `Story.tsx` and `Project.tsx` are not edited by this story.
- **O-5 accepted.** LW-11 with a literal; code points are converted to UTF-16 offsets once, in `lawPlace.ts`.
- **O-6 accepted.** Placement is the model's, fed to `setDiagnostics` after every transaction (CodeMirror's own mapping is overwritten); a result that is not from this document's history goes through `placeResult` and is quoted, not drawn (LW-16, LW-77). Residual risk: the model's `mapDiagnostics` and CodeMirror's rendering of a mapped range must agree on boundaries: LW-15 pins the insert-at-edge cases.
- **O-7 accepted.** Am-6: `outcome-unknown`, `Read the file again`, the three-way comparison (not saved, already in the file, now different); no retry; LW-35.
- **O-8 accepted.** `base` is the served `law_hash` verbatim; `loadText`/`saveText` identity over eight literals (LW-14); pure CRLF keeps CRLF through `lineSeparator`, mixed endings open read-only; `canSave` refuses when no hash is served (the pre-S-A5 state).
- **O-9 accepted, flagged to A.** LW-12 renders a missing end as a point and says so, never a guessed span; L-7 asks A to always serve `end` for `resolve` diagnostics (S1 acceptance 2 needs it); T-23's first step diffs the sample and stops (stop 3) if `end` is absent or exclusive.
- **O-10 flagged, not decided.** L-6 and Q-1: the Save control offers a pick list and no default; the engine port takes the list from the work items (field name to confirm with A or C.5); until then Save reads `Save unavailable: no copy to save to is known` and Check still works on the main checkout.
- **O-11 accepted.** Am-5: one at a time, `seq`, `reset` on discard and worktree change; LW-30 has the late-answer literal.
- **O-12 accepted.** L-12: explicit Check only, no auto-check, no chord (the pilot's shortcuts-off setting stays honest).
- **O-13 accepted with its reasoning.** `lawKeywords.test.ts` is a data sync with two failing fixtures and a hard failure on an unreadable array; it parses the compiler's source because no action serves the keyword list and RC-L1 requires the comparison; it is the family of ST-209's `\rigor` drift check. The AGENTS.md rejection targets tests that assert source text *instead of running the code*; here the code under test is the tokenizer (run in LW-01 to LW-04) and the Rust file is the reference data. Named in the PR 1 body.
- **O-14 accepted.** Am-7: ports before wiring; the literals and builders only in PR 5 and PR 6; LW-93.
- **O-15 accepted.** Am-4: one tolerated `style-src-attr`, in one named step, every other violation fails.
- **O-16 accepted as a rule.** LW-61 asserts the computed font family and `document.fonts.check`.
- **O-17 accepted.** T-1 `npm ls @codemirror/state` and the lockfile guard in LW-06.
- **O-18 accepted.** The module is named `lawEditor.ts` so the chunk is `assets/lawEditor.js`; LW-63 asserts the name, the absence of `modulepreload`, and the entry-chunk strings; LW-62 asserts the network behaviour.
- **O-19 accepted.** Am-8: six PRs; the edit side (PR 4) is the pilot-write surface reviewed on its own.
- **O-20 accepted.** T-12 starts after ST-210 PR 2, or the lead lands the one-line `fx` widening; stated in the plan.
- **O-21 flagged.** L-2: inside Laws the draft asks (keep, discard with a confirmation, stay); across places the draft is kept and marked on the rail, and `beforeunload` guards reload and close. Nothing is lost silently and (b) holds.
- **O-22 accepted.** Am-9: LW-41 binds no verdict to a duplicated id and says so.
- **O-23 accepted.** T-22 (PR 4) and T-24 name the independent reviewer and the documents they read.
- **O-24 flagged.** L-5: reading by default with the holder named; editing allowed with the warning; the engine's `law_locked` refusal at the holder's submit is the real guard.
- **O-25 flagged.** L-4: caret always solid.
- **O-26 accepted.** LW-61 and `canMount`: an unavailable sentence naming the cause; no fallback reading mode (the pilot's decision), L-15.
- **O-27 accepted.** Render rules read the document through the editor handle's `text()` exposed on the host as `data-` free, test-only accessor `host.__law.text()` registered by `Host.tsx` only when `fx=law` is on the route; they never infer text from the DOM.
- **O-28 accepted.** LW-63 builds into `os.tmpdir()`; `dist` is untouched.
- **O-29 accepted.** Archi section 7 item 4: the host reserves its final height; the settle gate re-applies the saved scroll once.
- **O-30 accepted.** LW-01 pins `%` at column 1 only; a mid-line `%` is `invalid` unless it follows a number.
- **O-31 accepted.** LW-51 (stray value), LW-52 (absent versus empty), LW-53 (entered rows are local and not evaluable).
- **O-32 accepted as a known limit.** First match in scope order, `also in <repo>` shown (archi 6).

**Verdict: go with the amendments above** (all applied to the files of this directory). No blocker for PR 1 to PR 4. Answers needed before the tasks they gate: L-1, L-2, L-3, L-5, L-6, L-11 before T-12 and T-17; the rest are defaults the plan already assumes. A stop 3 is expected to be possible at T-23 and T-24 (Q-2, Q-3, Q-4).

## Pilot arbitrations needed (with recommendations)

Asked in one batch with the wave 2 plan batch. None is a mandatory stop on its own; a wiring mismatch with L-7, L-8 or Q-1 to Q-4 is a stop 3.

1. **L-1 `@codemirror/search` is not installed.** The amendment authorises it as optional; no RC-L needs it; it adds 7.6 kB gzip to a chunk with about 9 kB of headroom; its reason (find in a long file for screen readers) belongs to #506. The rule list and the diagnostics panel are the navigation. **Recommend: do not install; add it under #506 with a budget amendment if the pilot asks.**
2. **L-2 What "leaving with unsaved changes asks" means.** Inside Laws (another domain, Back to list, closing the frame) an inline ask with `Keep as draft` (default), `Discard` (one more confirmation) and `Stay`; leaving the place keeps the draft, marks Laws on the rail, and `beforeunload` guards reload and close. A hash router cannot veto a place change. **Recommend: accept.**
3. **L-3 `Frame.tsx` (a shared C.1 file) gets a focus key and a settle gate in this story.** The fix of the UX review's check (b) belongs to the first consumer with late content and a shadow-root control; additive, about thirty lines, one line shared with ST-211 (`toList`). **Recommend: accept**; the alternative is to hand it to the C.1 lead as a separate PR and make PR 4 wait.
4. **L-4 The caret never blinks.** The package's blink is an infinite animation; the product's rule is that nothing loops (ST-203 AC-9). **Recommend: always solid.**
5. **L-5 A locked domain opens in reading mode with the holder named, and can be edited with a warning** (`Saving will make AT-12's next submit fail with law_locked`). RC-L8 says "open read-only"; RA-G12 says the lock refuses the holder's submit, not the pilot's save. **Recommend: accept**; the alternative (hard read-only) leaves the pilot unable to correct a law an agent holds.
6. **L-6 The worktree has no default and comes from a pick list**, never `main`, never the repository root; with no list, Save is unavailable with its reason and Check still runs on the main checkout. The list comes from the work items (Q-1). **Recommend: accept**; a typed path is rejected (a registered-but-wrong copy is the danger, not a typo).
7. **L-7 A diagnostic with no `end` is a point, never a guessed span**, and A is asked to always serve `end` (inclusive) for `resolve` diagnostics in S-A5 PR 1, which S1 acceptance 2 relies on. **Recommend: accept and ask A now** (one field, in A's PR 1 before it merges).
8. **L-8 Go to definition stops at the resolution.** Hover and the Proof row show what `law.status` serves (`resolves` terms, ids, status, `checks`); opening the Rust item at a file and line needs a location neither A nor B serves (a contract row: stop 3). **Recommend: accept for the MVP** and ask A whether `{path, line}` per resolved id is cheap to add to RA-G10 now.
9. **L-9 Unsaved drafts are mirrored to `sessionStorage`** (per tab, gone when the tab closes, 2 MiB cap, corrupt entries ignored) so a reload loses nothing. **Recommend: accept**; the alternative (memory only) loses a draft on a reload.
10. **L-10 The returned `rev` is published as `lastSaved(workItem)` for C.5** (RC-L6: the next action on the work item carries it); ST-211 reads it in its wiring task; until then nothing consumes it. **Recommend: accept**; the simpler alternative (C.5 re-reads the work item before acting) is correct but races a stale cache, which RC-L6's wording exists to prevent.
11. **L-11 The four frame layers carry Reading (Gist), Bench (Behaviour), Proof (Grounds) and Source (the editor)**, where the IA drew three synchronised panes. One frame model for every object is the consolidation; "Show in source" is RC-F5. **Recommend: accept.**
12. **L-12 Check is an explicit action** (a button), no auto-check on edit and no key chord: `law.check` compiles against the Rust items of a worktree, and the pilot's shortcuts-off setting stays honest. **Recommend: accept.**
13. **L-13 One fresh Opus-medium devil's-advocate pass on this plan** before the batch (about one session): the story has no Full-zone file, so none is mandated, but it is the riskiest of stream C. **Recommend: yes.**
14. **L-14 The known-limits section cites the pilot's VoiceOver results** as the four limits reported on 2026-12-20; the raw notes are not in the repository. **Recommend: point the plan at the notes (a path under `.ctdd/stories/ST-205/` or backlog #506) so the section can cite them verbatim**, then close.
15. **L-15 A browser without constructable stylesheets on shadow roots gets an `The editor is unavailable in this browser` sentence and no editor**, no fallback reading mode (the pilot decided none). **Recommend: accept.**
16. **L-16 The byte budget is 135 000 bytes, gzip level 9, on the built chunk `assets/lawEditor.js`** (decimal kilobytes, the stricter reading), with a tripwire at the measured size plus 4 000 so a creep is seen early; an overrun is a stop and a new amendment, never a quiet bump. **Recommend: accept.**
17. **L-17 Saving a text identical to its base is refused client-side** (`Nothing to save`): no empty commit, and the engine is not asked. **Recommend: accept.**
18. **L-18 Situations the pilot enters in the Bench are local to the page** (never stored, never sent to a check or a save), read `entered · not evaluable`, and are capped at 200 characters. **Recommend: accept.**

## Risks (carried from the plan)

1. The byte budget: 9 kB of headroom over the spike's floor, measured at T-9 (and T-10 with the merge view); an overrun is stop 2.
2. Wave 3 contract drift (the range end, `resolves.ids`, the worktree source, `copy_busy` and `conflict` shapes): stop 3 at each wiring task's first step; the model and the port isolate each.
3. The shadow root changes what the page can see: focus (fixed by the key), `document.activeElement`, find-in-page and screen readers (known limits), page CSS (tokens only). The render rules read the editor through its handle, not through the light DOM.
4. A pilot write with an unsaved draft is the data-loss surface: drafts kept in memory and `sessionStorage`, nothing retried, an unknown outcome never reported as a failure, the save sentence naming the copy and the file, and an independent border review.
5. The render runner runs with the engine down: every `[R]` rule runs on `F-LAW` and its port; the engine ports are exercised by `[U]` adapter tests on literal documents and by the S1 demonstration with the pilot.
6. Integrator files shared with ST-210, ST-211 and ST-204 (`03_archi.md` section 9): `route.ts` (one widening), `shell.tsx` (one map entry), `Frame.tsx` (disjoint lines), `rules.mjs` and `check.mjs` (append-only): this story edits them late and small.

## Open questions

- **Q-1** Where does C learn the registered worktrees of a repository and the work item each belongs to: a field of `agents.chantier.list` or `show`, or a new read? (T-24's first step; asked of A and of ST-211, which also needs the copy of a work item.)
- **Q-2** In `law.status` v2, what is an item of `resolves[].ids` (a path, a fully qualified name), and does it carry a file and line? (L-8.)
- **Q-3** Is `range.end` always present for a `resolve` diagnostic, and is it inclusive, as S1 states and F-ATLAS `expected.json` pins? (L-7, T-23.)
- **Q-4** Does a `law.check` answer carry the facts of the draft text (so the Proof layer can show them for the draft) and any revision field for the worktree head, or only diagnostics? (RA-G11 says both; the shape is to confirm at T-23.)
- **Q-5** Where are the pilot's raw VoiceOver notes, so the known-limits section can cite them rather than the four-line summary? (L-14.)
- **Q-6** Is the Node major pinned by `scripts/tools.env` the one the pilot's machine runs, so the gzip byte count of LW-63 is the same on both? (T-1 reads it; if two Node majors are in use the tripwire literal gets a per-major note.)
