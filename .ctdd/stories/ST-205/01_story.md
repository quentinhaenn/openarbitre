# ST-205: read a law and see whether it holds (MVP C.4, reduced scope)

Revision of 2026-12-22. It replaces the plan of 2026-12-21 (`3d0ed00e`, 61 sessions with the editor) after the pilot's [scope reduction](../../cadre/mvp/scope-reduction-2026-12-21.md) and after what landed on `main` since. The earlier text stays in git; it is the starting point when the editor returns.

Unit C.4 of stream C. Zone `Gen` (interface only). **Not validated: nothing here is built before the pilot's answer** to the three questions below.

## Need

A session proposes a law in its working copy. The pilot must read it, see what the compiler says about it at the right place, and see what the last verification proved, without opening an editor or a terminal.

Today's Laws page shows the main checkout's law as uncoloured text with one line per diagnostic. It never shows a proposed law, has no page per rule, shows a result as a badge with no rule for how old it is, and does not follow the G3 design of Review.

## What the pilot gets

1. **A page per rule** in the G3 composition: the list of rules on the left, the rule in the middle with its title, result and age, the coloured source beside it.
2. **Proposed or current.** For each session's copy of the repository, the law as it stands in that copy, uncommitted lines included, with the compiler's findings on their exact words, and the lines added or removed against the current law.
3. **Check.** Selecting a copy checks it with the real compiler (`law.check`); one button checks it again after the session has changed it.
4. **What was proven, in exact words**: tests, exercise, model exploration and proof stay four separate statements; an old result is shown as old.

Points 1 and 4 come first (PR 1) and wait for nothing. Points 2 and 3 (PR 2) wait for the engine's #510.

## Three questions for the pilot

| # | Question | Recommendation | If the answer is no |
|---|---|---|---|
| **P-1** | Build the reader with plain page elements and leave CodeMirror for the day editing returns? This changes the 2026-12-21 note, which kept the CodeMirror tasks because the read-only layer was planned on it. | **Yes.** Laws are 9 to 35 lines long today: a read-only page needs no editor engine, no new dependency, no 135 kB chunk and no size gate. **The cost:** requirement RC-L11 wants reading and editing in one component, so this source view will probably be replaced when editing returns; its word colouring, its placing of findings and its page stay. | The reader is built on CodeMirror as in `3d0ed00e` (T-1, T-7, T-8, T-9, T-11): 7 sessions more, and the already validated dependency is installed. |
| **P-2** | Add a `repo` input to `law.check` before #510 is signed? #510 gives it `{domain, text, worktree?}` only, so it always works on the repository the server was started in. | **Yes.** With several projects, Check would refuse every copy of the others. With `repo`, the engine itself proves that a copy belongs to the repository. A small addition to a contract row that is not signed yet, in stream A. | Check is offered only for the server's own repository, and the page says so for the others. |
| **P-3** | Drop the early "frame focus" PR? | **Yes.** `screens/Frame.tsx` is used by one screen, `Scenarios.tsx` (sample data). Review and this page do not use it, and the Knowledge tasks that waited for it are postponed. | It stays as planned in `3d0ed00e` (4 sessions); nothing here waits for it. |

## Acceptance criteria

PR 1:

1. The 45 keywords of the page equal the compiler's; a word added on either side fails a test.
2. The source shows line numbers, coloured words, and every finding on its line, or on its exact words once the engine serves them. A finding outside the text is listed apart, never moved to a nearby line.
3. Only a `pass` that the engine says is not stale is drawn as success, here and in the rules card of the story and project pages. Until #510 the engine does not say: the page shows the result with its revision and date, and says that its freshness is unknown.
4. A result attaches to a rule by its id. A result whose rule is gone is listed as such; an id used twice gets no result.
5. A compiled spec older than its law is a sentence of its own, not a compile error.

PR 2:

6. A copy's text appears only once the engine has accepted that copy, with its path and session. The text of one copy is never shown under the name of another. The text checked is the text shown.
7. A check refused, a copy that cannot be read, a law absent from the copy and a check with no finding are different sentences. The last says that it is neither a test result nor a proof. A failed check keeps the previous answer and its time.
8. Added and removed lines, and removed rules, are all visible.
9. A copy shows its own verification results or says that it has none; the main checkout's results never appear as the copy's.
10. No example is given a value that nothing executed; one that depends on an unresolved name says which name.

Both: everything works by keyboard and at 390 px, and follows G3 beside the reference captures `g-forge-folio-t3-law.jpg` and `g-forge-folio-t3-law-edit-390.jpg` (without its editing controls).

## Out of scope

- Editing, drafts, saving, conflicts (postponed on 2026-12-21).
- Detecting a law changed after its plan was validated (frozen with S-A5 PR 2; the page must not suggest it does).
- Evaluating an example. Going from a name to its Rust source (the engine serves ids, no file and line).
- A rule "in words" beyond its written title: no source serves it.
- A link straight to a proposed text: the address holds the rule, not the copy. Needs you cannot open a proposal in one step yet.
- Any change here to Rust, the contract, presence or `store.tsx`.

## Dependencies

- **PR 1 starts at validation.** It uses `law.status`, `law.compile` and `law.verify` as they are on `main`. It edits three files that #510 also edits (`laws.ts`, `laws.test.ts`, `screens/Laws.tsx`): whichever merges second takes `main` in and applies LW-109, which contradicts #510's test "a missing flag is fresh".
- **PR 2 waits for #510** merged with T-10 (facts per rule), T-11 (`law.check`) and P-2's `repo`. The first two are not written yet.

## Cycle

Full cycle kept, although the reduced scope would fit the light one: the plan exists and the page states guarantees. One independent devil's-advocate pass (`05_da_review.md`), then the phase 8 review on each PR.
