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

## Review of T-4 (PR #300)

Verdict: APPROVED. Reviewer and ponytail-review run on the diff of `origin/main...HEAD`.

- Inputs match the server: `question.show` takes `question` + `environment` (enum employer|personal, required, `arbitre_memory_vocab.rs`); `answer` takes `question` + `option` (`keep_first|keep_second|both`). The UI sends exactly these; the environment is always the pilot's button, never defaulted.
- Sides: `Pair::new` orders `a <= b` (string order); `examples` iterates a `BTreeSet<String>` of the same ids (explicit pair: the two knowledge ids), so statements come out in id order, first id first; `keep_first` keeps `a` and drops `b`. Verified in `crates/memory/src/answer.rs` and `contradict.rs`. A withdrawn statement is still shown, so the pair stays two. Missing, other-environment or other-project statements give fewer than 2 rows or statements, so `sidesOf` returns null and only Both is offered. No MAJOR.
- Tests: `questions.test.ts` asserts literal values and the null cases (disjoint motif, one statement, two projects, empty); `npm test` 187 pass. Build run: `crates/web/dist` clean.
- MINOR: two partitions of one project in one environment give two rows with the same project, so a duplicate React key (screen only; sides are then unknown anyway). Not fixed.
- MINOR: the screen has no DOM test (known, stated in the PR).
- ponytail: lean.
