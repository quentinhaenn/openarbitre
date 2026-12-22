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

## Fourth pass (T-5a): verdicts, rules, checks and merge state as the engine serves them

One independent reviewer (Opus, read-only, `reviewer` + `ponytail-review`), two rounds. Round 1 on bacf9f18: blocking (2 blockers, 8 should-fix). Round 2 on the fixes: not blocking (3 should-fix, nits). The fixes made after round 2 were checked by tests and the browser journeys, not by a third review.

Fixed, blockers: a source counted as opened before its text arrived, which unlocked Accept (it now counts once its text was shown or could not be read); the page said a verdict holds while the files stay the same, but its digest covers the sentence and the paths only (a verdict given at another head is now said as such, in the well and in the ledger).
Fixed, others: the Merge row no longer uses facts of another head, of a merged or closed pull request, or of one that left the list; rules read "none violated", never "hold"; a decision without a source is matched on text and base (W-2 amended); the reason a decision has no verdict control is the true one; the summary can be read again, and computed again when it uses another base; a recorded verdict is announced; the GitHub list shows its age, a refresh and the refusal of a refresh; "none failing" needs every item to say success; unreadable decisions are not an empty list.
Ponytail lens: the `live` option of `buildModel`, `src()` and two copies of `short` deleted.
Left, with reason: `toReview` drops a decision without id or summary (the engine emits none); `j`/`k` do not reach "Other decisions" (B.3 brings one list); `o` stays on a source still being read, `]` moves on; `render/*.mjs` journeys are run by hand, like `reading.mjs`.
Wrong cases tried, each made a test fail, then restored: link ignoring the base; zero rules reading as evaluated; the head check of a verdict removed; an unreadable source not counted; a source counted on opening; an unlisted pull request keeping its blocker; verdicts of another head not counted; a merged pull request accepting verdicts.
Not checked: a verdict against the real service with a real Touch ID window. The journey uses a stubbed service.

## Fifth pass (T-13): skipped and neutral checks

One independent reviewer (Opus, read-only, `reviewer` + `ponytail-review`), one round on 61e5842c: not blocking, 3 should-fix, 5 nits. The merge guard is unchanged in code and in behaviour.
Fixed: a success rollup contradicted by its own checks is no longer drawn as a pass in the old list; "none of the checks listed succeeded" (the list stops at 50); the contract row is written as a proposal in `04_plan.md`, for the pilot to sign; an empty list under a success says so; the counts are in the icon's tooltip; a test renamed after what it checks; one helper instead of three copies.
Left, with reason: a list stored before the upgrade keeps `success` for a skipped check until its next refresh (no migration for a cache).
Wrong cases tried, each made a test fail, then restored: `SKIPPED` read as a success in the engine; a success rollup always drawn as a pass; the contradicting checks ignored.
The fixes after the review were checked by tests, not by a second review.

## Sixth pass (T-14): the merge from the review page

One independent reviewer (Opus, read-only, `reviewer` + `ponytail-review`), two rounds.

**Round 1, on c6fa7b5e: blocking.** With the "a session is still working" question open, a push made "Yes, merge" send the new head, which the pilot had not read. Seven should-fix with it. Fixed: one condition stops the three merge buttons and `merge()` itself; a new head starts the box again (no reason or refusal survives it); no second merge after a success; GitHub is read again after an unconfirmed one, and its words stay in the box; the box names the account that merges; three sentences that claimed too much; the focus stays in the box; a check that could not fail.

**Round 2, on 102e006f: not blocking.** One should-fix, introduced by round 1: in the old list, the refresh after `pr_head_moved` moved the row to a head nobody had read and removed the refusal. Fixed, with a journey case that failed first. Three nits fixed. These last fixes were checked by the tests and journeys, not by a third review.

Left, with reason:
- a pull request listed by both accounts opens with the first one (as before); the box names the account;
- a rule refusal is silent when the pilot leaves the page while the merge is in flight (as in the old list): nothing was merged;
- a merge already being refreshed is not refreshed twice: the outcome text stays in the box.

Wrong cases tried, each made a journey fail, then restored: the question ignoring a moved head, or a blocked pull request; Merge on again after a success; GitHub not read again after a refusal; a refused decision that does not stop the merge.
Not checked: a merge on real GitHub, and the real Touch ID prompt.
