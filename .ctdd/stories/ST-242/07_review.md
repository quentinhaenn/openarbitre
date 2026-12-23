# ST-242 delivery 1 - Phase 8 review (independent)

One Opus reviewer (effort medium) who did not write the code. Reviewed at `6e672c04`, read only, with probes and faults in a copy. The code was written by a fresh Sonnet coder from the red tests; the author of the sheet then changed two lines of it (the test paths, the end-of-page rule) and one test case, before the review.

**Verdict: approve with fixes.** Nothing that was on the page is lost; Accept, Refuse, the gate section and the merge box are untouched and outside the folds.

| Finding | Answer (`5ced02ac`) |
|---|---|
| 1, blocking: opening a fold without scrolling left "Decision 1" in the running head while quotes were read (AC-4) | The size of the page is watched. Case added to AC-4. |
| 2: quotes could disappear with every test green: the fixture had no comment, no unknown source, one role | The three are in the fixture, and each quote is compared, once. |
| 3: a contradicted observation was named on the outer fold, then not found inside | Its closed row says "contradicts". |
| 4: a removed rule still in the specification was counted twice | Counted once, as a removed rule. The exact text is asserted. |
| 5: coming back to a pull request restored the position but not the folds | The open folds are kept with the position, until the page is reloaded. |
| 6: two section titles were no longer headings | They are headings inside the summary. |
| 7, nit: focus lost when the fold of the opened source was closed | It goes to the closed row. |
| 8, nit: an empty fold when nothing is unexplained | A plain line. No test: seen by reading only. |
| 9, to cut: a second `groupBy`, a needless `return` | Done. |

Findings 1 to 7 were seen failing on the code before the fixes, except 2, which is a hole of the tests: see the faults below. The fixes were not read again by the reviewer.

## Wrong cases tried after the fixes (`--folds`, 19 of 19 without a fault)

| Fault | Cases red |
|---|---|
| quotes of an unknown source not rendered | 4 |
| code comments not rendered | 6 |
| only the last role rendered | 4 |
| page size not watched | 2 |
| open folds forgotten | 2 |

Not checked: a real screen reader, contrast, real touch, Safari, Firefox, the live service.

## Delivery 2 (the summary, then one decision)

One independent Opus reviewer (effort medium) on `3ffa1320`, after the older browser cases were adapted. Verdict: not ready, one blocking finding, five to fix. No way found to accept without every source shown, nor to merge on a head that was not read.

| Finding | After |
|---|---|
| B1, a typed refusal lost when its decision is left; a rejected refusal lost silently | Fixed: what a verdict well holds outlives it, the call in flight included; a failure is said outside the page. |
| F1, the bar said "no blocker reported" over a listed blocker | Fixed: the bar reads the blockers of the list. |
| F2, "the check runs when you merge" with the summary unread | Fixed. |
| F3, a recorded refusal left the blockers when the head moved | Fixed. |
| F4, cited contradiction, `no-rule` pointing to a covered decision, observation source unreadable, `decisions` with no cause, stale review | Fixed; new line `stale-review`. |
| F5, the report's own importance shown nowhere | Fixed, when no summary decision is matched. |
| Minor: double `esc`, rank moving under the reader, "no other use observed" without a comparison, running head without a scroll, description link, two weak assertions | Fixed. |
| Minor: a written reason asked by the merge while a decision is open is said only on return; `esc` with the "More" menu open leaves it open; the page title does not change with the decision | Not fixed. |

Each fix has a case, seen failing on the code before it, but the `reveal()` selector cleanup, which changes nothing observable. The fixes were not read again by the reviewer.

Not checked: a real screen reader, real touch, contrast, Safari, Firefox, the real #618, #510 and #634 reports, more than seven decisions in a browser, the live service.
