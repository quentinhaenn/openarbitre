# ST-220 phase 8 review: PR #553 (design/g3-lecture, head 7608deec)

Read-only review of the full diff against origin/main. `npx tsc --noEmit` clean; `npm test` 764 pass, 0 fail. Browser scripts (render/*.mjs) not run.
No write or network call from fixtures found in ReviewG3.tsx or the render scripts (read-only local server, temp dir).

## Blocker

None.

## Should-fix

1. `crates/web/ui/src/ui.tsx` (`Unoffered`, ~l.78-82), used by Laws.tsx:153, Knowledge.tsx:200/294, Roadmap.tsx:29, Story.tsx:345, Milestones.tsx:62, Inbox.tsx:324, Settings.tsx.
   Scenario: callers gate on `!can([...]).real`; while `conn === 'loading'` the catalogue is null so `can` is false, and `Unoffered` prints "the local service does not offer this yet". That states as fact something not yet known (unavailable shown as "not offered").
   Fix: render a loading state (or nothing) when `conn === 'loading'`; keep the "does not offer" wording for `live`.

2. `crates/web/ui/src/excerpt.ts` `hunks()` (new, ~25 lines of pairing logic that feeds the FullDiff +/- counts) has no test: `excerpt.test.ts` imports only `byPath`, `expand`, `pick`.
   Scenario: a regression (wrong pairing, `seen` dedupe, edge context) changes the added/removed counts shown to the pilot with no test failing.
   Fix: one test with literal windows and blocks asserting exact rows and counts, plus a block whose range is not in any window (skipped).

3. `crates/web/ui/src/shell.tsx` `More` (~l.93-118): Escape moved from a window listener to React `onKeyDown` on the container. It only fires when focus is inside the box.
   Scenario: Safari (and Firefox on macOS) do not focus a button on click, so after opening the menu with the mouse, Escape does nothing (focus on body); before this PR it closed.
   Fix: keep the window Escape listener (with `e.defaultPrevented` guard) or move focus to the first item on open by mouse too.

## Nit

1. `crates/web/ui/src/screens/ReviewG3.tsx:545-562` global key handler does not look at an open modal `<dialog>`. With the Inspect panel open and a Modal on top, Escape closes the modal (native) and also the reader; j/k/o act behind it. Fix: return early if `document.querySelector('dialog[open]')`.
2. `ReviewG3.tsx:33` and `morph.ts:11`: `startViewTransition(...).updateCallbackDone.then(after)` has no catch; if `update` throws, an unhandled rejection and `after` never runs. Fix: `.then(after, after)` or a catch.
3. `ReviewG3.tsx:70` header says "fixture text from git": a provenance claim the UI cannot check; "fixture text" is enough.
4. `AgentPanel.tsx:46` window Escape listener ignores `defaultPrevented`; Escape with the agent panel and the reader both open closes both (pre-existing, now more reachable).
5. `proofs.ts` `gate` text "Open every source to unlock Accept and Refuse" promises an unlock that never comes on fixtures (the buttons are always `disabled`). Second sentence is honest only after all are opened; reword the first to "Accept and Refuse are off on sample data; sources opened: n of m".
6. `ReviewG3.tsx:136` `useCurrent` effect depends on `[fx.id]` but reads `ids` (stable per fixture today); fine, add `ids` join to deps if models ever change.
7. Folio renders `NextStep` twice (`.mnext` and `.dock`); only one is visible per breakpoint, but both stay in the tree. If CSS hides with `display:none` it is out of the a11y tree (OK); verify it is not `visibility`/offscreen only.

## Checked, no defect

- Effects: `useCurrent`, `useGone`, key handler, and the App focus-on-title effect clean up listeners/observers; deps are `[fx.id]`/`[fx]`/`[r.page]`, none re-run per render. Inspector focus uses a `dataset.f` guard (inline ref re-fires each render but only focuses once per mount).
- Reduced motion: all new animations/transitions sit in `prefers-reduced-motion: no-preference`; `morph` skips under reduce; scroll-behavior forced auto.
- Shared shell: `Card`/`CardHead` only gain data attributes; `PageHead`/`Unoffered`/`CardLabel` are presentational (behaviour change on other screens is wording only, plus finding 1). `PAGE_TITLE.cockpit` renamed to "Needs you" and its test updated to a literal.
- Tests: updated proofs/renderDecision/route tests assert literal values; no source-text assertions.

## ponytail-review (over-engineering)

- `ReviewG3.tsx` module-level mutable `opener` and `stepDir` globals: acceptable (single reader), but a `ponytail:` note naming the single-instance ceiling would be honest.
- `morphTo` hash round-trip inside a transition (`hashchange` + `setTimeout`) is the heaviest piece for a cosmetic effect; keep only if the browser pass shows it matters.
- `scripts/textures.py` + 5 SVG textures and ~715 net CSS lines: design scope, not logic; nothing to delete on correctness grounds.

## Resolution

Should-fix 1: `Unoffered` now takes its tail from `unofferedTail(conn)` (modules.ts): "checking what the local service offers…" while loading, the old wording for `live` and `down`; literal test in modules.test.ts.
Should-fix 2: `hunks()` test in excerpt.test.ts (literal windows and blocks, exact rows, +2/-1 counts, a block in no window, another path). Wrong case tried: capped the add rows to one in `hunks()`; the new test failed; restored.
Should-fix 3: `More` has a window Escape listener again (skips `defaultPrevented`, refocuses the button).
Nits 1-5 fixed (open `dialog[open]` ignored by the reader keys; `.then(after, after)` in morph.ts, the only call site; header "fixture text"; AgentPanel Escape checks `defaultPrevented`; gate wording "Accept and Refuse are off on sample data; sources opened: n of m."), plus a `ponytail:` note on the `opener`/`stepDir` globals. Nit 7 confirmed: `.mnext` and `.dock .next` hide with `display: none`. Nits 6 skipped.
Checks: `npm test` 766 pass, 0 fail; `tsc --noEmit` clean.
