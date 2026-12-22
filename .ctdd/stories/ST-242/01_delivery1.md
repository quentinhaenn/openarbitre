# ST-242, delivery 1 - Review: the long sections folded, and a banner that tells the truth

Light cycle, size S, zone Gen (interface only: no action, no contract). Proposal: [`01_story.md`](01_story.md). **No product code before the pilot's go on the proposal.**

## Need

The page of #618 is 161 screens high at 1440 px, and 90 % of it is unexplained changes and observations. The banner says "Decision 1" where no decision is read. On a phone the next-step bar is under the navigation.

## Acceptance criteria

- **AC-1 Folded, and built when opened.** Stories and specifications, commit messages and comments, unaddressed observations and unexplained changes are closed folds. Before one is opened it holds no element and no `diff.excerpt` is asked.
- **AC-2 A closed fold says how many, and names what to look at.** Named, in this order: contradicted by a source (one fact is counted once: a removed rule is only a removed rule); tests removed; tests checking less; rules removed; laws changed; items used in 10 places or more outside the tests; binary files; every other kind. Only untouched callers and tests, lockfiles, generated files and renames are routine. A kind nobody knows yet is named, never silent. Unexplained changes say the share of lines in no decision.
- **AC-3 Counters equal what the folds hold.** Every quote is in exactly one fold, an unknown source included. Unexplained changes are one fold per file; the code of a file is read when the file opens. Closing a fold removes its content.
- **AC-4 The running head names a decision only when one is read.** Before the first: "1 decision below". After the last, the end of the page included: as today, "Accounting and file changes".
- **AC-4 bis (review).** Opening or closing a fold corrects the running head without a scroll. Coming back to a pull request finds the same folds open at the same place.
- **AC-5 A fold is not a source.** Accept stays locked after every fold is opened. Verdicts, other decisions, kept refusals and the merge box stay on the page, without a click, at their place. The limits of the analysers too.
- **AC-6** A source opened from a fold closes on its own row, the fold still open.
- **AC-7** At 390 px the next-step bar is entirely above the navigation, and the folds are 44 px high.

A story passage is "changed here" when a new line of the comparison falls inside its range. Without a comparison, nothing is said to be changed or unchanged. A passage that only lost lines counts as unchanged: known limit.

## Tasks

- T-1: this sheet and the red tests. **Done.**
- T-2 `src/folds.ts` (pure): `quoteFolds`, `storyWords`, `quoteWords`, `observationWarnings`, `unexplainedWarning`, `reading`. Reuse the types of `renderDecision.ts`. AC-2, AC-3, AC-4.
- T-3 `ReviewG3.tsx`, function `Leaf`: the four sections become folds, with the class `fold` that exists. Hooks the tests read: `data-fold` (`stories`, `quotes`, `observations`, `unexplained`), `data-warn` on the warnings, `data-observation=<id>`, and `details[data-file=<path>]` inside the unexplained changes. Reuse `Evidence`, `Unexplained`, `St`. `visible()` on every quoted text. Runner: l.569, and `useCurrent` for the end of a short page (`render/reading.mjs` covers it). AC-1 to AC-6.
- T-4 `g3.css`: the phone bar and the fold height. AC-7.

## Lines agreed with the neighbours (2026-12-22)

- Merge box session (ST-208): nothing in `ReviewG3.tsx` nor `g3.css`. The Merge heading and the `<MergeBox>` call stay as they are.
- Kept refusals session: one import and the `blocked=` prop of `<MergeBox>`. `GateSection` stays rendered without a click, at its place.
- Whoever merges second merges `main` and keeps both.

## Red tests

- `src/folds.test.ts`, 11 tests: red because the module does not exist.
- `render/review-live.mjs --folds`, 15 cases (7 at 1440 px, 8 at 390 px): all red on today's page.
- `render/review-live.mjs`, "4 Retry under Unexplained changes": now opens the fold and the file first; red until then.

**Can they pass, and can they fail?** A throwaway implementation outside the repository turned them all green, with the whole of `review-live.mjs` and `reading.mjs`. Twelve faults put in its pure part were caught, but for one that changed no behaviour. It is not committed: the coder starts from the tests.

On the delivered code, review fixes included, #618: 6.8 screens at 1440 px, 5.5 at 1100 px, 8.5 at 390 px; 344 elements; first decision after 1.7, 1.3 and 2.2 screens.

Measured with the throwaway on #618 (`32b17c53..3f4a4819`): 6.5 screens at 1440 px (161 today), 5.3 at 1100 px (126), 7.5 at 390 px (212); 340 elements (11,263); first decision after 1.5 screens at 1440 px (13.4).

## Out of scope

The summary, the ranking, one decision at a time and Back (delivery 2). What the engine quotes (delivery 4).
