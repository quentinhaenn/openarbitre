# ST-220 phase 8 review (independent reviewer, one pass)

Verdict: no blocking issue. Fixed in this PR: withdrawn "still owed" only when a refusal exists; "N decisions to review" instead of an asserted zero; unknown evidence kinds read unknown (only `resolved` is "not a fact"); inert verdict buttons are `disabled` and not primary; keyboard focus follows "go to decision"; dead fields removed; "partial" without limits says "no reason given".
Left, with reason: RC-R3 collapsed mechanical list (fixtures hold none), full-diff path (wiring PR), inline styles to classes (polish), no render test of ReviewG3 (no DOM test harness in the UI; the model is tested, the screen was checked in headless Chrome at 1440 and 390), focus-visible rules rely on the shell style.
Ponytail lens: `bump` and dead fields deleted.

## Second pass (PR #548): Inspect panel, gate, folds, narrow layouts

One independent reviewer (Sonnet, read-only) plus the ponytail lens, one pass.
Fixed: a contradicting proof shown open by default no longer counts as "opened by you" (the gate counts only the pilot's own opens and inspections); `[`, `]` and Escape ignored in form fields; focus moves to the panel on open; a stale target is dropped when the fixture changes; Inspect buttons carry their claim as accessible name with a stable label; gate text no longer promises enablement; Full diff summary says "only the windows around cited lines"; unused `compact` prop removed.
Left, with reason: stepping with `]` counts as opening (stated: Inspect counts as opened); `aria-modal` on the sheet at <= 900 px (no dialog infrastructure, focus is moved and Escape closes); no DOM test harness, so the screen is checked by rendering (captures/) and the store, gate, step, byPath and mechanicalWords are unit-tested; mechanical list is a collapsed row reading 0 because every fixture reports 0 mechanical.
Wrong case tried: gate comparison inverted, `proofs.test.ts` failed, restored.
Mobile review page could not scroll (main was overflow hidden at <= 900 px): fixed here.

## Third pass: wiring to real pull requests (diff.report, diff.excerpt)

One independent reviewer (Sonnet, read-only) plus the ponytail lens, one pass. No blocking issue.
Fixed: opened proofs were keyed by locator, so "Read again" on a moved head kept them opened (fx id now carries the head); the live banner said nothing is sent while "Read again" stores the comparison (reworded); dead `live.head` removed.
Left, with reason: Full diff opened before the project list is read stays empty until reopened; the clone directory is not in the report, so each declared repository is tried until one holds the commit (suggestion for B: clone path in `Report`, not a prerequisite); the list gives no base, so the clone's default branch is used.
Wrong case tried: `excerptRef` old/new swapped, `live.test.ts` failed, restored.
Checked live on a scratch store copy (port 8497, stub for prs.* only): #551 complete with six decisions, excerpts and Full diff read; head not in clone gives head_unavailable; no clone gives pr_not_local.

Rebased onto the merged G3 reference (#553): the wiring was re-applied on its components (reader, running head, footer, keys j/k/o, `[` `]`, Escape untouched). Two items its last pass left open are closed here: on phones a live connection hides the status line, so the tab bar and the next-step bar remain (two bars, not three); "1 untouched callers" is pluralized in the UI (`singular` in reportWords.ts, tested), not in the analyzer text. The dock-overflow fix of the earlier pass is no longer needed (the reference's dock is compact).

## Fix: renamed and modified files
The old side of a block whose file was renamed now reads `old_path` at `comparison.base.resolved` (diff.excerpt, reader, File changes, Full diff); the window is shown under the current path. Test: `live.test.ts` "a renamed and modified file". Wrong case tried: the old-path lookup disabled, the test failed, restored.
