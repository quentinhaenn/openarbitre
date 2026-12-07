# ST-69 review (self-check only; the real review is run by the pilot)

- AC-1..AC-5 covered in `crates/web/ui` (`questions.ts`, `screens/Questions.tsx`, `screens/Knowledge.tsx`, `day.ts`); AC-6: only `crates/web/ui`, dist and this story folder changed.
- T-4 resumed (see `01_story.md`): environment chosen by the pilot, statements shown, Both always, Keep first/second when sides are known.
- Tests: `questions.test.ts`, `day.test.ts`; each behaviour broken once and watched to fail (see the PR body).
- Not checked by a test: the three screens (no DOM test harness in `crates/web/ui`), only `tsc` and the build.

## debt (berzerk 2026-12-07)
- `question.list` and `seen` are pilot-only: the list is read only while the Touch ID window is open (no prompt on page load). ponytail: a server read without the window would remove the empty "open the window" state.
- Confirm and Correct go through the plain mutating route, not the pilot one; the author is what the server gives a caller that is not a session (A-3).
- Alerted notes are a second `search` with `states: ['alerted']`, first page only (20 results).
- The corrected-statement field is not cleared when another note is selected.
